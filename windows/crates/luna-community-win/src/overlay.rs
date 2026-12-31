//! Always-on-top translucent floating bilingual subtitle bar rendered with
//! Direct2D + DirectWrite into a premultiplied BGRA DIB and presented via
//! `UpdateLayeredWindow` (zero GPU requirement, crisp ClearType/alpha CJK text,
//! draggable when unlocked, and instant `WS_EX_TRANSPARENT` click-through lock).

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;
    use std::mem::size_of;

    use windows::core::{w, HSTRING, PCWSTR};
    use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
    use windows::Win32::Graphics::Direct2D::Common::{
        D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT, D2D_RECT_F,
    };
    use windows::Win32::Graphics::Direct2D::{
        D2D1CreateFactory, ID2D1DCRenderTarget, ID2D1Factory, D2D1_DRAW_TEXT_OPTIONS_NONE,
        D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_FEATURE_LEVEL_DEFAULT,
        D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_DEFAULT,
        D2D1_RENDER_TARGET_USAGE_NONE, D2D1_ROUNDED_RECT,
    };
    use windows::Win32::Graphics::DirectWrite::{
        DWriteCreateFactory, IDWriteFactory, DWRITE_FACTORY_TYPE_SHARED,
        DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_NORMAL,
        DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        DWRITE_TEXT_ALIGNMENT_CENTER,
    };
    use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC,
        SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS,
        HBITMAP, HDC, AC_SRC_ALPHA, AC_SRC_OVER,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, GetWindowLongPtrW, GetWindowRect,
        RegisterClassW, SetWindowLongPtrW, SetWindowPos, ShowWindow, SystemParametersInfoW,
        UpdateLayeredWindow, GWL_EXSTYLE, HTCAPTION, SPI_GETWORKAREA, SWP_FRAMECHANGED,
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SW_HIDE, SW_SHOWNOACTIVATE,
        ULW_ALPHA, WM_NCHITTEST, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
        WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
    };

    const OVERLAY_CLASS: PCWSTR = w!("LunaFloatingOverlayWnd");

    unsafe extern "system" fn overlay_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if msg == WM_NCHITTEST {
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
            if (ex & WS_EX_TRANSPARENT.0) == 0 {
                return LRESULT(HTCAPTION as isize);
            }
        }
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    pub struct FloatingOverlay {
        pub hwnd: HWND,
        d2d_factory: ID2D1Factory,
        dwrite_factory: IDWriteFactory,
        render_target: ID2D1DCRenderTarget,
        width: i32,
        height: i32,
        click_through: bool,
        visible: bool,
    }

    impl FloatingOverlay {
        pub fn create(hinstance: HINSTANCE) -> Result<Self, String> {
            unsafe {
                let wc = WNDCLASSW {
                    lpfnWndProc: Some(overlay_wnd_proc),
                    hInstance: hinstance,
                    lpszClassName: OVERLAY_CLASS,
                    ..Default::default()
                };
                let _ = RegisterClassW(&wc);

                let mut work = RECT::default();
                let _ = SystemParametersInfoW(
                    SPI_GETWORKAREA,
                    0,
                    Some(&mut work as *mut _ as *mut c_void),
                    Default::default(),
                );
                let screen_w = (work.right - work.left).max(640);
                let width = ((screen_w as f32) * 0.72).round().clamp(520.0, 960.0) as i32;
                let height = 128;
                let x = work.left + (screen_w - width) / 2;
                let y = (work.bottom - height - 48).max(work.top + 24);

                let ex_style = WS_EX_TOPMOST | WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
                let hwnd = CreateWindowExW(
                    ex_style,
                    OVERLAY_CLASS,
                    w!("Luna Live Subtitles"),
                    WS_POPUP,
                    x,
                    y,
                    width,
                    height,
                    None,
                    None,
                    hinstance,
                    None,
                )
                .map_err(|e| format!("CreateWindowExW(overlay) failed: {e}"))?;

                let d2d_factory: ID2D1Factory =
                    match D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None) {
                        Ok(f) => f,
                        Err(e) => {
                            let _ = DestroyWindow(hwnd);
                            return Err(format!("D2D1CreateFactory failed: {e}"));
                        }
                    };
                let dwrite_factory: IDWriteFactory =
                    match DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED) {
                        Ok(f) => f,
                        Err(e) => {
                            let _ = DestroyWindow(hwnd);
                            return Err(format!("DWriteCreateFactory failed: {e}"));
                        }
                    };
                let props = D2D1_RENDER_TARGET_PROPERTIES {
                    r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                    pixelFormat: D2D1_PIXEL_FORMAT {
                        format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                    },
                    dpiX: 96.0,
                    dpiY: 96.0,
                    usage: D2D1_RENDER_TARGET_USAGE_NONE,
                    minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
                };
                let render_target = match d2d_factory.CreateDCRenderTarget(&props) {
                    Ok(rt) => rt,
                    Err(e) => {
                        let _ = DestroyWindow(hwnd);
                        return Err(format!("CreateDCRenderTarget failed: {e}"));
                    }
                };

                Ok(Self {
                    hwnd,
                    d2d_factory,
                    dwrite_factory,
                    render_target,
                    width,
                    height,
                    click_through: false,
                    visible: false,
                })
            }
        }

        pub fn show(&mut self, show: bool) {
            self.visible = show;
            unsafe {
                let _ = ShowWindow(self.hwnd, if show { SW_SHOWNOACTIVATE } else { SW_HIDE });
            }
        }

        pub fn is_visible(&self) -> bool {
            self.visible
        }

        pub fn set_click_through(&mut self, enabled: bool) -> bool {
            unsafe {
                let cur = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE) as u32;
                let next = if enabled {
                    cur | WS_EX_TRANSPARENT.0
                } else {
                    cur & !WS_EX_TRANSPARENT.0
                };
                SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, next as isize);
                let _ = SetWindowPos(
                    self.hwnd,
                    None,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                );
                let after = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE) as u32;
                let verified = ((after & WS_EX_TRANSPARENT.0) != 0) == enabled;
                if verified {
                    self.click_through = enabled;
                }
                verified
            }
        }

        pub fn dimensions(&self) -> (i32, i32) {
            let mut rc = RECT::default();
            unsafe {
                if GetWindowRect(self.hwnd, &mut rc).is_ok() {
                    return ((rc.right - rc.left).max(0), (rc.bottom - rc.top).max(0));
                }
            }
            (self.width, self.height)
        }

        pub fn render(
            &mut self,
            original: &str,
            translation: &str,
            bilingual: bool,
            font_scale: f32,
        ) -> Result<(), String> {
            let _ = &self.d2d_factory;
            let w = self.width;
            let h = self.height;
            let scale = font_scale.clamp(0.75, 2.0);

            unsafe {
                let hdc_screen: HDC = GetDC(None);
                let hdc_mem: HDC = CreateCompatibleDC(hdc_screen);
                let bmi = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER {
                        biSize: size_of::<BITMAPINFOHEADER>() as u32,
                        biWidth: w,
                        biHeight: -h, // top-down DIB
                        biPlanes: 1,
                        biBitCount: 32,
                        biCompression: BI_RGB.0,
                        ..Default::default()
                    },
                    ..Default::default()
                };
                let mut bits: *mut c_void = std::ptr::null_mut();
                let hbm: HBITMAP = CreateDIBSection(hdc_mem, &bmi, DIB_RGB_COLORS, &mut bits, None, 0)
                    .map_err(|e| {
                        let _ = DeleteDC(hdc_mem);
                        let _ = ReleaseDC(None, hdc_screen);
                        format!("CreateDIBSection failed: {e}")
                    })?;
                let old_obj = SelectObject(hdc_mem, hbm);

                let rc = RECT {
                    left: 0,
                    top: 0,
                    right: w,
                    bottom: h,
                };
                let draw_res = (|| -> Result<(), String> {
                    self.render_target
                        .BindDC(hdc_mem, &rc)
                        .map_err(|e| format!("BindDC failed: {e}"))?;
                    self.render_target.BeginDraw();
                    let inner_draw = (|| -> Result<(), String> {
                        self.render_target.Clear(Some(&D2D1_COLOR_F {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 0.0,
                        }));

                        let bg_brush = self
                            .render_target
                            .CreateSolidColorBrush(
                                &D2D1_COLOR_F {
                                    r: 0.07,
                                    g: 0.09,
                                    b: 0.13,
                                    a: 0.88,
                                },
                                None,
                            )
                            .map_err(|e| format!("CreateSolidColorBrush(bg) failed: {e}"))?;
                        let border_brush = self
                            .render_target
                            .CreateSolidColorBrush(
                                &D2D1_COLOR_F {
                                    r: 1.0,
                                    g: 1.0,
                                    b: 1.0,
                                    a: if self.click_through { 0.09 } else { 0.22 },
                                },
                                None,
                            )
                            .map_err(|e| format!("CreateSolidColorBrush(border) failed: {e}"))?;
                        let orig_brush = self
                            .render_target
                            .CreateSolidColorBrush(
                                &D2D1_COLOR_F {
                                    r: 0.82,
                                    g: 0.86,
                                    b: 0.92,
                                    a: 0.92,
                                },
                                None,
                            )
                            .map_err(|e| format!("CreateSolidColorBrush(orig) failed: {e}"))?;
                        let trans_brush = self
                            .render_target
                            .CreateSolidColorBrush(
                                &D2D1_COLOR_F {
                                    r: 1.0,
                                    g: 1.0,
                                    b: 1.0,
                                    a: 1.0,
                                },
                                None,
                            )
                            .map_err(|e| format!("CreateSolidColorBrush(trans) failed: {e}"))?;

                        let rounded = D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F {
                                left: 2.0,
                                top: 2.0,
                                right: (w - 2) as f32,
                                bottom: (h - 2) as f32,
                            },
                            radiusX: 18.0,
                            radiusY: 18.0,
                        };
                        self.render_target.FillRoundedRectangle(&rounded, &bg_brush);
                        self.render_target.DrawRoundedRectangle(&rounded, &border_brush, 1.5, None);

                        let orig_fmt = self
                            .dwrite_factory
                            .CreateTextFormat(
                                w!("Segoe UI"),
                                None,
                                DWRITE_FONT_WEIGHT_NORMAL,
                                DWRITE_FONT_STYLE_NORMAL,
                                DWRITE_FONT_STRETCH_NORMAL,
                                15.0 * scale,
                                w!("zh-CN"),
                            )
                            .map_err(|e| format!("CreateTextFormat(orig) failed: {e}"))?;
                        let _ = orig_fmt.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
                        let _ = orig_fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);

                        let trans_fmt = self
                            .dwrite_factory
                            .CreateTextFormat(
                                w!("Segoe UI"),
                                None,
                                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                                DWRITE_FONT_STYLE_NORMAL,
                                DWRITE_FONT_STRETCH_NORMAL,
                                20.0 * scale,
                                w!("en-US"),
                            )
                            .map_err(|e| format!("CreateTextFormat(trans) failed: {e}"))?;
                        let _ = trans_fmt.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
                        let _ = trans_fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);

                        if bilingual {
                            let orig_text = HSTRING::from(if original.is_empty() {
                                "等待语音输入…"
                            } else {
                                original
                            });
                            let orig_rect = D2D_RECT_F {
                                left: 24.0,
                                top: 12.0,
                                right: (w - 24) as f32,
                                bottom: (h / 2 - 2) as f32,
                            };
                            self.render_target.DrawText(
                                orig_text.as_wide(),
                                &orig_fmt,
                                &orig_rect,
                                &orig_brush,
                                D2D1_DRAW_TEXT_OPTIONS_NONE,
                                Default::default(),
                            );
                            let trans_text = HSTRING::from(if translation.is_empty() {
                                "Ready for live translation"
                            } else {
                                translation
                            });
                            let trans_rect = D2D_RECT_F {
                                left: 24.0,
                                top: (h / 2 - 4) as f32,
                                right: (w - 24) as f32,
                                bottom: (h - 12) as f32,
                            };
                            self.render_target.DrawText(
                                trans_text.as_wide(),
                                &trans_fmt,
                                &trans_rect,
                                &trans_brush,
                                D2D1_DRAW_TEXT_OPTIONS_NONE,
                                Default::default(),
                            );
                        } else {
                            let trans_text = HSTRING::from(if translation.is_empty() {
                                "Ready for live translation"
                            } else {
                                translation
                            });
                            let full_rect = D2D_RECT_F {
                                left: 24.0,
                                top: 12.0,
                                right: (w - 24) as f32,
                                bottom: (h - 12) as f32,
                            };
                            self.render_target.DrawText(
                                trans_text.as_wide(),
                                &trans_fmt,
                                &full_rect,
                                &trans_brush,
                                D2D1_DRAW_TEXT_OPTIONS_NONE,
                                Default::default(),
                            );
                        }
                        Ok(())
                    })();
                    let end_res = self
                        .render_target
                        .EndDraw(None, None)
                        .map_err(|e| format!("EndDraw failed: {e}"));
                    inner_draw?;
                    end_res?;

                    let mut win_rc = RECT::default();
                    let _ = GetWindowRect(self.hwnd, &mut win_rc);
                    let pt_dst = POINT {
                        x: win_rc.left,
                        y: win_rc.top,
                    };
                    let size = SIZE { cx: w, cy: h };
                    let pt_src = POINT { x: 0, y: 0 };
                    let blend = BLENDFUNCTION {
                        BlendOp: AC_SRC_OVER as u8,
                        BlendFlags: 0,
                        SourceConstantAlpha: 255,
                        AlphaFormat: AC_SRC_ALPHA as u8,
                    };
                    UpdateLayeredWindow(
                        self.hwnd,
                        hdc_screen,
                        Some(&pt_dst),
                        Some(&size),
                        hdc_mem,
                        Some(&pt_src),
                        COLORREF(0),
                        Some(&blend),
                        ULW_ALPHA,
                    )
                    .map_err(|e| format!("UpdateLayeredWindow failed: {e}"))?;
                    Ok(())
                })();

                let _ = SelectObject(hdc_mem, old_obj);
                let _ = DeleteObject(hbm);
                let _ = DeleteDC(hdc_mem);
                let _ = ReleaseDC(None, hdc_screen);
                draw_res
            }
        }
    }

    impl Drop for FloatingOverlay {
        fn drop(&mut self) {
            unsafe {
                let _ = DestroyWindow(self.hwnd);
            }
        }
    }
}

#[cfg(windows)]
pub use imp::FloatingOverlay;
