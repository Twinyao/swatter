use std::path::PathBuf;
use std::process::{Child, Command};
use std::ptr::{null, null_mut};
use std::{env, io};

use windows_sys::Win32::Security::{
    DuplicateTokenEx, SecurityImpersonation, TOKEN_ADJUST_DEFAULT, TOKEN_ADJUST_SESSIONID,
    TOKEN_ASSIGN_PRIMARY, TOKEN_DUPLICATE, TOKEN_QUERY, TokenPrimary,
};
use windows_sys::Win32::System::Threading::{
    CreateProcessW, CreateProcessWithTokenW, OpenProcess, PROCESS_INFORMATION,
    PROCESS_QUERY_LIMITED_INFORMATION, STARTUPINFOW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetShellWindow, GetWindowThreadProcessId};

use crate::win::{self, Handle, wide};

#[derive(Debug)]
pub struct Launch {
    pub program: PathBuf,
    pub command_line: Option<String>,
    pub is_elevated: bool,
}

impl Launch {
    pub fn start(&self) -> io::Result<()> {
        let program = wide(&self.program);
        let folder = self.program.parent().map(wide);
        let folder = folder.as_ref().map_or(null(), Vec::as_ptr);
        let mut command_line = wide(self.arguments());
        let startup = STARTUPINFOW {
            cb: size_of::<STARTUPINFOW>() as u32,
            ..Default::default()
        };
        let mut started = PROCESS_INFORMATION::default();
        let must_drop_rights = !self.is_elevated && win::is_elevated(&win::current_process());
        let succeeded = if must_drop_rights {
            let token = shell_token()?;
            unsafe {
                CreateProcessWithTokenW(
                    token.raw(),
                    0,
                    program.as_ptr(),
                    command_line.as_mut_ptr(),
                    0,
                    null(),
                    folder,
                    &raw const startup,
                    &raw mut started,
                )
            }
        } else {
            unsafe {
                CreateProcessW(
                    program.as_ptr(),
                    command_line.as_mut_ptr(),
                    null(),
                    null(),
                    0,
                    0,
                    null(),
                    folder,
                    &raw const startup,
                    &raw mut started,
                )
            }
        };
        win::check(succeeded)?;
        drop(Handle::new(started.hThread));
        drop(Handle::new(started.hProcess));
        Ok(())
    }

    fn arguments(&self) -> String {
        self.command_line
            .clone()
            .filter(|line| !line.trim().is_empty())
            .unwrap_or_else(|| format!("\"{}\"", self.program.display()))
    }
}

pub fn start_self(argument: &str) -> io::Result<Child> {
    Command::new(env::current_exe()?).arg(argument).spawn()
}

pub fn session_user_id() -> io::Result<String> {
    win::token_user_id(&shell_token()?)
}

fn shell_token() -> io::Result<Handle> {
    let mut id = 0;
    unsafe { GetWindowThreadProcessId(GetShellWindow(), &raw mut id) };
    let shell = Handle::new(unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, id) })?;
    let token = win::process_token(&shell, TOKEN_DUPLICATE)?;
    let mut copy = null_mut();
    win::check(unsafe {
        DuplicateTokenEx(
            token.raw(),
            TOKEN_QUERY
                | TOKEN_ASSIGN_PRIMARY
                | TOKEN_DUPLICATE
                | TOKEN_ADJUST_DEFAULT
                | TOKEN_ADJUST_SESSIONID,
            null(),
            SecurityImpersonation,
            TokenPrimary,
            &raw mut copy,
        )
    })?;
    Handle::new(copy)
}
