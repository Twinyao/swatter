use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};
use std::{io, thread};

use eframe::egui::{
    self, Align, Button, Color32, CursorIcon, IconData, Id, Layout, Modal, Response, Sense, Stroke,
    ThemePreference, Ui, ViewportBuilder, ViewportCommand, vec2,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use swatter::agent::{self, BACKGROUND_ARGUMENT, Request};
use swatter::hotkey::{Hotkey, known_keys};
use swatter::settings::{Language, OnClose, Settings, Theme};
use swatter::texts::Texts;
use swatter::update::{self, VERSION};
use swatter::{autostart, icon, launch};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN, VK_CONTROL, VK_ESCAPE, VK_LWIN,
    VK_MENU, VK_RWIN, VK_SHIFT,
};

const WINDOW_SIZE: [f32; 2] = [460.0, 316.0];
const ICON_SIZE: u32 = 64;
const ROW_HEIGHT: f32 = 30.0;
const BUTTON_WIDTH: f32 = 170.0;
const SWITCH_SIZE: [f32; 2] = [36.0, 20.0];
const MODIFIER_KEYS: [(u16, u32); 5] = [
    (VK_CONTROL, MOD_CONTROL),
    (VK_MENU, MOD_ALT),
    (VK_SHIFT, MOD_SHIFT),
    (VK_LWIN, MOD_WIN),
    (VK_RWIN, MOD_WIN),
];
const RECORDING_LIMIT: Duration = Duration::from_secs(12);
const RECORDING_POLL: Duration = Duration::from_millis(20);
const ACCENT: Color32 = Color32::from_rgb(214, 58, 62);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Slot {
    Close,
    Target,
}

struct Recording {
    slot: Slot,
    started: Instant,
    is_ready: bool,
}

enum Update {
    Unknown,
    Checking(Receiver<io::Result<Option<String>>>),
    Latest,
    Available(String),
}

struct SettingsWindow {
    settings: Settings,
    texts: &'static Texts,
    recording: Option<Recording>,
    is_reload_pending: bool,
    is_asking: bool,
    is_choice_remembered: bool,
    leaving: Option<OnClose>,
    title_theme: Option<egui::Theme>,
    is_autostart: bool,
    autostart_change: Option<Receiver<io::Result<bool>>>,
    update: Update,
    error: Option<String>,
}

pub fn show() -> eframe::Result {
    let settings = Settings::load(&Settings::file());
    let texts = Texts::for_language(settings.language);
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size(WINDOW_SIZE)
            .with_resizable(false)
            .with_maximize_button(false)
            .with_icon(IconData {
                rgba: icon::render(ICON_SIZE),
                width: ICON_SIZE,
                height: ICON_SIZE,
            }),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        texts.window_title,
        options,
        Box::new(move |creation| Ok(Box::new(SettingsWindow::new(creation, settings, texts)))),
    )
}

impl SettingsWindow {
    fn new(
        creation: &eframe::CreationContext<'_>,
        settings: Settings,
        texts: &'static Texts,
    ) -> Self {
        creation.egui_ctx.all_styles_mut(|style| {
            style.spacing.item_spacing = vec2(10.0, 6.0);
            style.spacing.button_padding = vec2(12.0, 5.0);
            style.interaction.selectable_labels = false;
            style.visuals.selection.bg_fill = ACCENT;
            style.visuals.selection.stroke.color = Color32::WHITE;
            style.visuals.widgets.noninteractive.fg_stroke.color = if style.visuals.dark_mode {
                Color32::from_gray(220)
            } else {
                Color32::from_gray(35)
            };
        });
        let window = Self {
            settings,
            texts,
            recording: None,
            is_reload_pending: false,
            is_asking: false,
            is_choice_remembered: false,
            leaving: None,
            title_theme: None,
            is_autostart: autostart::is_enabled(),
            autostart_change: None,
            update: Update::Unknown,
            error: None,
        };
        window.apply_theme(&creation.egui_ctx);
        window.save_if_missing();
        window
    }

    fn apply_theme(&self, context: &egui::Context) {
        context.set_theme(match self.settings.theme {
            Theme::System => ThemePreference::System,
            Theme::Dark => ThemePreference::Dark,
            Theme::Light => ThemePreference::Light,
        });
    }

    fn repaint_title_bar(&mut self, context: &egui::Context, frame: &eframe::Frame) {
        let theme = context.theme();
        if self.title_theme == Some(theme) {
            return;
        }
        let Ok(handle) = frame.window_handle() else {
            return;
        };
        let RawWindowHandle::Win32(handle) = handle.as_raw() else {
            return;
        };
        self.title_theme = Some(theme);
        let is_dark = theme == egui::Theme::Dark;
        for value in [!is_dark, is_dark].map(i32::from) {
            unsafe {
                DwmSetWindowAttribute(
                    handle.hwnd.get() as HWND,
                    DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
                    (&raw const value).cast(),
                    size_of_val(&value) as u32,
                );
            }
        }
    }

    fn save_if_missing(&self) {
        let file = Settings::file();
        if !file.exists() {
            let _ = self.settings.save(&file);
        }
    }

    fn change(&mut self, context: &egui::Context, settings: Settings) {
        self.settings = settings;
        self.texts = Texts::for_language(self.settings.language);
        self.apply_theme(context);
        context.send_viewport_cmd(ViewportCommand::Title(self.texts.window_title.to_owned()));
        self.error = self
            .settings
            .save(&Settings::file())
            .err()
            .map(|error| error.to_string());
        self.is_reload_pending = true;
    }

    fn start_recording(&mut self, context: &egui::Context, slot: Slot) {
        agent::send(Request::PauseHotkeys);
        self.error = None;
        self.recording = Some(Recording {
            slot,
            started: Instant::now(),
            is_ready: false,
        });
        context.request_repaint();
    }

    fn record(&mut self, context: &egui::Context) {
        let Some(recording) = &mut self.recording else {
            return;
        };
        context.request_repaint_after(RECORDING_POLL);
        let is_abandoned = recording.started.elapsed() > RECORDING_LIMIT
            || is_held(VK_ESCAPE)
            || context.input(|input| input.viewport().focused == Some(false));
        if is_abandoned {
            self.stop_recording();
            return;
        }
        let pressed = known_keys().find(|key| is_held(*key));
        if !recording.is_ready {
            recording.is_ready = pressed.is_none();
            return;
        }
        let Some(key) = pressed else {
            return;
        };
        let slot = recording.slot;
        let hotkey = Hotkey {
            modifiers: held_modifiers(),
            key,
        };
        self.stop_recording();
        self.assign(context, slot, hotkey);
    }

    fn stop_recording(&mut self) {
        if self.recording.take().is_some() {
            self.is_reload_pending = true;
        }
    }

    fn reload_agent(&mut self, context: &egui::Context) {
        if !self.is_reload_pending {
            return;
        }
        if known_keys().any(is_held) {
            context.request_repaint_after(RECORDING_POLL);
            return;
        }
        self.is_reload_pending = false;
        agent::send(Request::ReloadSettings);
    }

    fn assign(&mut self, context: &egui::Context, slot: Slot, hotkey: Hotkey) {
        let mut settings = self.settings.clone();
        let (changed, other) = match slot {
            Slot::Close => (&mut settings.close_hotkey, settings.target_hotkey),
            Slot::Target => (&mut settings.target_hotkey, settings.close_hotkey),
        };
        let problem = if !hotkey.is_allowed() {
            Some(self.texts.hotkey_not_allowed)
        } else if hotkey == other {
            Some(self.texts.hotkey_repeated)
        } else if !agent::is_free(hotkey) {
            Some(self.texts.hotkey_taken)
        } else {
            None
        };
        if let Some(problem) = problem {
            self.error = Some(format!("{hotkey}: {problem}"));
            return;
        }
        *changed = hotkey;
        self.change(context, settings);
    }

    fn change_autostart(&mut self, context: &egui::Context) {
        let is_wanted = !self.is_autostart;
        self.error = None;
        self.autostart_change = Some(run_in_background(context, move || {
            autostart::request(is_wanted)
        }));
    }

    fn finish_autostart_change(&mut self) {
        let Some(result) = self
            .autostart_change
            .as_ref()
            .and_then(|receiver| receiver.try_recv().ok())
        else {
            return;
        };
        self.autostart_change = None;
        self.is_autostart = autostart::is_enabled();
        if !matches!(result, Ok(true)) {
            self.error = Some(self.texts.autostart_failed.to_owned());
            start_agent_if_missing();
        }
    }

    fn finish_update_check(&mut self) {
        let Update::Checking(receiver) = &self.update else {
            return;
        };
        let Ok(result) = receiver.try_recv() else {
            return;
        };
        self.update = match result {
            Ok(Some(version)) => Update::Available(version),
            Ok(None) => Update::Latest,
            Err(_) => {
                self.error = Some(self.texts.updates_not_checked.to_owned());
                Update::Unknown
            }
        };
    }

    fn show_update(&mut self, ui: &mut Ui) {
        let texts = self.texts;
        let title = match &self.update {
            Update::Unknown | Update::Checking(_) => format!("{} {VERSION}", texts.version),
            Update::Latest => format!("{}: {VERSION}", texts.latest_version),
            Update::Available(version) => format!("{}: {version}", texts.new_version),
        };
        let action = match &self.update {
            Update::Unknown | Update::Latest => texts.check_for_updates,
            Update::Checking(_) => texts.checking,
            Update::Available(_) => texts.download,
        };
        let is_ready = !matches!(self.update, Update::Checking(_));
        let is_available = matches!(self.update, Update::Available(_));
        let button = wide_button(action, is_available);
        if !show_row(ui, &title, |ui| ui.add_enabled(is_ready, button).clicked()) {
            return;
        }
        self.error = None;
        if !is_available {
            self.update = Update::Checking(run_in_background(ui.ctx(), update::find_newer_version));
        } else if update::open_download_page().is_err() {
            self.error = Some(texts.page_not_opened.to_owned());
        }
    }

    fn show_hotkey(&mut self, ui: &mut Ui, title: &str, slot: Slot) {
        let is_recording = self
            .recording
            .as_ref()
            .is_some_and(|recording| recording.slot == slot);
        let text = match (is_recording, slot) {
            (true, _) => self.texts.press_keys.to_owned(),
            (false, Slot::Close) => self.settings.close_hotkey.to_string(),
            (false, Slot::Target) => self.settings.target_hotkey.to_string(),
        };
        let is_clicked = show_row(ui, title, |ui| {
            let response = ui.add(wide_button(&text, is_recording));
            if response.clicked() {
                response.surrender_focus();
            }
            response.clicked()
        });
        if is_clicked && !is_recording {
            self.start_recording(ui.ctx(), slot);
        }
    }

    fn answer_close_request(&mut self, context: &egui::Context) {
        context.send_viewport_cmd(ViewportCommand::CancelClose);
        self.stop_recording();
        if self.settings.on_close == OnClose::Ask && agent::is_running() {
            self.is_asking = true;
            context.send_viewport_cmd(ViewportCommand::Minimized(false));
            context.send_viewport_cmd(ViewportCommand::Focus);
            return;
        }
        self.leaving = Some(self.settings.on_close);
    }

    fn ask_how_to_close(&mut self, ui: &Ui) {
        let texts = self.texts;
        let context = ui.ctx();
        let frame = egui::Frame::popup(ui.style()).inner_margin(18.0);
        let modal = Modal::new(Id::unique("closing"))
            .frame(frame)
            .show(context, |ui| {
                ui.spacing_mut().item_spacing.y = 14.0;
                ui.label(texts.hide_or_exit);
                ui.checkbox(&mut self.is_choice_remembered, texts.remember);
                ui.horizontal(|ui| {
                    let hide = Button::new(texts.hide).selected(true);
                    let is_hidden = ui.add(hide).clicked();
                    let is_exited = ui.button(texts.exit).clicked();
                    match (is_hidden, is_exited) {
                        (true, _) => Some(OnClose::Hide),
                        (_, true) => Some(OnClose::Exit),
                        _ => None,
                    }
                })
                .inner
            });
        self.is_asking = !modal.should_close() && modal.inner.is_none();
        let Some(choice) = modal.inner else {
            return;
        };
        if self.is_choice_remembered {
            let settings = Settings {
                on_close: choice,
                ..self.settings.clone()
            };
            self.change(context, settings);
        }
        self.leaving = Some(choice);
        context.request_repaint();
    }

    fn leave(&self, context: &egui::Context) {
        let Some(choice) = self.leaving else {
            return;
        };
        if self.is_reload_pending || self.autostart_change.is_some() {
            return;
        }
        if choice == OnClose::Exit {
            agent::send(Request::Quit);
        }
        context.send_viewport_cmd(ViewportCommand::Close);
    }
}

fn run_in_background<T: Send + 'static>(
    context: &egui::Context,
    task: impl FnOnce() -> T + Send + 'static,
) -> Receiver<T> {
    let (sender, receiver) = channel();
    let context = context.clone();
    thread::spawn(move || {
        let _ = sender.send(task());
        context.request_repaint();
    });
    receiver
}

impl eframe::App for SettingsWindow {
    fn logic(&mut self, context: &egui::Context, frame: &mut eframe::Frame) {
        self.repaint_title_bar(context, frame);
        if self.leaving.is_none() && context.input(|input| input.viewport().close_requested()) {
            self.answer_close_request(context);
        }
        self.record(context);
        self.finish_autostart_change();
        self.finish_update_check();
        self.reload_agent(context);
        self.leave(context);
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let texts = self.texts;
        let mut settings = self.settings.clone();
        let frame = egui::Frame::central_panel(ui.style()).inner_margin(16.0);
        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            show_row(ui, texts.theme, |ui| {
                ui.selectable_value(&mut settings.theme, Theme::Light, texts.theme_light);
                ui.selectable_value(&mut settings.theme, Theme::Dark, texts.theme_dark);
                ui.selectable_value(&mut settings.theme, Theme::System, texts.as_in_system);
            });
            show_row(ui, texts.language, |ui| {
                ui.selectable_value(&mut settings.language, Language::English, "English");
                ui.selectable_value(&mut settings.language, Language::Russian, "Русский");
                ui.selectable_value(&mut settings.language, Language::System, texts.as_in_system);
            });
            show_row(ui, texts.on_close, |ui| {
                ui.selectable_value(&mut settings.on_close, OnClose::Exit, texts.exit);
                ui.selectable_value(&mut settings.on_close, OnClose::Hide, texts.hide);
                ui.selectable_value(&mut settings.on_close, OnClose::Ask, texts.ask);
            });
            show_row(ui, texts.autostart, |ui| {
                let is_ready = self.autostart_change.is_none();
                let switch = |ui: &mut Ui| show_switch(ui, self.is_autostart);
                if ui.add_enabled(is_ready, switch).clicked() {
                    self.change_autostart(ui.ctx());
                }
            });
            self.show_hotkey(ui, texts.close_window, Slot::Close);
            self.show_hotkey(ui, texts.close_by_click, Slot::Target);
            self.show_update(ui);
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
        });
        if settings != self.settings {
            self.change(ui.ctx(), settings);
        }
        if self.is_asking {
            self.ask_how_to_close(ui);
        }
    }
}

fn show_row<T>(ui: &mut Ui, title: &str, add_contents: impl FnOnce(&mut Ui) -> T) -> T {
    ui.horizontal(|ui| {
        ui.set_min_height(ROW_HEIGHT);
        ui.label(title);
        ui.with_layout(Layout::right_to_left(Align::Center), add_contents)
            .inner
    })
    .inner
}

fn wide_button(text: &str, is_selected: bool) -> Button<'_> {
    Button::new(text)
        .selected(is_selected)
        .min_size(vec2(BUTTON_WIDTH, 0.0))
}

fn show_switch(ui: &mut Ui, is_on: bool) -> Response {
    let (area, response) = ui.allocate_exact_size(SWITCH_SIZE.into(), Sense::click());
    let position = ui.ctx().animate_bool(response.id, is_on);
    let off = ui.visuals().widgets.inactive.bg_fill;
    let track = if is_on { ACCENT } else { off };
    let radius = area.height() / 2.0;
    let knob = egui::pos2(
        egui::lerp(area.left() + radius..=area.right() - radius, position),
        area.center().y,
    );
    ui.painter().rect_filled(area, radius, track);
    if response.has_focus() {
        let outline = Stroke::new(1.5, ui.visuals().text_color());
        ui.painter()
            .rect_stroke(area, radius, outline, egui::StrokeKind::Outside);
    }
    ui.painter()
        .circle_filled(knob, radius - 3.0, Color32::WHITE);
    response.on_hover_cursor(CursorIcon::PointingHand)
}

fn is_held(key: u16) -> bool {
    unsafe { GetAsyncKeyState(i32::from(key)) < 0 }
}

fn held_modifiers() -> u32 {
    MODIFIER_KEYS
        .iter()
        .filter(|(key, _)| is_held(*key))
        .fold(0, |held, (_, modifier)| held | modifier)
}

fn start_agent_if_missing() {
    if !agent::is_running() {
        let _ = launch::start_self(BACKGROUND_ARGUMENT);
    }
}
