use std::path::{Path, PathBuf};
use std::{env, io};

use windows_sys::Wdk::System::Threading::{
    NtQueryInformationProcess, ProcessCommandLineInformation,
};
use windows_sys::Win32::Foundation::{UNICODE_STRING, WAIT_OBJECT_0};
use windows_sys::Win32::System::Threading::{
    IsProcessCritical, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_SYNCHRONIZE, PROCESS_TERMINATE, QueryFullProcessImageNameW, TerminateProcess,
    WaitForSingleObject,
};

use crate::launch::Launch;
use crate::win::{self, Handle};

const SYSTEM_PROCESSES: [&str; 24] = [
    "system",
    "registry",
    "smss.exe",
    "csrss.exe",
    "wininit.exe",
    "winlogon.exe",
    "logonui.exe",
    "services.exe",
    "lsass.exe",
    "svchost.exe",
    "dwm.exe",
    "fontdrvhost.exe",
    "sihost.exe",
    "explorer.exe",
    "applicationframehost.exe",
    "lockapp.exe",
    "searchapp.exe",
    "searchhost.exe",
    "searchui.exe",
    "shellexperiencehost.exe",
    "shellhost.exe",
    "startmenuexperiencehost.exe",
    "textinputhost.exe",
    "swatter.exe",
];
const LAST_SYSTEM_ID: u32 = 4;
const LONGEST_PATH: usize = 32_768;
const EXIT_TIMEOUT_MS: u32 = 2_000;
const EXIT_CODE: u32 = 1;

#[derive(Debug)]
pub enum Outcome {
    Closed {
        name: String,
        launch: Launch,
        is_finished: bool,
    },
    Protected(String),
    Failed {
        name: String,
        error: io::Error,
    },
}

fn is_protected(name: &str) -> bool {
    SYSTEM_PROCESSES
        .iter()
        .any(|known| known.eq_ignore_ascii_case(name))
        || own_name().is_some_and(|own| own.eq_ignore_ascii_case(name))
}

fn own_name() -> Option<String> {
    file_name(&env::current_exe().ok()?)
}

pub fn name(id: u32) -> Option<String> {
    let process = open(id, PROCESS_QUERY_LIMITED_INFORMATION).ok()?;
    file_name(&image_path(&process).ok()?)
}

pub fn close(id: u32) -> Outcome {
    let access = PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE | PROCESS_SYNCHRONIZE;
    let name = name(id).unwrap_or_else(|| id.to_string());
    if id <= LAST_SYSTEM_ID || id == std::process::id() || is_protected(&name) {
        return Outcome::Protected(name);
    }
    let process = match open(id, access) {
        Ok(process) => process,
        Err(error) => return Outcome::Failed { name, error },
    };
    if is_critical(&process) {
        return Outcome::Protected(name);
    }
    let closed = describe(&process).and_then(|launch| Ok((launch, terminate(&process)?)));
    match closed {
        Ok((launch, is_finished)) => Outcome::Closed {
            name,
            launch,
            is_finished,
        },
        Err(error) => Outcome::Failed { name, error },
    }
}

fn open(id: u32, access: u32) -> io::Result<Handle> {
    Handle::new(unsafe { OpenProcess(access, 0, id) })
}

fn terminate(process: &Handle) -> io::Result<bool> {
    win::check(unsafe { TerminateProcess(process.raw(), EXIT_CODE) })?;
    Ok(unsafe { WaitForSingleObject(process.raw(), EXIT_TIMEOUT_MS) } == WAIT_OBJECT_0)
}

fn is_critical(process: &Handle) -> bool {
    let mut is_critical = 0;
    let succeeded = unsafe { IsProcessCritical(process.raw(), &raw mut is_critical) };
    succeeded == 0 || is_critical != 0
}

fn describe(process: &Handle) -> io::Result<Launch> {
    Ok(Launch {
        program: image_path(process)?,
        command_line: command_line(process),
        is_elevated: win::is_elevated(process),
    })
}

fn image_path(process: &Handle) -> io::Result<PathBuf> {
    let mut buffer = vec![0_u16; LONGEST_PATH];
    let mut length = LONGEST_PATH as u32;
    win::check(unsafe {
        QueryFullProcessImageNameW(
            process.raw(),
            PROCESS_NAME_WIN32,
            buffer.as_mut_ptr(),
            &raw mut length,
        )
    })?;
    Ok(PathBuf::from(win::from_wide(&buffer)))
}

fn command_line(process: &Handle) -> Option<String> {
    let mut buffer = vec![0_u64; (LONGEST_PATH * 2 + size_of::<UNICODE_STRING>()).div_ceil(8)];
    let mut returned = 0;
    let status = unsafe {
        NtQueryInformationProcess(
            process.raw(),
            ProcessCommandLineInformation,
            buffer.as_mut_ptr().cast(),
            (buffer.len() * 8) as u32,
            &raw mut returned,
        )
    };
    if status < 0 {
        return None;
    }
    let text = unsafe { &*buffer.as_ptr().cast::<UNICODE_STRING>() };
    if text.Buffer.is_null() {
        return None;
    }
    let units = unsafe { std::slice::from_raw_parts(text.Buffer, usize::from(text.Length) / 2) };
    Some(String::from_utf16_lossy(units))
}

fn file_name(path: &Path) -> Option<String> {
    Some(path.file_name()?.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protects_itself_under_any_file_name_and_the_windows_shell() {
        let program = env::current_exe().unwrap();
        for name in [
            &*file_name(&program).unwrap(),
            "StartMenuExperienceHost.exe",
            "SearchHost.exe",
        ] {
            assert!(is_protected(name), "{name}");
        }
    }

    #[test]
    fn protects_windows_and_itself() {
        for name in ["CSRSS.exe", "dwm.exe", "Explorer.EXE", "swatter.exe"] {
            assert!(is_protected(name), "{name}");
        }
        assert!(!is_protected("notepad.exe"));
        assert!(matches!(close(LAST_SYSTEM_ID), Outcome::Protected(_)));
    }
}
