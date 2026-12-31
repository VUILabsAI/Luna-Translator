mod client;
mod overlay;

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc;
use std::time::Duration;

use gtk4::gdk::Display;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, CssProvider, DropDown, Entry,
    EventControllerKey, FileDialog, Label, Orientation, PasswordEntry, ScrolledWindow, Separator,
    Stack, StringList, ToggleButton, Window, WindowHandle,
};
use serde_json::json;

use crate::client::{
    default_socket_path, ensure_daemon_running, start_daemon_bridge, CaptionView, DaemonUiEvent,
    WorkspaceSnapshot,
};

const APP_CSS: &str = r#"
window.luna-main {
  background-color: @window_bg_color;
}
.luna-brand-title {
  font-size: 16px;
  font-weight: 700;
}
.luna-badge {
  background-color: rgba(46, 143, 107, 0.14);
  color: #2e8f6b;
  border-radius: 999px;
  padding: 2px 8px;
  font-size: 11px;
  font-weight: 600;
}
.luna-card {
  background-color: rgba(128, 128, 128, 0.08);
  border-radius: 12px;
  padding: 14px;
}
.luna-transcript-card {
  background-color: @view_bg_color;
  border: 1px solid rgba(128, 128, 128, 0.25);
  border-radius: 12px;
  padding: 16px;
}
.luna-section-label {
  font-size: 10px;
  font-weight: 700;
  letter-spacing: 0.6px;
  opacity: 0.65;
}
.luna-translation-heading {
  color: #2e8f6b;
}
.luna-translation-text {
  font-size: 19px;
  font-weight: 500;
}
.luna-error {
  color: #d93025;
}
.luna-primary {
  background: #2e8f6b;
  color: #ffffff;
  font-weight: 600;
}
.luna-danger {
  background: #c62828;
  color: #ffffff;
  font-weight: 600;
}
window.luna-overlay {
  background: transparent;
}
.luna-overlay-card {
  background-color: rgba(10, 28, 33, 0.88);
  border: 1px solid rgba(255, 255, 255, 0.16);
  border-radius: 16px;
  padding: 14px 20px;
}
.luna-overlay-dot-live {
  background-color: #40c78f;
  border-radius: 999px;
  min-width: 8px;
  min-height: 8px;
}
.luna-overlay-dot-idle {
  background-color: rgba(255, 255, 255, 0.35);
  border-radius: 999px;
  min-width: 8px;
  min-height: 8px;
}
.luna-overlay-meta {
  color: rgba(255, 255, 255, 0.62);
  font-size: 11px;
  font-weight: 600;
}
.luna-overlay-hint {
  color: rgba(255, 255, 255, 0.44);
  font-size: 10px;
}
.luna-overlay-source {
  color: rgba(255, 255, 255, 0.82);
  font-size: 15px;
}
.luna-overlay-translation {
  color: #8febc2;
  font-size: 21px;
  font-weight: 600;
}
"#;

fn escape_markup(text: &str) -> String {
    glib::markup_escape_text(text).to_string()
}

fn format_caption_markup(
    cap: &CaptionView,
    live: bool,
    color: &str,
    draft_color: &str,
    placeholder: &str,
    placeholder_color: &str,
) -> String {
    if cap.text.is_empty() {
        return format!(
            "<span foreground=\"{placeholder_color}\">{}</span>",
            escape_markup(placeholder)
        );
    }
    let confirmed = escape_markup(&cap.confirmed);
    let draft = escape_markup(&cap.draft);
    let dcol = if live { draft_color } else { color };
    if draft.is_empty() {
        format!("<span foreground=\"{color}\">{confirmed}</span>")
    } else if confirmed.is_empty() {
        format!("<span foreground=\"{dcol}\">{draft}</span>")
    } else {
        format!(
            "<span foreground=\"{color}\">{confirmed}</span><span foreground=\"{dcol}\">{draft}</span>"
        )
    }
}

struct FloatingOverlay {
    window: Window,
    dot: GtkBox,
    orig_label: Label,
    trans_label: Label,
    mode_label: Label,
    visible: Cell<bool>,
    layer_shell_active: bool,
    x11_applied: Cell<bool>,
}

impl FloatingOverlay {
    fn new(app: &Application) -> Self {
        let window = Window::builder()
            .application(app)
            .title("Luna Translator · Live Captions")
            .decorated(false)
            .resizable(true)
            .default_width(760)
            .default_height(128)
            .build();
        window.add_css_class("luna-overlay");

        let layer_shell_active = overlay::try_enable_wayland_layer_shell(&window);

        let handle = WindowHandle::new();
        let card = GtkBox::new(Orientation::Vertical, 6);
        card.add_css_class("luna-overlay-card");

        let top = GtkBox::new(Orientation::Horizontal, 8);
        let dot = GtkBox::new(Orientation::Horizontal, 0);
        dot.add_css_class("luna-overlay-dot-idle");
        dot.set_valign(Align::Center);
        let title = Label::new(Some("Luna Translator · Live Captions"));
        title.add_css_class("luna-overlay-meta");
        title.set_halign(Align::Start);
        let mode_label = Label::new(Some(overlay::overlay_mode_label(layer_shell_active, false)));
        mode_label.add_css_class("luna-overlay-hint");
        mode_label.set_hexpand(true);
        mode_label.set_halign(Align::End);
        top.append(&dot);
        top.append(&title);
        top.append(&mode_label);

        let orig_label = Label::new(None);
        orig_label.add_css_class("luna-overlay-source");
        orig_label.set_xalign(0.0);
        orig_label.set_wrap(true);
        orig_label.set_lines(2);

        let trans_label = Label::new(None);
        trans_label.add_css_class("luna-overlay-translation");
        trans_label.set_xalign(0.0);
        trans_label.set_wrap(true);
        trans_label.set_lines(2);

        card.append(&top);
        card.append(&orig_label);
        card.append(&trans_label);
        handle.set_child(Some(&card));
        window.set_child(Some(&handle));

        Self {
            window,
            dot,
            orig_label,
            trans_label,
            mode_label,
            visible: Cell::new(false),
            layer_shell_active,
            x11_applied: Cell::new(false),
        }
    }

    fn set_visible(&self, show: bool) {
        self.visible.set(show);
        if show {
            self.window.present();
            if !self.layer_shell_active && !self.x11_applied.get() {
                let above = overlay::try_set_x11_above(&self.window);
                self.x11_applied.set(above);
                self.mode_label.set_text(overlay::overlay_mode_label(false, above));
            }
        } else {
            self.window.set_visible(false);
        }
    }

    fn update(&self, snap: &WorkspaceSnapshot) {
        let live = matches!(snap.phase.as_str(), "streaming" | "finishing");
        if live {
            self.dot.remove_css_class("luna-overlay-dot-idle");
            self.dot.add_css_class("luna-overlay-dot-live");
        } else {
            self.dot.remove_css_class("luna-overlay-dot-live");
            self.dot.add_css_class("luna-overlay-dot-idle");
        }
        let bilingual = snap.subtitle_display != "translationOnly";
        self.orig_label.set_visible(bilingual);
        if bilingual {
            self.orig_label.set_markup(&format_caption_markup(
                &snap.original,
                live,
                "#d8e4e7",
                "#9fb3b8",
                "Listening for speech…",
                "#7e9399",
            ));
        }
        self.trans_label.set_markup(&format_caption_markup(
            &snap.translation,
            live,
            "#8febc2",
            "#5ea88a",
            "Translated subtitles will appear here.",
            "#7e9399",
        ));
    }
}

struct UiRefs {
    window: ApplicationWindow,
    overlay: FloatingOverlay,
    stack: Stack,
    header_actions: GtkBox,
    overlay_btn: ToggleButton,
    mute_btn: ToggleButton,
    disconnect_btn: Button,
    url_entry: Entry,
    password_entry: PasswordEntry,
    connect_btn: Button,
    connect_cancel_btn: Button,
    connect_error: Label,
    session_error: Label,
    provider_dd: DropDown,
    provider_ids: RefCell<Vec<String>>,
    mic_toggle: ToggleButton,
    sys_toggle: ToggleButton,
    source_dd: DropDown,
    source_codes: RefCell<Vec<String>>,
    target_dd: DropDown,
    target_codes: RefCell<Vec<String>>,
    display_dd: DropDown,
    wav_label: Label,
    choose_wav_btn: Button,
    orig_text: Label,
    trans_text: Label,
    audio_badge: Label,
    primary_btn: Button,
    sample_btn: Button,
    stop_btn: Button,
    status_label: Label,
    updating_controls: Cell<bool>,
    current: RefCell<WorkspaceSnapshot>,
}

fn set_dropdown_items(dd: &DropDown, labels: &[String], selected_idx: Option<u32>) {
    let model = StringList::new(&labels.iter().map(String::as_str).collect::<Vec<_>>());
    dd.set_model(Some(&model));
    if let Some(idx) = selected_idx {
        if (idx as usize) < labels.len() {
            dd.set_selected(idx);
        }
    }
}

fn apply_snapshot(ui: &UiRefs, snap: &WorkspaceSnapshot) {
    ui.updating_controls.set(true);
    *ui.current.borrow_mut() = snap.clone();

    let connected = !matches!(snap.phase.as_str(), "disconnected" | "connecting");
    ui.stack.set_visible_child_name(if connected { "session" } else { "connect" });
    ui.header_actions.set_visible(connected);

    ui.mute_btn.set_active(snap.muted);
    ui.mute_btn.set_label(if snap.muted { "Muted" } else { "Mute" });
    ui.disconnect_btn.set_sensitive(!snap.busy());

    let connecting = snap.phase == "connecting";
    ui.url_entry.set_sensitive(!connecting);
    ui.password_entry.set_sensitive(!connecting);
    ui.connect_btn.set_sensitive(!connecting);
    ui.connect_btn.set_label(if connecting { "Connecting…" } else { "Connect Workspace" });
    ui.connect_cancel_btn.set_visible(connecting);

    if let Some(ref err) = snap.error {
        if connected {
            ui.session_error.set_text(err);
            ui.session_error.set_visible(true);
            ui.connect_error.set_visible(false);
        } else {
            ui.connect_error.set_text(err);
            ui.connect_error.set_visible(true);
            ui.session_error.set_visible(false);
        }
    } else {
        ui.connect_error.set_visible(false);
        ui.session_error.set_visible(false);
    }

    if let Some(ref cfg) = snap.config {
        let ready = cfg.ready_providers();
        let pids: Vec<String> = ready.iter().map(|p| p.id.clone()).collect();
        let plabels: Vec<String> = ready.iter().map(|p| p.label().to_string()).collect();
        let sel_p = pids.iter().position(|id| id == &snap.provider).map(|i| i as u32);
        if *ui.provider_ids.borrow() != pids {
            *ui.provider_ids.borrow_mut() = pids;
            set_dropdown_items(&ui.provider_dd, &plabels, sel_p);
        } else if let Some(idx) = sel_p {
            ui.provider_dd.set_selected(idx);
        }

        let scodes: Vec<String> = cfg.source_languages(&snap.provider).to_vec();
        let sel_s = scodes.iter().position(|c| c == &snap.source).map(|i| i as u32);
        if *ui.source_codes.borrow() != scodes {
            *ui.source_codes.borrow_mut() = scodes.clone();
            set_dropdown_items(&ui.source_dd, &scodes, sel_s);
        } else if let Some(idx) = sel_s {
            ui.source_dd.set_selected(idx);
        }

        let tcodes: Vec<String> = cfg
            .target_languages(&snap.provider)
            .iter()
            .filter(|c| c.as_str() != snap.source.as_str())
            .cloned()
            .collect();
        let sel_t = tcodes.iter().position(|c| c == &snap.target).map(|i| i as u32);
        if *ui.target_codes.borrow() != tcodes {
            *ui.target_codes.borrow_mut() = tcodes.clone();
            set_dropdown_items(&ui.target_dd, &tcodes, sel_t);
        } else if let Some(idx) = sel_t {
            ui.target_dd.set_selected(idx);
        }
    }

    let is_sys = snap.audio_source == "systemAudio";
    ui.mic_toggle.set_active(!is_sys);
    ui.sys_toggle.set_active(is_sys);
    ui.display_dd.set_selected(if snap.subtitle_display == "translationOnly" { 1 } else { 0 });

    let busy = snap.busy();
    ui.provider_dd.set_sensitive(!busy);
    ui.mic_toggle.set_sensitive(!busy);
    ui.sys_toggle.set_sensitive(!busy);
    ui.source_dd.set_sensitive(!busy);
    ui.target_dd.set_sensitive(!busy);
    ui.choose_wav_btn.set_sensitive(!busy);

    if let Some(ref wav) = snap.input_wav {
        let name = PathBuf::from(wav)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| wav.clone());
        ui.wav_label.set_text(&format!("WAV: {name}"));
    } else {
        ui.wav_label.set_text("Live device input");
    }

    ui.orig_text.set_markup(&format_caption_markup(
        &snap.original,
        busy,
        "#1f2328",
        "#656d76",
        "Start live interpreting or run the simulation sample.",
        "#656d76",
    ));
    ui.trans_text.set_markup(&format_caption_markup(
        &snap.translation,
        busy,
        "#2e8f6b",
        "#656d76",
        "Translated captions and speech will appear here.",
        "#656d76",
    ));

    if snap.received_audio_chunks > 0 {
        ui.audio_badge.set_visible(true);
        ui.audio_badge.set_text(if snap.muted {
            "Audio (muted)"
        } else {
            "Audio playing"
        });
    } else {
        ui.audio_badge.set_visible(false);
    }

    ui.primary_btn.set_visible(!busy);
    ui.primary_btn.set_label(if is_sys {
        "Capture System Audio"
    } else {
        "Start Microphone"
    });
    ui.primary_btn.set_sensitive(!busy && !snap.provider.is_empty() && snap.source != snap.target);

    ui.sample_btn.set_visible(!busy && snap.provider == "demo");
    ui.sample_btn.set_sensitive(!busy && snap.provider == "demo");

    ui.stop_btn.set_visible(busy);
    ui.stop_btn.set_label(if snap.phase == "finishing" {
        "Cancel"
    } else {
        "Stop Interpreting"
    });

    let status = match snap.phase.as_str() {
        "disconnected" => "Disconnected",
        "connecting" => "Connecting…",
        "ready" => {
            if snap.finished {
                "Session completed"
            } else {
                "Ready"
            }
        }
        "starting" => "Starting session…",
        "streaming" => {
            if snap.running_sample {
                "Running simulation…"
            } else if is_sys {
                "Live (System Audio)"
            } else {
                "Live (Mic)"
            }
        }
        "finishing" => "Flushing final captions & audio…",
        other => other,
    };
    ui.status_label.set_text(status);

    ui.overlay.update(snap);
    ui.updating_controls.set(false);
}

fn build_ui(app: &Application, socket: PathBuf, self_check: bool) {
    if let Some(display) = Display::default() {
        let provider = CssProvider::new();
        provider.load_from_data(APP_CSS);
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let window = ApplicationWindow::builder()
        .application(app)
        .title("Luna Translator — Linux Community")
        .default_width(620)
        .default_height(660)
        .build();
    window.add_css_class("luna-main");
    window.set_size_request(540, 580);

    let root = GtkBox::new(Orientation::Vertical, 0);

    // Header bar
    let header = GtkBox::new(Orientation::Horizontal, 10);
    header.set_margin_start(18);
    header.set_margin_end(18);
    header.set_margin_top(12);
    header.set_margin_bottom(12);

    let title_col = GtkBox::new(Orientation::Vertical, 2);
    let title_row = GtkBox::new(Orientation::Horizontal, 8);
    let brand = Label::new(Some("Luna Translator"));
    brand.add_css_class("luna-brand-title");
    let badge = Label::new(Some("Linux Community"));
    badge.add_css_class("luna-badge");
    title_row.append(&brand);
    title_row.append(&badge);
    let subtitle = Label::new(Some("Self-hosted real-time simultaneous interpretation"));
    subtitle.set_xalign(0.0);
    subtitle.set_opacity(0.68);
    title_col.append(&title_row);
    title_col.append(&subtitle);
    title_col.set_hexpand(true);

    let header_actions = GtkBox::new(Orientation::Horizontal, 6);
    let overlay_btn = ToggleButton::with_label("Floating Subtitles");
    let mute_btn = ToggleButton::with_label("Mute");
    let disconnect_btn = Button::with_label("Disconnect");
    header_actions.append(&overlay_btn);
    header_actions.append(&mute_btn);
    header_actions.append(&disconnect_btn);
    header_actions.set_visible(false);

    header.append(&title_col);
    header.append(&header_actions);
    root.append(&header);
    root.append(&Separator::new(Orientation::Horizontal));

    let stack = Stack::new();
    stack.set_vexpand(true);

    // Connect page
    let connect_page = GtkBox::new(Orientation::Vertical, 16);
    connect_page.set_margin_start(24);
    connect_page.set_margin_end(24);
    connect_page.set_margin_top(24);
    connect_page.set_margin_bottom(24);
    connect_page.set_valign(Align::Center);

    let connect_heading = Label::new(Some("Connect to Your Self-Hosted Workspace"));
    connect_heading.set_xalign(0.0);
    connect_heading.add_css_class("title-3");
    let connect_desc = Label::new(Some(
        "Start the Go backend with ./start.sh or Docker Compose, then connect over http://localhost:8088 or your HTTPS workspace URL.",
    ));
    connect_desc.set_xalign(0.0);
    connect_desc.set_wrap(true);
    connect_desc.set_opacity(0.75);

    let form_card = GtkBox::new(Orientation::Vertical, 10);
    form_card.add_css_class("luna-card");
    let url_lbl = Label::new(Some("Workspace URL"));
    url_lbl.set_xalign(0.0);
    url_lbl.add_css_class("luna-section-label");
    let url_entry = Entry::builder().text("http://localhost:8088").build();
    let pw_lbl = Label::new(Some("Workspace Password"));
    pw_lbl.set_xalign(0.0);
    pw_lbl.add_css_class("luna-section-label");
    let password_entry = PasswordEntry::builder().show_peek_icon(true).build();
    form_card.append(&url_lbl);
    form_card.append(&url_entry);
    form_card.append(&pw_lbl);
    form_card.append(&password_entry);

    let connect_error = Label::new(None);
    connect_error.add_css_class("luna-error");
    connect_error.set_xalign(0.0);
    connect_error.set_wrap(true);
    connect_error.set_visible(false);

    let connect_row = GtkBox::new(Orientation::Horizontal, 10);
    let connect_btn = Button::with_label("Connect Workspace");
    connect_btn.add_css_class("luna-primary");
    let connect_cancel_btn = Button::with_label("Cancel");
    connect_cancel_btn.set_visible(false);
    connect_row.append(&connect_btn);
    connect_row.append(&connect_cancel_btn);

    connect_page.append(&connect_heading);
    connect_page.append(&connect_desc);
    connect_page.append(&form_card);
    connect_page.append(&connect_error);
    connect_page.append(&connect_row);
    stack.add_named(&connect_page, Some("connect"));

    // Session page
    let session_page = GtkBox::new(Orientation::Vertical, 14);
    session_page.set_margin_start(18);
    session_page.set_margin_end(18);
    session_page.set_margin_top(14);
    session_page.set_margin_bottom(14);

    let controls_card = GtkBox::new(Orientation::Vertical, 10);
    controls_card.add_css_class("luna-card");

    let row1 = GtkBox::new(Orientation::Horizontal, 10);
    let p_lbl = Label::new(Some("Provider"));
    let provider_dd = DropDown::from_strings(&[]);
    provider_dd.set_hexpand(true);
    let mic_toggle = ToggleButton::with_label("Mic");
    mic_toggle.set_active(true);
    let sys_toggle = ToggleButton::with_label("System Audio");
    sys_toggle.set_group(Some(&mic_toggle));
    row1.append(&p_lbl);
    row1.append(&provider_dd);
    row1.append(&mic_toggle);
    row1.append(&sys_toggle);

    let row2 = GtkBox::new(Orientation::Horizontal, 8);
    let src_lbl = Label::new(Some("From"));
    let source_dd = DropDown::from_strings(&[]);
    let arrow = Label::new(Some("→"));
    let target_dd = DropDown::from_strings(&[]);
    let overlay_lbl = Label::new(Some("Overlay"));
    let display_dd = DropDown::from_strings(&["Bilingual", "Translation Only"]);
    row2.append(&src_lbl);
    row2.append(&source_dd);
    row2.append(&arrow);
    row2.append(&target_dd);
    row2.append(&overlay_lbl);
    row2.append(&display_dd);

    let row3 = GtkBox::new(Orientation::Horizontal, 8);
    let wav_label = Label::new(Some("Live device input"));
    wav_label.set_hexpand(true);
    wav_label.set_xalign(0.0);
    wav_label.set_opacity(0.7);
    let choose_wav_btn = Button::with_label("Choose WAV…");
    let clear_wav_btn = Button::with_label("Use Device");
    row3.append(&wav_label);
    row3.append(&choose_wav_btn);
    row3.append(&clear_wav_btn);

    controls_card.append(&row1);
    controls_card.append(&row2);
    controls_card.append(&row3);

    let session_error = Label::new(None);
    session_error.add_css_class("luna-error");
    session_error.set_xalign(0.0);
    session_error.set_wrap(true);
    session_error.set_visible(false);

    let transcript_card = GtkBox::new(Orientation::Vertical, 12);
    transcript_card.add_css_class("luna-transcript-card");
    let orig_hdr = Label::new(Some("ORIGINAL"));
    orig_hdr.set_xalign(0.0);
    orig_hdr.add_css_class("luna-section-label");
    let orig_text = Label::new(None);
    orig_text.set_xalign(0.0);
    orig_text.set_wrap(true);
    orig_text.set_selectable(true);

    let trans_hdr_row = GtkBox::new(Orientation::Horizontal, 8);
    let trans_hdr = Label::new(Some("TRANSLATION"));
    trans_hdr.add_css_class("luna-section-label");
    trans_hdr.add_css_class("luna-translation-heading");
    trans_hdr.set_hexpand(true);
    trans_hdr.set_xalign(0.0);
    let audio_badge = Label::new(None);
    audio_badge.set_opacity(0.7);
    audio_badge.set_visible(false);
    trans_hdr_row.append(&trans_hdr);
    trans_hdr_row.append(&audio_badge);

    let trans_text = Label::new(None);
    trans_text.add_css_class("luna-translation-text");
    trans_text.set_xalign(0.0);
    trans_text.set_wrap(true);
    trans_text.set_selectable(true);

    transcript_card.append(&orig_hdr);
    transcript_card.append(&orig_text);
    transcript_card.append(&Separator::new(Orientation::Horizontal));
    transcript_card.append(&trans_hdr_row);
    transcript_card.append(&trans_text);

    let scroller = ScrolledWindow::builder()
        .child(&transcript_card)
        .vexpand(true)
        .build();

    let footer = GtkBox::new(Orientation::Horizontal, 10);
    let primary_btn = Button::with_label("Start Microphone");
    primary_btn.add_css_class("luna-primary");
    let sample_btn = Button::with_label("Run Simulation Sample");
    let stop_btn = Button::with_label("Stop Interpreting");
    stop_btn.add_css_class("luna-danger");
    stop_btn.set_visible(false);
    let status_label = Label::new(Some("Ready"));
    status_label.set_hexpand(true);
    status_label.set_halign(Align::End);
    status_label.set_opacity(0.72);
    footer.append(&primary_btn);
    footer.append(&sample_btn);
    footer.append(&stop_btn);
    footer.append(&status_label);

    session_page.append(&controls_card);
    session_page.append(&session_error);
    session_page.append(&scroller);
    session_page.append(&footer);
    stack.add_named(&session_page, Some("session"));

    root.append(&stack);
    window.set_child(Some(&root));

    let overlay = FloatingOverlay::new(app);
    let ui = Rc::new(UiRefs {
        window: window.clone(),
        overlay,
        stack,
        header_actions,
        overlay_btn: overlay_btn.clone(),
        mute_btn: mute_btn.clone(),
        disconnect_btn: disconnect_btn.clone(),
        url_entry: url_entry.clone(),
        password_entry: password_entry.clone(),
        connect_btn: connect_btn.clone(),
        connect_cancel_btn: connect_cancel_btn.clone(),
        connect_error,
        session_error,
        provider_dd: provider_dd.clone(),
        provider_ids: RefCell::new(Vec::new()),
        mic_toggle: mic_toggle.clone(),
        sys_toggle: sys_toggle.clone(),
        source_dd: source_dd.clone(),
        source_codes: RefCell::new(Vec::new()),
        target_dd: target_dd.clone(),
        target_codes: RefCell::new(Vec::new()),
        display_dd: display_dd.clone(),
        wav_label,
        choose_wav_btn: choose_wav_btn.clone(),
        orig_text,
        trans_text,
        audio_badge,
        primary_btn: primary_btn.clone(),
        sample_btn: sample_btn.clone(),
        stop_btn: stop_btn.clone(),
        status_label,
        updating_controls: Cell::new(false),
        current: RefCell::new(WorkspaceSnapshot::default()),
    });

    if self_check {
        run_gui_self_check(ui, app.clone());
        return;
    }

    let (ui_tx, ui_rx) = mpsc::channel::<DaemonUiEvent>();
    let cmd_tx = start_daemon_bridge(socket, ui_tx);

    // Wire actions
    {
        let tx = cmd_tx.clone();
        let u_url = url_entry.clone();
        let u_pw = password_entry.clone();
        connect_btn.connect_clicked(move |_| {
            let url = u_url.text().to_string();
            let pw = u_pw.text().to_string();
            u_pw.set_text("");
            let _ = tx.send(json!({ "cmd": "connect", "url": url, "password": pw }));
        });
    }
    {
        let btn = connect_btn.clone();
        password_entry.connect_activate(move |_| btn.emit_clicked());
    }
    {
        let tx = cmd_tx.clone();
        connect_cancel_btn.connect_clicked(move |_| {
            let _ = tx.send(json!({ "cmd": "cancel" }));
        });
    }
    {
        let tx = cmd_tx.clone();
        disconnect_btn.connect_clicked(move |_| {
            let _ = tx.send(json!({ "cmd": "disconnect" }));
        });
    }
    {
        let ui_c = ui.clone();
        overlay_btn.connect_toggled(move |b| {
            ui_c.overlay.set_visible(b.is_active());
        });
    }
    {
        let tx = cmd_tx.clone();
        let ui_c = ui.clone();
        mute_btn.connect_toggled(move |b| {
            if ui_c.updating_controls.get() {
                return;
            }
            let _ = tx.send(json!({ "cmd": "mute", "muted": b.is_active() }));
        });
    }
    {
        let tx = cmd_tx.clone();
        let ui_c = ui.clone();
        provider_dd.connect_selected_notify(move |dd| {
            if ui_c.updating_controls.get() {
                return;
            }
            let idx = dd.selected() as usize;
            if let Some(pid) = ui_c.provider_ids.borrow().get(idx) {
                let _ = tx.send(json!({ "cmd": "configure", "provider": pid }));
            }
        });
    }
    {
        let tx = cmd_tx.clone();
        let ui_c = ui.clone();
        mic_toggle.connect_toggled(move |b| {
            if ui_c.updating_controls.get() || !b.is_active() {
                return;
            }
            let _ = tx.send(json!({ "cmd": "configure", "audioSource": "microphone" }));
        });
    }
    {
        let tx = cmd_tx.clone();
        let ui_c = ui.clone();
        sys_toggle.connect_toggled(move |b| {
            if ui_c.updating_controls.get() || !b.is_active() {
                return;
            }
            let _ = tx.send(json!({ "cmd": "configure", "audioSource": "systemAudio" }));
        });
    }
    {
        let tx = cmd_tx.clone();
        let ui_c = ui.clone();
        source_dd.connect_selected_notify(move |dd| {
            if ui_c.updating_controls.get() {
                return;
            }
            let idx = dd.selected() as usize;
            if let Some(code) = ui_c.source_codes.borrow().get(idx) {
                let _ = tx.send(json!({ "cmd": "configure", "source": code }));
            }
        });
    }
    {
        let tx = cmd_tx.clone();
        let ui_c = ui.clone();
        target_dd.connect_selected_notify(move |dd| {
            if ui_c.updating_controls.get() {
                return;
            }
            let idx = dd.selected() as usize;
            if let Some(code) = ui_c.target_codes.borrow().get(idx) {
                let _ = tx.send(json!({ "cmd": "configure", "target": code }));
            }
        });
    }
    {
        let tx = cmd_tx.clone();
        let ui_c = ui.clone();
        display_dd.connect_selected_notify(move |dd| {
            if ui_c.updating_controls.get() {
                return;
            }
            let mode = if dd.selected() == 1 { "translationOnly" } else { "bilingual" };
            let _ = tx.send(json!({ "cmd": "configure", "subtitleDisplay": mode }));
        });
    }
    {
        let tx = cmd_tx.clone();
        let win = window.clone();
        choose_wav_btn.connect_clicked(move |_| {
            let dialog = FileDialog::builder().title("Choose PCM16 WAV File").build();
            let tx2 = tx.clone();
            dialog.open(Some(&win), gtk4::gio::Cancellable::NONE, move |res| {
                if let Ok(file) = res {
                    if let Some(path) = file.path() {
                        let _ = tx2.send(json!({
                            "cmd": "configure",
                            "inputWav": path.to_string_lossy().to_string(),
                        }));
                    }
                }
            });
        });
    }
    {
        let tx = cmd_tx.clone();
        clear_wav_btn.connect_clicked(move |_| {
            let _ = tx.send(json!({ "cmd": "configure", "clearInputWav": true }));
        });
    }
    {
        let tx = cmd_tx.clone();
        primary_btn.connect_clicked(move |_| {
            let _ = tx.send(json!({ "cmd": "start", "sample": false }));
        });
    }
    {
        let tx = cmd_tx.clone();
        sample_btn.connect_clicked(move |_| {
            let _ = tx.send(json!({ "cmd": "start", "sample": true }));
        });
    }
    {
        let tx = cmd_tx.clone();
        let ui_c = ui.clone();
        stop_btn.connect_clicked(move |_| {
            let phase = ui_c.current.borrow().phase.clone();
            if phase == "streaming" && !ui_c.current.borrow().running_sample {
                let _ = tx.send(json!({ "cmd": "stop" }));
            } else {
                let _ = tx.send(json!({ "cmd": "cancel" }));
            }
        });
    }

    // Keyboard shortcuts: Ctrl+M (mute), Ctrl+Shift+S (floating subtitles), Esc (stop/cancel)
    let key_ctrl = EventControllerKey::new();
    {
        let ui_c = ui.clone();
        key_ctrl.connect_key_pressed(move |_, key, _, state| {
            let ctrl = state.contains(gtk4::gdk::ModifierType::CONTROL_MASK);
            let shift = state.contains(gtk4::gdk::ModifierType::SHIFT_MASK);
            if ctrl && !shift && (key == gtk4::gdk::Key::m || key == gtk4::gdk::Key::M) {
                ui_c.mute_btn.set_active(!ui_c.mute_btn.is_active());
                return glib::Propagation::Stop;
            }
            if ctrl && shift && (key == gtk4::gdk::Key::S || key == gtk4::gdk::Key::s) {
                ui_c.overlay_btn.set_active(!ui_c.overlay_btn.is_active());
                return glib::Propagation::Stop;
            }
            if key == gtk4::gdk::Key::Escape && ui_c.current.borrow().busy() {
                ui_c.stop_btn.emit_clicked();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
    }
    window.add_controller(key_ctrl);

    // Poll daemon events onto GTK main loop.
    let ui_poll = ui.clone();
    glib::timeout_add_local(Duration::from_millis(30), move || {
        while let Ok(evt) = ui_rx.try_recv() {
            match evt {
                DaemonUiEvent::Snapshot(snap) => apply_snapshot(&ui_poll, &snap),
                DaemonUiEvent::Error(err) => {
                    let mut snap = ui_poll.current.borrow().clone();
                    snap.error = Some(err);
                    apply_snapshot(&ui_poll, &snap);
                }
            }
        }
        glib::ControlFlow::Continue
    });

    window.present();
}

/// Automated GTK4 self-check runnable under WSLg or `xvfb-run -a`.
fn run_gui_self_check(ui: Rc<UiRefs>, app: Application) {
    ui.window.present();
    let step = Cell::new(0u32);
    glib::timeout_add_local(Duration::from_millis(120), move || {
        match step.get() {
            0 => {
                // Stage 1: verify initial connect view
                assert_eq!(ui.stack.visible_child_name().as_deref(), Some("connect"));
                assert!(ui.window.width() > 0 && ui.window.height() > 0);
                // Stage 2: transition to ready + streaming with confirmed & draft captions + overlay
                let snap = WorkspaceSnapshot {
                    phase: "streaming".into(),
                    address: "http://localhost:8088".into(),
                    provider: "demo".into(),
                    source: "zh".into(),
                    target: "en".into(),
                    audio_source: "microphone".into(),
                    subtitle_display: "bilingual".into(),
                    received_audio_chunks: 4,
                    original: CaptionView {
                        text: "你好世界。实时同传".into(),
                        confirmed: "你好世界。".into(),
                        draft: "实时同传".into(),
                    },
                    translation: CaptionView {
                        text: "Hello world. Live interpreting".into(),
                        confirmed: "Hello world.".into(),
                        draft: " Live interpreting".into(),
                    },
                    config: Some(client::ConfigView {
                        default_provider: "demo".into(),
                        providers: vec![client::ProviderView {
                            id: "demo".into(),
                            ready: true,
                            source_languages: Some(vec!["zh".into(), "en".into()]),
                            target_languages: Some(vec!["zh".into(), "en".into()]),
                        }],
                        consumer_source_languages: vec!["zh".into(), "en".into()],
                        consumer_target_languages: vec!["zh".into(), "en".into()],
                    }),
                    ..Default::default()
                };
                apply_snapshot(&ui, &snap);
                ui.overlay.set_visible(true);
                step.set(1);
                glib::ControlFlow::Continue
            }
            1 => {
                assert_eq!(ui.stack.visible_child_name().as_deref(), Some("session"));
                assert!(ui.overlay.window.is_visible());
                assert!(ui.orig_text.text().contains("你好世界"));
                assert!(ui.trans_text.text().contains("Hello world"));
                assert!(ui.overlay.orig_label.text().contains("实时同传"));
                assert!(ui.overlay.trans_label.text().contains("Live interpreting"));
                assert!(ui.audio_badge.is_visible());

                let mode = ui.overlay.mode_label.text().to_string();
                let res = json!({
                    "ok": true,
                    "mainWidth": ui.window.width(),
                    "mainHeight": ui.window.height(),
                    "overlayVisible": ui.overlay.window.is_visible(),
                    "overlayMode": mode,
                });
                println!("{}", serde_json::to_string(&res).unwrap());
                ui.overlay.set_visible(false);
                app.quit();
                glib::ControlFlow::Break
            }
            _ => glib::ControlFlow::Break,
        }
    });
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let self_check = args.iter().any(|a| a == "--self-check");
    let socket = args
        .windows(2)
        .find(|w| w[0] == "--socket")
        .map(|w| PathBuf::from(&w[1]))
        .unwrap_or_else(default_socket_path);

    let _spawned_daemon = if !self_check {
        match ensure_daemon_running(&socket) {
            Ok(child) => child,
            Err(e) => {
                eprintln!("[luna-community-linux] warning: {e}");
                None
            }
        }
    } else {
        None
    };

    let app_id = if self_check {
        "ai.vuilabs.luna.Community.SelfCheck"
    } else {
        "ai.vuilabs.luna.Community"
    };
    let app = Application::builder()
        .application_id(app_id)
        .build();

    let socket_c = socket.clone();
    app.connect_activate(move |app| {
        build_ui(app, socket_c.clone(), self_check);
    });
    // Pass no unrecognized flags to GTK Application::run.
    let exit_code = app.run_with_args::<&str>(&[]);
    if exit_code != glib::ExitCode::SUCCESS {
        std::process::exit(1);
    }
}
