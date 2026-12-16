#!/bin/bash
# TK-1115 part L — idea → answer, the no-build lane. One command from a saved feature to the answer table; the engine is NOT rebuilt (record `docs/research/reviews/tk1108-turbo-critic-idea2answer-2026-12-16.md`, part L).
#   tools/p42/tk1115/idea.sh <feature.py | feature.rs | values.csv>          (runs on srv; srv paths are in sets/<SET>.sh)
#   SIGLIST=<list file | dir> tools/p42/tk1115/idea.sh <feature …>          (part LL: a new signal LIST — a level definition or a trigger from new code — to the answer table in ONE command: list → tables → answer)
#
#   feature.py   `def feature(w): return {name: array}` over the signals of ONE window (`w.sym`, `w.sig_ms`, `w.sig_epoch_ms`, `w.cols[name]` of the native columns known at the signal; rows sorted by time);
#                optional `SCALE = {name: int}`; an optional `asof_ms` array (the time of the last datum used, same ms as `sig_ms`) is checked by the importer against the signal. See examples/.
#   feature.rs   a snippet `fn feature(w: &Win) -> Vec<(String, Vec<f64>)>` (host: rs_host.rs, compiled with `rustc -O`, no cargo, no engine crate; `// SCALE: name=int`)
#   values.csv   `window,sym,sig_ms|sig_epoch_ms,<name>…,asof_ms` computed anywhere; `asof_ms` (the time of the last datum used) is REQUIRED: without it nothing shows the value was known at the signal and the run is refused
#
# Steps (the answer card prints each wall):  setup (cached per set: the signals + native columns exported by `xcols --ftab-cols`)  →  feature (compute outside the engine, the prefix probe for look-ahead, the
# engine's ftab files)  →  import (`xcols --from-ftab`, one process a window, into `xcols.<tag>` beside links to the set's tables; the set's own files are never changed)  →  plan (entries: the base config `a` +
# `from=a … fa=<column> fo=<hi|lo> fv=<quantile value>` mask lines; spec = the set's screening spec + `en = all`)  →  sweep (`breakout xgrid --entries`, the engine lock, the nulls built in)  →  answer.
#
#   PLAN=wt     the feature is a STAKE WEIGHT in [0, 1] (the engine's axis `wt`: money of a trade = the engine's net x the weight; a value above 1 is leverage and refused) instead of a mask; the sweep walks the weights `one` + each column
#                + WT_CTRL (19) shuffled copies of each column (the values permuted among the signals of a window and 30-day stratum: the placebo, printed under the table); no mask, the engine's nulls off
# env: SET (vf5)  BIN (/data/tk1115/alpha-l-plain)  THREADS (8)  QS (25 50 75: the quantiles of a threshold)  OPS (hi lo: `hi` keeps value <= fv, `lo` keeps value >= fv)  FU (1)  PROBE (error; warn|off need ALLOW_UNCHECKED=1)
#      ALLOW_UNCHECKED=1 (run a feature whose known_at is not checked: a values.csv without asof_ms, PROBE=warn|off; the answer header and the ledger line say «UNCHECKED known_at»)
#      NULL_DRAWS (400: the sign-flip null with re-selection)  SIGNULL_DRAWS (400: the same-count month-stratified null of the mask axis)  SIGNULL_CELLS (8: best rows it judges)  TAG  WORKROOT
#   SIGLIST (part LL)  the signals come from a LIST (`id,sym,sig_ms,side,lp_e8`, epoch ms, short side; `id` = the level number of the coin, the same on every signal of a level; give every candidate the definition makes, the ones
#      that do not trade too). One file for all windows, or a directory of `<window>.csv` (the stream of ONE window, e.g. `dump_lists.sh`'s). The set is built from the list by `build_set.sh` (the engine's `--ext-entries`, no phase 1,
#      no engine rebuild), named `list_<sha of the list>` (SET=… to name it), cached: the same list again skips the tables. BIN must be a binary of master with TK-1115 part LL. LIST_TEMPLATE (u16: windows, base line, spec,
#      graph of a set to copy), LIST_WINDOWS (a subset of its windows), SETS_ROOT (/data/tk1115/sets)
#      KEY CHECK (the verifier's finding on the list lane): a candidate whose (sym, sig_ms) is not in the table has no value and PASSES a filter. The plan step reads the importer's counters (and the engine's `filter_[…]` of the set's
#      batches when its entry line is filtered): `!! WARN key check …` when no_key / cands > 1 % (also in the answer's head), `!! FAIL …` and exit 2 when every candidate is without a key (before the sweep is spent)
#      NO_LOCK=1 (skip the engine lock)  PRIORITY (speed: a lane sweep is seconds, it goes before waiting research jobs)  ALLOW_NATIVE=1 (a feature column may carry a native name: the proofs)  NATIVE=1 (link the
#      native columns into the run's tables)  NO_NULL=1 (null draws 0)
#      CUBE=<dir> (default SET_CUBE of sets/<set>.sh for a `.py` feature; `CUBE=` = none)  the per-signal cube of TK-1116 (`breakout xcols --cube`, one folder per window of the set): a `.py` feature then reads `w.pre("sell"|…)` (1-min bars before the entry, NaN
#      after the signal), `w.pre1s(…)` (1-s bins of the hour before the signal), `w.btc(epoch_minutes)` (BTC closes) and, for a feature that declares `KNOWN_AT = "entry"`, `w.path(…)` / `w.fills(i, f)`; see cube_feat.py and examples/cube_*.py
set -uo pipefail
case "${1:-}" in -h | --help | "") sed -n '2,28p' "$0" | cut -c3-; exit 2 ;; esac
[ -f "$1" ] || { echo "idea: no file $1" >&2; exit 2; }
FEATURE=$(readlink -f "$1")
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
T_ALL=$(date +%s.%N); T_LAST=$T_ALL; STAGES=""
stage() {  # <name>: the wall since the last stage
  local now d; now=$(date +%s.%N); d=$(awk -v a="$T_LAST" -v b="$now" 'BEGIN{printf "%.2f", b-a}')
  STAGES="$STAGES${STAGES:+,}\"$1\":$d"; printf 'idea: %-8s %7.2f s\n' "$1" "$d" >&2; T_LAST=$now
}
fail() { echo "idea: $*" >&2; exit 2; }

SETS_ROOT=${SETS_ROOT:-/data/tk1115/sets}
if [ -n "${SIGLIST:-}" ]; then   # part LL: the set is made of the list (below, after the binary is known); its definition is the template's with the list's own table directory
  [ -e "$SIGLIST" ] || fail "no list $SIGLIST"
  SIGLIST=$(readlink -f "$SIGLIST")
  if [ -d "$SIGLIST" ]; then LSHA=$(cd "$SIGLIST" && sha256sum ./*.csv | sha256sum | cut -c1-8); else LSHA=$(sha256sum "$SIGLIST" | cut -c1-8); fi
  SET=${SET:-list_$LSHA}; . "$HERE/sets/${LIST_TEMPLATE:-u16}.sh" || fail "no set template ${LIST_TEMPLATE:-u16}"
  SET_BATCH="$SETS_ROOT/$SET/{w}/batch"; SET_WINDOWS=${LIST_WINDOWS:-$SET_WINDOWS}
  SET_CUBE=""   # the template's cube was written for the TEMPLATE's tables, not for the tables of this list (its rows_key would refuse every window); `CUBE=<dir>` still names one
else
  SET=${SET:-vf5}; . "$HERE/sets/$SET.sh" || fail "no set $SET (sets/$SET.sh)"
fi
PLAN=${PLAN:-mask}; WT_CTRL=${WT_CTRL:-19}
case "$PLAN" in mask | wt) ;; *) fail "PLAN=$PLAN: mask or wt" ;; esac
BIN=${BIN:-/data/tk1115/alpha-l-plain}; [ -x "$BIN" ] || fail "no binary $BIN (BIN=…)"
THREADS=${THREADS:-8}; WORKROOT=${WORKROOT:-/data/tk1115/work}; PROBE=${PROBE:-error}
QS=${QS:-25 50 75}; OPS=${OPS:-hi lo}; FU=${FU:-1}
NULL_DRAWS=${NULL_DRAWS:-400}; SIGNULL_DRAWS=${SIGNULL_DRAWS:-400}; SIGNULL_CELLS=${SIGNULL_CELLS:-8}
[ "${NO_NULL:-0}" = 1 ] && { NULL_DRAWS=0; SIGNULL_DRAWS=0; }
[ "$PLAN" = wt ] && { NULL_DRAWS=0; SIGNULL_DRAWS=0; }   # no mask axis to draw, and the engine's sign-flip null was not exercised with weights (TK-1114 part S): the placebo of a weight is its shuffled controls
ENGINE_LOCK_SH=${ENGINE_LOCK_SH:-/data/tk1107c/code/tk1054/engine-lock.sh}
LIB="python3 $HERE/idea_lib.py"
CUBE=${CUBE-${SET_CUBE:-}}   # unset: the set's cube (SET_CUBE); `CUBE=` (empty): no cube. The feature step reads the cube beside the signals when one is given
if [ -n "$CUBE" ] && [ "$CUBE" = "${SET_CUBE:-}" ]; then   # the set's default cube: for `.py` features, and only when it is on this machine
  [ "${FEATURE##*.}" != py ] && CUBE=""
  [ -n "$CUBE" ] && [ ! -f "$CUBE/btc/btc.json" ] && { echo "idea: the set's cube $CUBE is not here: running without a cube" >&2; CUBE=""; }
fi
[ -n "$CUBE" ] && [ "${FEATURE##*.}" != py ] && fail "CUBE=$CUBE is given: the feature must be a .py file (the cube is read by feature(w))"
FEATCMD="$LIB feat"
if [ -n "$CUBE" ]; then
  [ -f "$CUBE/btc/btc.json" ] || fail "no cube at $CUBE (btc/btc.json missing): build it with \`breakout xcols --table … --cube $CUBE\`"
  for w in $SET_WINDOWS; do [ -f "$CUBE/$w/cube.json" ] || fail "the cube $CUBE has no window $w"; done
  FEATCMD="python3 $HERE/cube_feat.py --cube $CUBE"
fi
SETDIR=$WORKROOT/$SET; IN=$SETDIR/in; mkdir -p "$IN"
STEM=$(basename "$FEATURE"); STEM=${STEM%.*}; STEM=${STEM//[^A-Za-z0-9_]/_}
TAG=${TAG:-${STEM}_$(sha256sum "$FEATURE" | cut -c1-8)}   # the code is part of the tag: a saved edit is a new run, the old run stays
RUN=$SETDIR/runs/$TAG
rm -rf "$RUN"; mkdir -p "$RUN/ftab" "$RUN/tables"

# ── list mode: the tables of the set from the list (`build_set.sh`: the engine's `--ext-entries`, one batch per window, the native columns) — cached per list ──
if [ -n "${SIGLIST:-}" ]; then
  SIGLIST=$SIGLIST SETS_ROOT=$SETS_ROOT THREADS=$THREADS bash "$HERE/build_set.sh" "$BIN" "$SET" "$SET_BASE_LINE_FILE" $SET_WINDOWS > "$SETDIR/list-build.log" 2>&1; rc=$?
  grep -E "FAIL|WARN|build_set|list rows|batches wall|native columns wall" "$SETDIR/list-build.log" | cut -c1-240 >&2
  [ $rc = 0 ] || fail "the tables of the list failed (rc $rc, see $SETDIR/list-build.log)"
  miss=""; for w in $SET_WINDOWS; do [ -f "${SET_BATCH//\{w\}/$w}/super/xcols.json" ] || miss="$miss $w"; done
  [ -z "$miss" ] || fail "no native columns in the windows:$miss (see $SETDIR/list-build.log)"
  stage tables
fi

# ── setup (cached): the signals of the set and its native columns known at the signal, as the engine's ftab files ──
SUPERS=""; for w in $SET_WINDOWS; do SUPERS="$SUPERS${SUPERS:+,}$w=${SET_BATCH//\{w\}/$w}/super"; done
[ -n "$CUBE" ] && { python3 "$HERE/cube_feat.py" --cube "$CUBE" --check-supers "$SUPERS" || exit 2; }   # the cube belongs to these tables (rows_key), else its entries and paths are another set's
SIGCOLS=$($LIB inspect --supers "$SUPERS" --out "$SETDIR/tables.tsv" --stamp "$SETDIR/stamp.new") || fail "the set's tables are not readable"
if ! cmp -s "$SETDIR/stamp.new" "$IN/stamp.txt" 2>/dev/null; then
  [ -n "$SIGCOLS" ] || fail "the set has no native columns (run \`breakout xcols\` on its super directories once)"
  tabs=""; for w in $SET_WINDOWS; do tabs="$tabs --table ${SET_BATCH//\{w\}/$w}/super"; done
  rm -f "$IN"/ftab-*.csv
  $BIN breakout xcols $tabs --ftab-cols "$SIGCOLS" --out "$IN" > "$SETDIR/export.log" 2>&1 || { tail -5 "$SETDIR/export.log" >&2; fail "the export of the signals failed"; }
  cp "$SETDIR/stamp.new" "$IN/stamp.txt"
fi
stage setup

# ── feature: outside the engine ──
FEAT_ARGS=(--probe "$PROBE"); [ "${ALLOW_NATIVE:-0}" = 1 ] && FEAT_ARGS+=(--allow-native-names); [ "${ALLOW_UNCHECKED:-0}" = 1 ] && FEAT_ARGS+=(--allow-unchecked); [ "$PLAN" = wt ] && FEAT_ARGS+=(--wt-controls "$WT_CTRL")
$FEATCMD --tables "$SETDIR/tables.tsv" --indir "$IN" --feature "$FEATURE" --out "$RUN/ftab" "${FEAT_ARGS[@]}" || exit $?
stage feature
KNOWN_CLASS=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1], encoding="utf-8")).get("known_at", "signal"))' "$RUN/ftab/feature.json")
if [ "$KNOWN_CLASS" != signal ]; then   # a column of the class entry / fire (it reads the cube's path / fills): the engine refuses an entry mask or a weight on it, so the lane stops here with the column files
  echo "idea: the feature is class $KNOWN_CLASS (it reads data after the signal): an entry mask or a stake weight on it is look-ahead and the engine refuses it. The feature step is done, the column files are in $RUN/ftab; the sweep is skipped (an exit rule on it is a fire column, TK-1116 part W)" >&2
  exit 3
fi

# ── import: the engine's no-build importer, one process a window, beside links to the set's tables ──
NAMES=$(cat "$RUN/ftab/names.arg")
for w in $SET_WINDOWS; do
  B=${SET_BATCH//\{w\}/$w}; D=$RUN/tables/$w/batch; mkdir -p "$D/super"
  ln -sfn "$B/xbatch.json" "$D/xbatch.json"; ln -sfn "$B/xmask.bin" "$D/xmask.bin"
  for f in xtable.json xtable.bin; do ln -sfn "$B/super/$f" "$D/super/$f"; done
  [ "${NATIVE:-0}" = 1 ] && for f in xcols.json xcols.bin; do ln -sfn "$B/super/$f" "$D/super/$f"; done
done
imp_one() { "$BIN" breakout xcols --table "$RUN/tables/$1/batch/super" --from-ftab "$RUN/ftab/ftab-$1.csv" --ftab-names "$NAMES" --tag "$TAG" > "$RUN/import-$1.log" 2>&1 || echo "import FAILED in $1: $(tail -2 "$RUN/import-$1.log" | tr '\n' ' ')" >&2; }
export -f imp_one; export BIN RUN NAMES TAG
printf '%s\n' $SET_WINDOWS | xargs -P "$THREADS" -I{} bash -c 'imp_one {}'
stage import

# ── plan ──
$LIB plan --run "$RUN" --tables "$SETDIR/tables.tsv" --base-line-file "$SET_BASE_LINE_FILE" --spec "$SET_SPEC" --qs "$QS" --ops "$OPS" --fu "$FU" --plan "$PLAN" || exit $?
stage plan

# ── sweep: the masked sweep with the nulls built in; the engine lock (one engine run at a time on srv) ──
TABS=""; for w in $SET_WINDOWS; do TABS="$TABS --table $RUN/tables/$w/batch"; done
rm -rf "$RUN/xgrid"
(
  if [ "${NO_LOCK:-0}" != 1 ]; then
    . "$ENGINE_LOCK_SH" && PRIORITY=${PRIORITY:-speed} p42_lock_acquire || { echo "idea: the engine lock is busy" >&2; exit 1; }
  fi
  echo "$(awk -v a="$T_LAST" -v b="$(date +%s.%N)" 'BEGIN{printf "%.2f", b-a}')" > "$RUN/lock_wait_s"
  P42_XLEDGER="$SETDIR/xgrid-ledger.jsonl" "$BIN" breakout xgrid $TABS --graph "$SET_GRAPH" --entries "$RUN/entries.txt" --spec "$RUN/spec.txt" --out "$RUN/xgrid" \
    --threads "$THREADS" --dump --topk 100 --null-draws "$NULL_DRAWS" --signal-null-draws "$SIGNULL_DRAWS" --signal-null-cells "$SIGNULL_CELLS" > "$RUN/xgrid.log" 2>&1
) || { tail -5 "$RUN/xgrid.log" >&2; fail "the sweep failed (see $RUN/xgrid.log)"; }
stage sweep

# ── answer ──
$LIB answer --run "$RUN" --set "$SET" --windows "$(echo $SET_WINDOWS | wc -w)" || exit $?
stage answer
IDLE=$(awk '/^  "wall_s"/ && !w {gsub(/[^0-9.]/,"",$2); w=$2} /^  "cpu_s"/ && !c {gsub(/[^0-9.]/,"",$2); c=$2} /^  "threads"/ && !t {gsub(/[^0-9.]/,"",$2); t=$2} END{ if (w>0 && c>0 && t>0) printf "%.0f %%", 100*(1-c/(w*t)); else print "n/a" }' "$RUN/xgrid/run.json")
TOTAL=$(awk -v a="$T_ALL" -v b="$(date +%s.%N)" 'BEGIN{printf "%.2f", b-a}')
$LIB ledger --run "$RUN" --set "$SET" --tag "$TAG" --file "$SETDIR/idea-ledger.jsonl" --stages "{$STAGES,\"total\":$TOTAL}" > /dev/null &   # the idea ledger line (the hash of the feature code), off the wall
echo "idea: wall save -> answer $TOTAL s (sweep engine idle share of $THREADS threads $IDLE; lock wait $(cat "$RUN/lock_wait_s") s); run dir $RUN" >&2
wait
