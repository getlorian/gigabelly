//! Data of other programs that cannot be recreated: browser profiles, password vaults,
//! wallets, photo libraries, messages and notes. Removing it is allowed, but the user must be told before confirming.

use crate::diet::Plan;
use crate::guard::{home, inside, key};
use crate::running::CACHES;
use crate::tree::Tree;
use serde::Serialize;
use std::path::{Path, PathBuf, MAIN_SEPARATOR};

/// Ordered by how bad the loss is, the worst first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Sensitive {
    Wallet,
    Passwords,
    Photos,
    /// Messages and mail.
    Messages,
    /// Notes, contacts, calendars and reminders.
    Notes,
    Browser,
}
use Sensitive::*;

/// Folders relative to the home folder.
const IN_HOME: &[(&str, Sensitive)] = &[
    ("Library/Application Support/Google/Chrome", Browser),
    ("Library/Application Support/Google/Chrome Beta", Browser),
    ("Library/Application Support/Google/Chrome Canary", Browser),
    ("Library/Application Support/Chromium", Browser),
    ("Library/Application Support/BraveSoftware/Brave-Browser", Browser),
    ("Library/Application Support/Microsoft Edge", Browser),
    ("Library/Application Support/Vivaldi", Browser),
    ("Library/Application Support/Arc", Browser),
    ("Library/Application Support/com.operasoftware.Opera", Browser),
    ("Library/Application Support/Firefox", Browser),
    ("Library/Application Support/zen", Browser),
    ("Library/Safari", Browser),
    ("Library/Containers/com.apple.Safari", Browser),
    ("AppData/Local/Google/Chrome/User Data", Browser),
    ("AppData/Local/Google/Chrome Beta/User Data", Browser),
    ("AppData/Local/Google/Chrome SxS/User Data", Browser),
    ("AppData/Local/Chromium/User Data", Browser),
    ("AppData/Local/BraveSoftware/Brave-Browser/User Data", Browser),
    ("AppData/Local/Microsoft/Edge/User Data", Browser),
    ("AppData/Local/Vivaldi/User Data", Browser),
    ("AppData/Roaming/Opera Software", Browser),
    ("AppData/Roaming/Mozilla/Firefox", Browser),
    ("AppData/Roaming/zen", Browser),
    ("Library/Group Containers/2BUA8C4S2C.com.1password", Passwords),
    ("Library/Application Support/1Password", Passwords),
    ("Library/Application Support/Bitwarden", Passwords),
    ("Library/Containers/com.bitwarden.desktop", Passwords),
    ("Library/Application Support/KeePassXC", Passwords),
    ("AppData/Local/1Password", Passwords),
    ("AppData/Roaming/Bitwarden", Passwords),
    ("AppData/Roaming/KeePass", Passwords),
    ("AppData/Roaming/KeePassXC", Passwords),
    ("Library/Application Support/Bitcoin", Wallet),
    ("Library/Application Support/Exodus", Wallet),
    ("Library/Application Support/Ledger Live", Wallet),
    ("Library/Application Support/atomic", Wallet),
    ("Library/Ethereum/keystore", Wallet),
    ("AppData/Roaming/Bitcoin", Wallet),
    ("AppData/Local/Bitcoin", Wallet),
    ("AppData/Roaming/Electrum", Wallet),
    ("AppData/Roaming/Ethereum/keystore", Wallet),
    ("AppData/Local/Ethereum/keystore", Wallet),
    ("AppData/Roaming/Exodus", Wallet),
    ("AppData/Roaming/Ledger Live", Wallet),
    ("AppData/Roaming/atomic", Wallet),
    (".electrum", Wallet),
    (".ethereum/keystore", Wallet),
    (".config/solana", Wallet),
    ("Monero/wallets", Wallet),
    ("Library/Messages", Messages),
    ("Library/Mail", Messages),
    ("Library/Thunderbird", Messages),
    ("Library/Application Support/Signal", Messages),
    ("Library/Group Containers/group.net.whatsapp.WhatsApp.shared", Messages),
    ("Library/Group Containers/UBF8T346G9.Office/Outlook", Messages),
    ("AppData/Roaming/Thunderbird", Messages),
    ("AppData/Roaming/Signal", Messages),
    ("AppData/Local/Microsoft/Outlook", Messages),
    ("Library/Group Containers/group.com.apple.notes", Notes),
    ("Library/Group Containers/group.com.apple.reminders", Notes),
    ("Library/Group Containers/group.com.apple.calendar", Notes),
    ("Library/Calendars", Notes),
    ("Library/Application Support/AddressBook", Notes),
];

/// Recognizes a vault, wallet, photo library or mail archive by its name, wherever it is.
fn vault(name: &str) -> Option<Sensitive> {
    let ends = |e: &str| name.len() >= e.len() && name.as_bytes()[name.len() - e.len()..].eq_ignore_ascii_case(e.as_bytes());
    if name.eq_ignore_ascii_case("wallet.dat") {
        Some(Wallet)
    } else {
        const NAMES: &[(&str, Sensitive)] = &[
            (".kdbx", Passwords), (".opvault", Passwords), (".agilekeychain", Passwords), (".photoslibrary", Photos), (".lrlibrary", Photos),
            (".lrcat", Photos), (".aplibrary", Photos), (".migratedphotolibrary", Photos), (".pst", Messages),
        ];
        NAMES.iter().find(|(e, _)| ends(e)).map(|(_, s)| *s)
    }
}

type Found = Option<(Sensitive, String)>;

/// Keeps the worst find.
fn note(best: &mut Found, name: &str) {
    if let Some(s) = vault(name) {
        if best.as_ref().is_none_or(|(b, _)| s < *b) {
            *best = Some((s, name.to_string()));
        }
    }
}

/// Searches a folder on disk. Links are not followed.
fn search(dir: &Path, best: &mut Found) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        note(best, &e.file_name().to_string_lossy());
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            search(&e.path(), best);
        }
    }
}

pub struct Places {
    roots: Vec<(String, Sensitive)>,
}

impl Places {
    pub fn now() -> Self {
        home().map_or(Places { roots: vec![] }, |h| Self::for_home(&h))
    }

    /// Only folders that exist count, so that `Google` without Chrome is not reported.
    pub fn for_home(home: &Path) -> Self {
        let found = IN_HOME.iter().map(|(d, s)| (home.join(d), *s)).filter(|(d, _): &(PathBuf, _)| d.is_dir());
        Places { roots: found.map(|(d, s)| (key(&d), s)).collect() }
    }

    /// Returns what the path holds. A folder containing a sensitive folder also matches,
    /// a cache inside one does not. Vault files count anywhere. `mark` also searches for
    /// them inside folders.
    pub fn of(&self, path: &Path) -> Option<Sensitive> {
        let k = key(path);
        if let Some(s) = vault(k.rsplit(MAIN_SEPARATOR).next().unwrap_or(&k)) {
            return Some(s);
        }
        let holds = |root: &str| {
            inside(root, &k) || inside(&k, root) && !k[root.len()..].split(MAIN_SEPARATOR).any(|p| CACHES.contains(&p))
        };
        self.roots.iter().find(|(d, _)| holds(d)).map(|(_, s)| *s)
    }

    /// `tree` is the scan the plan was made from. A folder that is not in it, or that
    /// changed since, is searched on disk.
    pub fn mark(&self, plan: &mut Plan, tree: Option<&Tree>) {
        for i in &mut plan.items {
            i.sensitive = self.of(Path::new(&i.path));
            if !i.dir {
                continue;
            }
            let mut best = None;
            match (tree, i.id) {
                (Some(t), Some(id)) if !i.changed => t.walk(id, &mut |c, _| {
                    if c != id {
                        note(&mut best, t.name(c));
                    }
                    true
                }),
                _ => search(Path::new(&i.path), &mut best),
            }
            if let Some((s, name)) = best {
                i.sensitive = Some(i.sensitive.map_or(s, |known| known.min(s)));
                i.vault = Some(name);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn knows_what_does_not_come_back() {
        let d = tempfile::tempdir().unwrap();
        let h = d.path();
        for f in ["Library/Application Support/Google/Chrome/Default/Cache", "Library/Application Support/Bitwarden", "Library/Application Support/Microsoft", ".electrum/wallets", "Library/Messages/Attachments", "Library/Group Containers/group.com.apple.notes"] {
            std::fs::create_dir_all(h.join(f)).unwrap();
        }
        let on = Places::for_home(h);
        for (p, want) in [
            ("Library/Application Support/Google/Chrome", Some(Browser)),
            ("Library/Application Support/Google", Some(Browser)),
            ("Library/Application Support/Google/Chrome/Default", Some(Browser)),
            ("Library/Application Support/Google/Chrome/Default/Cache", None),
            ("Library/Application Support/Google/Chrome/Default/Code Cache/js", None),
            ("Library/Application Support/Google/Chrome2", None),
            ("Library/Application Support/Bitwarden/data.json", Some(Passwords)),
            ("Library/Application Support/Microsoft", None),
            ("Library/Application Support/Firefox", None),
            ("Library/Caches/Google/Chrome", None),
            (".electrum/wallets/default_wallet", Some(Wallet)),
            ("Documents/Family.KDBX", Some(Passwords)),
            ("old/wallet.dat", Some(Wallet)),
            ("Library/Messages/chat.db", Some(Messages)),
            ("Library/Group Containers/group.com.apple.notes", Some(Notes)),
            ("Pictures/Photos Library.photoslibrary", Some(Photos)),
            ("Pictures/Lightroom/Catalog.lrcat", Some(Photos)),
            ("Documents/notes.txt", None),
        ] {
            assert_eq!(on.of(&h.join(p)), want, "{p}");
        }
    }
}
