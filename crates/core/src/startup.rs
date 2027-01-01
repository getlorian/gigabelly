//! What starts together with the computer. Only reads, and only what needs no admin rights,
//! so the list can be incomplete. Parts of the system are left out.

use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Starter {
    pub name: String,
    /// Key of the icon: the path of an app, or the id of a Windows program.
    pub icon: Option<String>,
    /// Runs without a window.
    pub background: bool,
}

/// Sorts by name. An app that starts several parts is listed once.
#[cfg(any(target_os = "macos", windows, test))]
fn tidy(mut all: Vec<Starter>) -> Vec<Starter> {
    all.sort_by_key(|s| (s.name.to_lowercase(), s.background));
    all.dedup_by(|b, a| a.name.eq_ignore_ascii_case(&b.name));
    all
}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn list() -> Vec<Starter> {
    vec![]
}
#[cfg(target_os = "macos")]
pub use mac::list;
#[cfg(windows)]
pub use win::list;

#[cfg(target_os = "macos")]
mod mac {
    use super::*;
    use crate::apps::{self, Glance};
    use crate::history::short_name;
    use plist::{Dictionary, Value};
    use std::collections::HashSet;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    /// A file in a `LaunchAgents` or `LaunchDaemons` folder.
    #[derive(Debug, PartialEq, Eq)]
    pub struct Job {
        pub label: String,
        pub program: PathBuf,
        /// Ids of the apps it belongs to, if it names them.
        pub of: Vec<String>,
    }
    /// `None` for a job that waits for something else than the start of the computer.
    pub fn job(d: &Dictionary) -> Option<Job> {
        let on = |k: &str| match d.get(k) {
            Some(Value::Boolean(b)) => *b,
            // Conditions under which it is kept running.
            Some(Value::Dictionary(_)) => k == "KeepAlive",
            _ => false,
        };
        if on("Disabled") || !(on("RunAtLoad") || on("KeepAlive")) {
            return None;
        }
        let first = || d.get("ProgramArguments")?.as_array()?.first()?.as_string();
        let of = match d.get("AssociatedBundleIdentifiers") {
            Some(Value::String(s)) => vec![s.to_lowercase()],
            Some(Value::Array(a)) => a.iter().filter_map(Value::as_string).map(str::to_lowercase).collect(),
            _ => vec![],
        };
        Some(Job { label: d.get("Label")?.as_string()?.into(), program: d.get("Program").and_then(Value::as_string).or_else(first)?.into(), of })
    }

    /// The app a job belongs to: the one its program is in, one it names, or the only one
    /// of the same vendor.
    pub fn owner<'a>(j: &Job, apps: &'a [Glance]) -> Option<&'a Glance> {
        let vendor = |id: &str| id.to_lowercase().split('.').take(2).map(String::from).collect::<Vec<_>>();
        let inside = apps.iter().find(|a| a.path.is_absolute() && j.program.starts_with(&a.path));
        inside.or_else(|| apps.iter().find(|a| j.of.contains(&a.id))).or_else(|| {
            let mine = vendor(&j.label);
            let mut same = apps.iter().filter(|a| mine.len() == 2 && vendor(&a.id) == mine);
            same.next().filter(|_| same.next().is_none())
        })
    }

    /// Labels in the output of `launchctl list` and `launchctl print`: the last word of a line.
    pub fn labels(out: &str) -> HashSet<&str> {
        out.lines().filter_map(|l| l.split_whitespace().last()).collect()
    }
    fn launchctl(args: &[&str]) -> Option<String> {
        let out = Command::new("/bin/launchctl").args(args).output().ok().filter(|o| o.status.success())?;
        Some(String::from_utf8_lossy(&out.stdout).into_owned())
    }
    fn files(dir: &Path, ext: &str) -> Vec<PathBuf> {
        let all = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path());
        all.filter(|p| p.extension().is_some_and(|e| e == ext)).collect()
    }
    fn read(file: &Path) -> Option<Dictionary> {
        Value::from_file(file).ok()?.into_dictionary()
    }

    pub fn list() -> Vec<Starter> {
        let apps = apps::glance();
        let (user, system) = (launchctl(&["list"]), launchctl(&["print", "system"]));
        let (user, system) = (user.as_deref().map(labels), system.as_deref().map(labels));
        // Without an answer, everything that is set up counts as turned on.
        let on = |known: &Option<HashSet<&str>>, label: &str| known.as_ref().is_none_or(|k| k.contains(label));
        let of = |a: &Glance| Starter { name: a.name.clone(), icon: Some(a.path.to_string_lossy().into_owned()), background: true };
        let mut out = vec![];

        let mut folders = vec![(PathBuf::from("/Library/LaunchAgents"), &user), (PathBuf::from("/Library/LaunchDaemons"), &system)];
        folders.extend(crate::guard::home().map(|h| (h.join("Library/LaunchAgents"), &user)));
        for (dir, known) in folders {
            for j in files(&dir, "plist").iter().filter_map(|f| job(&read(f)?)) {
                let gone = std::fs::symlink_metadata(&j.program).is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound);
                if gone || j.label.starts_with("com.apple.") || !on(known, &j.label) {
                    continue;
                }
                out.push(owner(&j, &apps).map(of).unwrap_or_else(|| Starter { name: short_name(&j.label), icon: None, background: true }));
            }
        }
        // Helpers inside of apps. They only count if the system has loaded them.
        let Some(user) = user else { return tidy(out) };
        for a in apps.iter().filter(|a| a.path.is_absolute()) {
            let library = a.path.join("Contents/Library");
            let helpers = files(&library.join("LoginItems"), "app").into_iter().filter_map(|h| read(&h.join("Contents/Info.plist"))?.get("CFBundleIdentifier")?.as_string().map(String::from));
            let agents = files(&library.join("LaunchAgents"), "plist").into_iter().filter_map(|f| {
                let d = read(&f)?;
                // The program is often given relative to the app, in a key `job` does not know.
                let starts = ["RunAtLoad", "KeepAlive"].iter().any(|k| d.get(k).is_some_and(|v| v.as_boolean() != Some(false)));
                d.get("Label")?.as_string().filter(|_| starts).map(String::from)
            });
            if helpers.chain(agents).any(|label| user.contains(label.as_str())) {
                out.push(of(a));
            }
        }
        tidy(out)
    }
}

/// The program in a command line of the registry.
#[cfg(any(windows, test))]
fn program(command: &str) -> &str {
    let c = command.trim();
    if let Some(rest) = c.strip_prefix('"') {
        return rest.split('"').next().unwrap_or(rest);
    }
    // Paths with spaces are often not quoted. ASCII only, so that the length stays the same.
    match c.to_ascii_lowercase().find(".exe") {
        Some(i) => &c[..i + 4],
        None => c.split_whitespace().next().unwrap_or(c),
    }
}
/// A value in `StartupApproved`. The user has turned the entry off if the first byte is odd.
#[cfg(any(windows, test))]
fn approved(value: Option<&[u8]>) -> bool {
    value.and_then(|v| v.first()).is_none_or(|b| b % 2 == 0)
}
/// Some programs register under a name with a long random part.
#[cfg(any(windows, test))]
fn readable(value: &str, program: &str) -> String {
    let file = program.rsplit(['\\', '/']).next().unwrap_or(program);
    let stem = file.rsplit_once('.').map_or(file, |(s, _)| s);
    if value.is_empty() || value.chars().count() > 24 { stem.into() } else { value.into() }
}
/// "SpotifyMusic" for the package "SpotifyAB.SpotifyMusic_zpdnekdrzrea0".
#[cfg(any(windows, test))]
fn package(family: &str) -> &str {
    let name = family.rsplit_once('_').map_or(family, |(n, _)| n);
    name.split_once('.').map_or(name, |(_, n)| n)
}

#[cfg(windows)]
mod win {
    use super::*;
    use crate::programs::{self, icon_place, Entry, Key};
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_WOW64_32KEY, KEY_WOW64_64KEY};

    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved";
    const PACKAGES: &str = r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData";

    /// The installed program with this file in its folder.
    fn owner<'a>(file: &str, all: &[&'a Entry]) -> Option<&'a Entry> {
        let file = file.to_lowercase();
        let within = |dir: &str| {
            let dir = dir.trim_matches('"').trim_end_matches('\\').to_lowercase();
            // Not the root of a disk.
            if dir.len() > 3 && file.strip_prefix(&dir).is_some_and(|r| r.starts_with('\\')) { dir.len() } else { 0 }
        };
        let fit = |e: &Entry| within(&e.folder).max(icon_place(&e.icon).and_then(|(f, _)| Some(within(f.rsplit_once('\\')?.0))).unwrap_or(0));
        all.iter().copied().map(|e| (fit(e), e)).filter(|(n, _)| *n > 0).max_by_key(|(n, _)| *n).map(|(_, e)| e)
    }

    pub fn list() -> Vec<Starter> {
        let entries = programs::read().unwrap_or_default();
        let shown = programs::shown(&entries);
        let windows = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into()).to_lowercase();
        let named = |value: &str, file: &str| match owner(file, &shown) {
            Some(e) => Starter { name: e.name.clone(), icon: Some(e.id.clone()), background: false },
            None => Starter { name: readable(value, file), icon: None, background: false },
        };
        let mut out = vec![];

        let places = [
            (HKEY_CURRENT_USER, 0, "Run"),
            (HKEY_LOCAL_MACHINE, KEY_WOW64_64KEY, "Run"),
            (HKEY_LOCAL_MACHINE, KEY_WOW64_32KEY, "Run32"),
        ];
        for (root, view, switch) in places {
            let Ok(run) = Key::open(root, RUN, view) else { continue };
            // The switches of both views are in the 64-bit one.
            let switches = Key::open(root, &format!("{APPROVED}\\{switch}"), if view == 0 { 0 } else { KEY_WOW64_64KEY }).ok();
            for value in run.values() {
                let command = run.text(&value);
                let file = program(&command);
                let on = approved(switches.as_ref().and_then(|s| s.bytes(&value)).as_deref());
                if on && !file.is_empty() && !file.to_lowercase().starts_with(&windows) {
                    out.push(named(&value, file));
                }
            }
        }
        for (dir, root, view) in crate::folders::startup().into_iter().zip([(HKEY_CURRENT_USER, 0), (HKEY_LOCAL_MACHINE, KEY_WOW64_64KEY)]).filter_map(|(d, (r, v))| Some((d?, r, v))) {
            let switches = Key::open(root, &format!("{APPROVED}\\StartupFolder"), view).ok();
            for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                let on = approved(switches.as_ref().and_then(|s| s.bytes(&name)).as_deref());
                if on && !name.eq_ignore_ascii_case("desktop.ini") {
                    out.push(Starter { name: name.rsplit_once('.').map_or(name.as_str(), |(s, _)| s).into(), icon: None, background: false });
                }
            }
        }
        // Apps from the store. 2 is turned on, and 4 is turned on by the administrator.
        for family in Key::open(HKEY_CURRENT_USER, PACKAGES, 0).map(|k| k.children()).unwrap_or_default() {
            let Ok(app) = Key::open(HKEY_CURRENT_USER, &format!("{PACKAGES}\\{family}"), 0) else { continue };
            let on = app.children().iter().any(|task| Key::open(HKEY_CURRENT_USER, &format!("{PACKAGES}\\{family}\\{task}"), 0).is_ok_and(|t| matches!(t.number("State"), 2 | 4)));
            if on {
                out.push(Starter { name: package(&family).into(), icon: None, background: false });
            }
        }
        tidy(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_windows_entries() {
        assert_eq!(program(r#""C:\Program Files\App\app.exe" --hidden"#), r"C:\Program Files\App\app.exe");
        assert_eq!(program(r"C:\Program Files\App\App.EXE /min"), r"C:\Program Files\App\App.EXE");
        assert_eq!((program("rundll32 x,y"), program("")), ("rundll32", ""));
        assert!(approved(None) && approved(Some(&[2, 0])) && approved(Some(&[6])) && !approved(Some(&[3, 0, 0])) && !approved(Some(&[7])));
        assert_eq!(readable("Steam", r"C:\Steam\steam.exe"), "Steam");
        assert_eq!(readable("BrowserAutoLaunch_0123456789ABCDEF", r"C:\B\browser.exe"), "browser");
        assert_eq!((package("SpotifyAB.SpotifyMusic_zpdnekdrzrea0"), package("odd")), ("SpotifyMusic", "odd"));
    }
    #[test]
    fn lists_an_app_once() {
        let s = |name: &str, background| Starter { name: name.into(), icon: None, background };
        assert_eq!(tidy(vec![s("Zoom", true), s("docker", true), s("Docker", false)]), [s("Docker", false), s("Zoom", true)]);
    }
    #[cfg(target_os = "macos")]
    #[test]
    fn reads_mac_jobs() {
        use super::mac::*;
        use crate::apps::Glance;
        let read = |body: &str| {
            let text = format!(r#"<?xml version="1.0"?><plist version="1.0"><dict><key>Label</key><string>com.maker.tool.helper</string>{body}</dict></plist>"#);
            job(plist::from_bytes::<plist::Value>(text.as_bytes()).unwrap().as_dictionary().unwrap())
        };
        let program = "<key>ProgramArguments</key><array><string>/Applications/Tool.app/Contents/MacOS/x</string><string>-a</string></array>";
        let j = read(&format!("<key>RunAtLoad</key><true/>{program}")).unwrap();
        assert_eq!(j.program.to_str(), Some("/Applications/Tool.app/Contents/MacOS/x"));
        assert!(read(&format!("<key>KeepAlive</key><dict/>{program}")).is_some());
        assert!(read(&format!("<key>StartInterval</key><integer>3600</integer>{program}")).is_none());
        assert!(read(&format!("<key>RunAtLoad</key><true/><key>Disabled</key><true/>{program}")).is_none());

        let app = |path: &str, id: &str| Glance { path: path.into(), name: path.into(), id: id.into() };
        let apps = [app("/Applications/Other.app", "com.maker.other"), app("/Applications/Tool.app", "org.else")];
        assert_eq!(owner(&j, &apps).unwrap().id, "org.else");
        let elsewhere = Job { program: "/opt/x".into(), ..j };
        assert_eq!(owner(&elsewhere, &apps).unwrap().id, "com.maker.other");
        // Two apps of the same vendor leave it open.
        assert!(owner(&elsewhere, &[app("/a.app", "com.maker.a"), app("/b.app", "com.maker.b")]).is_none());
        assert!(labels("PID\tStatus\tLabel\n-\t0\tcom.docker.helper\n").contains("com.docker.helper"));
    }
    /// Prints what starts with this computer: `cargo test -p belly-core starts_here -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn starts_here() {
        println!("{:#?}", list());
    }
}
