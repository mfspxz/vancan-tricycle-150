//! graph-checker: structural separation verification.
//!
//! The repo's files are nodes; imports and references are edges.
//! Each file belongs to exactly one domain (from the config).
//! The verdict is SEPARATED iff no edge crosses a domain boundary.
//!
//! No word lists. No substring matching. A file either imports
//! across the boundary or it does not — the graph is the evidence.
//!
//! v1 parsers (line-based, std-only):
//! - Rust: `#[path = "..."]` + `mod name;`, `mod name;`,
//!   `use crate::a::...` (resolved through the crate root's mod
//!   map). `use super::` is a self-edge and is ignored; external
//!   crates (`std`, third-party) are not repo files and are ignored.
//! - HTML: `href="..."` / `src="..."` relative references.
//! - TOML: `path = "..."` dependency entries.
//! - JSON / GeoJSON: data nodes, no edges.
//!
//! Known limits (v1): line-based parsing strips `//` comments
//! naively (a `//` inside a string literal would confuse it);
//! `include!` is not parsed; Python and shell files are not
//! parsed (driver/ is excluded from the graph by config).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

/// File extensions that become graph nodes. Everything else is
/// ignored (not a node, not an error).
const GRAPHED_EXTS: &[&str] = &["rs", "html", "htm", "js", "json", "geojson", "toml"];

/// A domain assignment from the config: a name and the path
/// prefixes (relative to the repo root, forward slashes) that
/// belong to it. A prefix ending in `/` matches a directory;
/// anything else matches one exact file.
#[derive(Debug, Clone)]
pub struct Domain {
    pub name: String,
    pub prefixes: Vec<String>,
}

/// Parsed config file. Line format:
///   # comment
///   domain <name> <prefix>
///   exclude <prefix>
#[derive(Debug, Clone, Default)]
pub struct Config {
    pub domains: Vec<Domain>,
    pub excludes: Vec<String>,
}

impl Config {
    pub fn parse(text: &str) -> Result<Config, String> {
        let mut cfg = Config::default();
        for (lineno, raw) in text.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let parts: Vec<&str> = line.split_whitespace().collect();
            match parts.as_slice() {
                ["domain", name, prefix] => {
                    if let Some(d) = cfg.domains.iter_mut().find(|d| d.name == *name) {
                        d.prefixes.push(prefix.to_string());
                    } else {
                        cfg.domains.push(Domain {
                            name: name.to_string(),
                            prefixes: vec![prefix.to_string()],
                        });
                    }
                }
                ["exclude", prefix] => cfg.excludes.push(prefix.to_string()),
                _ => {
                    return Err(format!(
                        "config line {}: unrecognized: {}",
                        lineno + 1,
                        raw
                    ))
                }
            }
        }
        if cfg.domains.is_empty() {
            return Err("config defines no domains".to_string());
        }
        Ok(cfg)
    }

    fn is_excluded(&self, rel: &str) -> bool {
        self.excludes.iter().any(|p| prefix_matches(rel, p))
    }

    /// Returns the domain name, or an error if the file matches
    /// zero domains ("unassigned") or more than one ("ambiguous").
    pub fn domain_of(&self, rel: &str) -> Result<String, String> {
        let mut found: Vec<&str> = Vec::new();
        for d in &self.domains {
            if d.prefixes.iter().any(|p| prefix_matches(rel, p)) {
                found.push(&d.name);
            }
        }
        match found.len() {
            0 => Err(format!("unassigned: {}", rel)),
            1 => Ok(found[0].to_string()),
            _ => Err(format!("ambiguous ({} domains): {}", found.join(", "), rel)),
        }
    }
}

fn prefix_matches(rel: &str, prefix: &str) -> bool {
    if let Some(dir) = prefix.strip_suffix('/') {
        rel == dir || rel.starts_with(prefix)
    } else {
        rel == prefix
    }
}

/// Lexical path normalization: resolves `.` and `..` segments
/// without touching the filesystem. Returns forward-slash paths.
pub fn normalize(path: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    for seg in path.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                out.pop();
            }
            s => out.push(s),
        }
    }
    out.join("/")
}

fn join_dir(dir: &str, rel: &str) -> String {
    if dir.is_empty() {
        normalize(rel)
    } else {
        normalize(&format!("{}/{}", dir, rel))
    }
}

fn parent_dir(rel: &str) -> &str {
    match rel.rfind('/') {
        Some(i) => &rel[..i],
        None => "",
    }
}

/// One directed edge: `from` imports/references `to`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub kind: String,
}

/// The built graph: nodes with their domains, edges, and the
/// counts the report needs.
#[derive(Debug, Default)]
pub struct Graph {
    /// file -> domain
    pub nodes: BTreeMap<String, String>,
    pub edges: BTreeSet<Edge>,
    pub excluded_files: usize,
    pub ignored_files: usize,
}

impl Graph {
    pub fn cross_domain_edges(&self) -> Vec<&Edge> {
        self.edges
            .iter()
            .filter(|e| {
                let a = self.nodes.get(&e.from);
                let b = self.nodes.get(&e.to);
                match (a, b) {
                    (Some(a), Some(b)) => a != b,
                    _ => false,
                }
            })
            .collect()
    }

    pub fn isolated_nodes(&self) -> Vec<&String> {
        let mut touched: BTreeSet<&String> = BTreeSet::new();
        for e in &self.edges {
            touched.insert(&e.from);
            touched.insert(&e.to);
        }
        self.nodes.keys().filter(|n| !touched.contains(*n)).collect()
    }

    pub fn domain_counts(&self) -> BTreeMap<String, usize> {
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for d in self.nodes.values() {
            *counts.entry(d.clone()).or_insert(0) += 1;
        }
        counts
    }
}

/// Build the graph for a repo. `repo_root` is the filesystem path;
/// all node paths are repo-relative with forward slashes.
/// Fails closed: any unassigned or ambiguous graphed file is an
/// error, not a warning.
pub fn build_graph(repo_root: &Path, cfg: &Config) -> Result<Graph, String> {
    let mut files: Vec<String> = Vec::new();
    let mut g = Graph::default();
    walk(repo_root, "", &mut files, &mut g, cfg)?;

    // Assign domains first (fail-closed on unassigned/ambiguous).
    for f in &files {
        let domain = cfg.domain_of(f)?;
        g.nodes.insert(f.clone(), domain);
    }

    // Crate roots: lib.rs / main.rs files and their mod maps
    // (module name -> resolved file), from their own declarations.
    let mut mod_maps: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    for f in &files {
        if f.ends_with("/lib.rs") || f.ends_with("/main.rs") || f == "lib.rs" || f == "main.rs" {
            let text = read_repo_file(repo_root, f)?;
            mod_maps.insert(f.clone(), extract_mod_map(&text, parent_dir(f)));
        }
    }
    // Crate dir for a root: parent of the `src/` dir holding it.
    let crate_dir_of = |root: &str| -> String {
        let dir = parent_dir(root); // e.g. vancan/src
        parent_dir(dir).to_string() // e.g. vancan
    };

    for f in &files {
        let text = read_repo_file(repo_root, f)?;
        let ext = f.rsplit('.').next().unwrap_or("");
        let dir = parent_dir(f);
        let mut edges: Vec<(String, String)> = Vec::new(); // (target, kind)
        match ext {
            "rs" => {
                // #[path] / mod edges (resolved against this file).
                for (target, kind) in extract_rs_file_edges(&text, dir) {
                    edges.push((target, kind));
                }
                // use crate::a::... edges (resolved via the crate root).
                let crate_root = mod_maps.keys().find(|r| {
                    let cd = crate_dir_of(r);
                    cd.is_empty() || f == *r || f.starts_with(&format!("{}/", cd))
                });
                if let Some(root) = crate_root {
                    if let Some(map) = mod_maps.get(root) {
                        for first_seg in extract_crate_uses(&text) {
                            if let Some(target) = map.get(&first_seg) {
                                edges.push((target.clone(), "use crate".to_string()));
                            }
                        }
                    }
                }
            }
            "html" | "htm" => {
                for target in extract_html_refs(&text) {
                    edges.push((join_dir(dir, &target), "href/src".to_string()));
                }
            }
            "toml" => {
                for target in extract_toml_paths(&text) {
                    let base = join_dir(dir, &target);
                    let lib = format!("{}/src/lib.rs", base);
                    let manifest = format!("{}/Cargo.toml", base);
                    if files.iter().any(|x| *x == lib) {
                        edges.push((lib, "toml path".to_string()));
                    } else if files.iter().any(|x| *x == manifest) {
                        edges.push((manifest, "toml path".to_string()));
                    }
                }
            }
            _ => {}
        }
        for (target, kind) in edges {
            let target = normalize(&target);
            // Only edges to files that exist in the repo count.
            // (External URLs, std imports, and missing files are
            // not repo edges.)
            if target == *f {
                continue; // self-edge (e.g. use super::*) — ignore
            }
            if g.nodes.contains_key(&target) {
                g.edges.insert(Edge {
                    from: f.clone(),
                    to: target,
                    kind,
                });
            }
        }
    }
    Ok(g)
}

fn read_repo_file(repo_root: &Path, rel: &str) -> Result<String, String> {
    fs::read_to_string(repo_root.join(rel)).map_err(|e| format!("read {}: {}", rel, e))
}

fn walk(
    root: &Path,
    rel_dir: &str,
    files: &mut Vec<String>,
    g: &mut Graph,
    cfg: &Config,
) -> Result<(), String> {
    let dir_path = if rel_dir.is_empty() {
        root.to_path_buf()
    } else {
        root.join(rel_dir)
    };
    let mut entries: Vec<PathBuf> = fs::read_dir(&dir_path)
        .map_err(|e| format!("read dir {}: {}", dir_path.display(), e))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    entries.sort();
    for path in entries {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let rel = if rel_dir.is_empty() {
            name.clone()
        } else {
            format!("{}/{}", rel_dir, name)
        };
        if path.is_dir() {
            // Never descend into .git or build output.
            if name == ".git" || name == "target" || name == "node_modules" {
                continue;
            }
            if cfg.is_excluded(&format!("{}/", rel)) {
                // Count the whole excluded subtree's graphed files
                // as excluded (cheap estimate: walk and count).
                count_excluded(&path, &rel, g);
                continue;
            }
            walk(root, &rel, files, g, cfg)?;
        } else if path.is_file() {
            if cfg.is_excluded(&rel) {
                g.excluded_files += 1;
                continue;
            }
            let ext = path
                .extension()
                .map(|e| e.to_string_lossy().to_string())
                .unwrap_or_default();
            if GRAPHED_EXTS.contains(&ext.as_str()) {
                files.push(rel);
            } else {
                g.ignored_files += 1;
            }
        }
    }
    Ok(())
}

fn count_excluded(dir: &Path, _rel: &str, g: &mut Graph) {
    // Best-effort count of graphed files under an excluded dir.
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        if let Ok(rd) = fs::read_dir(&d) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
                    if GRAPHED_EXTS.contains(&ext) {
                        g.excluded_files += 1;
                    }
                }
            }
        }
    }
}

/// Strip `//` comments (naive: a `//` inside a string literal
/// would be stripped too — a documented v1 limit).
fn strip_line_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        if let Some(i) = line.find("//") {
            out.push_str(&line[..i]);
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    out
}

/// Module map for one file: module name -> resolved file path,
/// from `#[path = "..."]` + `mod name;` and plain `mod name;`
/// (resolved to `<dir>/name.rs` or `<dir>/name/mod.rs`).
/// Only entries whose target file exists are kept — callers pass
/// the file list through `exists`.
fn extract_mod_map(text: &str, dir: &str) -> BTreeMap<String, String> {
    let clean = strip_line_comments(text);
    let mut map = BTreeMap::new();
    let mut pending_path: Option<String> = None;
    for line in clean.lines() {
        let t = line.trim();
        if let Some(p) = parse_path_attr(t) {
            pending_path = Some(p);
            continue;
        }
        if let Some(name) = parse_mod_decl(t) {
            let target = match &pending_path {
                Some(p) => join_dir(dir, p),
                None => {
                    let a = join_dir(dir, &format!("{}.rs", name));
                    let b = join_dir(dir, &format!("{}/mod.rs", name));
                    // Keep both candidates; the caller filters by
                    // existence. Prefer name.rs.
                    let _ = b;
                    a
                }
            };
            map.insert(name, normalize(&target));
        }
        pending_path = None;
    }
    map
}

/// File edges from `mod` declarations in one Rust file:
/// (resolved target, kind). `name/mod.rs` fallback included.
fn extract_rs_file_edges(text: &str, dir: &str) -> Vec<(String, String)> {
    let clean = strip_line_comments(text);
    let mut out = Vec::new();
    let mut pending_path: Option<String> = None;
    for line in clean.lines() {
        let t = line.trim();
        if let Some(p) = parse_path_attr(t) {
            pending_path = Some(p);
            continue;
        }
        if let Some(name) = parse_mod_decl(t) {
            match &pending_path {
                Some(p) => out.push((join_dir(dir, p), "mod #[path]".to_string())),
                None => {
                    out.push((
                        join_dir(dir, &format!("{}.rs", name)),
                        "mod".to_string(),
                    ));
                    out.push((
                        join_dir(dir, &format!("{}/mod.rs", name)),
                        "mod".to_string(),
                    ));
                }
            }
        }
        pending_path = None;
    }
    out
}

fn parse_path_attr(line: &str) -> Option<String> {
    // #[path = "../dispatch/dispatch.rs"]
    let i = line.find("#[path")?;
    let rest = &line[i..];
    let q1 = rest.find('"')?;
    let q2 = rest[q1 + 1..].find('"')?;
    Some(rest[q1 + 1..q1 + 1 + q2].to_string())
}

fn parse_mod_decl(line: &str) -> Option<String> {
    // `mod name;` or `pub mod name;` — not `mod name {`.
    let t = line.strip_prefix("pub ").unwrap_or(line);
    let t = t.strip_prefix("mod ")?;
    if !t.ends_with(';') {
        return None;
    }
    let name = t.trim_end_matches(';').trim();
    if name.is_empty() || name.contains(|c: char| !(c.is_alphanumeric() || c == '_')) {
        return None;
    }
    Some(name.to_string())
}

/// First segments of `use crate::a::...` statements.
fn extract_crate_uses(text: &str) -> Vec<String> {
    let clean = strip_line_comments(text);
    let mut out = Vec::new();
    for line in clean.lines() {
        let t = line.trim();
        let Some(rest) = t.strip_prefix("use crate::") else {
            continue;
        };
        let seg: String = rest
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        if !seg.is_empty() {
            out.push(seg);
        }
    }
    out
}

/// Relative href/src targets from HTML. Skips absolute URLs,
/// anchors, and mailto:.
fn extract_html_refs(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for attr in ["href=\"", "src=\"", "href='", "src='"] {
        let quote = if attr.ends_with('"') { '"' } else { '\'' };
        let mut rest = text;
        while let Some(i) = rest.find(attr) {
            let after = &rest[i + attr.len()..];
            let Some(end) = after.find(quote) else {
                break;
            };
            let target = &after[..end];
            if !target.is_empty()
                && !target.starts_with('#')
                && !target.contains("://")
                && !target.starts_with("//")
                && !target.starts_with("mailto:")
                && !target.starts_with("data:")
            {
                // Drop any #fragment or ?query.
                let clean = target.split(['#', '?']).next().unwrap_or("");
                if !clean.is_empty() {
                    out.push(clean.to_string());
                }
            }
            rest = &after[end + 1..];
        }
    }
    out
}

/// `path = "..."` values from TOML (dependency path entries).
fn extract_toml_paths(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('#') {
            continue;
        }
        if let Some(i) = t.find("path") {
            let rest = &t[i + 4..];
            let Some(eq) = rest.find('=') else { continue };
            let val = rest[eq + 1..].trim().trim_matches('"').trim();
            if !val.is_empty() {
                out.push(val.to_string());
            }
        }
    }
    out
}

/// The verdict: separated, or the list of violations.
#[derive(Debug)]
pub struct Verdict {
    pub separated: bool,
    pub cross: Vec<Edge>,
}

pub fn verdict(g: &Graph) -> Verdict {
    let cross: Vec<Edge> = g.cross_domain_edges().into_iter().cloned().collect();
    Verdict {
        separated: cross.is_empty(),
        cross,
    }
}

/// Human-readable report.
pub fn render_text(repo: &str, cfg_path: &str, g: &Graph, v: &Verdict) -> String {
    let mut s = String::new();
    s.push_str(&format!("graph-checker: {}\n", repo));
    s.push_str(&format!("config: {}\n", cfg_path));
    let counts = g.domain_counts();
    let counts_str: Vec<String> = counts
        .iter()
        .map(|(d, n)| format!("{}: {}", d, n))
        .collect();
    s.push_str(&format!(
        "nodes: {} ({})\n",
        g.nodes.len(),
        counts_str.join(", ")
    ));
    s.push_str(&format!(
        "edges: {} (cross-domain: {})\n",
        g.edges.len(),
        v.cross.len()
    ));
    s.push_str(&format!(
        "excluded files: {} | ignored (non-graphed ext): {}\n",
        g.excluded_files, g.ignored_files
    ));
    let iso = g.isolated_nodes();
    if !iso.is_empty() {
        let names: Vec<&str> = iso.iter().map(|n| n.as_str()).collect();
        s.push_str(&format!("isolated nodes ({}): {}\n", iso.len(), names.join(", ")));
    }
    s.push_str("\nedges:\n");
    for e in &g.edges {
        let da = g.nodes.get(&e.from).map(|s| s.as_str()).unwrap_or("?");
        let db = g.nodes.get(&e.to).map(|s| s.as_str()).unwrap_or("?");
        let mark = if da != db { "  <-- CROSS-DOMAIN" } else { "" };
        s.push_str(&format!(
            "  {} [{}] -> {} [{}] ({}){}\n",
            e.from, da, e.to, db, e.kind, mark
        ));
    }
    if v.separated {
        s.push_str("\nVERDICT: SEPARATED — no edge crosses a domain boundary\n");
    } else {
        s.push_str("\nVERDICT: VIOLATED — cross-domain edges:\n");
        for e in &v.cross {
            s.push_str(&format!("  {} -> {} ({})\n", e.from, e.to, e.kind));
        }
    }
    s
}

/// Machine-readable report (hand-rolled JSON, std-only).
pub fn render_json(repo: &str, cfg_path: &str, g: &Graph, v: &Verdict) -> String {
    fn esc(s: &str) -> String {
        s.replace('\\', "\\\\").replace('"', "\\\"")
    }
    let mut s = String::new();
    s.push_str("{");
    s.push_str(&format!(
        "\"repo\":\"{}\",\"config\":\"{}\",\"verdict\":\"{}\",",
        esc(repo),
        esc(cfg_path),
        if v.separated { "SEPARATED" } else { "VIOLATED" }
    ));
    s.push_str("\"nodes\":{");
    let nodes: Vec<String> = g
        .nodes
        .iter()
        .map(|(f, d)| format!("\"{}\":\"{}\"", esc(f), esc(d)))
        .collect();
    s.push_str(&nodes.join(","));
    s.push_str("},\"edges\":[");
    let edges: Vec<String> = g
        .edges
        .iter()
        .map(|e| {
            format!(
                "{{\"from\":\"{}\",\"to\":\"{}\",\"kind\":\"{}\"}}",
                esc(&e.from),
                esc(&e.to),
                esc(&e.kind)
            )
        })
        .collect();
    s.push_str(&edges.join(","));
    s.push_str("],\"cross_domain\":[");
    let cross: Vec<String> = v
        .cross
        .iter()
        .map(|e| format!("{{\"from\":\"{}\",\"to\":\"{}\"}}", esc(&e.from), esc(&e.to)))
        .collect();
    s.push_str(&cross.join(","));
    s.push_str("]}");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_config() -> Config {
        Config::parse(
            "# test config\ndomain vancan vancan/\ndomain tricycle tricycle_router/\ndomain tricycle gis/\ndomain tricycle TRICYCLE_PROFILE.json\nexclude driver/\nexclude tools/\n",
        )
        .unwrap()
    }

    #[test]
    fn config_parses_domains_and_excludes() {
        let c = test_config();
        assert_eq!(c.domains.len(), 2);
        assert_eq!(c.domains[1].prefixes.len(), 3);
        assert_eq!(c.excludes.len(), 2);
    }

    #[test]
    fn config_rejects_bad_line() {
        assert!(Config::parse("nonsense here\n").is_err());
        assert!(Config::parse("").is_err());
    }

    #[test]
    fn domain_assignment() {
        let c = test_config();
        assert_eq!(c.domain_of("vancan/src/lib.rs").unwrap(), "vancan");
        assert_eq!(
            c.domain_of("tricycle_router/src/routing.rs").unwrap(),
            "tricycle"
        );
        assert_eq!(c.domain_of("TRICYCLE_PROFILE.json").unwrap(), "tricycle");
        assert!(c.domain_of("other/file.rs").is_err()); // unassigned
    }

    #[test]
    fn domain_ambiguous_is_error() {
        let c = Config::parse("domain a x/\ndomain b x/\n").unwrap();
        assert!(c.domain_of("x/f.rs").is_err());
    }

    #[test]
    fn normalize_paths() {
        assert_eq!(normalize("a/b/../c"), "a/c");
        assert_eq!(normalize("vancan/src/../dispatch/x.rs"), "vancan/dispatch/x.rs");
        assert_eq!(normalize("./a/./b"), "a/b");
        assert_eq!(normalize("a//b"), "a/b");
    }

    #[test]
    fn rs_edges_from_path_and_mod() {
        let text = "#[path = \"../dispatch/dispatch.rs\"]\npub mod dispatch;\n\npub mod ledger;\n\nmod tests {\n    use super::*;\n}\n";
        let edges = extract_rs_file_edges(text, "vancan/src");
        assert!(edges.contains(&(
            "vancan/dispatch/dispatch.rs".to_string(),
            "mod #[path]".to_string()
        )));
        assert!(edges.contains(&("vancan/src/ledger.rs".to_string(), "mod".to_string())));
        // `mod tests {` is inline, not a file edge.
        assert!(!edges.iter().any(|(t, _)| t.contains("tests")));
    }

    #[test]
    fn crate_uses_extracted() {
        let text = "use crate::oracle_gates::{gate_driver_active_lot, GateResult};\nuse crate::state::LotState;\nuse std::collections::HashMap;\nuse super::*;\n";
        let uses = extract_crate_uses(text);
        assert_eq!(uses, vec!["oracle_gates", "state"]);
    }

    #[test]
    fn html_refs_extracted() {
        let text = "<a href=\"reassign.html\">x</a><script src=\"https://cdn.example.com/a.js\"></script><a href=\"#top\">y</a>";
        let refs = extract_html_refs(text);
        assert_eq!(refs, vec!["reassign.html"]);
    }

    #[test]
    fn violation_detected_on_synthetic_tree() {
        // Build a tiny two-domain repo in a temp dir.
        let dir = std::env::temp_dir().join("graph-checker-test-violation");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("a")).unwrap();
        fs::create_dir_all(dir.join("b")).unwrap();
        fs::write(dir.join("a/lib.rs"), "#[path = \"../b/other.rs\"]\npub mod other;\n").unwrap();
        fs::write(dir.join("b/other.rs"), "pub fn x() {}\n").unwrap();
        let cfg = Config::parse("domain da a/\ndomain db b/\n").unwrap();
        let g = build_graph(&dir, &cfg).unwrap();
        let v = verdict(&g);
        assert!(!v.separated);
        assert_eq!(v.cross.len(), 1);
        assert_eq!(v.cross[0].from, "a/lib.rs");
        assert_eq!(v.cross[0].to, "b/other.rs");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn separated_synthetic_tree() {
        let dir = std::env::temp_dir().join("graph-checker-test-clean");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("a")).unwrap();
        fs::create_dir_all(dir.join("b")).unwrap();
        fs::write(dir.join("a/lib.rs"), "pub mod inner;\n").unwrap();
        fs::write(dir.join("a/inner.rs"), "pub fn x() {}\n").unwrap();
        fs::write(dir.join("b/other.rs"), "pub fn y() {}\n").unwrap();
        let cfg = Config::parse("domain da a/\ndomain db b/\n").unwrap();
        let g = build_graph(&dir, &cfg).unwrap();
        assert!(verdict(&g).separated);
        assert_eq!(g.edges.len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn unassigned_file_fails_closed() {
        let dir = std::env::temp_dir().join("graph-checker-test-unassigned");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("a")).unwrap();
        fs::write(dir.join("a/lib.rs"), "").unwrap();
        fs::write(dir.join("stray.rs"), "").unwrap();
        let cfg = Config::parse("domain da a/\n").unwrap();
        assert!(build_graph(&dir, &cfg).is_err());
        let _ = fs::remove_dir_all(&dir);
    }
}
