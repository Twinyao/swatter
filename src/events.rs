use std::cell::RefCell;
use std::collections::VecDeque;

use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_NULL};

#[derive(Clone, Copy)]
pub enum Event {
    CloseRequested,
    TargetRequested,
    TargetChosen(POINT),
    TargetCancelled,
    MenuRequested(POINT),
    SettingsRequested,
    NotificationClicked,
    TaskbarCreated,
    SettingsChanged,
    HotkeysPaused,
    TimerElapsed(usize),
    QuitRequested,
    StartAgainChosen,
    ExitChosen,
}

thread_local! {
    static QUEUE: RefCell<VecDeque<Event>> = const { RefCell::new(VecDeque::new()) };
}

pub fn push(event: Event) {
    if matches!(event, Event::MenuRequested(_)) {
        forget(|event| matches!(event, Event::MenuRequested(_)));
    }
    QUEUE.with_borrow_mut(|queue| queue.push_back(event));
    unsafe { PostThreadMessageW(GetCurrentThreadId(), WM_NULL, 0, 0) };
}

pub fn forget(is_outdated: fn(&Event) -> bool) {
    QUEUE.with_borrow_mut(|queue| queue.retain(|event| !is_outdated(event)));
}

pub fn pop() -> Option<Event> {
    QUEUE.with_borrow_mut(VecDeque::pop_front)
}

#[cfg(test)]
mod tests {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MSG, PM_REMOVE, PeekMessageW};

    use super::*;

    #[test]
    fn repeated_clicks_ask_for_one_menu_and_wake_the_loop() {
        for x in 0..5 {
            push(Event::MenuRequested(POINT { x, y: 0 }));
        }
        push(Event::QuitRequested);
        let mut message = MSG::default();
        let is_awake =
            unsafe { PeekMessageW(&raw mut message, std::ptr::null_mut(), 0, 0, PM_REMOVE) };
        assert_ne!(is_awake, 0);
        assert!(matches!(pop(), Some(Event::MenuRequested(point)) if point.x == 4));
        assert!(matches!(pop(), Some(Event::QuitRequested)));
        assert!(pop().is_none());
    }
}
