# graph-checker

Structural separation verification. The repo's files are nodes;
imports and references are edges. Each file belongs to exactly one
domain (from `separation.conf` at the repo root). The verdict is
SEPARATED iff no edge crosses a domain boundary.

No word lists. No substring matching. A file either imports across
the boundary or it does not — the graph is the evidence.

This replaces the word-ban greps (programme tasks 107/130/132/144)
as the separation mechanism. The greps were a textual shadow of
the real rule: the tricycle side has no edges to the bottle-return
side. A grep cannot tell a negation from a claim ("caller can log"
tripped the old check; so did a sentence saying we do NOT do the
thing). The graph can.

## Build and run

```sh
cd tools/graph-checker
cargo test          # 11 tests
cargo build --release
./target/release/graph-checker --repo <path-to-repo> [--json]
```

`--config` defaults to `<repo>/separation.conf`. Exit 0 when
SEPARATED, exit 1 when VIOLATED or when the graph cannot be built.

## Config format (`separation.conf`)

```
domain vancan vancan/
domain tricycle tricycle_router/
domain tricycle gis/
domain tricycle TRICYCLE_PROFILE.json
exclude driver/
exclude tools/
```

A prefix ending in `/` matches a directory; anything else matches
one exact file. Files under an `exclude` prefix are not graph nodes
(programme tooling, not app code). A graphed file matching no
domain fails the run — the config must cover the whole repo,
explicitly. A file matching two domains is also an error.

## What it parses (v1, std-only, no dependencies)

- Rust: `#[path = "..."]` + `mod name;`, `mod name;`,
  `use crate::a::...` (resolved through the crate root's mod map).
  `use super::` is a self-edge and is ignored; external crates are
  not repo files and are ignored.
- HTML: relative `href="..."` / `src="..."` references.
- TOML: `path = "..."` dependency entries.
- JSON / GeoJSON: data nodes, no edges.

## Dogfood (2026-11-21, run against this repo)

```
nodes: 27 (tricycle: 8, vancan: 19)
edges: 9 (cross-domain: 0)
VERDICT: SEPARATED
```

All 9 edges are internal to VanCan (lib.rs -> 4 modules, payout ->
ledger, dispatch -> oracle_gates + state, 2 HTML links). The
tricycle side has no edges at all: the router is a single
standalone file with no imports, and the GeoJSON files are data.

Negative test (same day): a planted `#[path]` import from the
router to the payout module was caught — VERDICT: VIOLATED, exit 1.

## Known limits (v1)

- Line-based parsing strips `//` comments naively (a `//` inside a
  string literal would confuse it).
- `include!` is not parsed.
- Python and shell files are not parsed (driver/ is excluded from
  the graph by config).
- `mod name;` resolves to `name.rs` first; `name/mod.rs` is only
  tried as a fallback edge candidate (both are emitted; only the
  one that exists in the repo becomes an edge).
