//! `belly`: command line interface to the engine, for scripts and servers.
//! Read-only by design: it has no command that removes anything.

use belly_core::{disks, report, report::{Report, Style}, scan, Appetite, Progress, ScanOptions};
use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "belly", version, about = "Who ate my storage? Read-only disk analysis for scripts.")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Scan a folder or disk and print a report
    Scan {
        path: PathBuf,
        #[arg(long, value_enum, default_value = "table")]
        format: Format,
        /// How many folders and files to list
        #[arg(long, default_value_t = 20)]
        top: usize,
        /// Use only two threads
        #[arg(long)]
        gentle: bool,
        /// Replace the home folder with ~ in the output
        #[arg(long)]
        private: bool,
        /// Leave this folder out. Can be given more than once
        #[arg(long)]
        skip: Vec<PathBuf>,
    },
    /// List disks. With --fail-above, exits with 2 when any disk is fuller
    Disks {
        #[arg(long)]
        json: bool,
        /// Percentage, e.g. 90
        #[arg(long, value_parser = clap::value_parser!(u8).range(1..=100))]
        fail_above: Option<u8>,
    },
}

#[derive(Clone, ValueEnum)]
enum Format {
    Table,
    Json,
    Csv,
    Html,
}

fn main() -> ExitCode {
    belly_core::scan::dont_download_cloud_files();
    match Cli::parse().cmd {
        Cmd::Scan { path, format, top, gentle, private, skip } => {
            // Skipped folders are compared by full path.
            let skip = skip.into_iter().filter_map(|p| std::fs::canonicalize(p).ok()).collect();
            let t0 = std::time::Instant::now();
            let appetite = if gentle { Appetite::Nibble } else { Appetite::Normal };
            let tree = match scan(&ScanOptions { root: path, appetite, skip }, &Progress::default()) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("belly: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let took = t0.elapsed();
            let r = Report::build(&tree, None, top, private);
            match format {
                Format::Json => println!("{}", r.json()),
                Format::Csv => print!("{}", r.csv(&Style::default())),
                Format::Html => println!("{}", r.html(&Style::default())),
                Format::Table => {
                    for (title, rows) in [("FOLDERS", &r.folders), ("LARGEST FILES", &r.largest_files)] {
                        println!("{title}");
                        for row in rows {
                            println!("{:>10}  {}", report::human(row.bytes), row.path);
                        }
                        println!();
                    }
                    println!("{} in {} files", report::human(r.bytes), r.files);
                }
            }
            eprintln!("scanned in {:.2}s, {} unreadable folders", took.as_secs_f64(), r.unreadable_folders);
            ExitCode::SUCCESS
        }
        Cmd::Disks { json, fail_above } => {
            let disks = disks::list();
            if json {
                println!("{}", serde_json::to_string_pretty(&disks).unwrap_or_default());
            }
            let mut over = false;
            for d in &disks {
                let pct = d.used as f64 / d.total as f64 * 100.0;
                over |= fail_above.is_some_and(|f| pct > f as f64);
                if !json {
                    println!("{:>5.1}%  {:>10} free of {:>10}  {}", pct, report::human(d.free), report::human(d.total), d.mount);
                }
            }
            if over { ExitCode::from(2) } else { ExitCode::SUCCESS }
        }
    }
}
