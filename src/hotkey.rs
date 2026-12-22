use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

const NAMED_KEYS: [(&str, u16); 21] = [
    ("Backspace", 0x08),
    ("Tab", 0x09),
    ("Enter", 0x0D),
    ("Pause", 0x13),
    ("Space", 0x20),
    ("PageUp", 0x21),
    ("PageDown", 0x22),
    ("End", 0x23),
    ("Home", 0x24),
    ("Left", 0x25),
    ("Up", 0x26),
    ("Right", 0x27),
    ("Down", 0x28),
    ("Insert", 0x2D),
    ("Delete", 0x2E),
    ("Num*", 0x6A),
    ("Num+", 0x6B),
    ("Num-", 0x6D),
    ("Num/", 0x6F),
    ("ScrollLock", 0x91),
    ("`", 0xC0),
];
const FIRST_FUNCTION_KEY: u16 = 0x70;
const FUNCTION_KEY_COUNT: u16 = 24;
const LAST_USUAL_FUNCTION_KEY: u16 = 12;
const F4: u16 = FIRST_FUNCTION_KEY + 3;
const PAUSE: u16 = 0x13;
const SCROLL_LOCK: u16 = 0x91;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Hotkey {
    pub modifiers: Modifiers,
    pub key: u16,
}

impl Hotkey {
    pub const CLOSE: Self = Self {
        modifiers: Modifiers {
            ctrl: true,
            alt: true,
            shift: false,
            win: false,
        },
        key: F4,
    };
    pub const TARGET: Self = Self {
        modifiers: Modifiers {
            ctrl: false,
            alt: false,
            shift: false,
            win: true,
        },
        key: F4,
    };

    pub fn is_allowed(&self) -> bool {
        let Modifiers {
            ctrl,
            alt,
            shift,
            win,
        } = self.modifiers;
        let function = function_number(self.key);
        let is_window_close = alt && !ctrl && !win && self.key == F4;
        let is_rare_key = matches!(self.key, PAUSE | SCROLL_LOCK)
            || function.is_some_and(|number| number > LAST_USUAL_FUNCTION_KEY);
        let held_count = [ctrl, alt, shift, win]
            .iter()
            .filter(|is_held| **is_held)
            .count();
        !is_window_close && (is_rare_key || held_count >= 2 || (win && function.is_some()))
    }
}

impl fmt::Display for Hotkey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (is_held, name) in [
            (self.modifiers.ctrl, "Ctrl"),
            (self.modifiers.alt, "Alt"),
            (self.modifiers.shift, "Shift"),
            (self.modifiers.win, "Win"),
        ] {
            if is_held {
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
        text.parse()
    }
}

impl FromStr for Hotkey {
    type Err = &'static str;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut modifiers = Modifiers::default();
        let mut rest = text;
        while let Some((name, tail)) = rest.split_once('+').filter(|(_, tail)| !tail.is_empty()) {
            let modifier = match name {
                "Ctrl" => &mut modifiers.ctrl,
                "Alt" => &mut modifiers.alt,
                "Shift" => &mut modifiers.shift,
                "Win" => &mut modifiers.win,
                _ => return Err("unknown modifier"),
            };
            *modifier = true;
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
    if let Some(number) = function_number(key) {
        return Some(format!("F{number}"));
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

fn function_number(key: u16) -> Option<u16> {
    key.checked_sub(FIRST_FUNCTION_KEY)
        .filter(|index| *index < FUNCTION_KEY_COUNT)
        .map(|index| index + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_form_survives_a_round_trip() {
        for key in known_keys() {
            let hotkey = Hotkey {
                modifiers: Modifiers {
                    ctrl: true,
                    shift: true,
                    ..Modifiers::default()
                },
                key,
            };
            assert_eq!(hotkey.to_string().parse(), Ok(hotkey));
        }
        assert_eq!("Ctrl+Alt+F4".parse(), Ok(Hotkey::CLOSE));
        assert_eq!("Win+F4".parse(), Ok(Hotkey::TARGET));
    }

    #[test]
    fn never_sees_mouse_buttons() {
        for button in 0x01..=0x06 {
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
            assert!(text.parse::<Hotkey>().is_err(), "{text}");
        }
        for text in ["F13", "Pause", "Win+F12", "Ctrl+Alt+Num+", "Ctrl+Shift+K"] {
            assert!(text.parse::<Hotkey>().is_ok(), "{text}");
        }
    }
}
