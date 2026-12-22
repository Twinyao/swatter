use std::cell::Cell;
use std::io;
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{CreateBitmap, DeleteObject};
use windows_sys::Win32::UI::HiDpi::GetDpiForSystem;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, DefWindowProcW, DestroyCursor, DestroyWindow, GetSystemMetrics, HCURSOR,
    HWND_TOPMOST, ICONINFO, LWA_ALPHA, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
    SM_YVIRTUALSCREEN, SWP_NOACTIVATE, SWP_SHOWWINDOW, SetCursor, SetLayeredWindowAttributes,
    SetWindowPos, WM_DISPLAYCHANGE, WM_LBUTTONUP, WM_RBUTTONUP, WM_SETCURSOR, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
};

use crate::events::{self, Event};
use crate::win::create_window;
use crate::{cursor, tray};

const ALMOST_INVISIBLE: u8 = 1;
const DEFAULT_DPI: i32 = 96;

thread_local! {
    static CURSOR: Cell<HCURSOR> = const { Cell::new(null_mut()) };
}

pub struct Target {
    overlay: HWND,
}

impl Target {
    pub fn open() -> io::Result<Self> {
        let style = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        let overlay = create_window("SwatterOverlay", Some(overlay_procedure), style)?;
        let target = Self { overlay };
        CURSOR.set(swatter_cursor()?);
        let screen = [
            SM_XVIRTUALSCREEN,
            SM_YVIRTUALSCREEN,
            SM_CXVIRTUALSCREEN,
            SM_CYVIRTUALSCREEN,
        ];
        let [x, y, width, height] = screen.map(|metric| unsafe { GetSystemMetrics(metric) });
        let flags = SWP_NOACTIVATE | SWP_SHOWWINDOW;
        unsafe {
            SetLayeredWindowAttributes(overlay, 0, ALMOST_INVISIBLE, LWA_ALPHA);
            SetWindowPos(overlay, HWND_TOPMOST, x, y, width, height, flags);
        }
        Ok(target)
    }
}

impl Drop for Target {
    fn drop(&mut self) {
        unsafe { DestroyWindow(self.overlay) };
        let cursor = CURSOR.replace(null_mut());
        if !cursor.is_null() {
            unsafe { DestroyCursor(cursor) };
        }
    }
}

fn swatter_cursor() -> io::Result<HCURSOR> {
    let size = cursor::SIZE * unsafe { GetDpiForSystem() } as i32 / DEFAULT_DPI;
    let mut pixels = cursor::render(size as u32);
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let hotspot = size * cursor::HOTSPOT / cursor::SIZE;
    let mask = vec![0_u8; pixels.len()];
    let cursor = unsafe {
        let color_bitmap = CreateBitmap(size, size, 1, 32, pixels.as_ptr().cast());
        let mask_bitmap = CreateBitmap(size, size, 1, 1, mask.as_ptr().cast());
        let description = ICONINFO {
            fIcon: 0,
            xHotspot: hotspot as u32,
            yHotspot: hotspot as u32,
            hbmMask: mask_bitmap,
            hbmColor: color_bitmap,
        };
        let cursor = CreateIconIndirect(&raw const description);
        DeleteObject(color_bitmap);
        DeleteObject(mask_bitmap);
        cursor
    };
    if cursor.is_null() {
        return Err(io::Error::last_os_error());
    }
    Ok(cursor)
}

unsafe extern "system" fn overlay_procedure(
    window: HWND,
    message: u32,
    first: WPARAM,
    second: LPARAM,
) -> LRESULT {
    let event = match message {
        WM_LBUTTONUP => Event::TargetChosen(on_screen(second)),
        WM_RBUTTONUP | WM_DISPLAYCHANGE => Event::TargetCancelled,
        WM_SETCURSOR => {
            unsafe { SetCursor(CURSOR.get()) };
            return 1;
        }
        _ => return unsafe { DefWindowProcW(window, message, first, second) },
    };
    events::push(event);
    0
}

fn on_screen(position: LPARAM) -> POINT {
    let point = tray::point(position);
    POINT {
        x: point.x + unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) },
        y: point.y + unsafe { GetSystemMetrics(SM_YVIRTUALSCREEN) },
    }
}

#[cfg(test)]
mod tests {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetCursor, IsWindow, SendMessageW};

    use super::*;
    use crate::win::on_hidden_desktop;

    #[test]
    fn open_swatter_keeps_its_overlay_and_cursor_until_dropped() {
        on_hidden_desktop("SwatterTargetTest", || {
            let target = Target::open().unwrap();
            let overlay = target.overlay;
            assert_ne!(unsafe { IsWindow(overlay) }, 0);
            unsafe { SendMessageW(overlay, WM_SETCURSOR, 0, 0) };
            let cursor = CURSOR.get();
            assert!(!cursor.is_null());
            assert_eq!(unsafe { GetCursor() }, cursor);
            drop(target);
            assert_eq!(unsafe { IsWindow(overlay) }, 0);
            assert!(CURSOR.get().is_null());
        });
    }
}
