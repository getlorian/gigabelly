//! Points out git projects with changes or commits that were not sent anywhere. Asks the
//! installed git, without letting the project run commands or reach the network.

use crate::diet::Plan;
use crate::guard::is_package;
use crate::tree::{NodeId, Tree};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// For the whole plan. A project that could not be checked in time counts as not sent.
const LIMIT: Duration = Duration::from_secs(4);

pub fn mark(plan: &mut Plan, tree: &Tree) {
    let end = Instant::now() + LIMIT;
    let mut git = None;
    for item in &mut plan.items {
        let Some(id) = item.id else { continue };
        item.unsent = projects(tree, id).into_iter().find(|p| {
            let git = git.get_or_insert_with(find_git);
            unsent(git.as_deref(), p, end)
        }).map(|p| p.file_name().unwrap_or_default().to_string_lossy().into_owned());
    }
}

/// Folders with a repository that would go with this item. Tools keep repositories of their
/// own in hidden folders, app data and `node_modules`. Those hold nothing of the user.
fn projects(tree: &Tree, id: NodeId) -> Vec<PathBuf> {
    let tool = |name: &str| name.starts_with('.') || matches!(name, "node_modules" | "Library" | "AppData") || is_package(name);
    let path = tree.path(id);
    let names: Vec<_> = path.iter().map(|c| c.to_string_lossy()).collect();
    if let Some(at) = names.iter().position(|n| n == ".git") {
        return if names[..at].iter().any(|n| tool(n)) { vec![] } else { vec![path.iter().take(at).collect()] };
    }
    if names.iter().any(|n| tool(n)) {
        return vec![];
    }
    let mut out = vec![];
    tree.walk(id, &mut |c, n| {
        // A file in worktrees and submodules. It names the folder of the repository.
        if tree.name(c) == ".git" {
            out.push(tree.path(n.parent));
        }
        if !n.is_dir() {
            return false;
        }
        c == id || !tool(tree.name(c))
    });
    out
}

fn unsent(git: Option<&Path>, project: &Path, end: Instant) -> bool {
    let Some((own, shared)) = repository(project) else { return true };
    let Some(git) = git else {
        // Without git only a project that was never connected to a server is certain.
        return !shared.join("refs/remotes").is_dir() && !packed(&shared);
    };
    // `--glob` needs a wildcard to match a single name. The branches of a worktree are in
    // the main repository, which stays.
    let commits = ["rev-list", "--max-count=1", "--branches", "--glob=refs/stas[h]", "--not", "--remotes"];
    if own == shared && ask(git, project, &commits, end) != Some(false) {
        return true;
    }
    // Commits made without a branch. A shallow clone of a tag has no branch either, so tags
    // count as sent. `--ignore-missing` is for a repository without commits.
    let loose = ["rev-list", "--max-count=1", "--ignore-missing", "HEAD", "--not", "--branches", "--remotes", "--tags"];
    if ask(git, project, &loose, end) != Some(false) {
        return true;
    }
    // Comparing files can run filters, which are commands from the settings of the project.
    if runs_commands(&own, &shared) {
        return true;
    }
    ask(git, project, &["status", "--porcelain", "--ignore-submodules=all"], end) != Some(false)
}

/// The git folder of a project, and the one with its branches and settings. They differ only
/// in a worktree.
fn repository(project: &Path) -> Option<(PathBuf, PathBuf)> {
    let git = project.join(".git");
    let own = if git.is_dir() { git } else { project.join(std::fs::read_to_string(git).ok()?.strip_prefix("gitdir:")?.trim()) };
    let shared = std::fs::read_to_string(own.join("commondir")).map_or_else(|_| own.clone(), |to| own.join(to.trim()));
    Some((own, shared))
}

fn packed(shared: &Path) -> bool {
    std::fs::read_to_string(shared.join("packed-refs")).is_ok_and(|t| t.contains(" refs/remotes/"))
}

fn runs_commands(own: &Path, shared: &Path) -> bool {
    [shared.join("config"), own.join("config.worktree")].iter().any(|f| match std::fs::read(f) {
        Ok(text) => {
            let text = String::from_utf8_lossy(&text).to_lowercase();
            text.contains("filter") || text.contains("include")
        }
        Err(e) => e.kind() != std::io::ErrorKind::NotFound,
    })
}

/// Whether the command prints anything. `None` if it failed or took too long.
fn ask(git: &Path, project: &Path, args: &[&str], end: Instant) -> Option<bool> {
    if Instant::now() >= end {
        return None;
    }
    let none = if cfg!(windows) { "NUL" } else { "/dev/null" };
    let mut c = Command::new(git);
    c.arg("--no-optional-locks").args(["-c", "core.fsmonitor=false", "-c", &format!("core.hooksPath={none}")]);
    c.arg("--git-dir").arg(project.join(".git")).arg("--work-tree").arg(project).args(args).current_dir(project);
    // No protocol is allowed, so a partial clone does not fetch what it lacks.
    c.env("GIT_ALLOW_PROTOCOL", "none").env("GIT_NO_LAZY_FETCH", "1").env("GIT_TERMINAL_PROMPT", "0");
    c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::os::windows::process::CommandExt::creation_flags(&mut c, CREATE_NO_WINDOW);
    }
    let mut child = c.spawn().ok()?;
    let mut out = child.stdout.take()?;
    // One byte is enough. Closing the pipe afterwards ends a git that has more to say.
    let (tell, told) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let some = std::io::Read::read(&mut out, &mut [0]).is_ok_and(|n| n > 0);
        drop(out);
        let _ = tell.send(some);
    });
    let some = told.recv_timeout(end.saturating_duration_since(Instant::now()));
    if some != Ok(false) {
        let _ = child.kill();
    }
    let ended = child.wait().ok()?;
    match some.ok()? {
        true => Some(true),
        false => ended.success().then_some(false),
    }
}

/// Apps do not get the search path of the terminal, so the usual places are tried.
#[cfg(target_os = "macos")]
fn find_git() -> Option<PathBuf> {
    let own = ["/opt/homebrew/bin/git", "/usr/local/bin/git"].iter().map(PathBuf::from).find(|p| p.is_file());
    own.or_else(|| {
        // Without the developer tools, /usr/bin/git opens a window that offers to install them.
        let tools = Command::new("/usr/bin/xcode-select").arg("-p").output().ok().filter(|o| o.status.success())?;
        let git = Path::new(String::from_utf8_lossy(&tools.stdout).trim()).join("usr/bin/git");
        git.is_file().then_some(git)
    })
}
#[cfg(not(target_os = "macos"))]
fn find_git() -> Option<PathBuf> {
    let name = if cfg!(windows) { "git.exe" } else { "git" };
    std::env::split_paths(&std::env::var_os("PATH")?).filter(|p| p.is_absolute()).map(|p| p.join(name)).find(|p| p.is_file())
}
