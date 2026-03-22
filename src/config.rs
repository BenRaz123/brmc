use crossterm::event::KeyCode;
use serde::{Deserialize, Deserializer, de::Error};
use serde_json::Value as JsonValue;
use std::{collections::HashMap, default::Default};
use thiserror::Error;

#[derive(Debug, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub strings: Strings,
    #[serde(default)]
    pub keys: Keys,
    pub default_user: Option<String>,
    #[serde(default)]
    pub users: HashMap<String, User>,
}

#[derive(Error, Debug)]
pub enum GetUserError {
    #[error("no default user specified")]
    NoDefaultUser,
    /// there are no users
    #[error("no users")]
    NoUsers,
    #[error("the default user specified does not exist")]
    /// the specified default user doesn't exist
    DefaultUserMissing,
}

impl Config {
    pub fn get_default_user(&self) -> Result<&User, GetUserError> {
        if self.users.len() == 0 {
            return Err(GetUserError::NoUsers);
        }

        if let Some(default_user) = &self.default_user {
            if let Some(host) = self.users.get(default_user) {
                return Ok(host);
            }
            return Err(GetUserError::DefaultUserMissing);
        }

        // there is no default user
        if self.users.len() == 1 {
            // easy way to just get the first one
            for (_uname, host) in &self.users {
                return Ok(&host);
            }
        }

        Err(GetUserError::NoDefaultUser)
    }
}

#[derive(Debug, Deserialize)]
pub struct Strings {
    #[serde(default = "default_selected")]
    pub selected: String,
}

fn default_selected() -> String {
    Strings::default().selected
}

#[derive(Debug, Deserialize)]
pub struct Keys {
    #[serde(default = "default_up")]
    #[serde(deserialize_with = "deserialize_key")]
    pub up: KeyCode,

    #[serde(default = "default_down")]
    #[serde(deserialize_with = "deserialize_key")]
    pub down: KeyCode,

    #[serde(default = "default_left")]
    #[serde(deserialize_with = "deserialize_key")]
    pub left: KeyCode,

    #[serde(default = "default_right")]
    #[serde(deserialize_with = "deserialize_key")]
    pub right: KeyCode,

    #[serde(default = "default_enter")]
    #[serde(deserialize_with = "deserialize_key")]
    pub enter: KeyCode,
}

pub type Port = u16;

fn default_up() -> KeyCode {
    Keys::VIM.up
}

fn default_down() -> KeyCode {
    Keys::VIM.down
}

fn default_left() -> KeyCode {
    Keys::VIM.left
}

fn default_right() -> KeyCode {
    Keys::VIM.right
}

fn default_enter() -> KeyCode {
    Keys::VIM.enter
}
#[derive(Debug, Deserialize)]
pub struct User {
    pub email: String,
    pub password: String,
    pub imap: Imap,
    pub smtp: Smtp,
}

//impl User {
//    pub fn from_json_value(v: JsonValue) -> Option<Self> {
//        let get_str = |n| match v.get(n) {
//            Some(o) => o.as_str(),
//            None => None,
//        };
//        let get_num = |n| {
//            let s = get_str(n);
//            if let Some(_) = s {
//                return match get_str(n)?.parse::<Port>() {
//                    Ok(p) => Some(p),
//                    Err(_) => None,
//                };
//            }
//            None
//        };
//        Some(Self {
//            imap: Imap {
//                addr: get_str("imap_addr")?.into(),
//                port: Some(get_num("imap_port")?),
//            }
//            smtp: Smtp {
//                addr: get_str("smtp_addr")?.into(),
//                port: get_num("smtp_port")?,
//            },
//        })
//    }
//}

#[derive(Debug, Deserialize)]
pub struct Imap {
    pub addr: String,
    pub port: Option<Port>,
}

impl Imap {
    pub const DEFAULT_PORT: Port = 993;
}

#[derive(Debug, Deserialize)]
pub struct Smtp {
    pub addr: String,
    pub port: Option<Port>,
}

impl Smtp {
    pub const DEFAULT_PORT: Port = 465;
}

fn deserialize_key<'de, D>(d: D) -> Result<KeyCode, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(d)?;
    keycode_from_str(&s).ok_or_else(|| D::Error::custom(format!("invalid keycode: {s}")))
}

fn keycode_from_str(s: &str) -> Option<KeyCode> {
    match s.to_uppercase().as_str() {
        "<BACKSPACE>" | "<BS>" => Some(KeyCode::Backspace),
        "<ENTER>" | "<RET>" | "<RETURN>" => Some(KeyCode::Enter),
        "<LEFT>" | "<-" => Some(KeyCode::Left),
        "<RIGHT>" | "->" => Some(KeyCode::Right),
        "<UP>" => Some(KeyCode::Up),
        "<DOWN>" => Some(KeyCode::Down),
        "<HOME>" => Some(KeyCode::Home),
        "<END>" => Some(KeyCode::End),
        "<PGUP>" | "<PAGEUP>" => Some(KeyCode::PageUp),
        "<PGDOWN>" | "<PAGEDOWN>" => Some(KeyCode::PageDown),
        "<TAB>" => Some(KeyCode::Tab),
        "<BACKTAB>" => Some(KeyCode::BackTab),
        "<DELETE>" | "<DEL>" => Some(KeyCode::Delete),
        "<INSERT>" => Some(KeyCode::Insert),
        "<ESCAPE>" | "<ESC>" => Some(KeyCode::Esc),
        "<F1>" => Some(KeyCode::F(1)),
        "<F2>" => Some(KeyCode::F(2)),
        "<F4>" => Some(KeyCode::F(4)),
        "<F5>" => Some(KeyCode::F(5)),
        "<F6>" => Some(KeyCode::F(6)),
        "<F7>" => Some(KeyCode::F(7)),
        "<F8>" => Some(KeyCode::F(8)),
        "<F9>" => Some(KeyCode::F(9)),
        "<F10>" => Some(KeyCode::F(10)),
        "<F11>" => Some(KeyCode::F(11)),
        "<F12>" => Some(KeyCode::F(12)),
        "<CAPSLOCK>" | "<CAPS>" => Some(KeyCode::CapsLock),
        "<SCROLL_LOCK>" | "<SCROLLLOCK>" => Some(KeyCode::ScrollLock),
        "<NUMLOCK>" => Some(KeyCode::NumLock),
        "<PRINTSCREEN>" | "<PRTSC>" => Some(KeyCode::PrintScreen),
        "<PAUSE>" => Some(KeyCode::Pause),
        "<MENU>" => Some(KeyCode::Menu),
        "<KEYPADBEGIN>" | "<KPBEGIN>" => Some(KeyCode::KeypadBegin),
        _ => {
            let mut cs = s.chars();
            if cs.clone().count() != 1 {
                return None;
            }
            return match cs.next() {
                Some(ch) => Some(KeyCode::Char(ch)),
                None => None,
            };
        }
    }
}

impl Keys {
    const VIM: Self = Self {
        up: KeyCode::Char('k'),
        down: KeyCode::Char('j'),
        left: KeyCode::Char('h'),
        right: KeyCode::Char('l'),
        enter: KeyCode::Enter,
    };
}
impl Default for Config {
    fn default() -> Self {
        Self {
            strings: Strings::default(),
            keys: Keys::default(),
            default_user: None,
            users: HashMap::new(),
        }
    }
}

impl Default for Keys {
    fn default() -> Self {
        Self::VIM
    }
}

impl Default for Strings {
    fn default() -> Self {
        Self {
            selected: "-> ".into(),
        }
    }
}
