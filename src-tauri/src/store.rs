//! Settings and achievements: one small JSON file on this computer.

use belly_core::{history::write_atomic, Appetite};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

macro_rules! choice {
    ($name:ident: $($v:ident),+) => {
        #[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
        #[serde(rename_all = "lowercase")]
        pub enum $name { #[default] $($v),+ }
    };
}
choice!(Lang: Auto, Tr, En);
choice!(Theme: System, Dark, Light);
choice!(Names: Belly, Plain);
choice!(Every: Week, Day, Never);

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub lang: Lang,
    pub theme: Theme,
    pub names: Names,
    /// Belly's comments and achievement pop-ups.
    pub jokes: bool,
    pub appetite: Appetite,
    /// Key into the UI's mascot registry.
    pub mascot: String,
    /// Stay in the menu bar, start with the computer. Off until asked for.
    pub watch: bool,
    /// How often to scan again by itself while watching.
    pub every: Every,
    /// Tell the user when the disk is this full, in percent. 0 means never.
    pub alert: u8,
}
impl Default for Settings {
    fn default() -> Self {
        Settings {
            lang: Lang::Auto,
            theme: Theme::System,
            names: Names::Belly,
            jokes: true,
            appetite: Appetite::Normal,
            mascot: "belly".into(),
            watch: false,
            every: Every::Week,
            alert: 90,
        }
    }
}

/// A place Belly keeps his hands off.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Keep {
    pub path: String,
    /// Not even looked into when scanning.
    pub skip: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    pub settings: Settings,
    pub achievements: BTreeMap<String, u64>,
    /// Bytes moved to the trash over all time.
    pub cleaned: u64,
    pub last_open: u64,
    pub keep: Vec<Keep>,
    /// The user was told the disk is full and it has not got better since.
    pub alerted: bool,
}

pub struct Store {
    file: PathBuf,
    pub data: Saved,
}

impl Store {
    pub fn open(file: PathBuf) -> Self {
        let data = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Store { file, data }
    }
    pub fn save(&self) -> Result<(), String> {
        let json = serde_json::to_vec_pretty(&self.data).map_err(|e| e.to_string())?;
        write_atomic(&self.file, &json).map_err(|e| belly_core::trouble::describe(&e))
    }
}
