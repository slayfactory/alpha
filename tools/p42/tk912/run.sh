#!/bin/bash
# TK-912 (H19 leverage coin): engine cells, spliced roots, lever dump, spot / futures ratio.
#   run.sh eng     cells.txt (cn / c5n gate, w2 30 + l2s 2, take ladder top t_high 5 / 7,5 / 10 / 15) on the 12 windows of 2025, the 10 of 2026 and the forward window;
#                  gate: cn / c5n byte-equal to /data/tk904/run (2025) and /data/tk903/gate (2026 hist); t5 byte-equal to its base (the key path is the identity)
#   run.sh splice  /data/tk912/g25, /data/tk912/g26 = symlinks: the TK-904 / TK-903 cells + the new cells (no copies)
#   run.sh dump    rows-2025.csv, rows-2026.csv (dump.py) + ratio.csv (ratio.py, gate vs the TK-911 feat.csv)
# ONE engine process at a time under /data/p42-engine.lock, the bot excluded; 6 engine threads.
#   systemd-run --unit=tk912-<step> --collect -p MemoryMax=40G -p CPUQuota=600% -p Nice=15 bash /data/tk912/repo/tools/p42/tk912/run.sh <step>
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
P42=$(cd "$HERE/.." && pwd)
. "$P42/tk903/windows.sh"
BIN=${BIN:-/data/tk903/bin/alpha-tk903.ecd4e417}
PY=/data/tk592/venv/bin/python
ROOT=/data/tk912
LOG=$ROOT/run.log
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
NEW="cnwl cnt5 cnt75 cnt10 cnt15 c5nwl c5nt5 c5nt75 c5nt10 c5nt15"
eng() {  # <window> <ticks> <out>
  local w=$1 syms s
  syms=${P42_SYMS[$w]:-$(p42_fwd_syms)}
  idle; rm -rf "$3"; s=$(date +%s)
  P42_T0=${P42_WT0[$w]} P42_SIDES=short $BIN breakout tick --cache ${P42_CACHE[$w]} --trades ${P42_TRADES[$w]} --variants "$HERE/cells.txt" --out "$3" --symbols "$(cat $syms)" \
    --threads 6 --cap-gb 20 --tick-store "$2" --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH --keep-orders --ftab @hot > "$3.log" 2>&1 || fail "engine $w"
  say "$w: $(( $(date +%s) - s )) s, cn $(( $(wc -l < "$3/cn/short-trades.csv") - 1 )), c5n $(( $(wc -l < "$3/c5n/short-trades.csv") - 1 )) trades"
}
gate() {  # <out> <reference dir of the window> <w>
  for c in cn c5n; do
    if [ -n "$2" ]; then cmp -s "$1/$c/short-trades.csv" "$2/$c/short-trades.csv" || fail "gate $3: $c differs from $2"; fi
    cmp -s "$1/$c/short-trades.csv" "$1/${c}t5/short-trades.csv" || fail "gate $3: ${c}t5 differs from $c (t_high=5 is not the identity)"
  done
  say "gate $3: cn / c5n ${2:+= $2, }t5 = base"
}
case "${1:-}" in
eng)
  mkdir -p "$ROOT/run/hist"
  [ -x "$BIN" ] || fail "no binary $BIN"
  p42_check_trees $P42_WINS fwd >> "$LOG" || fail "dead aggTrades links"
  exec 9>>/data/p42-engine.lock; flock -w 3600 9 || fail "lock busy > 60 min"
  for w in $P42_WINS25; do
    O=$ROOT/run/hist/$w; [ -s "$O/c5nt15/short-trades.csv" ] || eng $w $P42_TICKS25 "$O"; gate "$O" /data/tk904/run/hist/$w $w
  done
  for w in $P42_WINS; do
    O=$ROOT/run/hist/$w; [ -s "$O/c5nt15/short-trades.csv" ] || eng $w $P42_TICKS "$O"; gate "$O" /data/tk903/gate/hist/$w $w
  done
  O=$ROOT/run/fwd; [ -s "$O/c5nt15/short-trades.csv" ] || eng fwd $P42_TICKS "$O"; gate "$O" "" fwd
  exec 9>&-
  say "eng done"
  ;;
splice)
  for y in 25 26; do rm -rf "$ROOT/g$y"; done
  for w in $P42_WINS25; do
    mkdir -p "$ROOT/g25/hist/$w"
    for d in /data/tk904/run/hist/$w/*/; do ln -s "${d%/}" "$ROOT/g25/hist/$w/$(basename "$d")"; done
    for c in $NEW; do ln -s "$ROOT/run/hist/$w/$c" "$ROOT/g25/hist/$w/$c"; done
    ln -s /data/tk904/run/ftab_$w.csv /data/tk904/run/ctx_$w.csv "$ROOT/g25/"
  done
  for w in $P42_WINS fwd; do
    s=/data/tk903/gate/hist/$w; o=$ROOT/g26/hist/$w; r=$ROOT/run/hist/$w
    [ $w = fwd ] && { s=/data/tk903/gate/fwd; o=$ROOT/g26/fwd; r=$ROOT/run/fwd; }
    mkdir -p "$o"
    for d in $s/*; do ln -s "$(readlink -f "$d")" "$o/$(basename "$d")"; done
    for c in $NEW; do ln -s "$r/$c" "$o/$c"; done
  done
  say "splice: g25 $(find $ROOT/g25 -type l | wc -l), g26 $(find $ROOT/g26 -type l | wc -l) links"
  ;;
dump)
  mkdir -p "$ROOT/out"
  $PY -I "$HERE/dump.py" 2026 $ROOT/g26 /data/tk903/run /data/tk903/oi/oi-all.csv /data/tk905/out/feat-trades.csv $ROOT/out/rows-2026.csv 2>> "$LOG" || fail "dump 2026"
  $PY -I "$HERE/dump.py" 2025 $ROOT/g25 /data/tk904/run/oi.csv /data/tk904/run/prem.csv $ROOT/out/rows-2025.csv 2>> "$LOG" || fail "dump 2025"
  $PY -I "$HERE/ratio.py" $ROOT/tk911code $ROOT/out/rows-2025.csv $ROOT/out/rows-2026.csv $ROOT/out/ratio.csv $ROOT/tk911-feat-early.csv >> "$LOG" 2>&1 || fail "ratio"
  say "dump done"
  ;;
*) echo "usage: $0 eng | splice | dump"; exit 2 ;;
esac
