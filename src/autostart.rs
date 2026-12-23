use std::ptr::null_mut;
use std::{env, io};

use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR};
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, REG_SZ, RRF_RT_ANY, RRF_ZEROONFAILURE, RegDeleteKeyValueW,
    RegGetValueW, RegSetKeyValueW,
};
use windows_sys::core::{PCWSTR, w};

use crate::agent::BACKGROUND_ARGUMENT;
use crate::win::wide;

pub const ENABLE_ARGUMENT: &str = "--enable-autostart";
pub const DISABLE_ARGUMENT: &str = "--disable-autostart";
const STARTUP_COMMANDS: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const STARTUP_SWITCHES: PCWSTR =
    w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run");
const ENTRY: PCWSTR = w!("Swatter");
const SWITCH_LENGTH: usize = 6;
const SWITCHED_OFF: u16 = 1;

pub fn is_enabled() -> bool {
    command().is_ok_and(|command| is_on(HKEY_CURRENT_USER, &command))
}

pub fn enable() -> io::Result<()> {
    turn_on(HKEY_CURRENT_USER, &command()?)
}

pub fn disable() -> io::Result<()> {
    turn_off(HKEY_CURRENT_USER)
}

fn command() -> io::Result<String> {
    let program = env::current_exe()?;
    Ok(format!("\"{}\" {BACKGROUND_ARGUMENT}", program.display()))
}

fn is_on(user: HKEY, command: &str) -> bool {
    let found = read(user, STARTUP_COMMANDS, wide(command).len());
    let switch = read(user, STARTUP_SWITCHES, SWITCH_LENGTH);
    let is_this_copy = String::from_utf16_lossy(&found)
        .trim_end_matches('\0')
        .eq_ignore_ascii_case(command);
    is_this_copy && switch[0] & SWITCHED_OFF == 0
}

fn turn_on(user: HKEY, command: &str) -> io::Result<()> {
    let text = wide(command);
    let size = size_of_val(&text[..]) as u32;
    check(unsafe {
        RegSetKeyValueW(
            user,
            STARTUP_COMMANDS,
            ENTRY,
            REG_SZ,
            text.as_ptr().cast(),
            size,
        )
    })?;
    delete(user, STARTUP_SWITCHES)
}

fn turn_off(user: HKEY) -> io::Result<()> {
    delete(user, STARTUP_COMMANDS)?;
    delete(user, STARTUP_SWITCHES)
}

fn read(user: HKEY, key: PCWSTR, length: usize) -> Vec<u16> {
    let mut value = vec![0; length];
    let mut size = size_of_val(&value[..]) as u32;
    unsafe {
        RegGetValueW(
            user,
            key,
            ENTRY,
            RRF_RT_ANY | RRF_ZEROONFAILURE,
            null_mut(),
            value.as_mut_ptr().cast(),
            &raw mut size,
        )
    };
    value
}

fn delete(user: HKEY, key: PCWSTR) -> io::Result<()> {
    let code = unsafe { RegDeleteKeyValueW(user, key, ENTRY) };
    if code == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    check(code)
}

fn check(code: WIN32_ERROR) -> io::Result<()> {
    if code != ERROR_SUCCESS {
        return Err(io::Error::from_raw_os_error(code as i32));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use windows_sys::Win32::System::Registry::{
        REG_BINARY, RegCloseKey, RegCreateKeyW, RegDeleteTreeW,
    };

    use super::*;

    const COMMAND: &str = r#""C:\Мои программы\swatter.exe" --background"#;
    const OFF_IN_TASK_MANAGER: [u8; 12] = [3, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8];

    struct TestUser {
        folder: Vec<u16>,
        key: HKEY,
    }

    impl TestUser {
        fn new(name: &str) -> Self {
            let folder = wide(format!(r"Software\{name}-{}", std::process::id()));
            let mut key = null_mut();
            let code = unsafe { RegCreateKeyW(HKEY_CURRENT_USER, folder.as_ptr(), &raw mut key) };
            check(code).unwrap();
            Self { folder, key }
        }
    }

    impl Drop for TestUser {
        fn drop(&mut self) {
            unsafe {
                RegCloseKey(self.key);
                RegDeleteTreeW(HKEY_CURRENT_USER, self.folder.as_ptr());
            }
        }
    }

    #[test]
    fn autostart_is_on_only_for_the_copy_that_windows_starts() {
        let user = TestUser::new("SwatterAutostartTest");
        assert!(!is_on(user.key, COMMAND));
        turn_off(user.key).unwrap();

        turn_on(user.key, COMMAND).unwrap();
        assert!(is_on(user.key, COMMAND));
        assert!(is_on(user.key, &COMMAND.replace("C:", "c:")));
        assert!(!is_on(user.key, &COMMAND.replace("C:", "D:")));
        assert!(!is_on(user.key, &COMMAND.replace("C:", r"C:\Swatter")));
        assert!(!is_on(user.key, &COMMAND.replace("Мои ", "")));

        turn_off(user.key).unwrap();
        assert!(!is_on(user.key, COMMAND));
    }

    #[test]
    fn autostart_follows_the_switch_in_task_manager() {
        let user = TestUser::new("SwatterSwitchTest");
        turn_on(user.key, COMMAND).unwrap();
        let size = OFF_IN_TASK_MANAGER.len() as u32;
        let switch = OFF_IN_TASK_MANAGER.as_ptr().cast();
        let code =
            unsafe { RegSetKeyValueW(user.key, STARTUP_SWITCHES, ENTRY, REG_BINARY, switch, size) };
        check(code).unwrap();
        assert!(!is_on(user.key, COMMAND));

        turn_on(user.key, COMMAND).unwrap();
        assert!(is_on(user.key, COMMAND));
    }
}
