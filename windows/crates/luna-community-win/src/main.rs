mod client;
mod overlay;

#[cfg(not(windows))]
fn main() {
    eprintln!("luna-community-windows only runs on Windows.");
    std::process::exit(1);
}

#[cfg(windows)]
fn main() {
    win_app::run();
}

#[cfg(windows)]
mod win_app {
    use std::cell::RefCell;
    use std::ffi::c_void;
    use std::mem::size_of;
    use std::sync::{Arc, Mutex};

    use serde_json::{json, Value};
    use windows::core::{w, HSTRING, PCWSTR};
    use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
    use windows::Win32::Graphics::Gdi::{GetStockObject, COLOR_WINDOW, DEFAULT_GUI_FONT, HBRUSH};
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
    use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
    use windows::Win32::UI::Shell::{
        Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
        DispatchMessageW, GetCursorPos, GetMessageW, GetWindowRect,
        GetWindowTextLengthW, GetWindowTextW, LoadIconW, PostMessageW, PostQuitMessage,
        RegisterClassW, SendMessageW, SetForegroundWindow, SetWindowTextW, ShowWindow,
        TrackPopupMenu, TranslateMessage, BM_GETCHECK, BM_SETCHECK, BS_AUTOCHECKBOX,
        BS_PUSHBUTTON, CB_ADDSTRING, CB_GETCURSEL, CB_RESETCONTENT, CB_SETCURSEL, CBS_DROPDOWNLIST,
        ES_AUTOHSCROLL, ES_MULTILINE, ES_PASSWORD, ES_READONLY, IDI_APPLICATION,
        MF_STRING, MSG, SW_HIDE, SW_RESTORE, SW_SHOW, TPM_BOTTOMALIGN, TPM_LEFTALIGN,
        TPM_RETURNCMD, WM_APP, WM_CLOSE, WM_COMMAND, WM_DESTROY, WM_SETFONT, WNDCLASSW,
        WS_BORDER, WS_CAPTION, WS_CHILD, WS_MINIMIZEBOX, WS_OVERLAPPED, WS_SYSMENU, WS_TABSTOP,
        WS_VISIBLE, WS_VSCROLL,
    };
    use zeroize::{Zeroize, Zeroizing};

    use crate::client::{self, DaemonUiEvent, WorkspaceSnapshot};
    use crate::overlay::FloatingOverlay;

    const MAIN_CLASS: PCWSTR = w!("LunaCommunityWinMain");
    const WM_APP_STATE_UPDATE: u32 = WM_APP + 1;
    const WM_APP_TRAY: u32 = WM_APP + 2;

    const ID_ADDR: isize = 101;
    const ID_PASS: isize = 102;
    const ID_CONNECT_BTN: isize = 103;
    const ID_PROVIDER: isize = 104;
    const ID_SOURCE: isize = 105;
    const ID_TARGET: isize = 106;
    const ID_AUDIO_SRC: isize = 107;
    const ID_SUB_DISP: isize = 108;
    const ID_WAV_EDIT: isize = 109;
    const ID_WAV_CLEAR: isize = 110;
    const ID_START_BTN: isize = 111;
    const ID_SAMPLE_BTN: isize = 112;
    const ID_STOP_BTN: isize = 113;
    const ID_CANCEL_BTN: isize = 114;
    const ID_MUTE_CHK: isize = 115;
    const ID_OVERLAY_CHK: isize = 116;
    const ID_LOCK_CHK: isize = 117;
    const ID_SCALE_CB: isize = 118;
    const ID_STATUS_LBL: isize = 119;
    const ID_ORIG_BOX: isize = 120;
    const ID_TRANS_BOX: isize = 121;

    const TRAY_OPEN: u32 = 9001;
    const TRAY_TOGGLE_OVERLAY: u32 = 9002;
    const TRAY_TOGGLE_LOCK: u32 = 9003;
    const TRAY_QUIT: u32 = 9004;

    const BST_CHECKED: usize = 1;
    const BST_UNCHECKED: usize = 0;

    struct AppState {
        hwnd: HWND,
        overlay: FloatingOverlay,
        events: Arc<Mutex<Vec<DaemonUiEvent>>>,
        cmd_tx: tokio::sync::mpsc::UnboundedSender<Value>,
        snapshot: WorkspaceSnapshot,
        provider_ids: Vec<String>,
        source_ids: Vec<String>,
        target_ids: Vec<String>,
        font_scale: f32,
        updating_ui: bool,
        ctrl_addr: HWND,
        ctrl_pass: HWND,
        ctrl_connect: HWND,
        ctrl_provider: HWND,
        ctrl_source: HWND,
        ctrl_target: HWND,
        ctrl_audio_src: HWND,
        ctrl_sub_disp: HWND,
        ctrl_wav: HWND,
        ctrl_start: HWND,
        ctrl_sample: HWND,
        ctrl_stop: HWND,
        ctrl_cancel: HWND,
        ctrl_mute: HWND,
        ctrl_overlay: HWND,
        ctrl_lock: HWND,
        ctrl_scale: HWND,
        ctrl_status: HWND,
        ctrl_orig: HWND,
        ctrl_trans: HWND,
        tray_added: bool,
    }

    thread_local! {
        static APP: RefCell<Option<AppState>> = const { RefCell::new(None) };
    }

    fn get_text(hwnd: HWND) -> String {
        unsafe {
            let len = GetWindowTextLengthW(hwnd);
            if len <= 0 {
                return String::new();
            }
            let mut buf = vec![0u16; (len + 1) as usize];
            let copied = GetWindowTextW(hwnd, &mut buf);
            String::from_utf16_lossy(&buf[..copied.max(0) as usize])
        }
    }

    fn get_secret_text(hwnd: HWND) -> Zeroizing<String> {
        unsafe {
            let len = GetWindowTextLengthW(hwnd);
            if len <= 0 {
                return Zeroizing::new(String::new());
            }
            let mut buf = vec![0u16; (len + 1) as usize];
            let copied = GetWindowTextW(hwnd, &mut buf);
            let out = Zeroizing::new(String::from_utf16_lossy(&buf[..copied.max(0) as usize]));
            buf.zeroize();
            out
        }
    }

    fn set_text(hwnd: HWND, text: &str) {
        unsafe {
            let _ = SetWindowTextW(hwnd, &HSTRING::from(text));
        }
    }

    fn set_font(hwnd: HWND) {
        unsafe {
            let font = GetStockObject(DEFAULT_GUI_FONT);
            let _ = SendMessageW(hwnd, WM_SETFONT, WPARAM(font.0 as usize), LPARAM(1));
        }
    }

    fn create_ctrl(
        hinst: HINSTANCE,
        parent: HWND,
        class: PCWSTR,
        text: &str,
        style: u32,
        x: i32,
        y: i32,
        w_px: i32,
        h_px: i32,
        id: isize,
    ) -> Result<HWND, String> {
        unsafe {
            let hwnd = CreateWindowExW(
                Default::default(),
                class,
                &HSTRING::from(text),
                windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | style),
                x,
                y,
                w_px,
                h_px,
                parent,
                windows::Win32::UI::WindowsAndMessaging::HMENU(id as *mut c_void),
                hinst,
                None,
            )
            .map_err(|e| format!("create control {id} failed: {e}"))?;
            set_font(hwnd);
            Ok(hwnd)
        }
    }

    fn combo_set_items(hwnd: HWND, items: &[String], selected: Option<&str>) {
        unsafe {
            SendMessageW(hwnd, CB_RESETCONTENT, WPARAM(0), LPARAM(0));
            let mut sel_idx: isize = -1;
            for (i, item) in items.iter().enumerate() {
                let wide = HSTRING::from(item.as_str());
                SendMessageW(hwnd, CB_ADDSTRING, WPARAM(0), LPARAM(wide.as_ptr() as isize));
                if selected == Some(item.as_str()) {
                    sel_idx = i as isize;
                }
            }
            if sel_idx >= 0 {
                SendMessageW(hwnd, CB_SETCURSEL, WPARAM(sel_idx as usize), LPARAM(0));
            } else if !items.is_empty() {
                SendMessageW(hwnd, CB_SETCURSEL, WPARAM(0), LPARAM(0));
            }
        }
    }

    fn combo_sel(hwnd: HWND) -> Option<usize> {
        unsafe {
            let idx = SendMessageW(hwnd, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0;
            if idx >= 0 { Some(idx as usize) } else { None }
        }
    }

    fn add_tray_icon(hwnd: HWND) -> bool {
        unsafe {
            let mut nid = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: hwnd,
                uID: 1,
                uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
                uCallbackMessage: WM_APP_TRAY,
                hIcon: LoadIconW(None, IDI_APPLICATION).unwrap_or_default(),
                ..Default::default()
            };
            let tip: Vec<u16> = "Luna Translator Community (Windows)"
                .encode_utf16()
                .collect();
            let n = tip.len().min(nid.szTip.len() - 1);
            nid.szTip[..n].copy_from_slice(&tip[..n]);
            Shell_NotifyIconW(NIM_ADD, &nid).as_bool()
        }
    }

    fn remove_tray_icon(hwnd: HWND) {
        unsafe {
            let nid = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: hwnd,
                uID: 1,
                ..Default::default()
            };
            let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
        }
    }

    fn apply_snapshot(st: &mut AppState, snap: WorkspaceSnapshot) {
        st.updating_ui = true;
        let connected = snap.phase != "disconnected";
        let ready = snap.phase == "ready";
        let busy = snap.busy();

        let status = if let Some(ref err) = snap.error {
            if !err.is_empty() {
                format!("Status: {}  |  Error: {err}", snap.phase)
            } else {
                format!("Status: {}", snap.phase)
            }
        } else {
            format!("Status: {}", snap.phase)
        };
        set_text(st.ctrl_status, &status);
        set_text(st.ctrl_connect, if connected { "Disconnect" } else { "Connect" });

        if let Some(ref cfg) = snap.config {
            let ready_p = cfg.ready_providers();
            st.provider_ids = ready_p.iter().map(|p| p.id.clone()).collect();
            let labels: Vec<String> = ready_p.iter().map(|p| p.label().to_string()).collect();
            let sel_label = ready_p
                .iter()
                .find(|p| p.id == snap.provider)
                .map(|p| p.label().to_string());
            combo_set_items(st.ctrl_provider, &labels, sel_label.as_deref());

            st.source_ids = cfg.source_languages(&snap.provider).to_vec();
            st.target_ids = cfg.target_languages(&snap.provider).to_vec();
            combo_set_items(st.ctrl_source, &st.source_ids, Some(&snap.source));
            combo_set_items(st.ctrl_target, &st.target_ids, Some(&snap.target));
        } else {
            st.provider_ids.clear();
            st.source_ids.clear();
            st.target_ids.clear();
            combo_set_items(st.ctrl_provider, &[], None);
            combo_set_items(st.ctrl_source, &[], None);
            combo_set_items(st.ctrl_target, &[], None);
        }

        unsafe {
            SendMessageW(
                st.ctrl_audio_src,
                CB_SETCURSEL,
                WPARAM(if snap.audio_source == "systemAudio" { 1 } else { 0 }),
                LPARAM(0),
            );
            SendMessageW(
                st.ctrl_sub_disp,
                CB_SETCURSEL,
                WPARAM(if snap.subtitle_display == "translationOnly" { 1 } else { 0 }),
                LPARAM(0),
            );
            SendMessageW(
                st.ctrl_mute,
                BM_SETCHECK,
                WPARAM(if snap.muted { BST_CHECKED } else { BST_UNCHECKED }),
                LPARAM(0),
            );
            let _ = EnableWindow(st.ctrl_start, ready);
            let _ = EnableWindow(st.ctrl_sample, ready && snap.provider == "demo");
            let _ = EnableWindow(st.ctrl_stop, snap.phase == "streaming");
            let _ = EnableWindow(st.ctrl_cancel, busy);
        }

        set_text(st.ctrl_orig, &snap.original.text);
        set_text(st.ctrl_trans, &snap.translation.text);

        let bilingual = snap.subtitle_display != "translationOnly";
        let _ = st.overlay.render(&snap.original.text, &snap.translation.text, bilingual, st.font_scale);
        st.snapshot = snap;
        st.updating_ui = false;
    }

    fn show_tray_menu(hwnd: HWND) {
        unsafe {
            let Ok(menu) = CreatePopupMenu() else { return };
            let _ = AppendMenuW(menu, MF_STRING, TRAY_OPEN as usize, w!("Open Luna Window"));
            let _ = AppendMenuW(menu, MF_STRING, TRAY_TOGGLE_OVERLAY as usize, w!("Toggle Floating Subtitles"));
            let _ = AppendMenuW(menu, MF_STRING, TRAY_TOGGLE_LOCK as usize, w!("Toggle Click-Through Lock"));
            let _ = AppendMenuW(menu, MF_STRING, TRAY_QUIT as usize, w!("Quit"));
            let mut pt = POINT::default();
            let _ = GetCursorPos(&mut pt);
            let _ = SetForegroundWindow(hwnd);
            let cmd = TrackPopupMenu(
                menu,
                TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD,
                pt.x,
                pt.y,
                0,
                hwnd,
                None,
            );
            let _ = DestroyMenu(menu);
            if cmd.0 > 0 {
                handle_tray_cmd(cmd.0 as u32);
            }
        }
    }

    fn handle_tray_cmd(cmd: u32) {
        let mut destroy_target: Option<HWND> = None;
        let mut show_target: Option<HWND> = None;
        APP.with(|cell| {
            let mut borrow = cell.borrow_mut();
            let Some(st) = borrow.as_mut() else { return };
            match cmd {
                TRAY_OPEN => {
                    show_target = Some(st.hwnd);
                }
                TRAY_TOGGLE_OVERLAY => {
                    let next = !st.overlay.is_visible();
                    st.overlay.show(next);
                    unsafe {
                        SendMessageW(
                            st.ctrl_overlay,
                            BM_SETCHECK,
                            WPARAM(if next { BST_CHECKED } else { BST_UNCHECKED }),
                            LPARAM(0),
                        );
                    }
                }
                TRAY_TOGGLE_LOCK => {
                    let cur = unsafe { SendMessageW(st.ctrl_lock, BM_GETCHECK, WPARAM(0), LPARAM(0)).0 as usize };
                    let next = cur != BST_CHECKED;
                    if st.overlay.set_click_through(next) {
                        unsafe {
                            SendMessageW(
                                st.ctrl_lock,
                                BM_SETCHECK,
                                WPARAM(if next { BST_CHECKED } else { BST_UNCHECKED }),
                                LPARAM(0),
                            );
                        }
                        let bilingual = st.snapshot.subtitle_display != "translationOnly";
                        let _ = st.overlay.render(&st.snapshot.original.text, &st.snapshot.translation.text, bilingual, st.font_scale);
                    }
                }
                TRAY_QUIT => {
                    // Release RefCell borrow before calling DestroyWindow (which dispatches WM_DESTROY synchronously!).
                    destroy_target = Some(st.hwnd);
                }
                _ => {}
            }
        });
        unsafe {
            if let Some(h) = show_target {
                let _ = ShowWindow(h, SW_RESTORE);
                let _ = SetForegroundWindow(h);
            }
            if let Some(h) = destroy_target {
                let _ = DestroyWindow(h);
            }
        }
    }

    unsafe extern "system" fn main_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_APP_STATE_UPDATE => {
                APP.with(|cell| {
                    let mut borrow = cell.borrow_mut();
                    let Some(st) = borrow.as_mut() else { return };
                    let drained: Vec<DaemonUiEvent> = st
                        .events
                        .lock()
                        .map(|mut g| g.drain(..).collect())
                        .unwrap_or_default();
                    for ev in drained {
                        match ev {
                            DaemonUiEvent::Snapshot(snap) => apply_snapshot(st, snap),
                            DaemonUiEvent::Error(err) => {
                                set_text(st.ctrl_status, &format!("Error: {err}"));
                            }
                        }
                    }
                });
                LRESULT(0)
            }
            WM_APP_TRAY => {
                let code = (lparam.0 & 0xFFFF) as u32;
                if code == 0x0205 /* WM_RBUTTONUP */ || code == 0x0202 /* WM_LBUTTONUP */ {
                    show_tray_menu(hwnd);
                }
                LRESULT(0)
            }
            WM_COMMAND => {
                let id = (wparam.0 & 0xFFFF) as isize;
                let notify = ((wparam.0 >> 16) & 0xFFFF) as u32;
                let mut clear_pass_hwnd: Option<HWND> = None;
                let mut clear_wav_hwnd: Option<HWND> = None;
                APP.with(|cell| {
                    let Ok(mut borrow) = cell.try_borrow_mut() else { return };
                    let Some(st) = borrow.as_mut() else { return };
                    if st.updating_ui {
                        return;
                    }
                    match id {
                        ID_CONNECT_BTN => {
                            if st.snapshot.phase == "disconnected" {
                                let addr = get_text(st.ctrl_addr);
                                let pw = get_secret_text(st.ctrl_pass);
                                let _ = st.cmd_tx.send(json!({ "cmd": "connect", "url": addr, "password": pw.as_str() }));
                                clear_pass_hwnd = Some(st.ctrl_pass);
                            } else {
                                let _ = st.cmd_tx.send(json!({ "cmd": "disconnect" }));
                            }
                        }
                        ID_PROVIDER if notify == 1 /* CBN_SELCHANGE */ => {
                            if let Some(idx) = combo_sel(st.ctrl_provider) {
                                if let Some(pid) = st.provider_ids.get(idx) {
                                    let _ = st.cmd_tx.send(json!({ "cmd": "configure", "provider": pid }));
                                }
                            }
                        }
                        ID_SOURCE if notify == 1 => {
                            if let Some(idx) = combo_sel(st.ctrl_source) {
                                if let Some(s) = st.source_ids.get(idx) {
                                    let _ = st.cmd_tx.send(json!({ "cmd": "configure", "source": s }));
                                }
                            }
                        }
                        ID_TARGET if notify == 1 => {
                            if let Some(idx) = combo_sel(st.ctrl_target) {
                                if let Some(t) = st.target_ids.get(idx) {
                                    let _ = st.cmd_tx.send(json!({ "cmd": "configure", "target": t }));
                                }
                            }
                        }
                        ID_AUDIO_SRC if notify == 1 => {
                            let src = if combo_sel(st.ctrl_audio_src) == Some(1) {
                                "systemAudio"
                            } else {
                                "microphone"
                            };
                            let _ = st.cmd_tx.send(json!({ "cmd": "configure", "audioSource": src }));
                        }
                        ID_SUB_DISP if notify == 1 => {
                            let disp = if combo_sel(st.ctrl_sub_disp) == Some(1) {
                                "translationOnly"
                            } else {
                                "bilingual"
                            };
                            let _ = st.cmd_tx.send(json!({ "cmd": "configure", "subtitleDisplay": disp }));
                        }
                        ID_WAV_CLEAR => {
                            clear_wav_hwnd = Some(st.ctrl_wav);
                            let _ = st.cmd_tx.send(json!({ "cmd": "configure", "clearInputWav": true }));
                        }
                        ID_START_BTN => {
                            let wav = get_text(st.ctrl_wav);
                            let trimmed = wav.trim();
                            if trimmed.is_empty() {
                                let _ = st.cmd_tx.send(json!({ "cmd": "configure", "clearInputWav": true }));
                            } else {
                                let _ = st.cmd_tx.send(json!({ "cmd": "configure", "inputWav": trimmed }));
                            }
                            let _ = st.cmd_tx.send(json!({ "cmd": "start", "sample": false }));
                        }
                        ID_SAMPLE_BTN => {
                            let _ = st.cmd_tx.send(json!({ "cmd": "start", "sample": true }));
                        }
                        ID_STOP_BTN => {
                            let _ = st.cmd_tx.send(json!({ "cmd": "stop" }));
                        }
                        ID_CANCEL_BTN => {
                            let _ = st.cmd_tx.send(json!({ "cmd": "cancel" }));
                        }
                        ID_MUTE_CHK => {
                            let checked = SendMessageW(st.ctrl_mute, BM_GETCHECK, WPARAM(0), LPARAM(0)).0 as usize == BST_CHECKED;
                            let _ = st.cmd_tx.send(json!({ "cmd": "mute", "muted": checked }));
                        }
                        ID_OVERLAY_CHK => {
                            let checked = SendMessageW(st.ctrl_overlay, BM_GETCHECK, WPARAM(0), LPARAM(0)).0 as usize == BST_CHECKED;
                            st.overlay.show(checked);
                        }
                        ID_LOCK_CHK => {
                            let checked = SendMessageW(st.ctrl_lock, BM_GETCHECK, WPARAM(0), LPARAM(0)).0 as usize == BST_CHECKED;
                            if st.overlay.set_click_through(checked) {
                                let bilingual = st.snapshot.subtitle_display != "translationOnly";
                                let _ = st.overlay.render(&st.snapshot.original.text, &st.snapshot.translation.text, bilingual, st.font_scale);
                            }
                        }
                        ID_SCALE_CB if notify == 1 => {
                            st.font_scale = match combo_sel(st.ctrl_scale) {
                                Some(1) => 1.25,
                                Some(2) => 1.5,
                                _ => 1.0,
                            };
                            let bilingual = st.snapshot.subtitle_display != "translationOnly";
                            let _ = st.overlay.render(&st.snapshot.original.text, &st.snapshot.translation.text, bilingual, st.font_scale);
                        }
                        _ => {}
                    }
                });
                if let Some(h) = clear_pass_hwnd {
                    set_text(h, "");
                }
                if let Some(h) = clear_wav_hwnd {
                    set_text(h, "");
                }
                LRESULT(0)
            }
            WM_CLOSE => {
                let minimize_to_tray = APP.with(|cell| cell.borrow().as_ref().is_some_and(|s| s.tray_added));
                if minimize_to_tray {
                    let _ = ShowWindow(hwnd, SW_HIDE);
                    LRESULT(0)
                } else {
                    let _ = DestroyWindow(hwnd);
                    LRESULT(0)
                }
            }
            WM_DESTROY => {
                APP.with(|cell| {
                    if let Some(st) = cell.borrow_mut().take() {
                        if st.tray_added {
                            remove_tray_icon(st.hwnd);
                        }
                    }
                });
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    fn create_main_window(hinst: HINSTANCE) -> Result<HWND, String> {
        unsafe {
            let wc = WNDCLASSW {
                lpfnWndProc: Some(main_wnd_proc),
                hInstance: hinst,
                hbrBackground: HBRUSH((COLOR_WINDOW.0 + 1) as *mut c_void),
                lpszClassName: MAIN_CLASS,
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);

            let hwnd = CreateWindowExW(
                Default::default(),
                MAIN_CLASS,
                w!("Luna Translator Community — Windows"),
                WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
                120,
                120,
                740,
                620,
                None,
                None,
                hinst,
                None,
            )
            .map_err(|e| format!("CreateWindowExW(main) failed: {e}"))?;

            let dark: i32 = 1;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                &dark as *const _ as *const c_void,
                size_of::<i32>() as u32,
            );
            Ok(hwnd)
        }
    }

    fn run_self_check() -> i32 {
        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let com_ok = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
            let hinst: HINSTANCE = match GetModuleHandleW(None) {
                Ok(h) => h.into(),
                Err(e) => {
                    if com_ok { CoUninitialize(); }
                    println!("{}", json!({ "ok": false, "error": format!("GetModuleHandleW: {e}") }));
                    return 1;
                }
            };
            let main_hwnd = match create_main_window(hinst) {
                Ok(h) => h,
                Err(e) => {
                    if com_ok { CoUninitialize(); }
                    println!("{}", json!({ "ok": false, "error": e }));
                    return 1;
                }
            };
            let mut overlay = match FloatingOverlay::create(hinst) {
                Ok(o) => o,
                Err(e) => {
                    let _ = DestroyWindow(main_hwnd);
                    if com_ok { CoUninitialize(); }
                    println!("{}", json!({ "ok": false, "error": e }));
                    return 1;
                }
            };
            let _ = ShowWindow(main_hwnd, SW_SHOW);
            overlay.show(true);
            if let Err(e) = overlay.render(
                "实时双语同传悬浮字幕自检",
                "Live bilingual floating subtitle self-check",
                true,
                1.0,
            ) {
                drop(overlay);
                let _ = DestroyWindow(main_hwnd);
                if com_ok { CoUninitialize(); }
                println!("{}", json!({ "ok": false, "error": e }));
                return 1;
            }
            let ct_on = overlay.set_click_through(true);
            let ct_off = overlay.set_click_through(false);
            let click_through_ok = ct_on && ct_off;
            let (ow, oh) = overlay.dimensions();
            let mut main_rc = RECT::default();
            let _ = GetWindowRect(main_hwnd, &mut main_rc);
            let mw = (main_rc.right - main_rc.left).max(0);
            let mh = (main_rc.bottom - main_rc.top).max(0);
            let vis = overlay.is_visible();

            drop(overlay);
            let _ = DestroyWindow(main_hwnd);
            if com_ok { CoUninitialize(); }

            let ok = mw > 0 && mh > 0 && ow > 0 && oh > 0 && vis && click_through_ok;
            println!(
                "{}",
                json!({
                    "ok": ok,
                    "mainWidth": mw,
                    "mainHeight": mh,
                    "overlayWidth": ow,
                    "overlayHeight": oh,
                    "overlayVisible": vis,
                    "clickThroughVerified": click_through_ok,
                    "renderer": "Direct2D+DirectWrite+UpdateLayeredWindow"
                })
            );
            if ok { 0 } else { 1 }
        }
    }

    pub fn run() {
        let args: Vec<String> = std::env::args().skip(1).collect();
        if args.iter().any(|a| a == "--self-check") {
            std::process::exit(run_self_check());
        }
        let mut pipe_name = client::default_pipe_name();
        let mut i = 0;
        while i < args.len() {
            if (args[i] == "--pipe" || args[i] == "--socket") && i + 1 < args.len() {
                pipe_name = args[i + 1].clone();
                i += 2;
            } else {
                i += 1;
            }
        }

        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let com_ok = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
            let hinst: HINSTANCE = GetModuleHandleW(None).expect("GetModuleHandleW").into();
            let hwnd = create_main_window(hinst).expect("main window");

            let _ = create_ctrl(hinst, hwnd, w!("STATIC"), "Workspace URL:", 0, 20, 22, 110, 22, 0);
            let ctrl_addr = create_ctrl(hinst, hwnd, w!("EDIT"), "http://localhost:8088", WS_BORDER.0 | WS_TABSTOP.0 | ES_AUTOHSCROLL as u32, 135, 18, 250, 24, ID_ADDR).unwrap();
            let _ = create_ctrl(hinst, hwnd, w!("STATIC"), "Password:", 0, 398, 22, 70, 22, 0);
            let ctrl_pass = create_ctrl(hinst, hwnd, w!("EDIT"), "", WS_BORDER.0 | WS_TABSTOP.0 | ES_PASSWORD as u32 | ES_AUTOHSCROLL as u32, 470, 18, 130, 24, ID_PASS).unwrap();
            let ctrl_connect = create_ctrl(hinst, hwnd, w!("BUTTON"), "Connect", WS_TABSTOP.0 | BS_PUSHBUTTON as u32, 612, 17, 92, 26, ID_CONNECT_BTN).unwrap();

            let _ = create_ctrl(hinst, hwnd, w!("STATIC"), "Provider:", 0, 20, 62, 70, 22, 0);
            let ctrl_provider = create_ctrl(hinst, hwnd, w!("COMBOBOX"), "", WS_TABSTOP.0 | CBS_DROPDOWNLIST as u32, 92, 58, 160, 180, ID_PROVIDER).unwrap();
            let _ = create_ctrl(hinst, hwnd, w!("STATIC"), "From:", 0, 268, 62, 45, 22, 0);
            let ctrl_source = create_ctrl(hinst, hwnd, w!("COMBOBOX"), "", WS_TABSTOP.0 | CBS_DROPDOWNLIST as u32, 314, 58, 100, 180, ID_SOURCE).unwrap();
            let _ = create_ctrl(hinst, hwnd, w!("STATIC"), "To:", 0, 428, 62, 28, 22, 0);
            let ctrl_target = create_ctrl(hinst, hwnd, w!("COMBOBOX"), "", WS_TABSTOP.0 | CBS_DROPDOWNLIST as u32, 460, 58, 100, 180, ID_TARGET).unwrap();

            let _ = create_ctrl(hinst, hwnd, w!("STATIC"), "Audio Source:", 0, 20, 100, 95, 22, 0);
            let ctrl_audio_src = create_ctrl(hinst, hwnd, w!("COMBOBOX"), "", WS_TABSTOP.0 | CBS_DROPDOWNLIST as u32, 118, 96, 220, 120, ID_AUDIO_SRC).unwrap();
            combo_set_items(
                ctrl_audio_src,
                &["Microphone".into(), "System Audio (WASAPI Isolated)".into()],
                Some("Microphone"),
            );
            let _ = create_ctrl(hinst, hwnd, w!("STATIC"), "Subtitles:", 0, 355, 100, 70, 22, 0);
            let ctrl_sub_disp = create_ctrl(hinst, hwnd, w!("COMBOBOX"), "", WS_TABSTOP.0 | CBS_DROPDOWNLIST as u32, 426, 96, 150, 120, ID_SUB_DISP).unwrap();
            combo_set_items(
                ctrl_sub_disp,
                &["Bilingual".into(), "Translation Only".into()],
                Some("Bilingual"),
            );

            let _ = create_ctrl(hinst, hwnd, w!("STATIC"), "WAV Input:", 0, 20, 138, 80, 22, 0);
            let ctrl_wav = create_ctrl(hinst, hwnd, w!("EDIT"), "", WS_BORDER.0 | WS_TABSTOP.0 | ES_AUTOHSCROLL as u32, 105, 134, 510, 24, ID_WAV_EDIT).unwrap();
            let _ = create_ctrl(hinst, hwnd, w!("BUTTON"), "Clear", WS_TABSTOP.0 | BS_PUSHBUTTON as u32, 625, 133, 79, 26, ID_WAV_CLEAR).unwrap();

            let ctrl_start = create_ctrl(hinst, hwnd, w!("BUTTON"), "Start", WS_TABSTOP.0 | BS_PUSHBUTTON as u32, 20, 174, 96, 30, ID_START_BTN).unwrap();
            let ctrl_sample = create_ctrl(hinst, hwnd, w!("BUTTON"), "Run Sample", WS_TABSTOP.0 | BS_PUSHBUTTON as u32, 126, 174, 110, 30, ID_SAMPLE_BTN).unwrap();
            let ctrl_stop = create_ctrl(hinst, hwnd, w!("BUTTON"), "Stop", WS_TABSTOP.0 | BS_PUSHBUTTON as u32, 246, 174, 96, 30, ID_STOP_BTN).unwrap();
            let ctrl_cancel = create_ctrl(hinst, hwnd, w!("BUTTON"), "Cancel", WS_TABSTOP.0 | BS_PUSHBUTTON as u32, 352, 174, 96, 30, ID_CANCEL_BTN).unwrap();

            let ctrl_mute = create_ctrl(hinst, hwnd, w!("BUTTON"), "Mute TTS", WS_TABSTOP.0 | BS_AUTOCHECKBOX as u32, 466, 178, 95, 22, ID_MUTE_CHK).unwrap();
            let ctrl_overlay = create_ctrl(hinst, hwnd, w!("BUTTON"), "Floating Subtitles", WS_TABSTOP.0 | BS_AUTOCHECKBOX as u32, 20, 214, 145, 22, ID_OVERLAY_CHK).unwrap();
            let ctrl_lock = create_ctrl(hinst, hwnd, w!("BUTTON"), "Lock Click-Through", WS_TABSTOP.0 | BS_AUTOCHECKBOX as u32, 178, 214, 155, 22, ID_LOCK_CHK).unwrap();
            let _ = create_ctrl(hinst, hwnd, w!("STATIC"), "Font Size:", 0, 350, 217, 68, 22, 0);
            let ctrl_scale = create_ctrl(hinst, hwnd, w!("COMBOBOX"), "", WS_TABSTOP.0 | CBS_DROPDOWNLIST as u32, 422, 212, 95, 120, ID_SCALE_CB).unwrap();
            combo_set_items(ctrl_scale, &["100%".into(), "125%".into(), "150%".into()], Some("100%"));

            let ctrl_status = create_ctrl(hinst, hwnd, w!("STATIC"), "Status: disconnected", 0, 20, 248, 684, 22, ID_STATUS_LBL).unwrap();

            let _ = create_ctrl(hinst, hwnd, w!("STATIC"), "Original", 0, 20, 278, 120, 20, 0);
            let ctrl_orig = create_ctrl(
                hinst,
                hwnd,
                w!("EDIT"),
                "",
                WS_BORDER.0 | WS_VSCROLL.0 | ES_MULTILINE as u32 | ES_READONLY as u32,
                20,
                300,
                684,
                116,
                ID_ORIG_BOX,
            )
            .unwrap();
            let _ = create_ctrl(hinst, hwnd, w!("STATIC"), "Translation", 0, 20, 428, 120, 20, 0);
            let ctrl_trans = create_ctrl(
                hinst,
                hwnd,
                w!("EDIT"),
                "",
                WS_BORDER.0 | WS_VSCROLL.0 | ES_MULTILINE as u32 | ES_READONLY as u32,
                20,
                450,
                684,
                116,
                ID_TRANS_BOX,
            )
            .unwrap();

            let mut overlay = FloatingOverlay::create(hinst).expect("overlay window");
            overlay.show(true);
            let _ = overlay.render("", "", true, 1.0);
            SendMessageW(ctrl_overlay, BM_SETCHECK, WPARAM(BST_CHECKED), LPARAM(0));

            let tray_added = add_tray_icon(hwnd);
            let events = Arc::new(Mutex::new(Vec::<DaemonUiEvent>::new()));
            let hwnd_raw = hwnd.0 as usize;
            let (cmd_tx, spawned_daemon) = client::start_daemon_bridge(pipe_name, events.clone(), move || {
                let _ = PostMessageW(HWND(hwnd_raw as *mut c_void), WM_APP_STATE_UPDATE, WPARAM(0), LPARAM(0));
            });

            APP.with(|cell| {
                *cell.borrow_mut() = Some(AppState {
                    hwnd,
                    overlay,
                    events,
                    cmd_tx,
                    snapshot: WorkspaceSnapshot::default(),
                    provider_ids: Vec::new(),
                    source_ids: Vec::new(),
                    target_ids: Vec::new(),
                    font_scale: 1.0,
                    updating_ui: false,
                    ctrl_addr,
                    ctrl_pass,
                    ctrl_connect,
                    ctrl_provider,
                    ctrl_source,
                    ctrl_target,
                    ctrl_audio_src,
                    ctrl_sub_disp,
                    ctrl_wav,
                    ctrl_start,
                    ctrl_sample,
                    ctrl_stop,
                    ctrl_cancel,
                    ctrl_mute,
                    ctrl_overlay,
                    ctrl_lock,
                    ctrl_scale,
                    ctrl_status,
                    ctrl_orig,
                    ctrl_trans,
                    tray_added,
                });
            });

            let _ = EnableWindow(ctrl_start, false);
            let _ = EnableWindow(ctrl_sample, false);
            let _ = EnableWindow(ctrl_stop, false);
            let _ = EnableWindow(ctrl_cancel, false);

            let _ = ShowWindow(hwnd, SW_SHOW);
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            if let Ok(mut g) = spawned_daemon.lock() {
                if let Some(mut child) = g.take() {
                    let _ = child.kill();
                    let _ = child.wait();
                }
            }
            if com_ok {
                CoUninitialize();
            }
        }
    }
}
