//! Settings and achievements: one small JSON file on this computer, and a copy
//! of it, because it also says what must never be removed.

use belly_core::{history::write_atomic, Appetite};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::io::ErrorKind;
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
    /// The "hands off" list could not be read. Nothing is removed until the user
    /// has seen that.
    pub keep_lost: bool,
}

pub struct Store {
    file: PathBuf,
    pub data: Saved,
    /// The file was damaged, but everything that matters could be saved.
    pub rescued: bool,
}

/// Takes what can still be read. `None` unless the whole "hands off" list is
/// there: half a list looks like protection and isn't.
fn salvage(json: &[u8]) -> Option<Saved> {
    if let Ok(s) = serde_json::from_slice(json) {
        return Some(s);
    }
    let v: Value = serde_json::from_slice(json).ok()?;
    fn part<T: for<'a> Deserialize<'a>>(v: &Value, name: &str) -> Option<T> {
        T::deserialize(v.get(name)?).ok()
    }
    let mut settings = serde_json::to_value(Settings::default()).ok()?;
    for (k, x) in v.get("settings").and_then(Value::as_object).into_iter().flatten() {
        // One choice this version doesn't know must not cost all the others.
        let mut tried = settings.clone();
        tried[k] = x.clone();
        if Settings::deserialize(&tried).is_ok() {
            settings = tried;
        }
    }
    Some(Saved {
        keep: part(&v, "keep")?,
        settings: Settings::deserialize(settings).ok()?,
        achievements: part(&v, "achievements").unwrap_or_default(),
        cleaned: part(&v, "cleaned").unwrap_or_default(),
        last_open: part(&v, "last_open").unwrap_or_default(),
        alerted: part(&v, "alerted").unwrap_or_default(),
        keep_lost: part(&v, "keep_lost").unwrap_or_default(),
    })
}

impl Store {
    pub fn open(file: PathBuf) -> Self {
        let main = std::fs::read(&file);
        if let Some(data) = main.as_ref().ok().and_then(|b| serde_json::from_slice(b).ok()) {
            return Store { file, data, rescued: false };
        }
        let second = std::fs::read(file.with_extension("backup.json"));
        let none = |r: &std::io::Result<Vec<u8>>| r.as_ref().is_err_and(|e| e.kind() == ErrorKind::NotFound);
        if none(&main) && none(&second) {
            return Store { file, data: Saved::default(), rescued: false };
        }
        // Put aside, not overwritten: someone may still get something out of it.
        if !none(&main) {
            let _ = std::fs::rename(&file, file.with_extension("damaged.json"));
        }
        let found = [main, second].into_iter().flatten().find_map(|b| salvage(&b));
        let rescued = found.is_some();
        let store = Store { file, data: found.unwrap_or_else(|| Saved { keep_lost: true, ..Saved::default() }), rescued };
        let _ = store.save();
        store
    }
    pub fn save(&self) -> Result<(), String> {
        let json = serde_json::to_vec_pretty(&self.data).map_err(|e| e.to_string())?;
        write_atomic(&self.file, &json).map_err(|e| belly_core::trouble::describe(&e))?;
        // A second copy, for the day the first one can't be read.
        let _ = write_atomic(&self.file.with_extension("backup.json"), &json);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn saved(dir: &std::path::Path) -> PathBuf {
        let file = dir.join("state.json");
        let mut s = Store::open(file.clone());
        assert!(!s.rescued && !s.data.keep_lost, "a first start is not an accident");
        s.data.keep.push(Keep { path: "/Users/ada/Thesis".into(), skip: false });
        s.data.settings.alert = 80;
        s.save().unwrap();
        file
    }
    fn state(s: &Store) -> (usize, u8, bool, bool) {
        (s.data.keep.len(), s.data.settings.alert, s.rescued, s.data.keep_lost)
    }

    #[test]
    fn a_damaged_file_does_not_cost_the_list() {
        let d = tempfile::tempdir().unwrap();
        let file = saved(d.path());
        assert_eq!(state(&Store::open(file.clone())), (1, 80, false, false));
        for damage in ["", "{\"keep\": [", "\0\0\0\0"] {
            fs::write(&file, damage).unwrap();
            assert_eq!(state(&Store::open(file.clone())), (1, 80, true, false), "{damage:?}");
            assert_eq!(fs::read_to_string(d.path().join("state.damaged.json")).unwrap(), damage);
            assert_eq!(state(&Store::open(file.clone())), (1, 80, false, false), "repaired for good");
        }
        fs::remove_file(&file).unwrap();
        assert_eq!(state(&Store::open(file)), (1, 80, true, false));
    }

    #[test]
    fn one_unknown_choice_costs_only_itself() {
        let d = tempfile::tempdir().unwrap();
        let file = saved(d.path());
        let odd = fs::read_to_string(&file).unwrap().replace("\"system\"", "\"sepia\"");
        assert!(odd.contains("sepia"));
        fs::write(&file, odd).unwrap();
        assert_eq!(state(&Store::open(file)), (1, 80, true, false));
    }

    #[test]
    fn a_lost_list_is_admitted_until_seen() {
        let d = tempfile::tempdir().unwrap();
        let file = saved(d.path());
        fs::write(&file, "x").unwrap();
        // Half a list is not a list.
        fs::write(d.path().join("state.backup.json"), r#"{"keep":[{"path":"/a","skip":false},{"path":5}]}"#).unwrap();
        assert!(Store::open(file.clone()).data.keep_lost);
        let mut again = Store::open(file.clone());
        assert!(again.data.keep_lost, "a restart does not make it go away");
        again.data.keep_lost = false;
        again.save().unwrap();
        assert!(!Store::open(file).data.keep_lost);
    }
}
