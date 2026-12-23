use std::fmt;

use serde::{Deserialize, Serialize};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN, VK_ADD, VK_BACK, VK_DELETE, VK_DIVIDE, VK_DOWN,
    VK_END, VK_F1, VK_F4, VK_F13, VK_F24, VK_HOME, VK_INSERT, VK_LEFT, VK_MULTIPLY, VK_NEXT,
    VK_OEM_3, VK_PAUSE, VK_PRIOR, VK_RETURN, VK_RIGHT, VK_SCROLL, VK_SPACE, VK_SUBTRACT, VK_TAB,
    VK_UP,
};

const MODIFIERS: [(&str, u32); 4] = [
    ("Ctrl", MOD_CONTROL),
    ("Alt", MOD_ALT),
    ("Shift", MOD_SHIFT),
    ("Win", MOD_WIN),
];
const NAMED_KEYS: [(&str, u16); 21] = [
    ("Backspace", VK_BACK),
    ("Tab", VK_TAB),
    ("Enter", VK_RETURN),
    ("Pause", VK_PAUSE),
    ("Space", VK_SPACE),
    ("PageUp", VK_PRIOR),
    ("PageDown", VK_NEXT),
    ("End", VK_END),
    ("Home", VK_HOME),
    ("Left", VK_LEFT),
    ("Up", VK_UP),
    ("Right", VK_RIGHT),
    ("Down", VK_DOWN),
    ("Insert", VK_INSERT),
    ("Delete", VK_DELETE),
    ("Num*", VK_MULTIPLY),
    ("Num+", VK_ADD),
    ("Num-", VK_SUBTRACT),
    ("Num/", VK_DIVIDE),
    ("ScrollLock", VK_SCROLL),
    ("`", VK_OEM_3),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Hotkey {
    pub modifiers: u32,
    pub key: u16,
}

impl Hotkey {
    pub const CLOSE: Self = Self {
        modifiers: MOD_CONTROL | MOD_ALT,
        key: VK_F4,
    };
    pub const TARGET: Self = Self {
        modifiers: MOD_WIN,
        key: VK_F4,
    };

    pub fn is_allowed(&self) -> bool {
        let is_window_close = self.modifiers & !MOD_SHIFT == MOD_ALT && self.key == VK_F4;
        let is_rare_key = matches!(self.key, VK_PAUSE | VK_SCROLL | VK_F13..=VK_F24);
        let is_win_function = self.modifiers == MOD_WIN && is_function_key(self.key);
        let is_combination = self.modifiers.count_ones() >= 2;
        !is_window_close && (is_rare_key || is_win_function || is_combination)
    }
}

impl fmt::Display for Hotkey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (name, modifier) in MODIFIERS {
            if self.modifiers & modifier != 0 {
                write!(formatter, "{name}+")?;
            }
        }
        formatter.write_str(&key_name(self.key).unwrap_or_default())
    }
}

impl From<Hotkey> for String {
    fn from(hotkey: Hotkey) -> Self {
        hotkey.to_string()
    }
}

impl TryFrom<String> for Hotkey {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let mut modifiers = 0;
        let mut rest = text.as_str();
        while let Some((name, tail)) = rest.split_once('+').filter(|(_, tail)| !tail.is_empty()) {
            let (_, modifier) = MODIFIERS
                .iter()
                .find(|(known, _)| *known == name)
                .ok_or("unknown modifier")?;
            modifiers |= modifier;
            rest = tail;
        }
        let key = known_keys()
            .find(|key| key_name(*key).as_deref() == Some(rest))
            .ok_or("unknown key")?;
        let hotkey = Self { modifiers, key };
        if hotkey.is_allowed() {
            Ok(hotkey)
        } else {
            Err("hotkey is not allowed")
        }
    }
}

pub fn known_keys() -> impl Iterator<Item = u16> {
    (0_u16..=0xFF).filter(|key| key_name(*key).is_some())
}

fn key_name(key: u16) -> Option<String> {
    if is_function_key(key) {
        return Some(format!("F{}", key - VK_F1 + 1));
    }
    let character = u8::try_from(key).ok().map(char::from)?;
    if character.is_ascii_uppercase() || character.is_ascii_digit() {
        return Some(character.to_string());
    }
    NAMED_KEYS
        .iter()
        .find(|(_, code)| *code == key)
        .map(|(name, _)| (*name).to_owned())
}

const fn is_function_key(key: u16) -> bool {
    matches!(key, VK_F1..=VK_F24)
}

#[cfg(test)]
mod tests {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_LBUTTON, VK_XBUTTON2};

    use super::*;

    fn parse(text: &str) -> Result<Hotkey, &'static str> {
        text.to_owned().try_into()
    }

    #[test]
    fn text_form_survives_a_round_trip() {
        for key in known_keys() {
            let hotkey = Hotkey {
                modifiers: MOD_CONTROL | MOD_SHIFT,
                key,
            };
            assert_eq!(parse(&hotkey.to_string()), Ok(hotkey));
        }
        assert_eq!(parse("Ctrl+Alt+F4"), Ok(Hotkey::CLOSE));
        assert_eq!(parse("Win+F4"), Ok(Hotkey::TARGET));
    }

    #[test]
    fn never_sees_mouse_buttons() {
        for button in VK_LBUTTON..=VK_XBUTTON2 {
            assert!(known_keys().all(|key| key != button), "{button}");
        }
    }

    #[test]
    fn refuses_keys_needed_for_normal_work() {
        for text in [
            "Alt+F4",
            "Alt+Shift+F4",
            "K",
            "Shift+K",
            "Enter",
            "Ctrl+C",
            "Ctrl+V",
            "Alt+Tab",
            "Win+E",
            "F5",
            "Ctrl+F4",
            "Hyper+K",
            "",
        ] {
            assert!(parse(text).is_err(), "{text}");
        }
        for text in ["F13", "Pause", "Win+F12", "Ctrl+Alt+Num+", "Ctrl+Shift+K"] {
            assert!(parse(text).is_ok(), "{text}");
        }
    }
}
