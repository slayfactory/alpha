#!/bin/bash
# TK-903: the lever matrix on the FIXED data (TK-897 trees, TK-899 merged minute store) — В-213: only what changed or never existed is run.
#   A  m06 + wa (the two windows whose trees gained trades): all 16 cells of cells-a.txt (4 bases × none / w2 30 / l2s 2 / p = 1)
#      + the signals-only dump → candidate tables (TK-867 ftab → TK-878 h3 join → TK-881 ctx) for the static flags of the new candidates.
#      Gate: c5n = the TK-897 / TK-899 n0 on the fixed trees (md5 below), else the run is void.
#   B  m01…m05, wb, wc, n1: cells-b.txt = the bases c0 / cn / c5 / c5n (gate: byte-equal to the TK-886 gate run — proves the new binary and, for wb / wc / n1,
#      that the fixed trees add no trade to any base) + the cells that never existed: K5 w2 30, l2s 2 on K0 / K0N / K5.
#   C  forward (bot data): all 16 cells (the bot window grew since the old runs; one consistent run).
# TK-905: CELLS_A=<cells file> (default cells-a.txt), FTAB=<csv, «{w}» = the window> (default @hot), ONLY_A=1 → stage A engine runs + the c5n gate only (no tables, no B / C).
# ONE engine process at a time under /data/p42-engine.lock, the bot excluded.
#   systemd-run --unit=tk903-run --collect -p MemoryMax=40G -p CPUQuota=700% -p Nice=15 bash /data/tk903/repo/tools/p42/tk903/run.sh
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/windows.sh"
ROOT=${ROOT:-/data/tk903/run}
BIN=${BIN:?binary with bars42 + l2s}
PY=/data/tk592/venv/bin/python
P42=$(cd "$HERE/.." && pwd)
OLD=/data/tk886/gate
CELLS_A=${CELLS_A:-$HERE/cells-a.txt}
FTAB=${FTAB:-@hot}
declare -A FIXED_MD5=([m06]=77afd1d8ba89900ca3198783a2b04ea8 [wa]=3dedc2afbdd38cef21be020830524aa3)
LOG=$ROOT/run.log
mkdir -p "$ROOT/hist" "$ROOT/fwd" "$ROOT/dump"
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
[ -x "$BIN" ] || fail "no binary $BIN"
p42_check_trees $P42_WINS fwd >> "$LOG" || fail "dead aggTrades links (see $LOG)"
exec 9>>/data/p42-engine.lock
flock -w 3600 9 || fail "lock busy > 60 min"
eng() {  # <window> <variants> <out>
  local w=$1 syms
  syms=${P42_SYMS[$w]:-$(p42_fwd_syms)}
  idle; rm -rf "$3"; local s=$(date +%s)
  P42_T0=${P42_WT0[$w]} P42_SIDES=short $BIN breakout tick --cache ${P42_CACHE[$w]} --trades ${P42_TRADES[$w]} --variants "$2" --out "$3" --symbols "$(cat $syms)" \
    --threads 6 --cap-gb 20 --tick-store $P42_TICKS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH --keep-orders --ftab ${FTAB//{w}/$w} > "$3.log" 2>&1 || fail "engine $w"
  say "$w: $(( $(date +%s) - s )) s, $(( $(wc -l < "$3/c5n/short-trades.csv") - 1 )) c5n trades"
}
for w in m06 wa; do
  O=$ROOT/hist/$w
  [ -s "$O/$(tail -1 "$CELLS_A" | cut -d' ' -f1)/short-trades.csv" ] || eng $w "$CELLS_A" "$O"
  [ "$(md5sum < "$O/c5n/short-trades.csv" | cut -c1-32)" = "${FIXED_MD5[$w]}" ] || fail "gate $w: c5n != the TK-897 / TK-899 n0 on the fixed tree"
  say "gate $w: c5n = fixed-tree n0 (${FIXED_MD5[$w]:0:8})"
  [ "${ONLY_A:-0}" = 1 ] && continue
  # candidate tables of the fixed window (signals-only dump, K0 keys) -> ftab_<w>.csv (TK-878 columns) + ctx_<w>.csv (TK-881)
  if [ ! -s "$ROOT/ctx_$w.csv" ]; then
    head -1 "$HERE/cells-a.txt" > "$ROOT/dump-variants.txt"
    idle; rm -rf "$ROOT/dump/$w"
    P42_T0=${P42_WT0[$w]} P42_SIDES=short P42_SIGSX=0:79 P42_SIGSX_ONLY=1 $BIN breakout tick --cache ${P42_CACHE[$w]} --trades ${P42_TRADES[$w]} --variants "$ROOT/dump-variants.txt" \
      --out "$ROOT/dump/$w" --symbols "$(cat ${P42_SYMS[$w]})" --threads 6 --cap-gb 20 --tick-store $P42_TICKS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH \
      > "$ROOT/dump-$w.log" 2>&1 || fail "dump $w"
    $PY -I "$P42/tk867/ftab.py" "$ROOT/dump/$w/c0/short-sigsx.csv" ${P42_CACHE[$w]} "$ROOT/ftab0_$w.csv" 2>> "$ROOT/ftab.log" || fail "ftab $w"
    $PY -I "$P42/tk878/ftab_h3.py" "$ROOT/ftab0_$w.csv" ${P42_WT0[$w]} "$ROOT/ftab_$w.csv" 2>> "$ROOT/ftab.log" || fail "ftab_h3 $w"
    $PY -I "$P42/tk881/ftab_ctx.py" "$ROOT/ftab_$w.csv" ${P42_CACHE[$w]} "$ROOT/ctx_$w.csv" --gate 2>> "$ROOT/ftab.log" || fail "ctx $w"
    say "tables $w: $(( $(wc -l < "$ROOT/ftab_$w.csv") - 1 )) candidates"
  fi
done
[ "${ONLY_A:-0}" = 1 ] && { exec 9>&-; say "done (ONLY_A)"; exit 0; }
for w in m01 m02 m03 m04 m05 wb wc n1; do
  O=$ROOT/hist/$w
  [ -s "$O/c5l/short-trades.csv" ] || eng $w "$HERE/cells-b.txt" "$O"
  for c in c0 cn c5 c5n; do
    cmp -s "$O/$c/short-trades.csv" $OLD/hist/$w/$c/short-trades.csv || { say "DIFF $w $c vs the TK-886 gate"; echo "$w $c" >> "$ROOT/changed.txt"; }
  done
  say "gate $w: bases vs TK-886 gate checked"
done
[ -s "$ROOT/fwd/c5np/short-trades.csv" ] || eng fwd "$HERE/cells-a.txt" "$ROOT/fwd"
exec 9>&-
say "done"
