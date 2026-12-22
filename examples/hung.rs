use std::ptr::{null, null_mut};
use std::thread;
use std::time::Duration;

use swatter::win::wide;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DispatchMessageW, MSG, PM_REMOVE, PeekMessageW, WS_OVERLAPPEDWINDOW,
    WS_VISIBLE,
};

const TIME_TO_HANG: Duration = Duration::from_secs(120);

fn main() {
    let mut message = MSG::default();
    unsafe {
        CreateWindowExW(
            0,
            wide("Static").as_ptr(),
            wide("This window does not respond").as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            200,
            200,
            480,
            280,
            null_mut(),
            null_mut(),
            null_mut(),
            null(),
        );
        while PeekMessageW(&raw mut message, null_mut(), 0, 0, PM_REMOVE) != 0 {
            DispatchMessageW(&raw const message);
        }
    }
    thread::sleep(TIME_TO_HANG);
}
