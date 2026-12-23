use std::path::{Path, PathBuf};
use std::{env, fs, io};

use serde::{Deserialize, Serialize};
use windows_sys::Win32::UI::Shell::FOLDERID_RoamingAppData;

use crate::hotkey::Hotkey;
use crate::win;

const UNINSTALLER: &str = "unins000.exe";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Theme {
    System,
    Dark,
    Light,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    System,
    Russian,
    English,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum OnClose {
    Ask,
    Hide,
    Exit,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub close_hotkey: Hotkey,
    pub target_hotkey: Hotkey,
    pub on_close: OnClose,
    pub theme: Theme,
    pub language: Language,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            close_hotkey: Hotkey::CLOSE,
            target_hotkey: Hotkey::TARGET,
            on_close: OnClose::Ask,
            theme: Theme::System,
            language: Language::System,
        }
    }
}

impl Settings {
    pub fn file() -> PathBuf {
        file_for(&env::current_exe().unwrap_or_default())
    }

    pub fn load(file: &Path) -> Self {
        fs::read(file)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, file: &Path) -> io::Result<()> {
        if let Some(folder) = file.parent() {
            fs::create_dir_all(folder)?;
        }
        let draft = file.with_extension("tmp");
        fs::write(&draft, serde_json::to_vec_pretty(self)?)?;
        fs::rename(draft, file)
    }
}

fn file_for(program: &Path) -> PathBuf {
    let is_installed = program.with_file_name(UNINSTALLER).exists();
    if !is_installed {
        return program.with_file_name("swatter-settings.json");
    }
    win::known_folder(&FOLDERID_RoamingAppData)
        .unwrap_or_default()
        .join("Swatter")
        .join("settings.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn survives_missing_damaged_and_partial_files() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("deep/settings.json");
        assert_eq!(Settings::load(&file), Settings::default());

        let changed = Settings {
            on_close: OnClose::Exit,
            theme: Theme::Light,
            ..Settings::default()
        };
        changed.save(&file).unwrap();
        assert_eq!(Settings::load(&file), changed);

        fs::write(&file, "{").unwrap();
        assert_eq!(Settings::load(&file), Settings::default());

        fs::write(&file, r#"{"close_hotkey":"Ctrl+Shift+K"}"#).unwrap();
        let partial = Settings::load(&file);
        assert_eq!(partial.close_hotkey.to_string(), "Ctrl+Shift+K");
        assert_eq!(partial.target_hotkey, Hotkey::TARGET);
    }

    #[test]
    fn stay_next_to_the_program_unless_it_is_installed() {
        let folder = tempfile::tempdir().unwrap();
        let program = folder.path().join("swatter.exe");
        let portable = folder.path().join("swatter-settings.json");
        assert_eq!(file_for(&program), portable);

        fs::write(folder.path().join(UNINSTALLER), "").unwrap();
        let installed = file_for(&program);
        assert!(installed.is_absolute() && installed.ends_with("Swatter/settings.json"));
        assert!(!installed.starts_with(folder.path()));
    }
}
