use crate::disks::Disk;
use crate::kind::Kind;
use crate::tree::{Tree, ROOT};
use serde::Serialize;
use std::fmt::Write;

#[derive(Serialize)]
pub struct Row {
    pub path: String,
    pub bytes: u64,
    pub files: u32,
    pub modified: u32,
}
#[derive(Serialize)]
pub struct KindRow {
    pub kind: Kind,
    pub bytes: u64,
    pub files: u32,
}
#[derive(Serialize)]
pub struct Report {
    pub generator: String,
    pub created: u64,
    pub root: String,
    pub bytes: u64,
    pub files: u32,
    pub unreadable_folders: usize,
    pub disk: Option<Disk>,
    pub kinds: Vec<KindRow>,
    pub folders: Vec<Row>,
    pub largest_files: Vec<Row>,
}

impl Report {
    /// `private` replaces the home folder with `~`, so shared reports do not
    /// contain the user name.
    pub fn build(tree: &Tree, disk: Option<Disk>, top: usize, private: bool) -> Report {
        let home = crate::guard::home().map(|h| h.to_string_lossy().into_owned());
        let show = |id| {
            let p = tree.path(id).to_string_lossy().into_owned();
            match &home {
                Some(h) if private => match p.strip_prefix(h.as_str()) {
                    Some(rest) if rest.is_empty() || rest.starts_with(['/', '\\']) => format!("~{rest}"),
                    _ => p,
                },
                _ => p,
            }
        };
        let row = |id| {
            let n = tree.node(id);
            Row { path: show(id), bytes: n.size, files: n.files, modified: n.mtime }
        };
        let by = tree.by_kind(ROOT);
        let mut kinds: Vec<KindRow> = Kind::ALL
            .iter()
            .filter(|&&k| k != Kind::Folder && by[k as usize].1 > 0)
            .map(|&kind| KindRow { kind, bytes: by[kind as usize].0, files: by[kind as usize].1 })
            .collect();
        kinds.sort_by_key(|k| std::cmp::Reverse(k.bytes));
        // List two levels: a top-level folder such as "/Users" alone is not informative.
        let mut dirs: Vec<_> = tree
            .children(ROOT)
            .flat_map(|c| std::iter::once(c).chain(tree.children(c)))
            .filter(|&c| tree.node(c).is_dir())
            .collect();
        dirs.sort_unstable_by_key(|&c| std::cmp::Reverse(tree.node(c).size));
        dirs.truncate(top);
        let r = tree.node(ROOT);
        Report {
            generator: format!("GigaBelly {}", env!("CARGO_PKG_VERSION")),
            created: crate::now_secs(),
            root: show(ROOT),
            bytes: r.size,
            files: r.files,
            unreadable_folders: tree.iter().filter(|(_, n)| n.flags & crate::tree::F_DENIED != 0).count(),
            disk,
            kinds,
            folders: dirs.into_iter().map(row).collect(),
            largest_files: tree.biggest(top, |_, _| true).into_iter().map(row).collect(),
        }
    }

    pub fn json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    pub fn csv(&self) -> String {
        let mut s = String::from("section,path,bytes,files,modified_unix\r\n");
        for (section, rows) in [("folder", &self.folders), ("file", &self.largest_files)] {
            for r in rows {
                let _ = write!(s, "{section},{},{},{},{}\r\n", csv_cell(&r.path), r.bytes, r.files, r.modified);
            }
        }
        s
    }

    pub fn html(&self) -> String {
        let mut s = format!("{HEAD}{}</style><main>", BRAND.trim());
        let _ = write!(
            s,
            "<h1>gigabelly</h1><p class=q>Your storage. His lunch.</p><p class=big>{}</p><p><code>{}</code><br>{} files, {} unreadable folders</p>",
            human(self.bytes), esc(&self.root), self.files, self.unreadable_folders
        );
        if let Some(d) = &self.disk {
            let _ = write!(s, "<p>Disk <code>{}</code>: {} used of {}, {} free ({})</p>", esc(&d.mount), human(d.used), human(d.total), human(d.free), esc(&d.fs));
        }
        s += "<h2>File types</h2><table>";
        for k in &self.kinds {
            let _ = write!(s, "<tr><td>{:?}<td class=n>{}<td class=n>{}</tr>", k.kind, k.files, human(k.bytes));
        }
        s += "</table>";
        for (title, rows) in [("Folders", &self.folders), ("Largest files", &self.largest_files)] {
            let _ = write!(s, "<h2>{title}</h2><table>");
            for r in rows {
                let _ = write!(s, "<tr><td>{}<td class=n>{}</tr>", esc(&r.path), human(r.bytes));
            }
            s += "</table>";
        }
        s + "</main>"
    }
}

const HEAD: &str = "<!doctype html><meta charset=utf-8><meta http-equiv=Content-Security-Policy content=\"default-src 'none'; style-src 'unsafe-inline'\"><title>Chonk Report</title><style>body{font:15px/1.5 system-ui;background:#F7F4ED;color:#222;margin:0}main{max-width:860px;margin:0 auto;padding:48px 24px}h1,h2,.big{font-family:ui-rounded,system-ui}h1{color:var(--brand);margin:0}.q{margin:0;color:#666}.big{font-size:56px;font-weight:300;letter-spacing:-.03em;margin:24px 0 0}table{width:100%;border-collapse:collapse}td{padding:6px 0;border-top:1px solid #ddd6c8;word-break:break-all}.n{text-align:right;white-space:nowrap;padding-left:24px;font-variant-numeric:tabular-nums}";
/// Written by `npm run icon` from ui/src/brand.ts.
const BRAND: &str = include_str!("brand.css");

pub fn human(b: u64) -> String {
    let base = if cfg!(windows) { 1024.0 } else { 1000.0 };
    let mut v = b as f64;
    for u in ["B", "KB", "MB", "GB"] {
        if v < base {
            return if u == "B" { format!("{b} B") } else { format!("{v:.1} {u}") };
        }
        v /= base;
    }
    format!("{v:.2} TB")
}

/// Quotes a CSV cell and prevents names such as `=cmd|...` from being read as
/// spreadsheet formulas.
fn csv_cell(s: &str) -> String {
    let lead = if s.starts_with(['=', '+', '-', '@', '\t', '\r']) { "'" } else { "" };
    format!("\"{lead}{}\"", s.replace('"', "\"\""))
}
fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hostile_names_are_neutralised() {
        assert_eq!(csv_cell("=1+\"x\""), "\"'=1+\"\"x\"\"\"");
        assert_eq!(esc("<img>"), "&lt;img&gt;");
    }
}
