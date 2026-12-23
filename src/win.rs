use std::ffi::{OsStr, c_void};
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::ptr::{null, null_mut};

use windows_core::PWSTR;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, HINSTANCE, HWND, LPARAM, POINT};
use windows_sys::Win32::Security::{
    GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation,
};
use windows_sys::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::OpenProcessToken;
use windows_sys::Win32::UI::Shell::{KF_FLAG_DEFAULT, SHGetKnownFolderPath};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, RegisterClassExW, WINDOW_EX_STYLE, WNDCLASSEXW, WNDPROC, WS_POPUP,
};
use windows_sys::core::GUID;

pub struct Handle(HANDLE);

impl Handle {
    pub fn new(handle: HANDLE) -> io::Result<Self> {
        check_handle(handle).map(Self)
    }

    pub const fn raw(&self) -> HANDLE {
        self.0
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

pub fn wide(text: impl AsRef<OsStr>) -> Vec<u16> {
    text.as_ref().encode_wide().chain([0]).collect()
}

pub fn check(result: i32) -> io::Result<()> {
    if result == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

pub fn check_handle(handle: *mut c_void) -> io::Result<*mut c_void> {
    if handle.is_null() {
        return Err(io::Error::last_os_error());
    }
    Ok(handle)
}

pub fn point(packed: LPARAM) -> POINT {
    POINT {
        x: i32::from(packed as i16),
        y: i32::from((packed >> 16) as i16),
    }
}

pub fn known_folder(id: &GUID) -> io::Result<PathBuf> {
    let mut path = null_mut();
    let status =
        unsafe { SHGetKnownFolderPath(id, KF_FLAG_DEFAULT as u32, null_mut(), &raw mut path) };
    if status < 0 {
        return Err(io::Error::from_raw_os_error(status));
    }
    let folder = unsafe { PWSTR(path).display().to_string() };
    unsafe { CoTaskMemFree(path.cast()) };
    Ok(folder.into())
}

pub fn start_com() {
    unsafe { CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32) };
}

pub fn instance() -> HINSTANCE {
    unsafe { GetModuleHandleW(null()) }
}

pub fn create_window(class: &str, procedure: WNDPROC, style: WINDOW_EX_STYLE) -> io::Result<HWND> {
    let name = wide(class);
    let description = WNDCLASSEXW {
        cbSize: size_of::<WNDCLASSEXW>() as u32,
        lpfnWndProc: procedure,
        hInstance: instance(),
        lpszClassName: name.as_ptr(),
        ..Default::default()
    };
    unsafe { RegisterClassExW(&raw const description) };
    check_handle(unsafe {
        CreateWindowExW(
            style,
            name.as_ptr(),
            name.as_ptr(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            instance(),
            null(),
        )
    })
}

pub fn is_elevated(process: &Handle) -> bool {
    let mut token = null_mut();
    unsafe { OpenProcessToken(process.raw(), TOKEN_QUERY, &raw mut token) };
    let Ok(token) = Handle::new(token) else {
        return false;
    };
    let mut elevation = TOKEN_ELEVATION::default();
    let mut returned = 0;
    let succeeded = unsafe {
        GetTokenInformation(
            token.raw(),
            TokenElevation,
            (&raw mut elevation).cast(),
            size_of::<TOKEN_ELEVATION>() as u32,
            &raw mut returned,
        )
    };
    succeeded != 0 && elevation.TokenIsElevated != 0
}

#[cfg(test)]
pub fn on_hidden_desktop(name: &str, check: fn()) {
    use windows_sys::Win32::Foundation::GENERIC_ALL;
    use windows_sys::Win32::System::StationsAndDesktops::{
        CloseDesktop, CreateDesktopW, SetThreadDesktop,
    };

    let name = wide(name);
    std::thread::spawn(move || {
        let desktop =
            unsafe { CreateDesktopW(name.as_ptr(), null(), null(), 0, GENERIC_ALL, null()) };
        assert_ne!(unsafe { SetThreadDesktop(desktop) }, 0);
        check();
        unsafe { CloseDesktop(desktop) };
    })
    .join()
    .unwrap();
}
