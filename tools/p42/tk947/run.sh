#!/bin/bash
# TK-947 (prereg PS-1223 A): 2026 windows m01…m06 on the honest universe (crypto with a tape on ≥ 1 owned day, no c539), cells c0 (K0) + c5n (K5N).
#   store  private store /data/tk947/m42 (links into /data/bars/m42; real copies for the 53 coins outside c539) + bars-add of the downloaded klines (kl0)
#   refs   bars-ref caches for the trees built by win.py (/data/tk947/w/<w>)
#   gate   m01, new tree / cache, OLD universe file → c0 / c5n short-trades byte-equal to /data/tk903/gate/hist/m01, else void
#   run    m01…m06 on the new universe → /data/tk947/run/hist/<w>/{c0,c5n}
# ONE engine process at a time (/data/p42-engine.lock), the bot excluded.
#   systemd-run --unit=tk947-<step> --collect -p MemoryMax=40G -p CPUQuota=700% -p Nice=15 bash /data/tk947/code/run.sh <step>
set -uo pipefail
BIN=/data/tk903/bin/alpha-tk903.ecd4e417
GRAPH=/data/p42-review/fx300rk-jw33-0221/graph.json
R=/data/tk947
STORE=$R/m42
LOG=$R/run.log
WINS="m01 m02 m03 m04 m05 m06"
declare -A T0=([m01]=2025-12-12 [m02]=2026-01-12 [m03]=2026-02-09 [m04]=2026-03-12 [m05]=2026-04-11 [m06]=2026-05-12)
declare -A END=([m01]=2026-02-01 [m02]=2026-03-01 [m03]=2026-04-01 [m04]=2026-05-01 [m05]=2026-06-01 [m06]=2026-07-01)
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
lock() { exec 9>>/data/p42-engine.lock; flock -w 3600 9 || fail "lock busy > 60 min"; }
eng() {  # <w> <symbols file> <out>
  idle; rm -rf "$3"; mkdir -p "$(dirname "$3")"; local s=$(date +%s)
  P42_T0=${T0[$1]} P42_SIDES=short $BIN breakout tick --cache $R/w/$1/cache --trades $R/w/$1/aggtrades --variants $R/cells.txt --out "$3" --symbols "$(cat "$2")" \
    --threads 6 --cap-gb 20 --tick-store $R/w/ticks --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $GRAPH --keep-orders --ftab @hot > "$3.log" 2>&1 || fail "engine $3"
  say "$3: $(( $(date +%s) - s )) s, c0 $(( $(wc -l < "$3/c0/short-trades.csv") - 1 )), c5n $(( $(wc -l < "$3/c5n/short-trades.csv") - 1 )) trades"
}
grep -E '^(c0|c5n) ' /data/tk947/code/cells-b.txt > $R/cells.txt
case "${1:-}" in
store)
  rm -rf $STORE; mkdir -p $STORE
  for f in /data/bars/m42/*; do ln -s "$f" $STORE/; done
  for s in $(ls $R/kl0/kl); do
    [ -e /data/bars/m42/$s.m42 ] && { rm $STORE/$s.m42; cp /data/bars/m42/$s.m42 $STORE/; }
  done
  for w in $WINS; do P42_T0=${T0[$w]} $BIN breakout bars-add --src $R/kl0/kl --store $STORE --threads 4 >> "$LOG" 2>&1 || fail "bars-add $w"; done
  say "store: $(ls $STORE | wc -l) files, $(find $STORE -maxdepth 1 -type f | wc -l) real; $(grep -c 'bars-add' $LOG) bars-add lines"
  ;;
refs)
  for w in $WINS; do
    rm -rf $R/w/$w/cache
    P42_T0=${T0[$w]} $BIN breakout bars-ref --store $STORE --out $R/w/$w/cache --end ${END[$w]} --symbols "$(cat $R/w/$w/symbols.txt)" >> "$LOG" 2>&1 || fail "bars-ref $w"
    nu=$(tr , '\n' < $R/w/$w/symbols.txt | grep -c .); nr=$(ls $R/w/$w/cache | grep -c '\.b42$')
    say "refs $w: $nr of $nu"; [ "$nu" = "$nr" ] || fail "refs $w"
  done
  ;;
gate)
  lock
  eng m01 /data/p42-tk700/universe/m01.txt $R/gate/m01
  for c in c0 c5n; do cmp $R/gate/m01/$c/short-trades.csv /data/tk903/gate/hist/m01/$c/short-trades.csv >> "$LOG" 2>&1 || fail "gate m01 $c"; done
  say "gate PASS: m01 old universe on the new tree / cache = /data/tk903/gate/hist/m01 (c0 $(md5sum < $R/gate/m01/c0/short-trades.csv | cut -c1-8), c5n $(md5sum < $R/gate/m01/c5n/short-trades.csv | cut -c1-8))"
  ;;
run)
  lock
  for w in $WINS; do [ -s $R/run/hist/$w/c5n/short-trades.csv ] || { mkdir -p $R/run/hist; eng $w $R/w/$w/symbols.txt $R/run/hist/$w; }; done
  say "run done"
  ;;
*) echo "usage: $0 store | refs | gate | run"; exit 2 ;;
esac
