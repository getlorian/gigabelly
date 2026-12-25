//! Apps and games managed by a store with an app of its own. Only the store removes them:
//! it keeps records of them, and deleting their folder would leave it out of step.
//!
//! Most stores on Windows also register their games with the system, and
//! [`crate::programs`] lists those. To add a store, extend [`Store`] and [`installed`].

use crate::guard::home;
use serde::Serialize;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Store {
    Steam,
    #[serde(rename = "Epic Games")]
    Epic,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Managed {
    pub store: Store,
    /// Id within the store.
    pub id: String,
    pub name: String,
    pub folder: PathBuf,
    /// Partial downloads and other folders that go with it.
    pub extra: Vec<PathBuf>,
    /// Main program, if the store names it.
    pub program: Option<PathBuf>,
    /// Unix seconds.
    pub used: Option<u64>,
    /// File in which the store records the installation. It disappears on removal.
    record: PathBuf,
}

impl Managed {
    /// Identifies it in the window, where apps are otherwise known by path.
    pub fn key(&self) -> String {
        format!("{:?}:{}", self.store, self.id)
    }
    /// Address that asks the store to remove it. Steam opens its own confirmation. Epic has
    /// no documented address for that, so only its app is opened.
    pub fn removal(&self) -> String {
        match self.store {
            Store::Steam => format!("steam://uninstall/{}", self.id),
            Store::Epic => "com.epicgames.launcher://".into(),
        }
    }
    /// True only if the store has certainly dropped its record. On a disconnected disk the
    /// folder around the record is missing too.
    pub fn gone(&self) -> bool {
        std::fs::symlink_metadata(&self.record).is_err_and(|e| e.kind() == ErrorKind::NotFound) && self.record.parent().is_some_and(Path::is_dir)
    }
}

/// Everything the known stores have installed.
pub fn installed() -> Vec<Managed> {
    let mut out = vec![];
    // On Windows, Steam registers every game with the system.
    if cfg!(target_os = "macos") {
        out.extend(steam_folder().map(|d| steam(&d)).unwrap_or_default());
    }
    out.extend(epic_folder().map(|d| epic(&d)).unwrap_or_default());
    out
}

pub(crate) fn steam_folder() -> Option<PathBuf> {
    Some(home()?.join("Library/Application Support/Steam"))
}
fn epic_folder() -> Option<PathBuf> {
    let data = if cfg!(windows) { PathBuf::from(std::env::var_os("ProgramData")?).join("Epic") } else { home()?.join("Library/Application Support/Epic") };
    Some(data.join("EpicGamesLauncher/Data/Manifests"))
}

/// Files in `dir` whose name ends with `ending`, sorted.
fn records(dir: &Path, ending: &str) -> Vec<PathBuf> {
    let all = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path());
    let mut out: Vec<_> = all.filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case(ending))).collect();
    out.sort();
    out
}

/// Values of `key` in Valve's text format, one `"key" "value"` pair per line.
fn values<'a>(text: &'a str, key: &'a str) -> impl Iterator<Item = &'a str> {
    text.lines().filter_map(move |l| {
        let mut parts = l.split('"').skip(1).step_by(2);
        (parts.next()? == key).then(|| parts.next())?
    })
}

/// `root` is the folder of Steam. Further libraries may be on other disks.
fn steam(root: &Path) -> Vec<Managed> {
    let list = std::fs::read_to_string(root.join("steamapps/libraryfolders.vdf")).unwrap_or_default();
    let mut libraries = vec![root.to_path_buf()];
    for l in values(&list, "path").map(PathBuf::from) {
        if !libraries.contains(&l) {
            libraries.push(l);
        }
    }
    let mut out: Vec<Managed> = vec![];
    for apps in libraries.iter().map(|l| l.join("steamapps")) {
        for record in records(&apps, "acf") {
            let Ok(text) = std::fs::read_to_string(&record) else { continue };
            let get = |k| values(&text, k).next().filter(|v| !v.is_empty());
            let (Some(id), Some(name), Some(dir)) = (get("appid"), get("name"), get("installdir")) else { continue };
            // Parts that games share. Steam installs and removes them by itself.
            let shared = name.starts_with("Steamworks ") || name.starts_with("Steam Linux Runtime") || name.starts_with("Proton ");
            let odd = !id.bytes().all(|b| b.is_ascii_digit()) || dir.contains(['/', '\\']) || dir == "." || dir == "..";
            if shared || odd || out.iter().any(|m| m.id == id) {
                continue;
            }
            out.push(Managed {
                store: Store::Steam, id: id.into(), name: name.into(),
                folder: apps.join("common").join(dir),
                extra: vec![apps.join("downloading").join(id)],
                program: None,
                used: get("LastPlayed").and_then(|t| t.parse().ok()).filter(|&t| t > 0),
                record,
            });
        }
    }
    out
}

/// `dir` holds one JSON file per game or add-on.
fn epic(dir: &Path) -> Vec<Managed> {
    let read = |record: PathBuf| {
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(&record).ok()?).ok()?;
        let get = |k: &str| v.get(k)?.as_str().filter(|s| !s.is_empty()).map(String::from);
        let (id, name, folder) = (get("AppName")?, get("DisplayName")?, PathBuf::from(get("InstallLocation")?));
        // Add-ons live in the folder of their game.
        if !folder.is_absolute() || get("MainGameAppName").is_some_and(|m| m != id) {
            return None;
        }
        let program = get("LaunchExecutable").map(|p| folder.join(p));
        Some(Managed { store: Store::Epic, id, name, folder, extra: vec![], program, used: None, record })
    };
    records(dir, "item").into_iter().filter_map(read).collect()
}

/// Id of the game a shortcut made by Steam starts.
#[cfg(any(test, target_os = "macos"))]
pub(crate) fn steam_target(script: &str) -> Option<String> {
    let rest = ["steam://run/", "steam://rungameid/"].iter().find_map(|s| script.split_once(s))?.1;
    let id: String = rest.chars().take_while(char::is_ascii_digit).collect();
    (!id.is_empty()).then_some(id)
}

/// Cover picture Steam keeps for a game, installed or not.
#[cfg(any(test, target_os = "macos"))]
pub(crate) fn steam_cover(root: &Path, id: &str) -> Option<PathBuf> {
    let dir = root.join("appcache/librarycache").join(id);
    let inside = std::fs::read_dir(&dir).ok()?.flatten().map(|e| e.path()).filter(|p| p.is_dir());
    let names = ["library_capsule.jpg", "library_600x900.jpg"];
    std::iter::once(dir.clone()).chain(inside).flat_map(|d| names.map(|n| d.join(n))).find(|p| p.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(p: PathBuf, text: &str) {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    #[test]
    fn steam_libraries() {
        let tmp = tempfile::tempdir().unwrap();
        let (root, other) = (tmp.path().join("Steam"), tmp.path().join("Other"));
        let game = |id: &str, name: &str, dir: &str| format!("\"AppState\"\n{{\n\t\"appid\"\t\t\"{id}\"\n\t\"name\"\t\t\"{name}\"\n\t\"installdir\"\t\t\"{dir}\"\n\t\"LastPlayed\"\t\t\"5\"\n}}");
        let folders = [&root, &other].map(|p| format!("\t\"path\"\t\t\"{}\"\n", p.display())).concat();
        write(root.join("steamapps/libraryfolders.vdf"), &folders);
        write(root.join("steamapps/appmanifest_1.acf"), &game("1", "Steamworks Common Redistributables", "Shared"));
        write(root.join("steamapps/appmanifest_2.acf"), &game("2", "Escape", "../.."));
        write(other.join("steamapps/appmanifest_7.acf"), &game("7", "My Game", "my game"));
        let all = steam(&root);
        assert_eq!(all.len(), 1, "{all:?}");
        let g = &all[0];
        assert_eq!((g.key().as_str(), g.name.as_str(), g.used), ("Steam:7", "My Game", Some(5)));
        assert_eq!(g.folder, other.join("steamapps/common/my game"));
        assert_eq!(g.removal(), "steam://uninstall/7");

        assert!(!g.gone());
        std::fs::remove_file(other.join("steamapps/appmanifest_7.acf")).unwrap();
        assert!(g.gone());
        // The disk with the library was disconnected.
        std::fs::remove_dir_all(&other).unwrap();
        assert!(!g.gone());
    }

    #[test]
    fn epic_records() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("Games/Thing");
        let item = |app: &str, main: &str| serde_json::json!({ "AppName": app, "MainGameAppName": main, "DisplayName": "Thing", "InstallLocation": folder, "LaunchExecutable": "bin/thing.exe" }).to_string();
        write(tmp.path().join("m/a.item"), &item("Abc", "Abc"));
        write(tmp.path().join("m/b.item"), &item("Extra", "Abc"));
        write(tmp.path().join("m/c.item"), "damaged");
        let all = epic(&tmp.path().join("m"));
        assert_eq!(all.len(), 1);
        assert_eq!((all[0].key().as_str(), &all[0].program), ("Epic:Abc", &Some(folder.join("bin/thing.exe"))));
    }

    #[test]
    fn steam_pictures() {
        assert_eq!(steam_target("#!/bin/bash\nopen steam://run/570\n").as_deref(), Some("570"));
        assert_eq!(steam_target("open https://example.com/run/570"), None);
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(steam_cover(tmp.path(), "7"), None);
        let cover = tmp.path().join("appcache/librarycache/7/abc/library_capsule.jpg");
        write(cover.clone(), "");
        assert_eq!(steam_cover(tmp.path(), "7"), Some(cover));
    }
}
