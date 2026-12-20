#!/usr/bin/env bash
# TK-1125 month C v2 (the verifier's look-ahead fix): an armed window needs 6 bursts KNOWN at D on a run past 13.11.2026 (`alpha-wickwin build`, the default of `Span::new`; A / B keep the stored 5).
# Steps: (1) the A / B gate with the new binary (out-ab3: files byte-identical to the gated out-ab2, npz and windows equal to the stored, contexts byte-identical), (2) the stored A / B under the strict rule (out-ab-strict, how many stored windows it drops),
# (3) month C windows and contexts through 13.12 and 18.12 into new dirs (out-c-v2 ctx-c-v2, out-c18-v2 ctx-c18-v2), (4) the look-ahead count (`lookahead.py`).
# usage (srv): flock /data/p42-engine.lock systemd-run --unit=tk1125-monthc-v2 --collect --wait -p MemoryMax=40G -p Nice=19 -E BIN=<alpha-wickwin> bash monthc_v2.sh
set -u
BIN=${BIN:?BIN: the alpha-wickwin binary}; W=${W:-/data/tk1125/win}; CODE=${CODE:-$W}; PY=${PY:-/data/tk592/venv/bin/python}
T=$W/tools-v2; cd "$W" || exit 1
t() { date +%s.%N; }
w() { echo "WALL $1 $(awk -v a=$2 -v b=$(t) 'BEGIN{printf "%.1f", b-a}') s"; }
step() { s=$(t); "$@"; rc=$?; w "$*" $s; return $rc; }
echo "== (1) A / B gate, default rule (day1 2026-11-13)"
IN=$W/in-ab OUT=$W/out-ab3 DAY1=2026-11-13 bash $CODE/run_wickwin.sh
for f in windows frozen skipped bf; do cmp "$W/out-ab2/$f.tsv" "$W/out-ab3/$f.tsv" && echo "A/B $f.tsv byte-identical to out-ab2 ($(wc -l < "$W/out-ab3/$f.tsv") lines)"; done
$PY $CODE/wickwin_inputs.py npz "$W/out-ab3" "$W/npz-ab3" /data/tk1125/wick-k1 | tail -4
$PY $CODE/wickwin_inputs.py windows "$W/out-ab3" /data/tk1125/levers/s2 | tail -3
WINS=$W/out-ab3 OUT=$W/ctx-rs-v2 BIN=$BIN bash $CODE/ctx_gate.sh
echo "== (2) A / B under the strict rule"
IN=$W/in-ab OUT=$W/out-ab-strict DAY1=2026-11-13 EXTRA="--strict-known true" bash $CODE/run_wickwin.sh
wc -l "$W/out-ab3/frozen.tsv" "$W/out-ab-strict/frozen.tsv" "$W/out-ab3/skipped.tsv" "$W/out-ab-strict/skipped.tsv"
echo "== (3) month C v2"
IN=$W/in-c RANK=$W/watch-c DAY1=2026-12-13 OUT=$W/out-c-v2 bash $CODE/run_wickwin.sh
IN=$W/in-c RANK=$W/watch-c WINS=$W/out-c-v2 OUT=$W/ctx-c-v2 DAY1=2026-12-13 MS1=1797206400000 bash $CODE/monthc_ctx.sh
IN=$W/in-c18 RANK=$W/watch-c18 DAY1=2026-12-18 OUT=$W/out-c18-v2 bash $CODE/run_wickwin.sh
IN=$W/in-c18 RANK=$W/watch-c18 WINS=$W/out-c18-v2 OUT=$W/ctx-c18-v2 DAY1=2026-12-18 MS1=1797638400000 bash $CODE/monthc_ctx.sh
echo "== (4) look-ahead count (nk < 6 at D, month C windows)"
for t in c c18; do echo "-- $t v2"; $PY $CODE/monthc_lookahead.py $W/in-$t $W/out-$t-v2; done
