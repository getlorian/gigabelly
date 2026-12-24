use crate::disks::Disk;
use crate::kind::Kind;
use crate::tree::{Tree, ROOT};
use serde::{Deserialize, Serialize};
use std::fmt::Write;
use std::path::MAIN_SEPARATOR;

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

    pub fn csv(&self, style: &Style) -> String {
        // Spreadsheets expect semicolons where the comma is the decimal sign.
        let c = if style.comma { ';' } else { ',' };
        let mut s = format!("section{c}path{c}size{c}bytes{c}files{c}modified\r\n");
        for (section, rows) in [("folder", &self.folders), ("file", &self.largest_files)] {
            for r in rows {
                let _ = write!(s, "{section}{c}{}{c}{}{c}{}{c}{}{c}{}\r\n", csv_cell(&r.path), style.size(r.bytes), r.bytes, r.files, day(r.modified));
            }
        }
        s
    }

    pub fn html(&self, style: &Style) -> String {
        let t = |en: &'static str, tr: &'static str| if style.turkish { tr } else { en };
        let share = |b: u64| b as f64 * 100.0 / self.bytes.max(1) as f64;
        let bar = |part: f64| format!("<td class=b><i style=\"width:{part:.1}%\"></i>");
        let mut s = format!("<!doctype html><html lang={}>{HEAD}{}</style><main>", t("en", "tr"), BRAND.trim());
        let _ = write!(s, "<header><b>gigabelly</b><span>{}</span></header>", esc(&style.date));
        let _ = write!(
            s,
            "<h1>{}</h1><p class=path>{}</p><p class=big>{}</p><p>{} {}</p>",
            t("Disk report", "Disk raporu"), esc(&self.root), style.size(self.bytes), style.count(self.files), t("files", "dosya")
        );
        if self.unreadable_folders > 0 {
            let n = style.count(self.unreadable_folders as u32);
            let _ = write!(s, "<p class=note>{} {n}</p>", t("The total may be low. Folders that could not be read:", "Toplam eksik olabilir. Okunamayan klasör sayısı:"));
        }
        if let Some(d) = &self.disk {
            let _ = write!(
                s,
                "<h2>{} <small>{}</small></h2><div class=disk><i style=\"width:{:.1}%\"></i></div><p class=ends><span>{} {}</span><span>{} {}</span></p>",
                t("Disk", "Disk"), esc(&d.mount), d.used as f64 * 100.0 / d.total.max(1) as f64,
                style.size(d.used), t("used", "dolu"), style.size(d.free), t("free", "boş")
            );
        }
        let _ = write!(s, "<h2>{}</h2><table>", t("File types", "Dosya türleri"));
        for k in &self.kinds {
            let _ = write!(s, "<tr><td>{}{}<td class=n>{}</tr>", kind_name(k.kind, style.turkish), bar(share(k.bytes)), style.size(k.bytes));
        }
        let _ = write!(s, "</table><h2>{}</h2><table>", t("Largest folders", "En büyük klasörler"));
        let below = |r: &'_ Row| r.path.strip_prefix(&self.root).unwrap_or(&r.path).trim_start_matches(MAIN_SEPARATOR).to_string();
        let named: Vec<_> = self.folders.iter().map(|r| (below(r), r.bytes)).collect();
        for (name, bytes) in named.iter().filter(|(n, _)| !n.contains(MAIN_SEPARATOR)).take(TOP_FOLDERS) {
            let _ = write!(s, "<tr class=top><td>{}{}<td class=n>{}</tr>", esc(name), bar(share(*bytes)), style.size(*bytes));
            let inside = named.iter().filter_map(|(n, b)| Some((n.strip_prefix(name.as_str())?.strip_prefix(MAIN_SEPARATOR)?, *b)));
            for (n, b) in inside.take(SUBFOLDERS) {
                let _ = write!(s, "<tr class=sub><td>{}{}<td class=n>{}</tr>", esc(n), bar(share(b)), style.size(b));
            }
        }
        let _ = write!(s, "</table><h2>{}</h2>", t("Largest files", "En büyük dosyalar"));
        let table = |rows: &[Row]| {
            let mut s = String::from("<table>");
            for r in rows {
                let (folder, name) = r.path.rsplit_once(MAIN_SEPARATOR).unwrap_or(("", &r.path));
                let _ = write!(s, "<tr><td>{}<small>{}</small><td class=\"n d\">{}<td class=n>{}</tr>", esc(name), esc(folder), day(r.modified), style.size(r.bytes));
            }
            s + "</table>"
        };
        let (first, rest) = self.largest_files.split_at(self.largest_files.len().min(TOP_FILES));
        s += &table(first);
        if !rest.is_empty() {
            let _ = write!(s, "<details><summary>{} ({})</summary>{}</details>", t("More files", "Diğer dosyalar"), rest.len(), table(rest));
        }
        s + "</main></html>"
    }
}

/// Entries the HTML report shows at first. CSV and JSON contain all of them.
const TOP_FOLDERS: usize = 12;
const SUBFOLDERS: usize = 4;
const TOP_FILES: usize = 25;

/// How a report is written for its reader. The default is English, as in the command line.
#[derive(Default, Deserialize)]
pub struct Style {
    pub turkish: bool,
    /// The decimal sign is a comma.
    pub comma: bool,
    /// Creation date in the reader's format. Shown as given, may be empty.
    pub date: String,
}
impl Style {
    fn size(&self, bytes: u64) -> String {
        let s = human(bytes);
        if self.comma { s.replace('.', ",") } else { s }
    }
    fn count(&self, n: u32) -> String {
        let digits = n.to_string();
        let mut s = String::new();
        for (i, c) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i).is_multiple_of(3) {
                s.push(if self.comma { '.' } else { ',' });
            }
            s.push(c);
        }
        s
    }
}

fn kind_name(k: Kind, turkish: bool) -> &'static str {
    let (en, tr) = match k {
        Kind::Media => ("Video and audio", "Video ve ses"),
        Kind::Code => ("Code and models", "Kod ve modeller"),
        Kind::Archive => ("Archives and installers", "Arşiv ve kurulum"),
        Kind::Doc => ("Documents and data", "Belge ve veri"),
        Kind::App => ("App files", "Uygulama dosyaları"),
        Kind::Image => ("Images", "Görseller"),
        Kind::Other => ("Everything else", "Geri kalan"),
        Kind::Folder => ("Folders", "Klasörler"),
    };
    if turkish { tr } else { en }
}

/// Date in UTC as `2026-12-24`, which spreadsheets recognize. Empty if unknown.
fn day(secs: u32) -> String {
    if secs == 0 {
        return String::new();
    }
    // Days are counted from March 1 of year 0, so that a leap day ends its year.
    let z = i64::from(secs / 86_400) + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    format!("{:04}-{m:02}-{d:02}", yoe + era * 400 + i64::from(m <= 2))
}

const HEAD: &str = "<meta charset=utf-8><meta name=viewport content=\"width=device-width\"><meta http-equiv=Content-Security-Policy content=\"default-src 'none'; style-src 'unsafe-inline'\"><title>Chonk Report</title><style>
:root{color-scheme:light dark;--bg:#fbfaf7;--text:#1f1c18;--muted:#6a6357;--line:#e6e1d6;--track:#ece7dc;--bar:var(--brand)}
@media(prefers-color-scheme:dark){:root{--bg:#141414;--text:#f7f4ed;--muted:#aaa499;--line:#2c2c2a;--track:#2a2a28;--bar:color-mix(in srgb,var(--brand) 78%,#fff)}}
body{font:15px/1.5 system-ui;background:var(--bg);color:var(--text);margin:0}
main{max-width:760px;margin:0 auto;padding:40px 24px 80px}
header{display:flex;justify-content:space-between;color:var(--muted);margin-bottom:44px}header b{color:var(--bar)}
h1{font-size:26px;font-weight:500;margin:0}h2{font-size:18px;font-weight:600;margin:52px 0 10px}
p{margin:0}.path,.note,.ends,small{color:var(--muted)}.path,td{overflow-wrap:anywhere}
.big{font-size:60px;font-weight:300;letter-spacing:-.035em;line-height:1.1;margin:26px 0 4px}.note{margin-top:8px}
h2 small{font-weight:400;font-size:13px;margin-left:6px}.ends{display:flex;justify-content:space-between;margin-top:8px}
.disk,.b i{border-radius:4px;overflow:hidden}.disk{height:12px;background:var(--track)}.disk i,.b i{display:block;height:100%;background:var(--bar)}
table{width:100%;border-collapse:collapse}td{padding:9px 0;border-top:1px solid var(--line)}tr:first-child td{border-top:0}
td small{display:block;font-size:12px}.n{text-align:right;white-space:nowrap;padding-left:24px;font-variant-numeric:tabular-nums;width:1%}.d{color:var(--muted)}
.b{width:34%;padding-left:24px}.b i{height:6px;min-width:2px}
.top td:first-child{font-weight:600}.sub td{border:0;padding:3px 0;color:var(--muted)}.sub td:first-child{padding-left:18px}.sub .b,.sub .n{padding-left:24px}.sub i{opacity:.45}.sub+.top td{padding-top:14px}
summary{cursor:pointer;color:var(--muted);padding:14px 0}
@media print{:root{color-scheme:light;--bg:#fff;--text:#000;--muted:#555;--line:#ddd;--track:#eee;--bar:var(--brand)}body{font-size:11px;print-color-adjust:exact;-webkit-print-color-adjust:exact}main{padding:0;max-width:none}tr{break-inside:avoid}h2{break-after:avoid;margin-top:28px}}
";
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
    #[test]
    fn dates_are_right() {
        let at = |s| day(s);
        assert_eq!([at(0), at(86_399), at(951_782_400), at(1_798_156_799), at(1_798_761_600)], ["", "1970-01-01", "2000-02-29", "2026-12-24", "2027-01-01"]);
    }
    #[test]
    fn numbers_follow_the_reader() {
        let tr = Style { turkish: true, comma: true, date: "<b>".into() };
        assert_eq!((tr.count(1_234_567), tr.count(999), Style::default().count(1000)), ("1.234.567".into(), "999".into(), "1,000".into()));
        let row = |p: &str| Row { path: p.replace('/', std::path::MAIN_SEPARATOR_STR), bytes: 1500, files: 1, modified: 0 };
        let r = Report {
            generator: String::new(), created: 0, root: "~".into(), bytes: 3000, files: 1234, unreadable_folders: 0, disk: None, kinds: vec![],
            folders: vec![row("~/a"), row("~/a/<i>"), row("~/ab")], largest_files: vec![row("~/a/x.mov")],
        };
        let html = r.html(&tr);
        assert!(html.contains("1.234 dosya") && html.contains("&lt;b&gt;"));
        assert!(html.contains("<tr class=top><td>a<") && html.contains("<tr class=sub><td>&lt;i&gt;<") && html.contains("<tr class=top><td>ab<"));
        assert_eq!(html.matches("class=sub>").count(), 1, "a folder with a similar name is not inside");
        assert!(r.csv(&tr).starts_with("section;path;") && r.csv(&Style::default()).starts_with("section,path,"));
    }
}
