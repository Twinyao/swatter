use std::ffi::{OsStr, c_void};
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::{io, mem};

use windows_core::PWSTR;
use windows_sys::Win32::Foundation::{
    CloseHandle, HANDLE, HINSTANCE, HWND, LPARAM, LocalFree, POINT,
};
use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows_sys::Win32::Security::{
    GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TOKEN_USER, TokenElevation, TokenUser,
};
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetExitCodeProcess, INFINITE, OpenProcessToken, WaitForSingleObject,
};
use windows_sys::Win32::UI::Shell::{
    KF_FLAG_DEFAULT, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW,
    SHGetKnownFolderPath, ShellExecuteExW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, RegisterClassExW, SW_SHOWNORMAL, WINDOW_EX_STYLE, WNDCLASSEXW, WNDPROC,
    WS_POPUP,
};
use windows_sys::core::{GUID, w};

const TOKEN_USER_WORDS: usize = 32;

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

pub fn process_token(process: &Handle, access: u32) -> io::Result<Handle> {
    let mut token = null_mut();
    check(unsafe { OpenProcessToken(process.raw(), access, &raw mut token) })?;
    Handle::new(token)
}

pub fn is_elevated(process: &Handle) -> bool {
    let Ok(token) = process_token(process, TOKEN_QUERY) else {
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

pub fn current_process() -> Handle {
    Handle(unsafe { GetCurrentProcess() })
}

pub fn user_id() -> io::Result<String> {
    token_user_id(&process_token(&current_process(), TOKEN_QUERY)?)
}

pub fn token_user_id(token: &Handle) -> io::Result<String> {
    let mut buffer = [0_u64; TOKEN_USER_WORDS];
    let mut returned = 0;
    check(unsafe {
        GetTokenInformation(
            token.raw(),
            TokenUser,
            buffer.as_mut_ptr().cast(),
            mem::size_of_val(&buffer) as u32,
            &raw mut returned,
        )
    })?;
    let user = unsafe { &*buffer.as_ptr().cast::<TOKEN_USER>() };
    let mut text = null_mut();
    check(unsafe { ConvertSidToStringSidW(user.User.Sid, &raw mut text) })?;
    let id = unsafe { PWSTR(text).display().to_string() };
    unsafe { LocalFree(text.cast()) };
    Ok(id)
}

pub fn run_elevated(program: &Path, arguments: &str) -> io::Result<bool> {
    let file = wide(program);
    let parameters = wide(arguments);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        lpVerb: w!("runas"),
        lpFile: file.as_ptr(),
        lpParameters: parameters.as_ptr(),
        nShow: SW_SHOWNORMAL,
        ..Default::default()
    };
    check(unsafe { ShellExecuteExW(&raw mut info) })?;
    let process = Handle::new(info.hProcess)?;
    let mut code = 1;
    unsafe { WaitForSingleObject(process.raw(), INFINITE) };
    check(unsafe { GetExitCodeProcess(process.raw(), &raw mut code) })?;
    Ok(code == 0)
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
