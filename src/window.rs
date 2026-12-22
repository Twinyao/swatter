use std::mem;
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{HWND, LPARAM, POINT, RECT};
use windows_sys::Win32::Graphics::Dwm::{
    DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute,
};
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, EnumWindows, GA_ROOT, GW_HWNDNEXT, GWL_EXSTYLE, GetAncestor, GetClassNameW,
    GetForegroundWindow, GetTopWindow, GetWindow, GetWindowLongW, GetWindowRect,
    GetWindowThreadProcessId, IsIconic, IsWindowVisible, WS_EX_LAYERED, WS_EX_TRANSPARENT,
    WindowFromPoint,
};

use crate::win::{self, wide};

const TASKBARS: [&str; 2] = ["Shell_TrayWnd", "Shell_SecondaryTrayWnd"];
const STORE_APP_FRAME: &str = "ApplicationFrameWindow";
const LONGEST_CLASS_NAME: usize = 257;
const CLICK_THROUGH: u32 = WS_EX_LAYERED | WS_EX_TRANSPARENT;

type HungWindowFromGhostWindow = unsafe extern "system" fn(HWND) -> HWND;

#[derive(Clone, Copy)]
pub struct Window(HWND);

impl Window {
    pub fn owner(self) -> Option<u32> {
        owner(self.0)
    }

    pub fn is_taskbar(self) -> bool {
        TASKBARS.contains(&class_name(self.0).as_str())
    }

    pub fn is_visible(self) -> bool {
        unsafe { IsWindowVisible(self.0) != 0 }
    }

    pub const fn raw(self) -> HWND {
        self.0
    }
}

pub fn foreground() -> Option<Window> {
    let window = unsafe { GetForegroundWindow() };
    (!window.is_null()).then_some(Window(window))
}

pub fn all() -> Vec<Window> {
    let mut windows = Vec::new();
    unsafe { EnumWindows(Some(collect), (&raw mut windows) as LPARAM) };
    windows
}

unsafe extern "system" fn collect(window: HWND, windows: LPARAM) -> i32 {
    unsafe { &mut *(windows as *mut Vec<Window>) }.push(Window(window));
    1
}

fn owner(window: HWND) -> Option<u32> {
    let window = behind_ghost(window).unwrap_or(window);
    if class_name(window) == STORE_APP_FRAME {
        return store_app(window);
    }
    process_id(window)
}

pub fn at(point: POINT) -> Option<Window> {
    topmost(point, unsafe { GetCurrentProcessId() })
}

fn topmost(point: POINT, own_id: u32) -> Option<Window> {
    let is_under_point = |window| {
        process_id(window).is_some_and(|id| id != own_id)
            && is_seen(window)
            && frame(window).is_some_and(|area| contains(&area, point))
    };
    let clicked = unsafe { GetAncestor(WindowFromPoint(point), GA_ROOT) };
    if is_under_point(clicked) {
        return Some(Window(clicked));
    }
    let mut window = unsafe { GetTopWindow(null_mut()) };
    while !window.is_null() {
        if is_under_point(window) {
            return Some(Window(window));
        }
        window = unsafe { GetWindow(window, GW_HWNDNEXT) };
    }
    None
}

fn frame(window: HWND) -> Option<RECT> {
    let mut area = RECT::default();
    let is_known = unsafe {
        DwmGetWindowAttribute(
            window,
            DWMWA_EXTENDED_FRAME_BOUNDS as u32,
            (&raw mut area).cast(),
            size_of::<RECT>() as u32,
        ) >= 0
            || GetWindowRect(window, &raw mut area) != 0
    };
    (is_known && area.right > area.left && area.bottom > area.top).then_some(area)
}

fn process_id(window: HWND) -> Option<u32> {
    let mut id = 0;
    unsafe { GetWindowThreadProcessId(window, &raw mut id) };
    (id != 0).then_some(id)
}

fn behind_ghost(window: HWND) -> Option<HWND> {
    let find = unsafe {
        let library = GetModuleHandleW(wide("user32.dll").as_ptr());
        GetProcAddress(library, c"HungWindowFromGhostWindow".as_ptr().cast())
    }?;
    let find: HungWindowFromGhostWindow = unsafe { mem::transmute(find) };
    let hung = unsafe { find(window) };
    (!hung.is_null()).then_some(hung)
}

fn store_app(frame: HWND) -> Option<u32> {
    let mut search = (process_id(frame)?, None);
    unsafe { EnumChildWindows(frame, Some(find_store_app), (&raw mut search) as LPARAM) };
    search.1
}

unsafe extern "system" fn find_store_app(window: HWND, search: LPARAM) -> i32 {
    let (host, found) = unsafe { &mut *(search as *mut (u32, Option<u32>)) };
    *found = process_id(window).filter(|id| id != host);
    i32::from(found.is_none())
}

fn class_name(window: HWND) -> String {
    let mut buffer = [0; LONGEST_CLASS_NAME];
    unsafe { GetClassNameW(window, buffer.as_mut_ptr(), buffer.len() as i32) };
    win::from_wide(&buffer)
}

fn is_seen(window: HWND) -> bool {
    let mut cloaked = 0_u32;
    unsafe {
        DwmGetWindowAttribute(
            window,
            DWMWA_CLOAKED as u32,
            (&raw mut cloaked).cast(),
            size_of::<u32>() as u32,
        )
    };
    let style = unsafe { GetWindowLongW(window, GWL_EXSTYLE) } as u32;
    cloaked == 0
        && style & CLICK_THROUGH != CLICK_THROUGH
        && unsafe { IsWindowVisible(window) != 0 && IsIconic(window) == 0 }
}

const fn contains(area: &RECT, point: POINT) -> bool {
    point.x >= area.left && point.x < area.right && point.y >= area.top && point.y < area.bottom
}

#[cfg(test)]
mod tests {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DefWindowProcW, DestroyWindow, HWND_TOP, LWA_ALPHA, SWP_NOACTIVATE, SWP_SHOWWINDOW,
        SetLayeredWindowAttributes, SetWindowPos, WINDOW_EX_STYLE,
    };

    use super::*;
    use crate::win::{create_window, on_hidden_desktop};

    const INSIDE: POINT = POINT { x: 200, y: 200 };

    fn show(style: WINDOW_EX_STYLE) -> HWND {
        let window = create_window("SwatterHitTest", Some(DefWindowProcW), style).unwrap();
        let flags = SWP_NOACTIVATE | SWP_SHOWWINDOW;
        unsafe {
            if style & WS_EX_LAYERED != 0 {
                SetLayeredWindowAttributes(window, 0, 0, LWA_ALPHA);
            }
            SetWindowPos(window, HWND_TOP, 100, 100, 300, 300, flags);
        }
        window
    }

    fn assert_click_lands_on_front(front_style: WINDOW_EX_STYLE, is_front_expected: bool) {
        let back = show(0);
        let front = show(front_style);
        let found = topmost(INSIDE, 0).map(Window::raw);
        unsafe {
            DestroyWindow(front);
            DestroyWindow(back);
        }
        assert_eq!(found, Some(if is_front_expected { front } else { back }));
    }

    #[test]
    fn click_lands_on_the_front_window() {
        on_hidden_desktop("SwatterFrontTest", || assert_click_lands_on_front(0, true));
    }

    #[test]
    fn click_passes_through_an_invisible_overlay() {
        on_hidden_desktop("SwatterOverlayTest", || {
            assert_click_lands_on_front(WS_EX_LAYERED, false);
            assert_click_lands_on_front(WS_EX_LAYERED | WS_EX_TRANSPARENT, false);
        });
    }

    #[test]
    fn click_does_not_pass_through_a_window_drawn_last() {
        on_hidden_desktop("SwatterTransparentTest", || {
            assert_click_lands_on_front(WS_EX_TRANSPARENT, true);
        });
    }
}
