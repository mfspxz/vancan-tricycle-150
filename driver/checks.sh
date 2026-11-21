#!/bin/bash
# checks.sh — deterministic ACCEPT checks for the 150-task work order.
# Usage: bash driver/checks.sh NNN   (run from the programme repo root)
# Exit 0 = ACCEPT PASS, 1 = FAIL (reason on stdout).
# Rule: a task is NOT done unless this passes. No LLM self-grading counts.
# Self-sufficient PATH: cargo lives in ~/.cargo/bin, not on a bare exec's
# PATH (caught at the A1 gate Nov 20 — 033 "failed" only for that reason).
export PATH="$HOME/.opencode/bin:$HOME/.cargo/bin:$PATH"
set -u
N="$1"
TASKS="TASKS-150-2026-11-20.md"

fail() { echo "FAIL task $N: $1"; exit 1; }
need_file() { [ -f "$1" ] || fail "missing file: $1"; }
need_dir() { [ -d "$1" ] || fail "missing dir: $1"; }
need_grep() { grep -qi -- "$2" "$1" 2>/dev/null || fail "missing '$2' in $1"; }
need_grep_cs() { grep -q -- "$2" "$1" 2>/dev/null || fail "missing '$2' in $1"; }
zero_grep() { local c; c=$(grep -ri -- "$2" "$1" 2>/dev/null | wc -l); [ "$c" = "0" ] || fail "$c forbidden hits for '$2' in $1"; }
# REGRESS=1 skips cargo test (regression sweeps check content preservation,
# not tests; the task's own check already ran cargo test for real).
# NOTE: the old version piped cargo test through `tail -3`, whose exit 0
# masked every cargo failure (pipefail bug, caught at the A1 gate Nov 20).
cargo_ok() { [ -n "${REGRESS:-}" ] && return 0; (cd vancan && cargo test --quiet > ../driver/logs/cargo-test.log 2>&1) || fail "cargo test failed in vancan/ (see driver/logs/cargo-test.log)"; }
valid_json() { python3 -m json.tool "$1" >/dev/null 2>&1 || fail "invalid JSON: $1"; }
task_text() { grep "^$N " "$TASKS" | head -1; }

# Tricycle app dir: recorded by task 076 in TRICYCLE_GIS_INVENTORY.md.
# Resolve once: first path-looking line in the inventory, else the known dir.
tri_dir() {
  if [ -f TRICYCLE_GIS_INVENTORY.md ]; then
    grep -oE "/[^ ]*tricycle[^ ]*|/[^ ]*gis[^ ]*" TRICYCLE_GIS_INVENTORY.md 2>/dev/null | head -1
  fi
}

case "$N" in
  001) need_file vancan/VANCAN_PERFECT.md; need_grep vancan/VANCAN_PERFECT.md "VanCan"; need_grep vancan/VANCAN_PERFECT.md "69%";;
  002) need_grep vancan/VANCAN_PERFECT.md "69%"; need_grep vancan/VANCAN_PERFECT.md "0 errors";;
  003) need_grep vancan/VANCAN_PERFECT.md "total redeemed";;
  004) need_grep vancan/VANCAN_PERFECT.md "No lost lots"; need_grep vancan/VANCAN_PERFECT.md "No double-assignments";;
  005) need_grep vancan/VANCAN_PERFECT.md "30s";;
  006) need_grep vancan/VANCAN_PERFECT.md "1 hour";;
  007) need_grep vancan/VANCAN_PERFECT.md "Rejected count"; need_grep vancan/VANCAN_PERFECT.md "100%";;
  008) need_grep_cs vancan/VANCAN_PERFECT.md "NO LIVE PICKUP TESTING TODAY";;
  009) need_file vancan/VANCAN_MATCHING.md; need_grep vancan/VANCAN_MATCHING.md "closest available driver";;
  010) need_grep vancan/VANCAN_MATCHING.md "No ML"; need_grep vancan/VANCAN_MATCHING.md "no surge"; need_grep vancan/VANCAN_MATCHING.md "no batching";;
  011) need_dir vancan/canner; need_dir vancan/driver; need_dir vancan/admin; need_dir vancan/dispatch; need_dir vancan/payout; need_file vancan/README.md; need_grep vancan/README.md "canner";;
  012) need_file vancan/schema.sql; for t in canners lots drivers assignments depot_receipts payouts events; do need_grep vancan/schema.sql "$t"; done;;
  013) need_grep vancan/schema.sql "canner_id"; need_grep vancan/schema.sql "estimated_count"; need_grep vancan/schema.sql "pickup_window";;
  014) need_grep vancan/schema.sql "depot_count"; need_grep vancan/schema.sql "rejected_count"; need_grep vancan/schema.sql "total_redeemed_cents"; need_grep vancan/schema.sql "is_simulated";;
  015) need_grep vancan/schema.sql "canner_cents"; need_grep vancan/schema.sql "driver_cents"; need_grep vancan/schema.sql "vancan_cents";;
  016) need_grep vancan/schema.sql "LOT_POSTED"; need_grep vancan/schema.sql "PAYOUT_PAID";;
  # NOTE (A1 gate fix Nov 20): these cases used to grep `ls *.html | head -1`,
  # which checks whichever file sorts first — not the file the task touched.
  # After later tasks added files, the checks grepped the wrong file and
  # passed/failed on content that wasn't theirs. Each case now names its file.
  017) need_file vancan/canner/post_lot.html; need_grep vancan/canner/post_lot.html "estimated"; need_grep vancan/canner/post_lot.html "pickup";;
  018) need_file vancan/canner/my_lots.html; need_grep_cs vancan/canner/my_lots.html "You get 69%";;
  019) need_file vancan/canner/lot_detail.html; need_grep vancan/canner/lot_detail.html "rejected";;
  020) need_file vancan/driver/index.html; need_grep vancan/driver/index.html "distance"; need_grep vancan/driver/index.html "pickup";;
  021) need_grep vancan/driver/index.html "Accept"; need_grep vancan/dispatch/oracle_gates.rs "DENY";;
  022) need_grep vancan/driver/index.html "PICKED_UP"; need_grep vancan/driver/index.html "SIMULATED";;
  023) need_file vancan/driver/depot_receipt.html; need_grep vancan/driver/depot_receipt.html "depot_count"; need_grep vancan/driver/depot_receipt.html "rejected_count"; need_grep vancan/driver/depot_receipt.html "is_simulated";;
  024) need_grep vancan/driver/depot_receipt.html "DELIVERED_TO_DEPOT";;
  025) need_grep vancan/admin/index.html "canner payout";;
  026) need_file vancan/admin/reassign.html; need_grep vancan/admin/reassign.html "Reassign"; need_grep vancan/admin/reassign.html "reason";;
  027) need_grep vancan/admin/index.html "Correct Count";;
  028) need_file vancan/dispatch/dispatch.rs; need_grep vancan/dispatch/dispatch.rs "assign_driver";;
  029) need_grep vancan/dispatch/dispatch.rs "haversine";;
  030) need_grep vancan/dispatch/oracle_gates.rs "DENY"; need_grep vancan/dispatch/oracle_gates.rs "active";;
  031) need_grep vancan/dispatch/dispatch.rs "input_hash"; need_grep vancan/dispatch/dispatch.rs "output_hash";;
  032) need_file vancan/lot_state.md; need_grep vancan/lot_state.md "LOT_POSTED"; need_grep vancan/lot_state.md "PAYOUT_PAID";;
  033) need_file vancan/dispatch/state.rs; need_grep vancan/dispatch/state.rs "DENY"; cargo_ok;;
  034) need_grep vancan/README.md "run"; need_grep vancan/README.md "cargo";;
  035) need_grep vancan/README.md "SIMULATED"; need_grep vancan/README.md "dogfood";;
  036) need_file vancan/vancan_split.json; valid_json vancan/vancan_split.json; need_grep vancan/vancan_split.json "69"; need_grep vancan/vancan_split.json "21"; need_grep vancan/vancan_split.json "10";;
  037) need_file vancan/payout/payout.rs; need_grep vancan/payout/payout.rs "split_payout";;
  038) need_grep vancan/payout/payout.rs "69"; need_grep vancan/payout/payout.rs "21";;
  039) need_grep vancan/payout/payout.rs "total"; cargo_ok;;
  040) need_grep vancan/payout/payout.rs "DENY"; need_grep vancan/dispatch/oracle_gates.rs "DENY"; cargo_ok;;
  041) cargo_ok; need_grep vancan/payout/payout.rs "690";;
  042) cargo_ok; need_grep vancan/payout/payout.rs "0";;
  043) cargo_ok; need_grep vancan/payout/payout.rs "rounding";;
  044) cargo_ok; need_grep vancan/payout/payout.rs "229";;
  045) cargo_ok; need_grep vancan/payout/payout.rs "rejected";;
  046) cargo_ok; need_grep vancan/payout/payout.rs "414";;
  047) cargo_ok; need_grep vancan/payout/payout.rs "6900";;
  048) cargo_ok; need_grep vancan/payout/payout.rs "negative";;
  049) cargo_ok; need_grep vancan/payout/payout.rs "REVIEW\|review";;
  050) cargo_ok; need_grep vancan/payout/payout.rs "REVIEW";;
  051) for d in canner driver admin; do grep -rq "69%" vancan/$d/*.html || fail "no 69% in any vancan/$d/*.html"; done;;
  052) need_grep vancan/payout/payout.rs "append";;
  053) cargo_ok; need_grep vancan/payout/payout.rs "depot";;
  054) f=$(grep -rl "REAL_PAYOUTS" vancan/ 2>/dev/null | head -1); [ -n "$f" ] || fail "REAL_PAYOUTS flag not found"; need_grep "$f" "REAL_PAYOUTS=false";;
  055) need_file vancan/PAYOUT_TESTS.md; cargo_ok; need_grep vancan/PAYOUT_TESTS.md "test result";;
  056) need_file vancan/DOGFOOD_LOG.md; need_grep vancan/DOGFOOD_LOG.md "SIMULATED";;
  057) need_grep vancan/DOGFOOD_LOG.md "SIM RUN 1"; need_grep vancan/DOGFOOD_LOG.md "SIMULATED";;
  058) need_grep vancan/DOGFOOD_LOG.md "331";;
  059) need_grep vancan/DOGFOOD_LOG.md "break";;
  060) need_grep vancan/DOGFOOD_LOG.md "SIM RUN 1";;
  061) need_grep vancan/DOGFOOD_LOG.md "SIM RUN 2";;
  062) need_grep vancan/DOGFOOD_LOG.md "SIM RUN 2";;
  063) need_grep vancan/DOGFOOD_LOG.md "SIM RUN 3"; need_grep vancan/DOGFOOD_LOG.md "REVIEW";;
  064) need_grep vancan/DOGFOOD_LOG.md "SIM RUN 3";;
  065) need_grep vancan/DOGFOOD_LOG.md "SIM RUN 4"; need_grep vancan/DOGFOOD_LOG.md "reassign";;
  066) need_grep vancan/DOGFOOD_LOG.md "SIM RUN 4";;
  067) need_grep vancan/DOGFOOD_LOG.md "SIM RUN 5"; need_grep vancan/DOGFOOD_LOG.md "69%";;
  068) need_grep vancan/DOGFOOD_LOG.md "SIM RUN 5";;
  069) need_grep vancan/DOGFOOD_LOG.md "SIM RUN 6"; need_grep vancan/DOGFOOD_LOG.md "333";;
  070) need_grep vancan/DOGFOOD_LOG.md "SIM RUN 6";;
  071) need_grep vancan/DOGFOOD_LOG.md "SIM RUN 7"; need_grep vancan/DOGFOOD_LOG.md "500";;
  072) need_grep vancan/DOGFOOD_LOG.md "SIM RUN 7";;
  073) need_grep vancan/DOGFOOD_LOG.md "SIM RUN 7"; need_grep vancan/DOGFOOD_LOG.md "0 payout errors";;
  074) need_grep vancan/DOGFOOD_LOG.md "SIM RUN 8\|3 clean";;
  075) need_grep_cs vancan/DOGFOOD_LOG.md "NO LIVE PICKUP DONE TODAY";;
  076) need_file TRICYCLE_GIS_INVENTORY.md; need_grep TRICYCLE_GIS_INVENTORY.md "tricycle";;
  077) need_grep TRICYCLE_GIS_INVENTORY.md "package.json\|Cargo.toml";;
  078) need_grep TRICYCLE_GIS_INVENTORY.md "OSRM\|GraphHopper\|QGIS\|Mapbox\|Google\|custom";;
  079) need_grep TRICYCLE_GIS_INVENTORY.md "OSM\|Mapbox\|Esri\|GeoJSON";;
  080) need_grep TRICYCLE_GIS_INVENTORY.md "max speed\|speed";;
  081) need_grep TRICYCLE_GIS_INVENTORY.md "Map view\|route view\|simulation";;
  082) need_grep TRICYCLE_GIS_INVENTORY.md "TODO";;
  083) need_grep TRICYCLE_GIS_INVENTORY.md "NOT cans";;
  084) need_file TRICYCLE_PROFILE.json; valid_json TRICYCLE_PROFILE.json;;
  085) need_grep TRICYCLE_PROFILE.json "20";;
  086) need_grep TRICYCLE_PROFILE.json "highway";;
  087) need_grep TRICYCLE_PROFILE.json "grade";;
  088) need_grep TRICYCLE_PROFILE.json "battery";;
  089) need_grep TRICYCLE_PROFILE.json "U-turn\|left turn";;
  090) need_file TRICYCLE_SCOPE.md; need_grep TRICYCLE_SCOPE.md "OUT OF SCOPE"; need_grep TRICYCLE_SCOPE.md "cans";;
  091) d=$(find . -path ./.git -prune -o -type d -name tricycle_router -print 2>/dev/null | head -1); [ -n "$d" ] || fail "tricycle_router/ not found";;
  092) d=$(find . -path ./.git -prune -o -type d -name tricycle_router -print 2>/dev/null | head -1); [ -n "$d" ] || fail "tricycle_router/ not found"; grep -rq "route_tricycle" "$d" || fail "route_tricycle not found in $d";;
  093) d=$(find . -path ./.git -prune -o -type d -name tricycle_router -print 2>/dev/null | head -1); grep -rq "distance_km" "$d" || fail "distance_km missing"; grep -rq "battery_used_pct" "$d" || fail "battery_used_pct missing";;
  094) d=$(find . -path ./.git -prune -o -type d -name tricycle_router -print 2>/dev/null | head -1); grep -rq "highway" "$d" || fail "highway filter missing"; grep -rq "DENY" "$d" || fail "DENY missing";;
  095) d=$(find . -path ./.git -prune -o -type d -name tricycle_router -print 2>/dev/null | head -1); grep -rq "10%" "$d" || grep -rq "0.10\|grade" "$d" || fail "grade filter missing";;
  096) d=$(find . -path ./.git -prune -o -type d -name tricycle_router -print 2>/dev/null | head -1); grep -rqi "bike lane" "$d" || fail "bike lane preference missing";;
  097) d=$(find . -path ./.git -prune -o -type d -name tricycle_router -print 2>/dev/null | head -1); grep -rq "TRICYCLE_MAX_KG" "$d" || fail "TRICYCLE_MAX_KG missing"; grep -rq "DENY" "$d" || fail "DENY missing";;
  098) d=$(find . -path ./.git -prune -o -type d -name tricycle_router -print 2>/dev/null | head -1); grep -rq "20" "$d" || fail "20% threshold missing"; grep -rqi "swap" "$d" || fail "swap stop missing";;
  099) d=$(find . -path ./.git -prune -o -type d -name tricycle_router -print 2>/dev/null | head -1); grep -rq "car_eta" "$d" || fail "car_eta comparison missing";;
  100) d=$(find . -path ./.git -prune -o -type d -name tricycle_router -print 2>/dev/null | head -1); grep -rqi "determin" "$d" || fail "determinism test missing";;
  101) d=$(find . -path ./.git -prune -o -type d -name tricycle_router -print 2>/dev/null | head -1); grep -rqi "highway.*deny\|deny.*highway" "$d" || fail "highway DENY test missing";;
  102) d=$(find . -path ./.git -prune -o -type d -name tricycle_router -print 2>/dev/null | head -1); grep -rqi "overweight\|overload" "$d" || fail "overweight DENY test missing";;
  103) d=$(find . -path ./.git -prune -o -type d -name tricycle_router -print 2>/dev/null | head -1); grep -rqi "low battery" "$d" || fail "low battery test missing";;
  104) d=$(find . -path ./.git -prune -o -type d -name tricycle_router -print 2>/dev/null | head -1); grep -rqi "flat alternative\|steep" "$d" || fail "steep grade test missing";;
  105) d=$(find . -path ./.git -prune -o -type d -name tricycle_router -print 2>/dev/null | head -1); grep -rqi "bike lane" "$d" || fail "bike lane test missing";;
  106) need_file TRICYCLE_TESTS.md; need_grep TRICYCLE_TESTS.md "pass\|ok";;
  107) d=$(find . -path ./.git -prune -o -type d -name tricycle_router -print 2>/dev/null | head -1); [ -n "$d" ] || fail "tricycle_router/ not found"; zero_grep "$d" "can\|depot\|payout\|vancan";;
  108) need_grep TRICYCLE_GIS_INVENTORY.md "OSRM\|GraphHopper\|QGIS\|Mapbox\|Google\|custom";;
  109) need_grep TRICYCLE_GIS_INVENTORY.md "OSRM\|GraphHopper\|QGIS";;
  110) t=$(tri_dir); [ -n "$t" ] && [ -f "$t/README.md" ] && need_grep "$t/README.md" "run" || need_file TRICYCLE_GIS_INVENTORY.md;;
  111) need_file gis/tricycle_scenario_A.geojson; valid_json gis/tricycle_scenario_A.geojson;;
  112) need_file gis/tricycle_scenario_B.geojson; valid_json gis/tricycle_scenario_B.geojson;;
  113) need_file gis/tricycle_scenario_C.geojson; valid_json gis/tricycle_scenario_C.geojson; need_grep gis/tricycle_scenario_C.geojson "hub";;
  114) need_file GIS_SIMULATION.md; need_grep GIS_SIMULATION.md "distance"; need_grep GIS_SIMULATION.md "battery";;
  115) need_grep GIS_SIMULATION.md "car ETA\|car_eta";;
  116) need_file TRICYCLE_ZONE.md;;
  117) need_grep TRICYCLE_ZONE.md "lat"; need_grep TRICYCLE_ZONE.md "hub";;
  118) ls gis/ | grep -qi "scenario_A" || fail "scenario A export missing in gis/";;
  119) ls gis/ | grep -qi "scenario_B" || fail "scenario B export missing in gis/";;
  120) ls gis/ | grep -qi "scenario_C" || fail "scenario C export missing in gis/";;
  121) need_grep GIS_SIMULATION.md "car_eta\|car ETA";;
  122) need_grep GIS_SIMULATION.md "fix";;
  123) need_grep GIS_SIMULATION.md "re-run\|rerun\|after fix";;
  124) need_file EXPERIMENT_tricycle_flat_vs_hilly.md; need_grep EXPERIMENT_tricycle_flat_vs_hilly.md "Hypothesis";;
  125) need_grep EXPERIMENT_tricycle_flat_vs_hilly.md "battery";;
  126) need_grep EXPERIMENT_tricycle_flat_vs_hilly.md "keep\|kill";;
  127) need_file EXPERIMENT_tricycle_battery_swap.md; need_grep EXPERIMENT_tricycle_battery_swap.md "Hypothesis";;
  128) need_grep EXPERIMENT_tricycle_battery_swap.md "25%";;
  129) need_grep EXPERIMENT_tricycle_battery_swap.md "keep\|kill";;
  130) zero_grep gis/ "cans\|empties\|depots\|canners";;
  131) need_file TRICYCLE_PERFECT.md; need_grep TRICYCLE_PERFECT.md "Highway"; need_grep TRICYCLE_PERFECT.md "90%";;
  132) need_file DOGFOOD_TRICYCLE_LOG.md; need_grep DOGFOOD_TRICYCLE_LOG.md "battery"; zero_grep DOGFOOD_TRICYCLE_LOG.md "cans";;
  133) need_grep DOGFOOD_TRICYCLE_LOG.md "DRY RUN 1";;
  134) need_grep DOGFOOD_TRICYCLE_LOG.md "DRY RUN 2";;
  135) need_grep DOGFOOD_TRICYCLE_LOG.md "DRY RUN 3";;
  136) need_grep DOGFOOD_TRICYCLE_LOG.md "DRY RUN 4"; need_grep DOGFOOD_TRICYCLE_LOG.md "swap";;
  137) need_grep DOGFOOD_TRICYCLE_LOG.md "DRY RUN 5"; need_grep DOGFOOD_TRICYCLE_LOG.md "DENY";;
  138) need_grep DOGFOOD_TRICYCLE_LOG.md "DRY RUN 3"; need_grep DOGFOOD_TRICYCLE_LOG.md "clean\|STOP";;
  139) need_grep DOGFOOD_TRICYCLE_LOG.md "DRY RUN 6\|3 clean";;
  140) need_grep DOGFOOD_TRICYCLE_LOG.md "simulation";;
  141) d=$(find . -path ./.git -prune -o -type d -name tricycle_router -print 2>/dev/null | head -1); [ -n "$d" ] || fail "tricycle_router/ not found"; zero_grep "$d" "TODO";;
  142) need_file TRICYCLE_TESTS.md; need_grep TRICYCLE_TESTS.md "gate";;
  143) t=$(tri_dir); [ -n "$t" ] && [ -f "$t/README.md" ] && need_grep "$t/README.md" "simulation" || need_file TRICYCLE_GIS_INVENTORY.md;;
  144) zero_grep vancan/README.md "tricycle"; t=$(tri_dir); [ -n "$t" ] && [ -f "$t/README.md" ] && zero_grep "$t/README.md" "vancan\|cans\|empties";;
  145) f=$(grep -rli "shared" --include="*.md" . 2>/dev/null | grep -v driver/ | head -1); [ -n "$f" ] || fail "no shared-files list found"; d=$(find . -path ./.git -prune -o -type d -name tricycle_router -print 2>/dev/null | head -1); [ -n "$d" ] && zero_grep "$d" "payout";;
  146) f=$(grep -rli "database\|DB" --include="*.md" . 2>/dev/null | grep -v driver/ | head -1); [ -n "$f" ] || fail "no DB list found";;
  147) need_file EXPERIMENT_tricycle_batching.md; need_grep EXPERIMENT_tricycle_batching.md "Hypothesis";;
  148) need_grep EXPERIMENT_tricycle_batching.md "battery";;
  149) need_grep EXPERIMENT_tricycle_batching.md "keep\|kill";;
  150) need_grep DOGFOOD_TRICYCLE_LOG.md "summary\|Summary"; need_grep vancan/VANCAN_PERFECT.md "summary\|Summary";;
  *)
    # Generic fallback: every filename with an extension named in the task
    # text must exist somewhere in the repo (excluding .git and driver/).
    txt=$(task_text)
    [ -n "$txt" ] || fail "task $N not found in $TASKS"
    files=$(echo "$txt" | grep -oE "[A-Za-z0-9_./-]+\.(md|json|sql|rs|html|geojson|py|toml)" | sort -u)
    [ -n "$files" ] || fail "no checkable filename in task text (manual gate needed)"
    for f in $files; do
      b=$(basename "$f")
      [ -f "$f" ] && continue
      find . -path ./.git -prune -o -path ./driver -prune -o -type f -name "$b" -print 2>/dev/null | grep -q . || fail "missing file: $f"
    done;;
esac
echo "ACCEPT PASS task $N"
exit 0
