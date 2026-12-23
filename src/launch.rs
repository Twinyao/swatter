use std::path::PathBuf;
use std::process::{Child, Command};
use std::ptr::null;
use std::{env, io};

use windows_sys::Win32::System::Threading::{CreateProcessW, PROCESS_INFORMATION, STARTUPINFOW};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetActiveWindow;
use windows_sys::Win32::UI::Shell::{
    PathGetArgsW, SEE_MASK_FLAG_NO_UI, SHELLEXECUTEINFOW, ShellExecuteExW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows_sys::core::{PCWSTR, w};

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
        let mut command_line = wide(self.full_command_line());
        if self.is_elevated {
            return start_elevated(&program, &command_line, folder);
        }
        let startup = STARTUPINFOW {
            cb: size_of::<STARTUPINFOW>() as u32,
            ..Default::default()
        };
        let mut started = PROCESS_INFORMATION::default();
        win::check(unsafe {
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
        })?;
        drop(Handle::new(started.hThread));
        drop(Handle::new(started.hProcess));
        Ok(())
    }

    fn full_command_line(&self) -> String {
        self.command_line
            .clone()
            .filter(|line| !line.trim().is_empty())
            .unwrap_or_else(|| format!("\"{}\"", self.program.display()))
    }
}

pub fn start_self(argument: &str) -> io::Result<Child> {
    Command::new(env::current_exe()?).arg(argument).spawn()
}

fn start_elevated(program: &[u16], command_line: &[u16], folder: PCWSTR) -> io::Result<()> {
    win::start_com();
    let mut request = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_FLAG_NO_UI,
        hwnd: unsafe { GetActiveWindow() },
        lpVerb: w!("runas"),
        lpFile: program.as_ptr(),
        lpParameters: unsafe { PathGetArgsW(command_line.as_ptr()) },
        lpDirectory: folder,
        nShow: SW_SHOWNORMAL,
        ..Default::default()
    };
    win::check(unsafe { ShellExecuteExW(&raw mut request) })
}
