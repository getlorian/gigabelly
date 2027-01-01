//! Windows programs. They are listed from the registry and removed only by their own
//! registered uninstaller, as Windows Settings does. Their folders are never touched.
//!
//! Reading names, commands and ownership compiles everywhere, so that it is tested
//! everywhere. Windows paths are handled as text for the same reason.

/// One key below `...\CurrentVersion\Uninstall`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entry {
    /// Registry view and key name, such as `m64\{GUID}`.
    pub id: String,
    pub name: String,
    pub version: String,
    pub maker: String,
    pub command: String,
    pub icon: String,
    /// `InstallLocation`. Often empty, sometimes wrong.
    pub folder: String,
    /// `EstimatedSize`, in KB.
    pub kb: u64,
    pub msi: bool,
    pub no_remove: bool,
    /// A component or an update of something else.
    pub hidden: bool,
}

impl Entry {
    /// Whether Windows Settings would list it too.
    pub fn listed(&self) -> bool {
        !self.hidden && !self.name.is_empty() && (self.no_remove || !self.command.is_empty())
    }
    /// The key name of an MSI entry is its product code.
    fn product(&self) -> Option<&str> {
        self.id.rsplit('\\').next().filter(|k| self.msi && is_guid(k))
    }
}

/// Listed entries without repetitions. The same product can be registered in both the
/// 32-bit and the 64-bit view.
pub fn shown(all: &[Entry]) -> Vec<&Entry> {
    let mut out: Vec<&Entry> = vec![];
    for e in all.iter().filter(|e| e.listed()) {
        let same = |o: &&Entry| {
            o.name.eq_ignore_ascii_case(&e.name) && (!e.command.is_empty() && o.command.eq_ignore_ascii_case(&e.command) || e.product().is_some() && e.product() == o.product())
        };
        if !out.iter().any(same) {
            out.push(e);
        }
    }
    out
}

// Uninstall commands

#[derive(Debug, PartialEq, Eq)]
pub struct Launch {
    pub file: String,
    pub args: String,
}

/// `{8-4-4-4-12}` hexadecimal digits.
fn is_guid(s: &str) -> bool {
    s.len() == 38
        && s.bytes().enumerate().all(|(i, b)| match i {
            0 => b == b'{',
            37 => b == b'}',
            9 | 14 | 19 | 24 => b == b'-',
            _ => b.is_ascii_hexdigit(),
        })
}

/// `C:\...` only. Network paths would contact another computer.
fn on_drive(p: &str) -> bool {
    let b = p.as_bytes();
    b.len() > 3 && b[0].is_ascii_alphabetic() && &b[1..3] == b":\\"
}

/// Name of a program file without folder and `.exe`, in lower case.
fn stem(file: &str) -> String {
    let name = file.rsplit('\\').next().unwrap_or(file).to_lowercase();
    name.strip_suffix(".exe").unwrap_or(&name).to_string()
}

/// Splits an uninstall command into program and arguments. `system` is the System32
/// folder. `None` if it cannot be started directly: the program is missing, not given
/// by its full path, or a shell.
pub fn launch(e: &Entry, system: &str, exists: &dyn Fn(&str) -> bool) -> Option<Launch> {
    // Always the interactive removal: the registered command of an MSI package is often
    // the one that repairs or changes it.
    let msi = |code: &str| Launch { file: format!("{system}\\msiexec.exe"), args: format!("/X{code}") };
    if let Some(code) = e.product() {
        return Some(msi(code));
    }
    let (file, args) = split(&e.command, exists)?;
    let file = file.replace('/', "\\");
    match stem(&file).as_str() {
        "msiexec" => args.match_indices('{').find_map(|(i, _)| args.get(i..i + 38).filter(|g| is_guid(g))).map(msi),
        "cmd" | "powershell" | "pwsh" | "wscript" | "cscript" | "mshta" => None,
        // Usually registered without a folder.
        "rundll32" if !args.is_empty() => Some(Launch { file: format!("{system}\\rundll32.exe"), args: args.into() }),
        _ => (on_drive(&file) && file.to_lowercase().ends_with(".exe") && exists(&file)).then(|| Launch { file, args: args.into() }),
    }
}

fn split<'a>(command: &'a str, exists: &dyn Fn(&str) -> bool) -> Option<(&'a str, &'a str)> {
    let command = command.trim();
    if let Some(rest) = command.strip_prefix('"') {
        return rest.split_once('"').map(|(file, args)| (file.trim(), args.trim()));
    }
    let first = command.split(' ').next()?;
    if ["msiexec", "rundll32"].contains(&stem(first).as_str()) {
        return Some((first, command[first.len()..].trim()));
    }
    // Unquoted with spaces. A cut counts only behind an existing `.exe`, so that
    // `C:\Program.exe` is never tried for `C:\Program Files\...`.
    command
        .match_indices(' ')
        .map(|(i, _)| i)
        .chain([command.len()])
        .map(|i| (&command[..i], command[i..].trim()))
        .find(|(file, _)| file.to_lowercase().ends_with(".exe") && exists(file))
}

/// Splits `DisplayIcon` into file and index. A negative index is a resource id.
pub fn icon_place(s: &str) -> Option<(String, i32)> {
    let s = s.trim();
    let (file, index) = match s.rsplit_once(',') {
        Some((f, i)) if i.trim().parse::<i32>().is_ok() => (f, i.trim().parse().ok()?),
        _ => (s, 0),
    };
    let file = file.trim().trim_matches('"').replace('/', "\\");
    on_drive(&file).then_some((file, index))
}

/// Whether this file only sets up or removes a program. Its icon says little about it.
fn helper(file: &str) -> bool {
    let name = stem(file);
    ["unins", "setup", "install", "msiexec", "crash", "update", "redist", "helper", "report"].iter().any(|w| name.contains(w))
}

/// Key name of a product below `Installer\Products`: the digits of its code in another order.
pub fn packed(product: &str) -> Option<String> {
    if !is_guid(product) {
        return None;
    }
    let groups: Vec<&str> = product[1..product.len() - 1].split('-').collect();
    let mut out: String = groups[..3].iter().flat_map(|g| g.chars().rev()).collect();
    for pair in groups[3..].concat().as_bytes().chunks(2) {
        out.extend(pair.iter().rev().map(|&b| b as char));
    }
    Some(out.to_uppercase())
}

/// Replaces `%NAME%` with the value of the variable.
pub fn expand(s: &str, value: &dyn Fn(&str) -> Option<String>) -> String {
    match s.strip_prefix('%').and_then(|r| r.split_once('%')) {
        Some((name, rest)) => value(name).map_or_else(|| s.to_string(), |v| v + rest),
        None => s.to_string(),
    }
}

/// Icon locations in a shortcut file, best first: its own icon, then its target.
/// Format: MS-SHLLINK.
pub fn link_icons(b: &[u8]) -> Vec<(String, i32)> {
    read_link(b).unwrap_or_default()
}
fn read_link(b: &[u8]) -> Option<Vec<(String, i32)>> {
    let short = |at: usize| Some(u16::from_le_bytes(b.get(at..at.checked_add(2)?)?.try_into().ok()?) as usize);
    let long = |at: usize| Some(u32::from_le_bytes(b.get(at..at.checked_add(4)?)?.try_into().ok()?));
    const HEADER: u32 = 0x4c;
    if long(0)? != HEADER {
        return None;
    }
    let flags = long(0x14)?;
    let index = long(0x38)? as i32;
    let mut at = HEADER as usize;
    if flags & 1 != 0 {
        at += 2 + short(at)?;
    }
    let mut target = None;
    if flags & 2 != 0 {
        let info = b.get(at..at.checked_add(long(at)? as usize)?)?;
        if long(at + 8)? & 1 != 0 {
            // Newer files repeat the path in UTF-16. The other one uses the system code page.
            target = if long(at + 4)? >= 0x24 {
                let text = info.get(long(at + 28)? as usize..)?;
                let units: Vec<u16> = text.as_chunks::<2>().0.iter().map(|&u| u16::from_le_bytes(u)).take_while(|&u| u != 0).collect();
                Some(String::from_utf16_lossy(&units))
            } else {
                let text = info.get(long(at + 16)? as usize..)?;
                Some(String::from_utf8_lossy(text.split(|&c| c == 0).next()?).into_owned())
            };
        }
        at += info.len();
    }
    let mut out = vec![];
    // Description, relative path, working folder, arguments, icon.
    for bit in [4, 8, 0x10, 0x20, 0x40] {
        if flags & bit == 0 {
            continue;
        }
        let unicode = flags & 0x80 != 0;
        let len = short(at)? * if unicode { 2 } else { 1 };
        let text = b.get(at + 2..at + 2 + len)?;
        at += 2 + len;
        if bit == 0x40 {
            let units: Vec<u16> = text.as_chunks::<2>().0.iter().map(|&u| u16::from_le_bytes(u)).collect();
            out.push((if unicode { String::from_utf16_lossy(&units) } else { String::from_utf8_lossy(text).into_owned() }, index));
        }
    }
    out.extend(target.map(|t| (t, 0)));
    Some(out)
}

/// Whether a Start menu entry of this name opens `e`. "Blender 4.2" opens "Blender".
pub fn opens(shortcut: &str, e: &Entry) -> bool {
    let known = short_names(e);
    names(&Entry { name: shortcut.into(), version: e.version.clone(), ..Entry::default() }).iter().any(|n| known.contains(n))
}

/// The most likely main program among the `.exe` files of a folder, given with their sizes.
pub fn main_file<'a>(e: &Entry, files: &'a [(String, u64)]) -> Option<&'a str> {
    let plain = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).collect::<String>();
    let known: Vec<String> = short_names(e).iter().map(|n| plain(n)).collect();
    let rank = |(file, size): &(String, u64)| {
        let name = plain(&stem(file));
        (known.contains(&name), known.iter().any(|k| name.len() > 2 && (k.starts_with(&name) || name.starts_with(k.as_str()))), *size)
    };
    files.iter().filter(|(f, _)| !helper(f)).max_by_key(|f| rank(f)).map(|f| f.0.as_str())
}

// Folders

/// Folders that belong to more than one program.
const GENERAL: &[&str] = &[
    "program files", "program files (x86)", "common files", "programdata", "package cache", "windowsapps", "users", "public", "appdata", "local",
    "locallow", "roaming", "programs", "temp", "tmp", "desktop", "documents", "downloads", "games", "apps", "tools", "bin",
];

fn tidy(folder: &str) -> String {
    folder.trim().trim_matches('"').replace('/', "\\").trim_end_matches('\\').to_string()
}
fn within(path: &str, dir: &str) -> bool {
    path.strip_prefix(dir).is_some_and(|r| r.starts_with('\\'))
}

/// Returns `folder` if it can only belong to this program.
pub fn own_folder(e: &Entry, folder: &str, all: &[Entry]) -> Option<String> {
    let folder = tidy(folder);
    let low = folder.to_lowercase();
    let parts: Vec<&str> = low.split('\\').collect();
    let general = parts.len() < 2 || parts.iter().any(|p| p.is_empty() || *p == "..") || GENERAL.contains(parts.last()?) || parts[1] == "windows" || parts[1] == "users" && parts.len() < 4;
    let shared = all.iter().any(|o| o.id != e.id && o.listed() && !o.name.eq_ignore_ascii_case(&e.name) && tidy(&o.folder).to_lowercase() == low);
    (on_drive(&folder) && !general && !shared).then_some(folder)
}

/// Folders of other programs inside `folder`, such as games in a launcher's folder.
pub fn nested(folder: &str, all: &[Entry]) -> Vec<String> {
    let low = folder.to_lowercase();
    all.iter().map(|o| tidy(&o.folder)).filter(|f| within(&f.to_lowercase(), &low)).collect()
}

// Leftovers

/// Folder names in AppData that Windows or several programs share.
const SHARED: &[&str] = &[
    "microsoft", "windows", "packages", "programs", "temp", "common", "comms", "publishers", "virtualstore", "crashdumps", "diagnostics",
    "elevateddiagnostics", "history", "connecteddevicesplatform", "d3dscache", "data", "cache", "logs", "update", "updater", "default", "user data",
];
/// Makers whose folder is never treated as belonging to a single program.
const MAKERS: &[&str] = &["google", "adobe", "mozilla", "apple", "apple computer", "intel", "amd", "nvidia", "nvidia corporation", "jetbrains"];

fn usable(name: &str) -> bool {
    name.chars().count() > 2 && !name.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|']) && !SHARED.contains(&name)
}

/// Tells whether a word at the end of a name is a version, an architecture or a language.
fn noise(word: &str, version: &str, bracket: bool) -> bool {
    let version = version.to_lowercase();
    let number = word.strip_prefix('v').unwrap_or(word);
    let digits = !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit());
    let dotted = number.contains('.') && number.starts_with(|c: char| c.is_ascii_digit()) && number.bytes().all(|b| b.is_ascii_digit() || b == b'.');
    let language = word.split_once('-').is_some_and(|(a, b)| a.len() == 2 && (2..5).contains(&b.len()) && word.bytes().all(|b| b.is_ascii_alphabetic() || b == b'-'));
    ["x64", "x86", "x86_64", "x86-64", "amd64", "arm64", "win64", "win32", "64-bit", "32-bit", "64bit", "32bit", "version", "-"].contains(&word)
        || dotted
        || !word.is_empty() && word == version
        || digits && (version == number || version.starts_with(&format!("{number}.")))
        || bracket && (language || word == "user" || word == "bit" || word == "64" || word == "32")
}

/// The name in lower case, then without version and architecture, one step at a time.
fn names(e: &Entry) -> Vec<String> {
    let mut name = e.name.trim().to_lowercase();
    let mut out = vec![];
    while !name.is_empty() {
        out.push(name.clone());
        let cut = match name.strip_suffix(')').and_then(|n| n.rsplit_once('(')) {
            Some((before, inner)) if inner.split([' ', ',', '/']).filter(|w| !w.is_empty()).all(|w| noise(w, &e.version, true)) => before,
            Some(_) => break,
            None => match name.rsplit_once(' ') {
                Some((before, word)) if noise(word, &e.version, false) => before,
                _ => break,
            },
        };
        name = cut.trim_end_matches([' ', ',', '-']).to_string();
    }
    out
}

/// The maker in lower case, also without its legal form: "valve corporation", "valve".
fn makers(e: &Entry) -> Vec<String> {
    const FORMS: &[&str] = &[
        "inc", "inc.", "llc", "ltd", "ltd.", "limited", "gmbh", "ag", "corp", "corp.", "corporation", "co", "co.", "company", "ab", "as", "a.s.", "oy", "bv", "b.v.",
        "sa", "s.a.", "sas", "srl", "s.r.l.", "s.r.o.", "pty", "a.ş.",
    ];
    let mut maker = e.maker.trim().to_lowercase();
    let mut out = vec![];
    while !maker.is_empty() {
        out.push(maker.clone());
        let Some((before, _)) = maker.rsplit_once([' ', ',']).filter(|(_, word)| FORMS.contains(word)) else { break };
        maker = before.trim_end_matches([' ', ',']).to_string();
    }
    out
}

/// Names the program may use inside the folder of its maker. "Google Chrome" by Google
/// is `Google\Chrome`.
fn short_names(e: &Entry) -> Vec<String> {
    let all = names(e);
    let cut: Vec<String> = makers(e).iter().flat_map(|m| all.iter().filter_map(move |n| n.strip_prefix(m.as_str())?.strip_prefix(' '))).map(String::from).collect();
    [all, cut].concat()
}

/// Whether a folder of this name in AppData belongs to `e`. `maker` is the folder around
/// it, if it is not AppData itself.
pub fn belongs(maker: Option<&str>, folder: &str, e: &Entry) -> bool {
    let folder = folder.to_lowercase();
    if !usable(&folder) {
        return false;
    }
    match maker.map(str::to_lowercase) {
        None => names(e).contains(&folder) && !MAKERS.contains(&folder.as_str()),
        Some(m) => usable(&m) && makers(e).contains(&m) && short_names(e).contains(&folder),
    }
}

/// Whether an installed program could use this folder. Errs toward yes.
pub fn could_own(maker: Option<&str>, folder: &str, path: &str, e: &Entry) -> bool {
    let (folder, path) = (folder.to_lowercase(), path.to_lowercase());
    let hit = |n: &String| n.strip_prefix(folder.as_str()).is_some_and(|r| r.is_empty() || r.starts_with(' '));
    let home = tidy(&e.folder).to_lowercase();
    short_names(e).iter().any(hit)
        // A folder named after a maker may hold the files of all its programs.
        || maker.is_none() && makers(e).iter().any(hit)
        || !home.is_empty() && (home == path || within(&home, &path) || within(&path, &home))
}

/// Splits the path of a leftover into the folder of the maker, if any, and its name.
fn place(path: &str) -> Option<(Option<&str>, &str)> {
    let mut parts = path.rsplit('\\');
    let (folder, around) = (parts.next()?, parts.next()?);
    let top = ["roaming", "local", "locallow"].contains(&around.to_lowercase().as_str());
    Some(((!top).then_some(around), folder))
}

/// Whether nothing in `installed` could own the leftover at `path`.
pub fn unclaimed(path: &str, installed: &[Entry]) -> bool {
    place(path).is_some_and(|(maker, folder)| !installed.iter().any(|e| could_own(maker, folder, path, e)))
}

#[cfg(windows)]
pub use sys::{file_icon, gone, glance, icon, leftovers, list, read, uninstall, Removing};

/// Elsewhere there is no list, so none of these is ever asked about a real program.
#[cfg(not(windows))]
mod none {
    use super::Entry;
    use crate::{apps::Part, guard::Guard, Appetite};
    pub struct Removing {
        pub entry: Entry,
    }
    impl Removing {
        pub fn open(&self) -> bool {
            false
        }
    }
    pub fn read() -> Option<Vec<Entry>> {
        None
    }
    pub fn gone(_: &Entry) -> bool {
        false
    }
    pub fn leftovers(_: &Entry, _: &Guard, _: Appetite) -> Vec<Part> {
        vec![]
    }
    pub fn uninstall(_: &Entry, _: &Guard, _: isize) -> std::io::Result<Option<Removing>> {
        Err(std::io::ErrorKind::Unsupported.into())
    }
}
#[cfg(windows)]
pub(crate) use sys::Key;
#[cfg(not(windows))]
pub use none::*;

#[cfg(windows)]
mod sys {
    use super::*;
    use crate::apps::{next_key, App, Apps, Glance, Part, What};
    use crate::guard::{home, open_in, Guard, Refusal, Stamp};
    use crate::scan::strip_verbatim;
    use crate::trouble::named;
    use crate::{scan, Appetite, Progress, ScanOptions};
    use std::io;
    use std::path::{Path, PathBuf};
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::*;
    use windows_sys::Win32::System::Registry::*;

    const UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";
    /// 64-bit and 32-bit view of the computer, then the user, who has only one view.
    const VIEWS: [(&str, HKEY, u32); 3] = [("m64", HKEY_LOCAL_MACHINE, KEY_WOW64_64KEY), ("m32", HKEY_LOCAL_MACHINE, KEY_WOW64_32KEY), ("u", HKEY_CURRENT_USER, 0)];

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }

    pub(crate) struct Key(HKEY);
    impl Drop for Key {
        fn drop(&mut self) {
            // SAFETY: opened by `open` and closed once.
            unsafe { RegCloseKey(self.0) };
        }
    }
    impl Key {
        pub(crate) fn open(root: HKEY, path: &str, view: u32) -> Result<Key, WIN32_ERROR> {
            let mut key = null_mut();
            // SAFETY: NUL-terminated path and a valid out-pointer.
            match unsafe { RegOpenKeyExW(root, wide(path).as_ptr(), 0, KEY_READ | view, &mut key) } {
                ERROR_SUCCESS => Ok(Key(key)),
                e => Err(e),
            }
        }
        pub(crate) fn children(&self) -> Vec<String> {
            let mut out = vec![];
            // Key names have at most 255 characters.
            let mut buf = [0u16; 256];
            for i in 0.. {
                let mut len = buf.len() as u32;
                // SAFETY: buffer and length belong together; the other pointers may be null.
                if unsafe { RegEnumKeyExW(self.0, i, buf.as_mut_ptr(), &mut len, null(), null_mut(), null_mut(), null_mut()) } != ERROR_SUCCESS {
                    break;
                }
                out.push(String::from_utf16_lossy(&buf[..len as usize]));
            }
            out
        }
        /// Names of the values, up to 255 characters long.
        pub(crate) fn values(&self) -> Vec<String> {
            let mut out = vec![];
            let mut buf = [0u16; 256];
            for i in 0.. {
                let mut len = buf.len() as u32;
                // SAFETY: buffer and length belong together; the other pointers may be null.
                match unsafe { RegEnumValueW(self.0, i, buf.as_mut_ptr(), &mut len, null(), null_mut(), null_mut(), null_mut()) } {
                    ERROR_SUCCESS => out.push(String::from_utf16_lossy(&buf[..len as usize])),
                    ERROR_MORE_DATA => {}
                    _ => break,
                }
            }
            out
        }
        /// A binary value of at most 64 bytes.
        pub(crate) fn bytes(&self, value: &str) -> Option<Vec<u8>> {
            let mut buf = [0u8; 64];
            let mut len = buf.len() as u32;
            // SAFETY: `len` is the size of the buffer.
            let e = unsafe { RegGetValueW(self.0, null(), wide(value).as_ptr(), RRF_RT_REG_BINARY, null_mut(), buf.as_mut_ptr().cast(), &mut len) };
            (e == ERROR_SUCCESS).then(|| buf[..len as usize].to_vec())
        }
        /// Expands environment variables where the type says so.
        pub(crate) fn text(&self, value: &str) -> String {
            let name = wide(value);
            let mut buf = vec![0u16; 1024];
            loop {
                let mut bytes = (buf.len() * 2) as u32;
                // SAFETY: `bytes` is the size of the buffer.
                match unsafe { RegGetValueW(self.0, null(), name.as_ptr(), RRF_RT_REG_SZ, null_mut(), buf.as_mut_ptr().cast(), &mut bytes) } {
                    ERROR_SUCCESS => {
                        let end = buf.iter().position(|&u| u == 0).unwrap_or(buf.len());
                        return String::from_utf16_lossy(&buf[..end]).trim().to_string();
                    }
                    ERROR_MORE_DATA if buf.len() < 1 << 16 => buf = vec![0; buf.len() * 4],
                    _ => return String::new(),
                }
            }
        }
        pub(crate) fn number(&self, value: &str) -> u64 {
            let (mut n, mut bytes) = (0u32, 4u32);
            // SAFETY: a DWORD fits into `n`.
            let e = unsafe { RegGetValueW(self.0, null(), wide(value).as_ptr(), RRF_RT_REG_DWORD, null_mut(), (&raw mut n).cast(), &mut bytes) };
            if e == ERROR_SUCCESS { n.into() } else { 0 }
        }
        fn entry(&self, id: String) -> Entry {
            let update = ["Update", "Hotfix", "Security Update", "Update Rollup", "Service Pack"].contains(&self.text("ReleaseType").as_str());
            Entry {
                id,
                name: self.text("DisplayName"),
                version: self.text("DisplayVersion"),
                maker: self.text("Publisher"),
                command: self.text("UninstallString"),
                icon: self.text("DisplayIcon"),
                folder: self.text("InstallLocation"),
                kb: self.number("EstimatedSize"),
                msi: self.number("WindowsInstaller") == 1,
                no_remove: self.number("NoRemove") == 1,
                hidden: self.number("SystemComponent") == 1 || update || !self.text("ParentKeyName").is_empty() || !self.text("ParentDisplayName").is_empty(),
            }
        }
    }

    /// Every entry, hidden ones included. `None` if the main list cannot be read.
    pub fn read() -> Option<Vec<Entry>> {
        let mut out = vec![];
        for (tag, root, view) in VIEWS {
            let list = match Key::open(root, UNINSTALL, view) {
                Ok(k) => k,
                Err(_) if tag == "m64" => return None,
                Err(_) => continue,
            };
            for name in list.children() {
                if let Ok(k) = Key::open(root, &format!("{UNINSTALL}\\{name}"), view) {
                    out.push(k.entry(format!("{tag}\\{name}")));
                }
            }
        }
        Some(out)
    }
    fn read_one(id: &str) -> Result<Entry, WIN32_ERROR> {
        let (tag, name) = id.split_once('\\').ok_or(ERROR_FILE_NOT_FOUND)?;
        let (_, root, view) = VIEWS.into_iter().find(|v| v.0 == tag).ok_or(ERROR_FILE_NOT_FOUND)?;
        Ok(Key::open(root, &format!("{UNINSTALL}\\{name}"), view)?.entry(id.into()))
    }

    /// True only if the entry is certainly gone. Some uninstallers leave an empty key.
    pub fn gone(e: &Entry) -> bool {
        match read_one(&e.id) {
            Ok(now) => now.name.is_empty() && now.command.is_empty(),
            Err(code) => code == ERROR_FILE_NOT_FOUND,
        }
    }

    pub fn glance() -> Vec<Glance> {
        shown(&read().unwrap_or_default()).into_iter().map(|e| Glance { path: PathBuf::from(&e.id), name: e.name.clone(), id: String::new() }).collect()
    }

    /// Folder of the program with 8.3 names resolved, if it exists.
    fn folder(e: &Entry, all: &[Entry]) -> Option<PathBuf> {
        let dir = own_folder(e, &e.folder, all)?;
        let dir = strip_verbatim(std::fs::canonicalize(dir).ok()?);
        // The registered path may have been a link to a shared folder.
        (dir.is_dir() && own_folder(e, dir.to_str()?, all).is_some()).then_some(dir)
    }
    /// Like `folder`, or the folder its uninstaller or icon is in. Not for sizes: that
    /// may be a subfolder.
    fn workplace(e: &Entry, all: &[Entry]) -> Option<PathBuf> {
        folder(e, all).or_else(|| {
            let files = [launch(e, &system(), &is_file).map(|l| l.file), icon_place(&e.icon).map(|i| i.0)];
            files.into_iter().flatten().find_map(|f| {
                let guess = Entry { folder: f.rsplit_once('\\')?.0.into(), ..e.clone() };
                folder(&guess, all)
            })
        })
    }

    fn measure(dir: &Path, appetite: Appetite, skip: Vec<PathBuf>) -> Option<(u64, u32)> {
        let t = scan(&ScanOptions { root: dir.into(), appetite, skip }, &Progress::default()).ok()?;
        Some((t.node(0).size, t.node(0).files))
    }

    fn locked(e: &Entry, dir: Option<&Path>, guard: &Guard) -> Option<Refusal> {
        if e.no_remove {
            return Some(Refusal::NoRemove);
        }
        // All of `Program Files` is off limits for the trash. Only the user's own list
        // matters for an uninstaller.
        dir.and_then(|d| guard.check_location(d).err()).filter(|r| *r == Refusal::Kept)
    }

    pub fn list(guard: &Guard, appetite: Appetite, tell: &dyn Fn(u64, u64)) -> Apps {
        let all = read().unwrap_or_default();
        let shown = shown(&all);
        let mut apps: Vec<App> = shown
            .iter()
            .enumerate()
            .map(|(i, e)| {
                tell(i as u64, shown.len() as u64);
                let dir = folder(e, &all);
                let measured = dir.as_deref().filter(|_| e.kb == 0).and_then(|d| {
                    measure(d, appetite, nested(d.to_str()?, &all).into_iter().map(PathBuf::from).collect())
                });
                let (size, files) = measured.unwrap_or((e.kb * 1024, 0));
                let workplace = dir.or_else(|| workplace(e, &all));
                let part = Part {
                    key: next_key(), what: What::Program, size, files, risky: false,
                    stamp: Stamp::default(), app: None, path: workplace.clone().unwrap_or_default(),
                };
                App {
                    id: e.id.clone(), name: e.name.clone(), used: None,
                    maker: Some(e.maker.clone()).filter(|m| !m.is_empty()),
                    version: Some(e.version.clone()).filter(|v| !v.is_empty()),
                    locked: locked(e, workplace.as_deref(), guard),
                    parts: vec![part], entry: Some((*e).clone()), store: None, managed: None,
                }
            })
            .collect();
        apps.sort_by_key(|a| std::cmp::Reverse(a.parts[0].size));
        Apps { apps, orphans: vec![] }
    }

    /// Folders a removed program left in AppData. Empty unless its entry is gone and
    /// nothing else that is installed could own them.
    pub fn leftovers(e: &Entry, guard: &Guard, appetite: Appetite) -> Vec<Part> {
        let Some(installed) = read().filter(|_| gone(e)) else { return vec![] };
        let folders = |dir: &Path| -> Vec<(PathBuf, String)> {
            let all = std::fs::read_dir(dir).into_iter().flatten().flatten();
            // Links are not folders here, so they are not followed.
            all.filter(|f| f.file_type().is_ok_and(|t| t.is_dir())).filter_map(|f| Some((f.path(), f.file_name().into_string().ok()?))).collect()
        };
        let mut found = vec![];
        for top in roots() {
            for (path, name) in folders(&top) {
                if makers(e).contains(&name.to_lowercase()) {
                    found.extend(folders(&path).into_iter().filter(|(_, n)| belongs(Some(&name), n, e)).map(|f| f.0));
                }
                if belongs(None, &name, e) {
                    found.push(path);
                }
            }
        }
        // A folder that is taken as a whole covers what was found inside it.
        let whole = found.clone();
        found.retain(|p| !whole.iter().any(|w| w != p && p.starts_with(w)));
        let mut parts: Vec<Part> = found
            .into_iter()
            .filter(|p| unclaimed(&p.to_string_lossy(), &installed) && guard.check_location(p).is_ok())
            .filter_map(|path| {
                let stamp = Stamp::of(&path).ok()?;
                let (size, files) = measure(&path, appetite, vec![])?;
                // Matched by name only, so never preselected.
                Some(Part { key: next_key(), what: What::Data, size, files, risky: true, stamp, app: None, path })
            })
            .collect();
        parts.sort_by_key(|p| std::cmp::Reverse(p.size));
        parts
    }
    fn roots() -> Vec<PathBuf> {
        let home = home();
        let known = |var: &str, usual: &str| {
            std::env::var_os(var).map(PathBuf::from).filter(|p| p.is_absolute()).or_else(|| Some(home.as_ref()?.join(usual)))
        };
        let low = home.as_ref().map(|h| h.join(r"AppData\LocalLow"));
        [known("APPDATA", r"AppData\Roaming"), known("LOCALAPPDATA", r"AppData\Local"), low].into_iter().flatten().collect()
    }

    fn system() -> String {
        let mut buf = [0u16; 260];
        // SAFETY: the buffer is as long as stated.
        let n = unsafe { windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW(buf.as_mut_ptr(), buf.len() as u32) } as usize;
        if (1..buf.len()).contains(&n) { String::from_utf16_lossy(&buf[..n]) } else { r"C:\Windows\System32".into() }
    }
    fn is_file(p: &str) -> bool {
        on_drive(p) && Path::new(p).is_file()
    }

    /// A started uninstaller.
    pub struct Removing {
        pub entry: Entry,
        /// Null if the system reported no process.
        process: HANDLE,
    }
    // SAFETY: a process handle may be used and closed on any thread.
    unsafe impl Send for Removing {}
    impl Drop for Removing {
        fn drop(&mut self) {
            if !self.process.is_null() {
                // SAFETY: owned by this struct.
                unsafe { CloseHandle(self.process) };
            }
        }
    }
    impl Removing {
        /// Whether the started process still runs. Many uninstallers continue in a second
        /// process, so `false` does not mean finished.
        pub fn open(&self) -> bool {
            // SAFETY: the handle is valid until dropped.
            !self.process.is_null() && unsafe { windows_sys::Win32::System::Threading::WaitForSingleObject(self.process, 0) } == WAIT_TIMEOUT
        }
    }

    /// Starts the registered uninstaller with its own window. `known` is the entry the
    /// user saw, `window` the owner for the elevation prompt. `None` if that prompt was
    /// declined.
    pub fn uninstall(known: &Entry, guard: &Guard, window: isize) -> io::Result<Option<Removing>> {
        let changed = || named("stale_plan", "the registry entry has changed");
        let all = read().ok_or_else(changed)?;
        let e = all.iter().find(|e| *e == known).ok_or_else(changed)?;
        let dir = workplace(e, &all);
        match locked(e, dir.as_deref(), guard) {
            Some(Refusal::Kept) => return Err(named("app_kept", "on the hands-off list")),
            Some(_) => return Err(named("no_uninstaller", "registered as not removable")),
            None => {}
        }
        let command = launch(e, &system(), &is_file).ok_or_else(|| named("no_uninstaller", "the uninstall command cannot be started"))?;
        if dir.is_some_and(|d| open_in(&d)) {
            return Err(named("app_running", "the program is running"));
        }
        let entry = e.clone();
        // COM is set up per thread, so the call gets its own.
        let job = std::thread::spawn(move || start(&command, window).map(|p| p.map(|process| Removing { entry, process: process.0 })));
        job.join().map_err(|_| io::Error::other("the uninstaller could not be started"))?
    }

    struct Process(HANDLE);
    fn start(command: &Launch, window: isize) -> io::Result<Option<Process>> {
        use windows_sys::Win32::System::Com::*;
        use windows_sys::Win32::UI::{Shell::*, WindowsAndMessaging::SW_SHOWNORMAL};
        let (file, args) = (wide(&command.file), wide(&command.args));
        // Not the program's own folder: a working folder cannot be deleted.
        let place = wide(&system());
        // SAFETY: zeroed is a valid initial state, and all strings outlive the call.
        // CoUninitialize runs only after a successful CoInitializeEx.
        unsafe {
            let mut info: SHELLEXECUTEINFOW = std::mem::zeroed();
            info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
            // NOASYNC: this thread ends right after the call.
            info.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI;
            info.hwnd = window as HWND;
            info.lpFile = file.as_ptr();
            info.lpParameters = args.as_ptr();
            info.lpDirectory = place.as_ptr();
            info.nShow = SW_SHOWNORMAL;
            let com = CoInitializeEx(null(), (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32);
            let ok = ShellExecuteExW(&mut info);
            let error = io::Error::last_os_error();
            if com >= 0 {
                CoUninitialize();
            }
            match (ok, error.raw_os_error().map(|c| c as u32)) {
                (0, Some(ERROR_CANCELLED)) => Ok(None),
                (0, _) => Err(error),
                _ => Ok(Some(Process(info.hProcess))),
            }
        }
    }

    /// Icon of a listed program as PNG. Many entries name no icon, or a file that is gone.
    pub fn icon(id: &str) -> Option<Vec<u8>> {
        let e = read_one(id).ok()?;
        let (last, first): (Vec<_>, Vec<_>) = icon_place(&e.icon).into_iter().partition(|(f, _)| helper(f));
        let draw = |(file, index): (String, i32)| {
            let file = Some(file).filter(|f| is_file(f))?;
            picture(&file, index).or_else(|| picture(&file, 0).filter(|_| index != 0))
        };
        first.into_iter().find_map(draw)
            .or_else(|| product_icon(&e).and_then(draw))
            .or_else(|| shortcut_icons(&e).into_iter().find_map(draw))
            .or_else(|| draw((program_in_folder(&e)?, 0)))
            .or_else(|| last.into_iter().find_map(draw))
    }

    /// Icon of a program file as PNG.
    pub fn file_icon(file: &Path) -> Option<Vec<u8>> {
        file.to_str().map(|f| f.replace('/', "\\")).filter(|f| is_file(f)).and_then(|f| picture(&f, 0))
    }

    /// Windows Installer keeps the icon of a product apart from the uninstall entry.
    fn product_icon(e: &Entry) -> Option<(String, i32)> {
        let key = packed(e.product()?)?;
        [(HKEY_LOCAL_MACHINE, r"Software\Classes\Installer\Products", KEY_WOW64_64KEY), (HKEY_CURRENT_USER, r"Software\Microsoft\Installer\Products", 0)]
            .into_iter()
            .find_map(|(root, path, view)| icon_place(&Key::open(root, &format!("{path}\\{key}"), view).ok()?.text("ProductIcon")))
    }

    fn shortcut_icons(e: &Entry) -> Vec<(String, i32)> {
        let menus = ["ProgramData", "APPDATA"].into_iter().filter_map(std::env::var_os);
        menus
            .flat_map(|m| files_in(&PathBuf::from(m).join(r"Microsoft\Windows\Start Menu\Programs"), "lnk", 2))
            .filter(|p| p.file_stem().and_then(|s| s.to_str()).is_some_and(|s| opens(s, e)))
            .filter_map(|p| std::fs::read(p).ok())
            .flat_map(|b| link_icons(&b))
            .filter_map(|(file, index)| Some((icon_place(&expand(&file, &|v| std::env::var(v).ok()))?.0, index)))
            .filter(|(f, _)| !helper(f))
            .collect()
    }

    fn program_in_folder(e: &Entry) -> Option<String> {
        let dir = workplace(e, &read()?)?;
        let sized = |p: PathBuf| Some((p.to_str()?.to_string(), p.metadata().ok()?.len()));
        let files: Vec<_> = files_in(&dir, "exe", 2).into_iter().filter_map(sized).collect();
        main_file(e, &files).map(String::from)
    }

    /// Files with this extension, down to `depth` folders below `dir`.
    fn files_in(dir: &Path, extension: &str, depth: usize) -> Vec<PathBuf> {
        let mut out = vec![];
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = entry.path();
            match entry.file_type() {
                Ok(t) if t.is_dir() && depth > 0 => out.extend(files_in(&path, extension, depth - 1)),
                Ok(t) if t.is_file() && path.extension().is_some_and(|e| e.eq_ignore_ascii_case(extension)) => out.push(path),
                _ => {}
            }
        }
        out
    }

    /// One icon of a file as PNG.
    fn picture(file: &str, index: i32) -> Option<Vec<u8>> {
        use windows_sys::Win32::Graphics::Gdi::*;
        use windows_sys::Win32::UI::WindowsAndMessaging::*;
        const SIDE: i32 = 256;
        // The API reads a buffer of exactly MAX_PATH units.
        let mut path = [0u16; 260];
        let name = wide(file);
        path.get_mut(..name.len())?.copy_from_slice(&name);
        let pixels = |bitmap: HBITMAP| {
            // SAFETY: a zeroed header is valid once filled in, and the buffer holds
            // SIDE x SIDE pixels of 4 bytes. Negative height means top row first.
            unsafe {
                let mut info: BITMAPINFO = std::mem::zeroed();
                info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
                (info.bmiHeader.biWidth, info.bmiHeader.biHeight) = (SIDE, -SIDE);
                (info.bmiHeader.biPlanes, info.bmiHeader.biBitCount) = (1, 32);
                let mut out = vec![0u8; (SIDE * SIDE * 4) as usize];
                let dc = CreateCompatibleDC(null_mut());
                let rows = GetDIBits(dc, bitmap, 0, SIDE as u32, out.as_mut_ptr().cast(), &mut info, DIB_RGB_COLORS);
                DeleteDC(dc);
                (rows == SIDE).then_some(out)
            }
        };
        // SAFETY: every handle is checked before use and released once.
        let (color, mask) = unsafe {
            let mut icon = null_mut();
            PrivateExtractIconsW(path.as_ptr(), index, SIDE, SIDE, &mut icon, null_mut(), 1, 0);
            if icon.is_null() {
                return None;
            }
            let mut info: ICONINFO = std::mem::zeroed();
            let ok = GetIconInfo(icon, &mut info);
            DestroyIcon(icon);
            if ok == 0 {
                return None;
            }
            let out = (Some(info.hbmColor).filter(|c| !c.is_null()).and_then(pixels), pixels(info.hbmMask));
            for b in [info.hbmColor, info.hbmMask] {
                if !b.is_null() {
                    DeleteObject(b);
                }
            }
            out
        };
        let mut px = color?;
        // Icons without an alpha channel keep their shape in the mask: black is opaque.
        if px.as_chunks::<4>().0.iter().all(|p| p[3] == 0) {
            for (p, m) in px.as_chunks_mut::<4>().0.iter_mut().zip(mask?.as_chunks::<4>().0) {
                p[3] = if m[0] == 0 { 255 } else { 0 };
            }
        }
        px.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p.swap(0, 2));
        let mut png = std::io::Cursor::new(vec![]);
        image::RgbaImage::from_raw(SIDE as u32, SIDE as u32, px)?.write_to(&mut png, image::ImageFormat::Png).ok()?;
        Some(png.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, version: &str, maker: &str) -> Entry {
        Entry { id: format!("u\\{name}"), name: name.into(), version: version.into(), maker: maker.into(), command: "x".into(), ..Entry::default() }
    }
    fn command(s: &str) -> Entry {
        Entry { command: s.into(), ..entry("Thing", "1", "Maker") }
    }

    #[test]
    fn uninstall_commands() {
        const CODE: &str = "{90160000-008C-0000-1000-0000000FF1CE}";
        let files = [r"C:\Program Files\Foo Bar\unins000.exe", r"C:\Apps\foo.exe\un.exe", r"C:\Program.exe", r"C:\Windows\System32\cmd.exe", r"C:\x\un.bat"];
        let exists = |p: &str| files.iter().any(|f| f.eq_ignore_ascii_case(p));
        let run = |s: &str| launch(&command(s), r"C:\Windows\System32", &exists).map(|l| (l.file, l.args));
        let to = |f: &str, a: &str| Some((f.to_string(), a.to_string()));
        let foo = r"C:\Program Files\Foo Bar\unins000.exe";
        assert_eq!(run(r#""C:\Program Files\Foo Bar\unins000.exe" /LOG "a b""#), to(foo, r#"/LOG "a b""#));
        assert_eq!(run(r"C:\Program Files\Foo Bar\unins000.exe /x C:\Program.exe"), to(foo, r"/x C:\Program.exe"));
        assert_eq!(run(r"  C:\Program Files\Foo Bar\unins000.exe "), to(foo, ""));
        assert_eq!(run(r"C:\Apps\foo.exe\un.exe -u"), to(r"C:\Apps\foo.exe\un.exe", "-u"));
        let msi = to(r"C:\Windows\System32\msiexec.exe", &format!("/X{CODE}"));
        for s in [format!("MsiExec.exe /I{CODE}"), format!("msiexec /x {CODE} /qn"), format!(r#""C:\Windows\SysWOW64\MsiExec.exe" /X{CODE}"#)] {
            assert_eq!(run(&s), msi, "{s}");
        }
        assert_eq!(run("rundll32.exe dfshim.dll,ShArpMaintain a.application, Culture=neutral"), to(r"C:\Windows\System32\rundll32.exe", "dfshim.dll,ShArpMaintain a.application, Culture=neutral"));
        for no in [
            "", "\"", r#""C:\Gone\un.exe" /S"#, r"C:\Gone Too\un.exe", "un.exe", r"..\un.exe", "msiexec /x thing", "msiexec /x {9016", "rundll32", r"\\server\share\un.exe",
            r"C:\Windows\System32\cmd.exe /c del x", r"C:\x\un.bat", "msiexec é{90160000-008C-0000-1000-0000000FF1Cé}",
        ] {
            assert_eq!(run(no), None, "{no}");
        }
        // The product code of the key wins over whatever the command says.
        let e = Entry { id: format!("m64\\{CODE}"), msi: true, ..command(r#""C:\Gone\un.exe""#) };
        assert_eq!(launch(&e, r"C:\Windows\System32", &exists).map(|l| (l.file, l.args)), msi);
    }

    #[test]
    fn icons() {
        let at = |s: &str| icon_place(s);
        assert_eq!(at(r#""C:\a b\x.exe",0"#), Some((r"C:\a b\x.exe".into(), 0)));
        assert_eq!(at(r"C:\a\x.dll,-101"), Some((r"C:\a\x.dll".into(), -101)));
        assert_eq!(at(r"C:\a, b\x.ico"), Some((r"C:\a, b\x.ico".into(), 0)));
        assert_eq!((at(r"\\server\x.ico"), at("x.exe"), at("")), (None, None, None));
    }

    #[test]
    fn product_keys() {
        assert_eq!(packed("{90160000-008C-0000-1000-0000000FF1CE}").as_deref(), Some("00006109C80000000100000000F01FEC"));
        assert_eq!(packed("Blender"), None);
    }

    #[test]
    fn shortcuts() {
        let units = |s: &str| s.encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<u8>>();
        let mut b = vec![0u8; 0x4c];
        b[0] = 0x4c;
        b[0x14] = 1 | 2 | 4 | 0x40 | 0x80;
        b[0x38..0x3c].copy_from_slice(&(-7i32).to_le_bytes());
        b.extend([3, 0, 9, 9, 9]);
        let target = b"C:\\Apps\\blender.exe\0";
        for n in [28 + target.len() as u32, 28, 1, 0, 28, 0, 0] {
            b.extend(n.to_le_bytes());
        }
        b.extend(target);
        for s in ["About", r"%SystemRoot%\Installer\x.ico"] {
            b.extend((s.len() as u16).to_le_bytes());
            b.extend(units(s));
        }
        assert_eq!(link_icons(&b), [(r"%SystemRoot%\Installer\x.ico".to_string(), -7), (r"C:\Apps\blender.exe".to_string(), 0)]);
        // Damaged files are ignored.
        for n in 0..b.len() {
            assert!(link_icons(&b[..n]).is_empty());
        }
        let windows = |v: &str| (v == "SystemRoot").then(|| r"C:\Windows".to_string());
        assert_eq!(expand(r"%SystemRoot%\x.ico", &windows), r"C:\Windows\x.ico");
        assert_eq!(expand(r"%Other%\x.ico", &windows), r"%Other%\x.ico");

        let e = entry("Blender", "4.2.0", "Blender Foundation");
        assert!(opens("Blender 4.2", &e) && opens("blender", &e));
        assert!(!opens("Blender Manual", &e) && !opens("Uninstall Blender", &e));
    }

    #[test]
    fn main_program_of_a_folder() {
        let files = |l: &[(&str, u64)]| l.iter().map(|(f, n)| (format!(r"C:\Apps\{f}"), *n)).collect::<Vec<_>>();
        let e = entry("Blender", "4.2.0", "Blender Foundation");
        let all = files(&[("python.exe", 900), ("blender-launcher.exe", 5), ("blender.exe", 100), ("uninstall.exe", 999)]);
        assert_eq!(main_file(&e, &all), Some(r"C:\Apps\blender.exe"));
        assert_eq!(main_file(&e, &files(&[("a.exe", 1), ("b.exe", 2), ("CrashReporter.exe", 9)])), Some(r"C:\Apps\b.exe"));
        assert_eq!(main_file(&e, &files(&[("unins000.exe", 1)])), None);
    }

    #[test]
    fn only_real_programs_once() {
        let base = entry("Thing", "1", "M");
        let all = [
            base.clone(),
            Entry { id: "m32\\Thing".into(), ..base.clone() },
            Entry { id: "u\\other".into(), command: "y".into(), ..base.clone() },
            Entry { hidden: true, ..entry("Part", "", "") },
            Entry { command: String::new(), ..entry("No way out", "", "") },
            Entry { command: String::new(), no_remove: true, ..entry("Stuck", "", "") },
            entry("", "", ""),
        ];
        assert_eq!(shown(&all).iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), ["u\\Thing", "u\\other", "u\\Stuck"]);
    }

    #[test]
    fn names_without_versions() {
        let last = |n: &str, v: &str| names(&entry(n, v, "")).pop().unwrap();
        for (name, version, want) in [
            ("7-Zip 24.08 (x64)", "24.08", "7-zip"),
            ("Notepad++ (64-bit x64)", "8.6", "notepad++"),
            ("Mozilla Firefox (x64 en-US)", "121.0", "mozilla firefox"),
            ("Blender 4", "4.1.0", "blender"),
            ("Studio Code (User)", "1.85", "studio code"),
            ("Foo - v1.2.3", "", "foo"),
            ("Foo version 1.2.3", "1.2.3", "foo"),
            ("Paint 3D", "1.0", "paint 3d"),
            ("Office 2019", "16.0", "office 2019"),
            ("Tool (Preview)", "1.0", "tool (preview)"),
            ("Çöpçü 2.0", "2.0", "çöpçü"),
        ] {
            assert_eq!(last(name, version), want);
        }
        assert_eq!(makers(&entry("", "", "Dropbox, Inc.")), ["dropbox, inc.", "dropbox"]);
        assert_eq!(makers(&entry("", "", "Valve Corporation")), ["valve corporation", "valve"]);
    }

    #[test]
    fn leftovers_match_exactly() {
        let chrome = entry("Google Chrome", "120.0", "Google LLC");
        assert!(belongs(Some("Google"), "Chrome", &chrome) && belongs(None, "google chrome", &chrome));
        assert!(!belongs(None, "Google", &chrome) && !belongs(None, "Chrome", &chrome));
        assert!(!belongs(Some("Google"), "Chrome Beta", &chrome) && !belongs(Some("Gogle"), "Chrome", &chrome));
        let steam = entry("Steam", "2.10", "Valve Corporation");
        assert!(belongs(None, "Steam", &steam) && belongs(Some("Valve"), "Steam", &steam) && !belongs(None, "Valve", &steam));
        // Folders shared with Windows or with other programs of a big maker.
        assert!(!belongs(None, "Microsoft", &entry("Microsoft", "", "Microsoft")) && !belongs(Some("Microsoft"), "Teams", &entry("Microsoft Teams", "", "Microsoft Corporation")));
        assert!(!belongs(None, "Mozilla", &entry("Mozilla", "", "Mozilla")) && !belongs(None, "Temp", &entry("Temp", "", "")) && !belongs(None, "vi", &entry("Vi", "", "")));
    }

    #[test]
    fn others_keep_their_folders() {
        let free = |path: &str, e: &Entry| unclaimed(path, std::slice::from_ref(e));
        const LOCAL: &str = r"C:\Users\ada\AppData\Local";
        // Another version, a bigger sibling, and a maker of that name.
        assert!(!free(&format!("{LOCAL}\\Python"), &entry("Python 3.12.1 (64-bit)", "3.12.1", "PSF")));
        assert!(!free(&format!("{LOCAL}\\Zoom"), &entry("Zoom Outlook Plugin", "5", "Zoom")));
        assert!(!free(&format!("{LOCAL}\\Zoom"), &entry("Rooms", "5", "Zoom Video Communications, Inc.")));
        assert!(!free(&format!("{LOCAL}\\Google\\Chrome"), &entry("Google Chrome", "120", "Google LLC")));
        assert!(free(&format!("{LOCAL}\\Google\\Chrome"), &entry("Google Drive", "80", "Google LLC")));
        assert!(free(&format!("{LOCAL}\\Zoom"), &entry("Zoomer", "1", "Zoo")));
        // Installed inside it, whatever its name.
        let inner = Entry { folder: format!("{LOCAL}\\Launcher\\games\\one\\"), ..entry("One", "", "") };
        assert!(!free(&format!("{LOCAL}\\Launcher"), &inner) && free(&format!("{LOCAL}\\Launch"), &inner));
        assert!(!unclaimed("odd", &[]), "a path without a parent folder is never offered");
    }

    #[test]
    fn folders_of_one_program() {
        let e = entry("Foo", "", "");
        let ok = |f: &str| own_folder(&e, f, &[]);
        assert_eq!(ok(r#""C:\Program Files\Foo\""#), Some(r"C:\Program Files\Foo".into()));
        assert_eq!(ok("D:/Foo"), Some(r"D:\Foo".into()));
        for no in ["", r"C:\", r"C:\Program Files", r"C:\Program Files (x86)\", r"C:\Windows\System32", r"C:\Users\ada", r"D:\Games", r"C:\a\..\b", r"\\server\Foo", "Foo", r"C:\Users\ada\AppData\Local\Programs"] {
            assert_eq!(ok(no), None, "{no}");
        }
        let game = Entry { folder: r"C:\Foo\common\Game".into(), ..entry("Game", "", "") };
        let twin = Entry { folder: r"c:\foo\".into(), ..entry("Bar", "", "") };
        assert_eq!(nested(r"C:\Foo", std::slice::from_ref(&game)), [r"C:\Foo\common\Game"]);
        assert!(own_folder(&e, r"C:\Foo", &[game]).is_some() && own_folder(&e, r"C:\Foo", &[twin]).is_none());
    }
}
