//! Settings and achievements in a small local JSON file. A backup copy is kept
//! because the file also lists what must never be removed.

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
choice!(Every: Week, Day, Never);

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub lang: Lang,
    pub theme: Theme,
    /// Belly's comments and achievement pop-ups.
    pub jokes: bool,
    pub appetite: Appetite,
    /// Key into the UI's mascot registry.
    pub mascot: String,
    /// Stay in the menu bar and start at login. Off by default.
    pub watch: bool,
    /// How often to rescan automatically while watching.
    pub every: Every,
    /// Notify when the disk is this full, in percent. 0 disables.
    pub alert: u8,
    /// Ask GitHub once a day whether there is a newer version.
    pub updates: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Settings {
            lang: Lang::Auto,
            theme: Theme::System,
            jokes: true,
            appetite: Appetite::Normal,
            mascot: "belly".into(),
            watch: false,
            every: Every::Week,
            alert: 90,
            updates: true,
        }
    }
}

/// An entry of the "hands off" list.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Keep {
    pub path: String,
    /// Excluded from scans.
    pub skip: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    pub settings: Settings,
    pub achievements: BTreeMap<String, u64>,
    /// Counters behind the achievements, named by the interface.
    pub tally: BTreeMap<String, u64>,
    /// Bytes moved to the trash over all time.
    pub cleaned: u64,
    /// The same by calendar year (UTC). Missing for years before this was counted.
    pub cleaned_in: BTreeMap<i64, u64>,
    pub last_open: u64,
    pub keep: Vec<Keep>,
    /// How urgent the last notification of a full disk was, by `Disk::id`. Disks with
    /// enough room are missing.
    pub alerts: BTreeMap<String, u8>,
    /// The "hands off" list could not be read. Nothing is removed until the user has
    /// acknowledged this.
    pub keep_lost: bool,
    /// The user has decided how much of the disk may be read (macOS).
    pub asked: bool,
    /// Pieces of the home folder to scan, see `commands::PIECES`. `None` means all.
    pub only: Option<Vec<String>>,
    /// Time of the last update check, and the last version the user was notified of.
    pub checked: u64,
    pub announced: String,
    /// Time of the last health check in the background, and the problems the user was
    /// notified of.
    pub health_checked: u64,
    pub disk_failing: bool,
    pub backup_old: bool,
    /// Version that is being installed. Empty otherwise.
    pub installing: String,
}

pub struct Store {
    file: PathBuf,
    pub data: Saved,
    /// The file was damaged, but the important data was recovered.
    pub rescued: bool,
}

/// Recovers what is still readable. Returns `None` unless the whole "hands off"
/// list is present: a partial list would give false protection.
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
        // Apply settings one by one, so an unknown value does not discard the others.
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
        tally: part(&v, "tally").unwrap_or_default(),
        cleaned: part(&v, "cleaned").unwrap_or_default(),
        cleaned_in: part(&v, "cleaned_in").unwrap_or_default(),
        last_open: part(&v, "last_open").unwrap_or_default(),
        alerts: part(&v, "alerts").unwrap_or_default(),
        keep_lost: part(&v, "keep_lost").unwrap_or_default(),
        asked: part(&v, "asked").unwrap_or_default(),
        only: part(&v, "only").unwrap_or_default(),
        checked: part(&v, "checked").unwrap_or_default(),
        announced: part(&v, "announced").unwrap_or_default(),
        health_checked: part(&v, "health_checked").unwrap_or_default(),
        disk_failing: part(&v, "disk_failing").unwrap_or_default(),
        backup_old: part(&v, "backup_old").unwrap_or_default(),
        installing: part(&v, "installing").unwrap_or_default(),
    })
}

/// Whether the interface may use this as the key of an achievement or a counter.
pub fn is_key(s: &str) -> bool {
    (1..=32).contains(&s.len()) && s.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}

/// Calendar year of a time in Unix seconds.
fn year(secs: u64) -> i64 {
    // Days since March 1 of year 0, in eras of 400 years.
    let days = (secs / 86_400) as i64 + 719_468;
    let of_era = days % 146_097;
    let years = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * years + years / 4 - years / 100);
    // January and February are at the end of such a year.
    days / 146_097 * 400 + years + i64::from(of_year >= 306)
}

impl Saved {
    pub fn count_cleaned(&mut self, bytes: u64, now: u64) {
        self.cleaned += bytes;
        *self.cleaned_in.entry(year(now)).or_default() += bytes;
    }
    /// Takes back a cleanup made at `then`.
    pub fn uncount_cleaned(&mut self, bytes: u64, then: u64) {
        self.cleaned = self.cleaned.saturating_sub(bytes);
        if let Some(n) = self.cleaned_in.get_mut(&year(then)) {
            *n = n.saturating_sub(bytes);
        }
    }
    /// Raises counters to `values`. A counter never goes down.
    pub fn raise(&mut self, values: BTreeMap<String, u64>) {
        for (k, v) in values {
            if is_key(&k) && (self.tally.contains_key(&k) || self.tally.len() < 100) {
                let old = self.tally.entry(k).or_default();
                *old = v.max(*old);
            }
        }
    }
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
        // Keep the damaged file for possible manual recovery.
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
        // Backup copy in case the main file becomes unreadable.
        let _ = write_atomic(&self.file.with_extension("backup.json"), &json);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn counts_by_calendar_year() {
        // Last second of 2026, first of 2027, and around February 29, 2028.
        assert_eq!([0, 1_798_761_599, 1_798_761_600, 1_835_395_200, 1_835_481_600].map(year), [1970, 2026, 2027, 2028, 2028]);
        let mut s = Saved::default();
        s.count_cleaned(50, 1_798_761_599);
        s.count_cleaned(30, 1_798_761_600);
        // Undone in the new year, but made in the old one.
        s.uncount_cleaned(20, 1_798_761_599);
        assert_eq!((s.cleaned, s.cleaned_in[&2026], s.cleaned_in[&2027]), (60, 30, 30));
    }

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
    fn counters_only_rise_and_have_plain_names() {
        let mut s = Saved::default();
        let mut raise = |k: &str, v| s.raise([(k.to_string(), v)].into());
        raise("weeks", 3);
        raise("weeks", 2);
        for bad in ["", "Weeks", "a b", "../x", &"x".repeat(33)] {
            raise(bad, 1);
        }
        for i in 0..200 {
            raise(&format!("n{i}"), 1);
        }
        assert_eq!((s.tally["weeks"], s.tally.len()), (3, 100));
        assert!(is_key("spit_100"));
    }

    #[test]
    fn a_setting_that_no_longer_exists_is_ignored() {
        let d = tempfile::tempdir().unwrap();
        let file = saved(d.path());
        let old = fs::read_to_string(&file).unwrap().replacen("\"jokes\"", "\"names\": \"plain\", \"jokes\"", 1);
        assert!(old.contains("names"));
        fs::write(&file, old).unwrap();
        assert_eq!(state(&Store::open(file)), (1, 80, false, false));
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
        // A partially valid list is rejected.
        fs::write(d.path().join("state.backup.json"), r#"{"keep":[{"path":"/a","skip":false},{"path":5}]}"#).unwrap();
        assert!(Store::open(file.clone()).data.keep_lost);
        let mut again = Store::open(file.clone());
        assert!(again.data.keep_lost, "a restart does not make it go away");
        again.data.keep_lost = false;
        again.save().unwrap();
        assert!(!Store::open(file).data.keep_lost);
    }
}
