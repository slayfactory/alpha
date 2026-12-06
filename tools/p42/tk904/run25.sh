#!/bin/bash
# TK-904: 2025 as the confirmation half of P-42 (owner 06.12 «я хочу второй половиной взять весь прошлый год»). Window roots — tools/p42/tk903/windows.sh (set P42_WINS25).
#   run25.sh gatec   gate C (TK-898): the 2026 window m03 rebuilt through this chain (win25.py tree with --within c539, bars-ref cache, tick-store view)
#                    → bases c0 / cn / c5 / c5n byte-equal to /data/tk886/gate/hist/m03, else the 2025 run is void
#   run25.sh build   the 12 windows y01…y12 (win25.py over the TK-898 listing) + bars-ref caches; refuses on any listed coin-day without a zip stub or a .tk
#   run25.sh run     per window: the 16 cells of tk903/cells-a.txt (4 bases × none / w2 30 / l2s 2 / p = 1) + the signals-only dump → candidate tables
#                    (TK-867 ftab → TK-878 h3 → TK-881 ctx), exactly as tk903/run.sh
# ONE engine process at a time under /data/p42-engine.lock, the bot excluded; 6 engine threads (≤ 7 cores).
#   systemd-run --unit=tk904-<step> --collect -p MemoryMax=40G -p CPUQuota=700% -p Nice=15 bash /data/tk904/repo/tools/p42/tk904/run25.sh <step>
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
P42=$(cd "$HERE/.." && pwd)
. "$P42/tk903/windows.sh"
BIN=${BIN:-/data/tk903/bin/alpha-tk903.ecd4e417}
PY=/data/tk592/venv/bin/python
ROOT=${ROOT:-/data/tk904}
STORE=/data/bars/m42
LIST=/data/tk898/list/files.tsv
LOG=$ROOT/run.log
mkdir -p "$ROOT/run/hist" "$ROOT/run/dump"
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
nextday() { date -u -d "$1 + 1 day" +%F; }
[ -x "$BIN" ] || fail "no binary $BIN"
lock() { exec 9>>/data/p42-engine.lock; flock -w 3600 9 || fail "lock busy > 60 min"; }
eng() {  # <T0> <cache> <trades> <symbols file> <ticks> <variants> <out>
  idle; rm -rf "$7"; local s=$(date +%s)
  P42_T0=$1 P42_SIDES=short $BIN breakout tick --cache "$2" --trades "$3" --variants "$6" --out "$7" --symbols "$(cat "$4")" \
    --threads 6 --cap-gb 20 --tick-store "$5" --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH --keep-orders --ftab @hot > "$7.log" 2>&1 || fail "engine $7"
  say "$7: $(( $(date +%s) - s )) s, $(( $(wc -l < "$7/c5n/short-trades.csv") - 1 )) c5n trades"
}
refs() {  # <T0> <symbols file> <end day exclusive> <cache>
  rm -rf "$4"
  P42_T0=$1 $BIN breakout bars-ref --store $STORE --out "$4" --end "$3" --symbols "$(cat "$2")" >> "$LOG" 2>&1 || fail "bars-ref $4"
  local nu nr
  nu=$(tr , '\n' < "$2" | grep -c .); nr=$(ls "$4" | grep -c '\.b42$')
  say "refs $4: $nr of $nu coins"
  [ "$nu" = "$nr" ] || fail "refs $4: $nr references for $nu coins"
}
case "${1:-}" in
gatec)
  G=$ROOT/gatec
  $PY -I "$HERE/win25.py" build /root/tk686/out/files.tsv "$G" --within /data/p42-tk621/universe/symbols-crypto.txt m03:2026-02-09:2026-03-01:2026-03-31 >> "$LOG" || fail "tree m03"
  cmp -s <(tr , '\n' < "$G/m03/symbols.txt" | grep .) <(tr , '\n' < /data/p42-tk700/universe/m03.txt | grep .) || fail "gate C: universe m03 != /data/p42-tk700/universe/m03.txt"
  refs 2026-02-09 "$G/m03/symbols.txt" 2026-04-01 "$G/m03/cache"
  head -4 "$P42/tk903/cells-b.txt" > "$G/cells.txt"
  lock
  eng 2026-02-09 "$G/m03/cache" "$G/m03/aggtrades" "$G/m03/symbols.txt" "$G/ticks" "$G/cells.txt" "$G/m03/run"
  for c in c0 cn c5 c5n; do
    cmp "$G/m03/run/$c/short-trades.csv" /data/tk886/gate/hist/m03/$c/short-trades.csv >> "$LOG" 2>&1 || fail "gate C: m03 $c differs from the TK-886 gate"
  done
  say "gate C PASS: m03 c0 / cn / c5 / c5n short-trades byte-equal to /data/tk886/gate/hist/m03 ($(md5sum < "$G/m03/run/c5n/short-trades.csv" | cut -c1-8))"
  ;;
build)
  specs=""
  for w in $P42_WINS25; do specs+=" $w:${P42_WT0[$w]}:${P42_WLO[$w]}:${P42_WHI[$w]}"; done
  $PY -I "$HERE/win25.py" build $LIST $P42_W25 $specs >> "$LOG" || fail "trees"
  $PY -I -c "import json,sys; s=json.load(open(sys.argv[1])); b=[k for k,v in s.items() if v['miss_zip'] or v['miss_tk']]; sys.exit(1 if b else 0)" \
    "$P42_W25/build-$(echo $P42_WINS25 | tr ' ' -).json" || fail "trees: listed coin-days without a zip stub or a .tk (see build json)"
  p42_check_trees $P42_WINS25 >> "$LOG" || fail "dead aggTrades links"
  for w in $P42_WINS25; do refs ${P42_WT0[$w]} ${P42_SYMS[$w]} "$(nextday ${P42_WHI[$w]})" ${P42_CACHE[$w]}; done
  say "build done"
  ;;
run)
  lock
  for w in $P42_WINS25; do
    O=$ROOT/run/hist/$w
    [ -s "$O/c5np/short-trades.csv" ] || eng ${P42_WT0[$w]} ${P42_CACHE[$w]} ${P42_TRADES[$w]} ${P42_SYMS[$w]} $P42_TICKS25 "$P42/tk903/cells-a.txt" "$O"
    if [ ! -s "$ROOT/run/ctx_$w.csv" ]; then
      head -1 "$P42/tk903/cells-a.txt" > "$ROOT/run/dump-variants.txt"
      idle; rm -rf "$ROOT/run/dump/$w"
      P42_T0=${P42_WT0[$w]} P42_SIDES=short P42_SIGSX=0:79 P42_SIGSX_ONLY=1 $BIN breakout tick --cache ${P42_CACHE[$w]} --trades ${P42_TRADES[$w]} \
        --variants "$ROOT/run/dump-variants.txt" --out "$ROOT/run/dump/$w" --symbols "$(cat ${P42_SYMS[$w]})" --threads 6 --cap-gb 20 --tick-store $P42_TICKS25 \
        --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH > "$ROOT/run/dump-$w.log" 2>&1 || fail "dump $w"
      $PY -I "$P42/tk867/ftab.py" "$ROOT/run/dump/$w/c0/short-sigsx.csv" ${P42_CACHE[$w]} "$ROOT/run/ftab0_$w.csv" 2>> "$ROOT/run/ftab.log" || fail "ftab $w"
      TK816_STORE=$P42_TICKS25 $PY -I "$P42/tk878/ftab_h3.py" "$ROOT/run/ftab0_$w.csv" ${P42_WT0[$w]} "$ROOT/run/ftab_$w.csv" 2>> "$ROOT/run/ftab.log" || fail "ftab_h3 $w"
      $PY -I "$P42/tk881/ftab_ctx.py" "$ROOT/run/ftab_$w.csv" ${P42_CACHE[$w]} "$ROOT/run/ctx_$w.csv" --gate 2>> "$ROOT/run/ftab.log" || fail "ctx $w"
      say "tables $w: $(( $(wc -l < "$ROOT/run/ftab_$w.csv") - 1 )) candidates"
    fi
  done
  exec 9>&-
  say "run done"
  ;;
post)  # lever inputs on the 2025 trades: OI (TK-894 tools) + premium p60 (TK-905 tools); the fetched zips are deleted after the feature files (В-258)
  R=$ROOT/run
  $PY -I "$HERE/matrix25.py" union $R $R/union.csv >> "$LOG" || fail "union"
  OI=/data/tk894/oi
  find $OI -name '*.zip' | sort > $R/oi-before.txt
  python3 -I "$P42/tk894/tk894_fetch.py" run $R/union.csv $OI >> "$LOG" 2>&1 || fail "oi fetch"
  cp $OI/missing.txt $R/oi-missing.txt
  $PY -I "$P42/tk894/tk894_oi.py" $R/union.csv $R/oi.csv >> "$LOG" 2>&1 || fail "oi features"
  find $OI -name '*.zip' | sort | comm -13 $R/oi-before.txt - > $R/oi-new.txt
  xargs -a $R/oi-new.txt rm -f; say "oi: $(( $(wc -l < $R/oi.csv) - 1 )) rows, fetched and deleted $(wc -l < $R/oi-new.txt) zips, missing $(wc -l < $R/oi-missing.txt)"
  P=$ROOT/prem; mkdir -p $P
  $PY -I "$P42/tk905/prem.py" need $P/tasks-all $R/union.csv >> "$LOG" || fail "prem need"
  grep ' premium ' $P/tasks-all > $P/tasks
  bash "$P42/tk905/fetch.sh" $P/tasks $P >> "$LOG" 2>&1 || fail "prem fetch"
  cp $P/log/miss.tsv $R/prem-miss.tsv
  $PY -I "$P42/tk905/prem.py" feat $R/prem.csv $P $R/union.csv >> "$LOG" 2>&1 || fail "prem feat"
  say "prem: $(( $(wc -l < $R/prem.csv) - 1 )) rows, $(find $P -name '*.zip' | wc -l) zips (deleted), miss $(wc -l < $R/prem-miss.tsv)"
  rm -rf $P
  ;;
*) echo "usage: $0 gatec | build | run | post"; exit 2 ;;
esac
