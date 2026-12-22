use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr::null_mut;
use std::{env, fs, io};

use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;
use windows_sys::Win32::UI::Shell::{
    FOLDERID_ProgramFiles, FOLDERID_System, KF_FLAG_DEFAULT, SHGetKnownFolderPath,
};
use windows_sys::core::GUID;

use crate::agent::{self, BACKGROUND_ARGUMENT};
use crate::{launch, win};

pub const ENABLE_ARGUMENT: &str = "--enable-autostart";
pub const DISABLE_ARGUMENT: &str = "--disable-autostart";
const TASK_NAME: &str = "Swatter";
const PROGRAM_FILE: &str = "swatter.exe";
const TASK_FILE: &str = "autostart.xml";
const UNINSTALLER_FILE: &str = "unins000.exe";

pub fn is_enabled() -> bool {
    folder().is_ok_and(|folder| folder.join(TASK_FILE).is_file())
}

pub fn request(is_enabled: bool) -> io::Result<bool> {
    let program = env::current_exe()?;
    let arguments = if is_enabled {
        format!("{ENABLE_ARGUMENT} {}", win::user_id()?)
    } else {
        DISABLE_ARGUMENT.to_owned()
    };
    win::run_elevated(&program, &arguments)
}

pub fn enable_for_session() -> io::Result<()> {
    enable(&launch::session_user_id()?)
}

pub fn enable(user: &str) -> io::Result<()> {
    if !is_user_id(user) {
        return Err(io::Error::from(io::ErrorKind::InvalidInput));
    }
    let folder = folder()?;
    let installed = folder.join(PROGRAM_FILE);
    let current = env::current_exe()?;
    if !agent::stop_running() {
        return Err(io::Error::from(io::ErrorKind::TimedOut));
    }
    fs::create_dir_all(&folder)?;
    if !is_same_file(&current, &installed) {
        fs::copy(&current, &installed)?;
    }
    let task = folder.join(TASK_FILE);
    let created = fs::write(&task, utf16(&definition(user, &installed)))
        .and_then(|()| schedule(&["/create", "/f", "/tn", TASK_NAME, "/xml"], Some(&task)));
    if created.is_err() {
        let _ = fs::remove_file(&task);
        return created;
    }
    schedule(&["/run", "/tn", TASK_NAME], None)
}

pub fn disable() -> io::Result<()> {
    delete_task(TASK_NAME)?;
    remove_copy(&folder()?)
}

fn remove_copy(folder: &Path) -> io::Result<()> {
    let task = folder.join(TASK_FILE);
    if task.exists() {
        fs::remove_file(task)?;
    }
    let is_installed = folder.join(UNINSTALLER_FILE).exists();
    if !is_installed && fs::remove_file(folder.join(PROGRAM_FILE)).is_ok() {
        fs::remove_dir(folder)?;
    }
    Ok(())
}

fn is_user_id(text: &str) -> bool {
    text.starts_with("S-1-")
        && text
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || letter == '-')
}

fn delete_task(name: &str) -> io::Result<()> {
    if schedule(&["/query", "/tn", name], None).is_err() {
        return Ok(());
    }
    schedule(&["/delete", "/f", "/tn", name], None)
}

fn folder() -> io::Result<PathBuf> {
    Ok(known_folder(&FOLDERID_ProgramFiles)?.join("Swatter"))
}

fn known_folder(id: &GUID) -> io::Result<PathBuf> {
    let mut path = null_mut();
    let status =
        unsafe { SHGetKnownFolderPath(id, KF_FLAG_DEFAULT as u32, null_mut(), &raw mut path) };
    if status < 0 {
        return Err(io::Error::from_raw_os_error(status));
    }
    let length = (0..).take_while(|index| unsafe { *path.add(*index) } != 0);
    let units = unsafe { std::slice::from_raw_parts(path, length.count()) };
    let folder = PathBuf::from(String::from_utf16_lossy(units));
    unsafe { CoTaskMemFree(path.cast()) };
    Ok(folder)
}

fn schedule(arguments: &[&str], file: Option<&Path>) -> io::Result<()> {
    let program = known_folder(&FOLDERID_System)?.join("schtasks.exe");
    let output = Command::new(program)
        .args(arguments)
        .args(file)
        .creation_flags(CREATE_NO_WINDOW)
        .output()?;
    if output.status.success() {
        return Ok(());
    }
    let message = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    Err(io::Error::other(message))
}

fn is_same_file(first: &Path, second: &Path) -> bool {
    match (first.canonicalize(), second.canonicalize()) {
        (Ok(first), Ok(second)) => first == second,
        _ => false,
    }
}

fn definition(user: &str, program: &Path) -> String {
    let program = program
        .display()
        .to_string()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <Triggers>
    <LogonTrigger>
      <Enabled>true</Enabled>
      <UserId>{user}</UserId>
    </LogonTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <UserId>{user}</UserId>
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>HighestAvailable</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>4</Priority>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>{program}</Command>
      <Arguments>{BACKGROUND_ARGUMENT}</Arguments>
    </Exec>
  </Actions>
</Task>
"#
    )
}

fn utf16(text: &str) -> Vec<u8> {
    text.encode_utf16()
        .fold(vec![0xFF, 0xFE], |mut bytes, unit| {
            bytes.extend(unit.to_le_bytes());
            bytes
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_starts_the_installed_copy_with_full_rights() {
        let task = definition("S-1-5-21-1", Path::new(r"C:\A & B\swatter.exe"));
        assert!(task.contains(r"<Command>C:\A &amp; B\swatter.exe</Command>"));
        assert!(task.contains("<RunLevel>HighestAvailable</RunLevel>"));
        assert_eq!(task.matches("<UserId>S-1-5-21-1</UserId>").count(), 2);
    }

    #[test]
    fn tells_a_user_id_from_other_text() {
        assert!(is_user_id("S-1-5-21-1004336348-1177238915-1001"));
        for text in ["", "Admin", "S-1-5<x>", "S-1-5 /tn"] {
            assert!(!is_user_id(text), "{text}");
        }
    }

    #[test]
    fn turning_off_removes_the_copy_but_not_an_installed_program() {
        let parent = tempfile::tempdir().unwrap();
        let folder = parent.path().join("Swatter");
        let create = |names: &[&str]| {
            fs::create_dir_all(&folder).unwrap();
            for name in names {
                fs::write(folder.join(name), "").unwrap();
            }
        };

        create(&[TASK_FILE, PROGRAM_FILE]);
        remove_copy(&folder).unwrap();
        assert!(!folder.exists());
        remove_copy(&folder).unwrap();

        create(&[PROGRAM_FILE]);
        remove_copy(&folder).unwrap();
        assert!(!folder.exists());

        create(&[TASK_FILE, PROGRAM_FILE, UNINSTALLER_FILE]);
        remove_copy(&folder).unwrap();
        assert!(!folder.join(TASK_FILE).exists());
        assert!(folder.join(PROGRAM_FILE).exists());
    }

    #[test]
    fn session_belongs_to_the_current_user() {
        assert_eq!(launch::session_user_id().unwrap(), win::user_id().unwrap());
    }

    #[test]
    fn missing_task_does_not_stop_turning_autostart_off() {
        let name = format!("SwatterTest-{}", std::process::id());
        assert!(delete_task(&name).is_ok());
    }
}
