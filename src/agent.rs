use std::process::{Child, Command};
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};
use std::{env, io, thread};

use windows_sys::Win32::Foundation::{ERROR_ACCESS_DENIED, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::System::Threading::{HIGH_PRIORITY_CLASS, SetPriorityClass};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN, RegisterHotKey, UnregisterHotKey,
    VK_ESCAPE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    ChangeWindowMessageFilterEx, DefWindowProcW, DestroyWindow, DispatchMessageW, EndMenu,
    FindWindowW, GetMessageW, IsIconic, KillTimer, MSG, MSGFLT_ALLOW, PM_REMOVE, PeekMessageW,
    PostMessageW, RegisterWindowMessageW, SW_RESTORE, SetForegroundWindow, SetTimer,
    ShowWindowAsync, WM_APP, WM_CLOSE, WM_HOTKEY, WM_TIMER, WS_EX_TOOLWINDOW,
};

use crate::events::{self, Event};
use crate::hotkey::{Hotkey, Modifiers};
use crate::launch::Launch;
use crate::process::{self, Outcome};
use crate::settings::Settings;
use crate::target::Target;
use crate::taskbar;
use crate::texts::Texts;
use crate::tray::{self, Tray};
use crate::win::{self, wide};
use crate::window::{self, Window};

pub const SETTINGS_ARGUMENT: &str = "--settings";
pub const BACKGROUND_ARGUMENT: &str = "--background";
const WINDOW_CLASS: &str = "SwatterAgent";
const TRAY_MESSAGE: u32 = WM_APP + 1;
const CLOSE_HOTKEY_ID: i32 = 1;
const TARGET_HOTKEY_ID: i32 = 2;
const ESCAPE_HOTKEY_ID: i32 = 3;
const PROBE_HOTKEY_ID: i32 = 4;
const PAUSE_TIMER: usize = 1;
const TRAY_TIMER: usize = 2;
const PAUSE_LIMIT_MS: u32 = 15_000;
const TRAY_RETRY_MS: u32 = 2_000;
const QUIT_TIMEOUT: Duration = Duration::from_secs(5);
const QUIT_POLL: Duration = Duration::from_millis(50);

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Request {
    OpenSettings = WM_APP + 2,
    ReloadSettings = WM_APP + 3,
    PauseHotkeys = WM_APP + 4,
    Quit = WM_APP + 5,
}

const REQUESTS: [(Request, Event); 4] = [
    (Request::OpenSettings, Event::SettingsRequested),
    (Request::ReloadSettings, Event::SettingsChanged),
    (Request::PauseHotkeys, Event::HotkeysPaused),
    (Request::Quit, Event::QuitRequested),
];

pub fn send(request: Request) -> bool {
    find().is_some_and(|window| unsafe { PostMessageW(window, request as u32, 0, 0) } != 0)
}

pub fn is_running() -> bool {
    find().is_some()
}

pub fn stop_running() -> bool {
    let deadline = Instant::now() + QUIT_TIMEOUT;
    send(Request::Quit);
    while is_running() {
        if Instant::now() > deadline {
            return false;
        }
        thread::sleep(QUIT_POLL);
    }
    true
}

pub fn is_free(hotkey: Hotkey) -> bool {
    let is_registered = register(null_mut(), PROBE_HOTKEY_ID, hotkey);
    if is_registered {
        unsafe { UnregisterHotKey(null_mut(), PROBE_HOTKEY_ID) };
    }
    is_registered
}

pub fn run(is_first_run: bool) -> io::Result<()> {
    unsafe { SetPriorityClass(win::current_process().raw(), HIGH_PRIORITY_CLASS) };
    let mut agent = Agent::new()?;
    agent.show_tray();
    agent.register_hotkeys();
    if is_first_run {
        agent.open_settings();
    }
    let mut message = MSG::default();
    while agent.is_active && unsafe { GetMessageW(&raw mut message, null_mut(), 0, 0) } > 0 {
        unsafe { DispatchMessageW(&raw const message) };
        while agent.is_active
            && let Some(event) = events::pop()
        {
            agent.handle(event);
        }
    }
    Ok(())
}

struct Agent {
    window: HWND,
    tray: Tray,
    settings: Settings,
    texts: &'static Texts,
    target: Option<Target>,
    last_closed: Option<(String, Launch)>,
    can_start_from_notification: bool,
    settings_window: Option<Child>,
    is_active: bool,
}

impl Agent {
    fn new() -> io::Result<Self> {
        let window = win::create_window(WINDOW_CLASS, Some(procedure), WS_EX_TOOLWINDOW)?;
        let requests = REQUESTS.iter().map(|(request, _)| *request as u32);
        for message in requests.chain([taskbar_created()]) {
            unsafe { ChangeWindowMessageFilterEx(window, message, MSGFLT_ALLOW, null_mut()) };
        }
        let settings = Settings::load(&Settings::file());
        Ok(Self {
            window,
            tray: Tray::new(window, TRAY_MESSAGE),
            texts: Texts::for_language(settings.language),
            settings,
            target: None,
            last_closed: None,
            can_start_from_notification: false,
            settings_window: None,
            is_active: true,
        })
    }

    fn handle(&mut self, event: Event) {
        match event {
            Event::CloseRequested => self.close_window(window::foreground()),
            Event::TargetRequested if self.target.is_some() => self.leave_target(),
            Event::TargetRequested => self.enter_target(),
            Event::TargetChosen(point) => {
                if self.target.is_some() {
                    self.leave_target();
                    self.close_at(point);
                }
            }
            Event::TargetCancelled => self.leave_target(),
            Event::MenuRequested(point) => self.show_menu(point),
            Event::SettingsRequested => self.open_settings(),
            Event::NotificationClicked if self.can_start_from_notification => self.start_again(),
            Event::NotificationClicked => {}
            Event::TaskbarCreated => self.show_tray(),
            Event::SettingsChanged => self.reload(),
            Event::HotkeysPaused => {
                self.unregister_hotkeys();
                unsafe { SetTimer(self.window, PAUSE_TIMER, PAUSE_LIMIT_MS, None) };
            }
            Event::TimerElapsed(PAUSE_TIMER) => self.reload(),
            Event::TimerElapsed(_) => self.show_tray(),
            Event::QuitRequested => self.is_active = false,
            Event::ExitChosen => {
                if let Some(mut process) = self.settings_window.take() {
                    let _ = process.kill();
                }
                self.is_active = false;
            }
        }
    }

    fn close_at(&mut self, point: POINT) {
        let window = window::at(point);
        let button = window
            .filter(|window| window.is_taskbar())
            .and_then(|_| taskbar::application_at(point.x, point.y));
        let Some(application) = button else {
            return self.close_window(window);
        };
        match taskbar::processes_of(&application)[..] {
            [] => {}
            [id] => self.close(id),
            _ => self.notify(self.texts.several_copies, self.texts.click_its_window),
        }
    }

    fn close_window(&mut self, window: Option<Window>) {
        if let Some(id) = window.and_then(Window::owner) {
            self.close(id);
        }
    }

    fn close(&mut self, id: u32) {
        let outcome = process::close(id);
        self.forget_hotkeys();
        match outcome {
            Outcome::Closed {
                name,
                launch,
                is_finished,
            } => {
                let state = if is_finished {
                    self.texts.closed
                } else {
                    self.texts.closing
                };
                self.notify(&format!("{state}: {name}"), self.texts.click_to_start_again);
                self.last_closed = Some((name, launch));
                self.can_start_from_notification = true;
            }
            Outcome::Protected(name) => self.notify(&name, self.texts.protected),
            Outcome::Failed { name, error } => {
                let title = format!("{}: {name}", self.texts.not_closed);
                let is_denied = error.raw_os_error() == Some(ERROR_ACCESS_DENIED as i32);
                if is_denied && !win::is_elevated(&win::current_process()) {
                    self.notify(&title, self.texts.needs_rights);
                } else {
                    self.notify(&title, &error.to_string());
                }
            }
        }
    }

    fn notify(&mut self, title: &str, text: &str) {
        self.can_start_from_notification = false;
        self.tray.notify(title, text);
    }

    fn forget_hotkeys(&self) {
        let mut message = MSG::default();
        while unsafe {
            PeekMessageW(
                &raw mut message,
                self.window,
                WM_HOTKEY,
                WM_HOTKEY,
                PM_REMOVE,
            )
        } != 0
        {}
    }

    fn start_again(&mut self) {
        self.can_start_from_notification = false;
        let Some((name, launch)) = self.last_closed.take() else {
            return;
        };
        if let Err(error) = launch.start() {
            let title = format!("{}: {name}", self.texts.not_started);
            self.notify(&title, &error.to_string());
            self.last_closed = Some((name, launch));
        }
    }

    fn enter_target(&mut self) {
        let target = match Target::open() {
            Ok(target) => target,
            Err(error) => return self.notify(self.texts.close_by_click, &error.to_string()),
        };
        unsafe {
            RegisterHotKey(
                self.window,
                ESCAPE_HOTKEY_ID,
                MOD_NOREPEAT,
                u32::from(VK_ESCAPE),
            );
        }
        self.target = Some(target);
    }

    fn leave_target(&mut self) {
        if self.target.take().is_some() {
            unsafe { UnregisterHotKey(self.window, ESCAPE_HOTKEY_ID) };
        }
    }

    fn show_menu(&mut self, point: POINT) {
        let target = format!("{}\t{}", self.texts.target, self.settings.target_hotkey);
        let start_again = self
            .last_closed
            .as_ref()
            .map(|(name, _)| format!("{}: {name}", self.texts.start_again));
        let mut items: Vec<(&str, Option<Event>)> = vec![
            (self.texts.settings, Some(Event::SettingsRequested)),
            (&target, Some(Event::TargetRequested)),
        ];
        if let Some(title) = &start_again {
            items.push((title, None));
        }
        items.push((self.texts.exit, Some(Event::ExitChosen)));
        let titles: Vec<&str> = items.iter().map(|(title, _)| *title).collect();
        let chosen = self.tray.choose(point, &titles).map(|index| items[index].1);
        if chosen.is_some() {
            events::forget_menu_requests();
        }
        match chosen {
            Some(Some(event)) => self.handle(event),
            Some(None) => self.start_again(),
            None => {}
        }
    }

    fn show_tray(&self) {
        if self.tray.show("Swatter") {
            unsafe { KillTimer(self.window, TRAY_TIMER) };
        } else {
            unsafe { SetTimer(self.window, TRAY_TIMER, TRAY_RETRY_MS, None) };
        }
    }

    fn open_settings(&mut self) {
        let is_starting = self
            .settings_window
            .as_mut()
            .is_some_and(|process| process.try_wait().is_ok_and(|status| status.is_none()));
        if show_open_settings() || is_starting {
            return;
        }
        let started = env::current_exe()
            .and_then(|program| Command::new(program).arg(SETTINGS_ARGUMENT).spawn());
        match started {
            Ok(process) => self.settings_window = Some(process),
            Err(error) => {
                let title = format!("{}: {}", self.texts.not_started, self.texts.settings);
                self.notify(&title, &error.to_string());
            }
        }
    }

    fn reload(&mut self) {
        self.settings = Settings::load(&Settings::file());
        self.texts = Texts::for_language(self.settings.language);
        self.unregister_hotkeys();
        self.register_hotkeys();
    }

    fn register_hotkeys(&mut self) {
        for (id, hotkey) in [
            (CLOSE_HOTKEY_ID, self.settings.close_hotkey),
            (TARGET_HOTKEY_ID, self.settings.target_hotkey),
        ] {
            if !register(self.window, id, hotkey) {
                self.notify(&hotkey.to_string(), self.texts.hotkey_taken);
            }
        }
    }

    fn unregister_hotkeys(&self) {
        unsafe {
            KillTimer(self.window, PAUSE_TIMER);
            UnregisterHotKey(self.window, CLOSE_HOTKEY_ID);
            UnregisterHotKey(self.window, TARGET_HOTKEY_ID);
        }
    }
}

impl Drop for Agent {
    fn drop(&mut self) {
        self.leave_target();
        self.unregister_hotkeys();
        self.tray.hide();
        unsafe { DestroyWindow(self.window) };
    }
}

fn find() -> Option<HWND> {
    let window = unsafe { FindWindowW(wide(WINDOW_CLASS).as_ptr(), null()) };
    (!window.is_null()).then_some(window)
}

fn register(window: HWND, id: i32, hotkey: Hotkey) -> bool {
    let Modifiers {
        ctrl,
        alt,
        shift,
        win,
    } = hotkey.modifiers;
    let modifiers = [
        (ctrl, MOD_CONTROL),
        (alt, MOD_ALT),
        (shift, MOD_SHIFT),
        (win, MOD_WIN),
    ]
    .into_iter()
    .filter(|(is_held, _)| *is_held)
    .fold(MOD_NOREPEAT, |all, (_, modifier)| all | modifier);
    unsafe { RegisterHotKey(window, id, modifiers, u32::from(hotkey.key)) != 0 }
}

fn taskbar_created() -> u32 {
    unsafe { RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) }
}

fn show_open_settings() -> bool {
    let window = Texts::ALL
        .iter()
        .map(|texts| unsafe { FindWindowW(null(), wide(texts.window_title).as_ptr()) })
        .find(|window| !window.is_null());
    let Some(window) = window else {
        return false;
    };
    unsafe {
        if IsIconic(window) != 0 {
            ShowWindowAsync(window, SW_RESTORE);
        }
        SetForegroundWindow(window);
    }
    true
}

unsafe extern "system" fn procedure(
    window: HWND,
    message: u32,
    first: WPARAM,
    second: LPARAM,
) -> LRESULT {
    let request = REQUESTS
        .iter()
        .find(|(request, _)| *request as u32 == message)
        .map(|(_, event)| *event);
    let event = match message {
        WM_HOTKEY => match first as i32 {
            CLOSE_HOTKEY_ID => Some(Event::CloseRequested),
            TARGET_HOTKEY_ID => Some(Event::TargetRequested),
            _ => Some(Event::TargetCancelled),
        },
        WM_TIMER => Some(Event::TimerElapsed(first)),
        WM_CLOSE => Some(Event::QuitRequested),
        TRAY_MESSAGE => tray::event(first, second),
        _ if message == taskbar_created() => Some(Event::TaskbarCreated),
        _ => request,
    };
    let Some(event) = event else {
        return unsafe { DefWindowProcW(window, message, first, second) };
    };
    if message != WM_TIMER {
        unsafe { EndMenu() };
    }
    events::push(event);
    0
}

#[cfg(test)]
mod tests {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_F24;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        IsIconic, SW_MINIMIZE, SW_SHOWNOACTIVATE, SendMessageW, SetWindowTextW, ShowWindow,
    };

    use super::*;
    use crate::win::on_hidden_desktop;

    #[test]
    fn unrelated_notification_does_not_start_the_closed_program() {
        on_hidden_desktop("SwatterNotificationTest", || {
            let mut agent = Agent::new().unwrap();
            let hotkey = Hotkey {
                modifiers: Modifiers {
                    ctrl: true,
                    alt: true,
                    shift: true,
                    win: false,
                },
                key: VK_F24,
            };
            agent.settings.close_hotkey = hotkey;
            agent.settings.target_hotkey = hotkey;
            agent.can_start_from_notification = true;
            agent.register_hotkeys();
            assert!(!agent.can_start_from_notification);
        });
    }

    #[test]
    fn hotkey_pressed_while_a_program_closes_is_forgotten() {
        on_hidden_desktop("SwatterRepeatTest", || {
            let mut agent = Agent::new().unwrap();
            let mut message = MSG::default();
            let pressed = CLOSE_HOTKEY_ID as WPARAM;
            unsafe { PostMessageW(agent.window, WM_HOTKEY, pressed, 0) };
            agent.close(std::process::id());
            let is_left = unsafe {
                PeekMessageW(
                    &raw mut message,
                    agent.window,
                    WM_HOTKEY,
                    WM_HOTKEY,
                    PM_REMOVE,
                )
            };
            assert_eq!(is_left, 0);
        });
    }

    #[test]
    fn minimized_settings_window_is_restored() {
        on_hidden_desktop("SwatterRestoreTest", || {
            assert!(!show_open_settings());
            let window = win::create_window("SwatterFakeSettings", Some(DefWindowProcW), 0);
            let window = window.unwrap();
            let title = wide(Texts::ALL[0].window_title);
            let mut message = MSG::default();
            unsafe {
                SetWindowTextW(window, title.as_ptr());
                ShowWindow(window, SW_SHOWNOACTIVATE);
                ShowWindow(window, SW_MINIMIZE);
                assert_ne!(IsIconic(window), 0);
                assert!(show_open_settings());
                while PeekMessageW(&raw mut message, null_mut(), 0, 0, PM_REMOVE) != 0 {
                    DispatchMessageW(&raw const message);
                }
                assert_eq!(IsIconic(window), 0);
                DestroyWindow(window);
            }
        });
    }

    #[test]
    fn closing_the_hidden_window_stops_the_agent() {
        on_hidden_desktop("SwatterQuitTest", || {
            let agent = Agent::new().unwrap();
            unsafe { SendMessageW(agent.window, WM_CLOSE, 0, 0) };
            assert!(matches!(events::pop(), Some(Event::QuitRequested)));
        });
    }
}
