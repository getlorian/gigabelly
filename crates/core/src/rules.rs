//! Cleanup suggestion rules for developer and junk files. A folder name alone is
//! not enough; for example, `target` only counts next to a project file.

use crate::guard::{is_package, Guard};
use crate::tree::{NodeId, Tree, F_SKIPPED, ROOT};
use serde::Serialize;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Risk {
    /// Rebuilt automatically by the tool that made it.
    Safe,
    /// Probably removable, but only the user can decide. Never preselected.
    Careful,
    /// Informational only. Must be cleaned with its own tool.
    Info,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Menu {
    Dev,
    Junk,
}

#[derive(Clone, Debug, Serialize)]
pub struct Finding {
    pub rule: &'static str,
    pub menu: Menu,
    pub risk: Risk,
    pub size: u64,
    pub items: Vec<NodeId>,
}

use Menu::*;
use Risk::*;

/// Paths relative to the home folder. `*` matches every entry at that position,
/// and each match is counted separately.
const HOME: &[(&str, &str, Menu, Risk)] = &[
    ("Library/Developer/Xcode/DerivedData/*", "xcode_derived", Dev, Safe),
    ("Library/Developer/Xcode/iOS DeviceSupport", "xcode_devices", Dev, Careful),
    ("Library/Developer/Xcode/watchOS DeviceSupport", "xcode_devices", Dev, Careful),
    ("Library/Developer/Xcode/tvOS DeviceSupport", "xcode_devices", Dev, Careful),
    ("Library/Developer/Xcode/Archives", "xcode_archives", Dev, Careful),
    ("Library/Developer/CoreSimulator/Devices", "simulators", Dev, Info),
    ("Library/Containers/com.docker.docker/Data/vms", "docker", Dev, Info),
    ("AppData/Local/Docker/wsl", "docker", Dev, Info),
    (".npm/_cacache", "pkg_cache", Dev, Safe),
    ("AppData/Local/npm-cache", "pkg_cache", Dev, Safe),
    ("AppData/Local/pip/cache", "pkg_cache", Dev, Safe),
    ("AppData/Local/uv/cache", "pkg_cache", Dev, Safe),
    ("AppData/Local/Yarn/Cache", "pkg_cache", Dev, Safe),
    ("AppData/Local/Yarn/Berry/cache", "pkg_cache", Dev, Safe),
    ("AppData/Local/go-build", "pkg_cache", Dev, Safe),
    (".cache/pip", "pkg_cache", Dev, Safe),
    (".cache/uv", "pkg_cache", Dev, Safe),
    (".cargo/registry", "pkg_cache", Dev, Safe),
    (".cargo/git", "pkg_cache", Dev, Safe),
    (".gradle/caches", "pkg_cache", Dev, Safe),
    (".gradle/wrapper/dists", "pkg_cache", Dev, Safe),
    (".nuget/packages", "pkg_cache", Dev, Safe),
    ("go/pkg/mod", "pkg_cache", Dev, Safe),
    (".yarn/berry/cache", "pkg_cache", Dev, Safe),
    (".bun/install/cache", "pkg_cache", Dev, Safe),
    // Only the downloads. The tools installed with `pub global activate` are next to them.
    (".pub-cache/hosted", "pkg_cache", Dev, Safe),
    ("AppData/Local/Pub/Cache/hosted", "pkg_cache", Dev, Safe),
    // Store files are hard-linked into node_modules folders, so deleting the store
    // frees almost nothing. pnpm can prune unused files itself.
    ("Library/pnpm/store", "pnpm_store", Dev, Info),
    ("AppData/Local/pnpm/store", "pnpm_store", Dev, Info),
    (".local/share/pnpm/store", "pnpm_store", Dev, Info),
    // rustup keeps its own record of what is installed.
    (".rustup/toolchains", "rust_toolchains", Dev, Info),
    // Hard-linked into the environments, like the pnpm store.
    (".conda/pkgs", "conda_pkgs", Dev, Info),
    ("miniconda3/pkgs", "conda_pkgs", Dev, Info),
    ("anaconda3/pkgs", "conda_pkgs", Dev, Info),
    ("miniforge3/pkgs", "conda_pkgs", Dev, Info),
    ("AppData/Local/miniconda3/pkgs", "conda_pkgs", Dev, Info),
    ("AppData/Local/anaconda3/pkgs", "conda_pkgs", Dev, Info),
    ("AppData/Local/miniforge3/pkgs", "conda_pkgs", Dev, Info),
    (".conda/envs/*", "venv", Dev, Careful),
    ("miniconda3/envs/*", "venv", Dev, Careful),
    ("anaconda3/envs/*", "venv", Dev, Careful),
    ("miniforge3/envs/*", "venv", Dev, Careful),
    ("AppData/Local/miniconda3/envs/*", "venv", Dev, Careful),
    ("AppData/Local/anaconda3/envs/*", "venv", Dev, Careful),
    ("AppData/Local/miniforge3/envs/*", "venv", Dev, Careful),
    (".m2/repository", "maven", Dev, Careful),
    (".android/avd", "android_avd", Dev, Careful),
    // One folder per Android version. Emulators do not start without theirs.
    ("Library/Android/sdk/system-images/*", "android_images", Dev, Careful),
    ("AppData/Local/Android/Sdk/system-images/*", "android_images", Dev, Careful),
    ("Android/Sdk/system-images/*", "android_images", Dev, Careful),
    (".cache/torch", "ai_models", Dev, Careful),
    (".cache/huggingface", "ai_models", Dev, Careful),
    (".ollama/models", "ai_models", Dev, Careful),
    (".lmstudio/models", "ai_models", Dev, Careful),
    // Test tools do not fetch their browsers again by themselves.
    (".cache/ms-playwright", "test_browsers", Dev, Careful),
    (".cache/puppeteer", "test_browsers", Dev, Careful),
    (".cache/Cypress", "test_browsers", Dev, Careful),
    ("AppData/Local/ms-playwright", "test_browsers", Dev, Careful),
    ("AppData/Local/Cypress/Cache", "test_browsers", Dev, Careful),
    ("Library/Caches/*", "app_cache", Junk, Safe),
    ("Library/Logs/*", "logs", Junk, Safe),
    ("AppData/Local/Mozilla/Firefox/Profiles/*/cache2", "app_cache", Junk, Safe),
    ("AppData/Local/CrashDumps", "logs", Junk, Safe),
    ("AppData/Local/Temp/*", "temp", Junk, Safe),
    ("Library/Application Support/MobileSync/Backup/*", "phone_backup", Junk, Careful),
    // iTunes from Apple's site, then the apps from the Microsoft Store.
    ("AppData/Roaming/Apple Computer/MobileSync/Backup/*", "phone_backup", Junk, Careful),
    ("Apple/MobileSync/Backup/*", "phone_backup", Junk, Careful),
];

/// Folders that hold Chromium profiles: browsers, and apps built like one (Slack, Discord, VS Code).
const CHROMIUM: &[&str] = &[
    "Library/Application Support/*",
    "AppData/Roaming/*",
    "AppData/Local/Google/Chrome/User Data/*",
    "AppData/Local/Microsoft/Edge/User Data/*",
    "AppData/Local/BraveSoftware/Brave-Browser/User Data/*",
    "AppData/Local/Vivaldi/User Data/*",
];

/// Returns every node matching a pattern.
fn matches(tree: &Tree, home: &Path, pattern: &str) -> Vec<NodeId> {
    let Some((dir, rest)) = pattern.split_once("/*") else {
        return tree.find(&home.join(pattern)).into_iter().collect();
    };
    let Some(d) = tree.find(&home.join(dir)) else { return vec![] };
    match rest.strip_prefix('/') {
        None => tree.children(d).collect(),
        Some(rest) => tree
            .children(d)
            .filter_map(|c| rest.split('/').try_fold(c, |at, name| tree.child_named(at, name)))
            .collect(),
    }
}

/// Splits a folder in `Library/Caches` if it also holds something that does not come back:
/// the local history of JetBrains IDEs and Android Studio, or the environments of Poetry.
fn app_cache(tree: &Tree, id: NodeId, add: &mut impl FnMut(&'static str, Menu, Risk, NodeId)) {
    let special = |c| {
        if tree.child_named(c, "LocalHistory").is_some() {
            Some("ide_history")
        } else {
            tree.child_named(c, "virtualenvs").map(|_| "venv")
        }
    };
    if matches!(tree.name(id), "ms-playwright" | "ms-playwright-go" | "Cypress") {
        return add("test_browsers", Dev, Careful, id);
    }
    match special(id) {
        // An IDE keeps an index of the history next to it, so its folder stays whole.
        Some("ide_history") => add("ide_history", Dev, Careful, id),
        Some(_) => {
            for c in tree.children(id) {
                if tree.name(c) == "virtualenvs" {
                    tree.children(c).for_each(|env| add("venv", Dev, Careful, env));
                } else {
                    add("app_cache", Junk, Safe, c);
                }
            }
        }
        // The folder of a maker, such as `JetBrains` or `Google`, with one folder per program.
        None if tree.children(id).any(|c| special(c).is_some()) => tree.children(id).for_each(|c| app_cache(tree, c, add)),
        None => add("app_cache", Junk, Safe, id),
    }
}

const MIN: u64 = 1_000_000;
/// Build files of a project changed within this time are not offered as safe.
const ACTIVE: u64 = 14 * 86_400;

/// Number of local Time Machine snapshots on this disk. macOS removes them when
/// space runs low, and only root can see their size.
pub fn local_snapshots() -> usize {
    if !cfg!(target_os = "macos") {
        return 0;
    }
    std::process::Command::new("/usr/bin/tmutil").args(["listlocalsnapshots", "/"]).output().map_or(0, |o| {
        String::from_utf8_lossy(&o.stdout).lines().filter(|l| l.starts_with("com.apple.TimeMachine.")).count()
    })
}

/// `now` is the scan time: a file that was recent then may still be in use.
pub fn suggest(tree: &Tree, guard: &Guard, home: Option<&Path>, now: u64) -> Vec<Finding> {
    let mut found: Vec<Finding> = Vec::new();
    let mut add = |rule, menu, risk, id: NodeId| {
        let size = tree.node(id).size;
        if size < MIN || (risk != Info && guard.check_location(&tree.path(id)).is_err()) {
            return;
        }
        match found.iter_mut().find(|f| f.rule == rule) {
            Some(f) => {
                f.size += size;
                f.items.push(id);
            }
            None => found.push(Finding { rule, menu, risk, size, items: vec![id] }),
        }
    };

    if let Some(home) = home {
        for &(rel, rule, menu, risk) in HOME {
            for c in matches(tree, home, rel) {
                // Apple's caches are managed and locked by the system.
                let apple = tree.name(c).starts_with("com.apple.");
                // Temp files changed in the last two days may still be in use.
                let fresh = rule == "temp" && now.saturating_sub(tree.node(c).mtime as u64) < 2 * 86_400;
                let active = rule == "xcode_derived" && now.saturating_sub(tree.node(c).mtime as u64) < ACTIVE;
                if rule == "temp" && holds_documents(tree, c) {
                    continue;
                }
                if active {
                    add("recent_projects", Dev, Careful, c);
                } else if !apple && !fresh {
                    if rel == "Library/Caches/*" {
                        app_cache(tree, c, &mut add);
                    } else {
                        add(rule, menu, risk, c);
                    }
                }
            }
        }
        for profile in CHROMIUM.iter().flat_map(|p| matches(tree, home, p)) {
            // "Cache" alone is ambiguous. All three folders together identify a Chromium profile.
            let parts: Vec<_> = ["Cache", "Code Cache", "GPUCache"].iter().filter_map(|n| tree.child_named(profile, n)).collect();
            if parts.len() == 3 {
                parts.into_iter().for_each(|c| add("app_cache", Junk, Safe, c));
            }
        }
        if let Some(d) = tree.find(&crate::folders::downloads(home)) {
            for c in tree.children(d) {
                let n = tree.name(c).to_lowercase();
                let installer = [".dmg", ".pkg", ".msi", ".iso"].iter().any(|e| n.ends_with(e))
                    || (cfg!(windows) && n.ends_with(".exe"));
                if installer && tree.node(c).is_plain_file() {
                    add("installers", Junk, Careful, c);
                }
            }
        }
    }
    if cfg!(windows) {
        for (rel, rule) in [("hiberfil.sys", "hibernate"), ("Windows.old", "windows_old"), ("Windows\\SoftwareDistribution\\Download", "win_update")] {
            let sys = std::env::var("SystemDrive").unwrap_or("C:".into());
            if let Some(id) = tree.find(Path::new(&format!("{sys}\\{rel}"))) {
                add(rule, Junk, Info, id);
            }
        }
    }

    tree.walk(ROOT, &mut |id, n| {
        if !n.is_dir() {
            return false;
        }
        if id == ROOT {
            return true;
        }
        if n.flags & F_SKIPPED != 0 {
            return false;
        }
        // A conda installation or environment. Its files belong to it, not to a project.
        if tree.child_named(id, "conda-meta").is_some() {
            return false;
        }
        let name = tree.name(id);
        if let Some((rule, risk)) = project_junk(tree, id, n.parent, name) {
            // Rebuilding interrupts whoever is working on the project right now.
            if risk == Safe && active(tree, n.parent, now) {
                add("recent_projects", Dev, Careful, id);
            } else {
                add(rule, Dev, risk, id);
            }
            return false;
        }
        // Editors, version managers and apps keep their own node_modules in these
        // places. Removing them breaks the tool, so they are not searched.
        !(name.starts_with('.')
            || is_package(name)
            || matches!(name, "Library" | "AppData" | "System" | "usr" | "opt" | "private" | "Windows"
                | "Program Files" | "Program Files (x86)" | "ProgramData" | "Applications" | "node_modules"))
    });
    for f in &mut found {
        f.items.sort_unstable_by_key(|&i| std::cmp::Reverse(tree.node(i).size));
    }
    found.sort_by_key(|f| std::cmp::Reverse(f.size));
    found
}

/// Mail programs and archive tools open attachments from the temp folder, where the user
/// may have saved changes to them.
fn holds_documents(t: &Tree, id: NodeId) -> bool {
    const TYPES: &[&str] = &[
        "doc", "docx", "docm", "xls", "xlsx", "xlsm", "ppt", "pptx", "pdf", "odt", "ods", "odp", "rtf", "pages", "numbers", "key",
        "jpg", "jpeg", "heic", "heif", "dng", "cr2", "cr3", "nef", "arw", "psd",
    ];
    let mut found = false;
    t.walk(id, &mut |i, _| {
        let of_type = |e: &std::ffi::OsStr| TYPES.iter().any(|x| e.eq_ignore_ascii_case(x));
        found = found || Path::new(t.name(i)).extension().is_some_and(of_type);
        !found
    });
    found
}

/// Whether the project in this folder was changed shortly before the scan, or since.
fn active(t: &Tree, project: NodeId, now: u64) -> bool {
    let recent = |mtime: u64| now.saturating_sub(mtime) < ACTIVE;
    let own = |&c: &NodeId| project_junk(t, c, project, t.name(c)).is_none();
    if t.children(project).filter(own).any(|c| recent(t.node(c).mtime as u64)) {
        return true;
    }
    // The scan may be old. Git and editors touch these folders when files change.
    let dir = t.path(project);
    [dir.join(".git"), dir].iter().any(|d| {
        let time = std::fs::symlink_metadata(d).and_then(|m| m.modified()).ok();
        time.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).is_some_and(|d| recent(d.as_secs()))
    })
}

fn project_junk(t: &Tree, id: NodeId, parent: NodeId, name: &str) -> Option<(&'static str, Risk)> {
    let beside = |f: &str| t.child_named(parent, f).is_some();
    let has = |f: &str| t.child_named(id, f).is_some();
    Some(match name {
        "node_modules" if beside("package.json") => ("node_modules", Safe),
        "target" if beside("Cargo.toml") || beside("pom.xml") => ("build_output", Safe),
        "build" | ".gradle" if beside("build.gradle") || beside("build.gradle.kts") => ("build_output", Safe),
        "build" | ".dart_tool" if beside("pubspec.yaml") => ("build_output", Safe),
        ".build" if beside("Package.swift") => ("build_output", Safe),
        // CLion makes these. Other CMake folders can hold options that were set by hand.
        n if n.starts_with("cmake-build-") && beside("CMakeLists.txt") => ("build_output", Safe),
        // A folder with a CMakeLists.txt of its own was built in place and holds source code.
        _ if has("CMakeCache.txt") && !has("CMakeLists.txt") && beside("CMakeLists.txt") => ("cmake_build", Careful),
        "obj" if t.children(parent).any(|c| t.name(c).ends_with(".csproj")) => ("build_output", Safe),
        ".next" | ".nuxt" | ".turbo" | ".parcel-cache" | ".svelte-kit" | ".angular" if beside("package.json") => ("build_output", Safe),
        "__pycache__" | ".pytest_cache" | ".mypy_cache" | ".ruff_cache" => ("build_output", Safe),
        "Pods" if beside("Podfile") => ("pods", Safe),
        ".venv" | "venv" | "env" if has("pyvenv.cfg") => ("venv", Careful),
        ".terraform" => ("terraform", Careful),
        _ => return None,
    })
}
