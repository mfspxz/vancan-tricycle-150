//! graph-checker CLI.
//!
//! Usage:
//!   graph-checker --repo <path> [--config <path>] [--json]
//!
//! --config defaults to <repo>/separation.conf. Exit 0 when the
//! repo is SEPARATED (no edge crosses a domain boundary), exit 1
//! when VIOLATED or when the graph cannot be built (unassigned or
//! ambiguous file, unreadable config).

use graph_checker::{build_graph, render_json, render_text, verdict, Config};
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

fn usage() -> ! {
    eprintln!("usage: graph-checker --repo <path> [--config <path>] [--json]");
    std::process::exit(2);
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let mut repo: Option<PathBuf> = None;
    let mut config: Option<PathBuf> = None;
    let mut json = false;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--repo" => {
                i += 1;
                if i >= args.len() {
                    usage();
                }
                repo = Some(PathBuf::from(&args[i]));
            }
            "--config" => {
                i += 1;
                if i >= args.len() {
                    usage();
                }
                config = Some(PathBuf::from(&args[i]));
            }
            "--json" => json = true,
            _ => usage(),
        }
        i += 1;
    }
    let Some(repo) = repo else { usage() };
    let config_path = config.unwrap_or_else(|| repo.join("separation.conf"));
    let config_text = match fs::read_to_string(&config_path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("graph-checker: cannot read config {}: {}", config_path.display(), e);
            return ExitCode::from(1);
        }
    };
    let cfg = match Config::parse(&config_text) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("graph-checker: config error: {}", e);
            return ExitCode::from(1);
        }
    };
    let g = match build_graph(&repo, &cfg) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("graph-checker: {}", e);
            return ExitCode::from(1);
        }
    };
    let v = verdict(&g);
    let repo_str = repo.display().to_string();
    let cfg_str = config_path.display().to_string();
    if json {
        println!("{}", render_json(&repo_str, &cfg_str, &g, &v));
    } else {
        print!("{}", render_text(&repo_str, &cfg_str, &g, &v));
    }
    if v.separated {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
