use std::ffi::CString;
use std::ptr;

use gtk4::glib::translate::ToGlibPtr;
use gtk4::prelude::*;
use gtk4::Window;

/// Layer-shell enum values matching gtk4-layer-shell.h.
const GTK_LAYER_SHELL_LAYER_OVERLAY: i32 = 3;
const GTK_LAYER_SHELL_EDGE_BOTTOM: i32 = 3;
const GTK_LAYER_SHELL_KEYBOARD_MODE_NONE: i32 = 0;

type FnIsSupported = unsafe extern "C" fn() -> i32;
type FnInitForWindow = unsafe extern "C" fn(window: *mut libc::c_void);
type FnSetLayer = unsafe extern "C" fn(window: *mut libc::c_void, layer: i32);
type FnSetAnchor = unsafe extern "C" fn(window: *mut libc::c_void, edge: i32, anchor_to_edge: i32);
type FnSetMargin = unsafe extern "C" fn(window: *mut libc::c_void, edge: i32, margin_px: i32);
type FnSetKeyboardMode = unsafe extern "C" fn(window: *mut libc::c_void, mode: i32);
type FnSetNamespace = unsafe extern "C" fn(window: *mut libc::c_void, namespace: *const libc::c_char);

/// Attempts to configure a GTK4 window as a Wayland `zwlr_layer_shell_v1` overlay
/// by dynamically probing `libgtk4-layer-shell.so.0`. Returns `true` when active.
pub fn try_enable_wayland_layer_shell(window: &Window) -> bool {
    unsafe {
        let lib_name = CString::new("libgtk4-layer-shell.so.0").unwrap();
        let handle = libc::dlopen(lib_name.as_ptr(), libc::RTLD_LAZY | libc::RTLD_LOCAL);
        if handle.is_null() {
            return false;
        }
        macro_rules! sym {
            ($name:expr, $ty:ty) => {{
                let cname = CString::new($name).unwrap();
                let p = libc::dlsym(handle, cname.as_ptr());
                if p.is_null() {
                    return false;
                }
                std::mem::transmute_copy::<*mut libc::c_void, $ty>(&p)
            }};
        }
        let is_supported: FnIsSupported = sym!("gtk_layer_is_supported", FnIsSupported);
        if is_supported() == 0 {
            return false;
        }
        let init: FnInitForWindow = sym!("gtk_layer_init_for_window", FnInitForWindow);
        let set_layer: FnSetLayer = sym!("gtk_layer_set_layer", FnSetLayer);
        let set_anchor: FnSetAnchor = sym!("gtk_layer_set_anchor", FnSetAnchor);
        let set_margin: FnSetMargin = sym!("gtk_layer_set_margin", FnSetMargin);
        let set_kb: FnSetKeyboardMode = sym!("gtk_layer_set_keyboard_mode", FnSetKeyboardMode);
        let set_ns: FnSetNamespace = sym!("gtk_layer_set_namespace", FnSetNamespace);

        let win_ptr: *mut gtk4::ffi::GtkWindow = window.to_glib_none().0;
        let raw = win_ptr as *mut libc::c_void;
        init(raw);
        set_layer(raw, GTK_LAYER_SHELL_LAYER_OVERLAY);
        set_anchor(raw, GTK_LAYER_SHELL_EDGE_BOTTOM, 1);
        set_margin(raw, GTK_LAYER_SHELL_EDGE_BOTTOM, 48);
        set_kb(raw, GTK_LAYER_SHELL_KEYBOARD_MODE_NONE);
        let ns = CString::new("luna-translator-subtitles").unwrap();
        set_ns(raw, ns.as_ptr());
        true
    }
}

/// Attempts to mark a realized X11/XWayland window as `_NET_WM_STATE_ABOVE` and
/// `_NET_WM_STATE_STICKY` so floating subtitles remain on top under X11 and WSLg.
pub fn try_set_x11_above(window: &Window) -> bool {
    let Some(surface) = window.surface() else {
        return false;
    };
    let display = gtk4::prelude::RootExt::display(window);
    let display_type = display.type_().name();
    if !display_type.contains("X11") {
        return false;
    }

    unsafe {
        let gdk_handle = libc::dlopen(ptr::null(), libc::RTLD_LAZY);
        let x11_name = CString::new("libX11.so.6").unwrap();
        let x11_handle = libc::dlopen(x11_name.as_ptr(), libc::RTLD_LAZY | libc::RTLD_LOCAL);
        if gdk_handle.is_null() || x11_handle.is_null() {
            return false;
        }
        type FnGetXDisplay = unsafe extern "C" fn(*mut libc::c_void) -> *mut libc::c_void;
        type FnGetXid = unsafe extern "C" fn(*mut libc::c_void) -> libc::c_ulong;
        type FnInternAtom = unsafe extern "C" fn(*mut libc::c_void, *const libc::c_char, i32) -> libc::c_ulong;
        type FnDefaultRoot = unsafe extern "C" fn(*mut libc::c_void) -> libc::c_ulong;
        type FnSendEvent = unsafe extern "C" fn(*mut libc::c_void, libc::c_ulong, i32, libc::c_long, *mut XClientMessageEvent) -> i32;
        type FnFlush = unsafe extern "C" fn(*mut libc::c_void) -> i32;

        #[repr(C)]
        struct XClientMessageEvent {
            event_type: i32,
            serial: libc::c_ulong,
            send_event: i32,
            display: *mut libc::c_void,
            window: libc::c_ulong,
            message_type: libc::c_ulong,
            format: i32,
            data: [libc::c_long; 5],
        }

        macro_rules! sym {
            ($h:expr, $name:expr, $ty:ty) => {{
                let c = CString::new($name).unwrap();
                let p = libc::dlsym($h, c.as_ptr());
                if p.is_null() {
                    return false;
                }
                std::mem::transmute_copy::<*mut libc::c_void, $ty>(&p)
            }};
        }

        let get_xdisplay: FnGetXDisplay = sym!(gdk_handle, "gdk_x11_display_get_xdisplay", FnGetXDisplay);
        let get_xid: FnGetXid = sym!(gdk_handle, "gdk_x11_surface_get_xid", FnGetXid);
        let intern_atom: FnInternAtom = sym!(x11_handle, "XInternAtom", FnInternAtom);
        let default_root: FnDefaultRoot = sym!(x11_handle, "XDefaultRootWindow", FnDefaultRoot);
        let send_event: FnSendEvent = sym!(x11_handle, "XSendEvent", FnSendEvent);
        let flush: FnFlush = sym!(x11_handle, "XFlush", FnFlush);

        let dpy_ptr: *mut gtk4::gdk::ffi::GdkDisplay = display.to_glib_none().0;
        let surf_ptr: *mut gtk4::gdk::ffi::GdkSurface = surface.to_glib_none().0;
        let xdpy = get_xdisplay(dpy_ptr as *mut libc::c_void);
        let xid = get_xid(surf_ptr as *mut libc::c_void);
        if xdpy.is_null() || xid == 0 {
            return false;
        }
        let wm_state = intern_atom(xdpy, CString::new("_NET_WM_STATE").unwrap().as_ptr(), 0);
        let above = intern_atom(xdpy, CString::new("_NET_WM_STATE_ABOVE").unwrap().as_ptr(), 0);
        let sticky = intern_atom(xdpy, CString::new("_NET_WM_STATE_STICKY").unwrap().as_ptr(), 0);
        let root = default_root(xdpy);
        let mut ev = XClientMessageEvent {
            event_type: 33, // ClientMessage
            serial: 0,
            send_event: 1,
            display: xdpy,
            window: xid,
            message_type: wm_state,
            format: 32,
            data: [1, above as libc::c_long, sticky as libc::c_long, 1, 0], // _NET_WM_STATE_ADD
        };
        const SUBSTRUCTURE_REDIRECT_MASK: libc::c_long = 1 << 20;
        const SUBSTRUCTURE_NOTIFY_MASK: libc::c_long = 1 << 19;
        send_event(xdpy, root, 0, SUBSTRUCTURE_REDIRECT_MASK | SUBSTRUCTURE_NOTIFY_MASK, &mut ev);
        flush(xdpy);
        true
    }
}

/// Returns human-readable overlay backend strategy label.
pub fn overlay_mode_label(layer_shell: bool, x11_above: bool) -> &'static str {
    if layer_shell {
        "Wayland layer-shell overlay"
    } else if x11_above {
        "X11 always-on-top"
    } else {
        "Floating window (use /overlay in GNOME Wayland)"
    }
}
