#!/bin/bash
# TK-883: parity gate of the live column. Per window: the TK-878 cell c5 (fa=h3 fo=hi fv=0.5 fu=1) with the new binary twice —
#   (a) --ftab <TK-878 table with h3 from ftab_h3.py>          -> must be byte-equal to TK-878's /data/tk878/batch/hist/<w>/c5/short-trades.csv (the new binary changes nothing else)
#   (b) --ftab @hot (the engine computes h3 from its own trades) -> short-trades.csv byte-equal to (a), and <out>/ftab-live.csv equal to the table cell by cell (live_parity.py)
# Window `fwd` = the bot's own tree (collector csv of the last days + archive zips): the table is dumped here (signals-only dump -> ftab.py -> ftab_h3.py, as TK-878 run_cells.sh) and the gate A is skipped (the tree grew since TK-878);
# keys of the live day (after CUT_MS from T0) are not compared: the bot appends to its csv outside the lock.
# Engine under /data/p42-engine.lock, one process at a time. Windows from the TK-878 run_cells.sh (the same trees, universes, T0).
#   systemd-run --unit=tk883-parity --collect -p MemoryMax=40G -p CPUQuota=700% -p Nice=15 bash /data/tk883/code/run_parity.sh <BIN> <window ...>
set -uo pipefail
BIN=${1:?binary}; shift
ROOT=/data/tk883/parity; B8=/data/tk878/batch
GRAPH=/data/p42-review/fx300rk-jw33-0221/graph.json; TICKS=/data/p42-tk599/tick-store; PY=/data/tk592/venv/bin/python
T=/data/p42-tk621
K="tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5"
echo "c5 $K fa=h3 fo=hi fv=0.5 fu=1" > $ROOT.variants
declare -A T0=([m01]=2025-12-12 [m02]=2026-01-12 [m03]=2026-02-09 [m04]=2026-03-12 [m05]=2026-04-11 [m06]=2026-05-12 [wa]=2026-06-17 [wb]=2026-07-25 [wc]=2026-09-01 [n1]=2026-10-25)
declare -A SY=([m01]=/data/p42-tk700/universe/m01.txt [m02]=/data/p42-tk700/universe/m02.txt [m03]=/data/p42-tk700/universe/m03.txt [m04]=/data/p42-tk700/universe/m04.txt [m05]=/data/p42-tk700/universe/m05.txt [m06]=/data/p42-tk700/universe/m06.txt [wa]=$T/wa/symbols-crypto.txt [wb]=$T/wb/symbols-crypto.txt [wc]=/data/p42-tk790/syms-wc.txt [n1]=/data/p42-tk790/syms-n1.txt)
mkdir -p $ROOT
say() { echo "$(date -u +%FT%TZ) $*" | tee -a $ROOT/parity.log; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
exec 9>>/data/p42-engine.lock
flock -w 3600 9 || { say "FAIL lock"; exit 1; }
CODE=/data/tk878/code
for w in "$@"; do
  CACHE=$T/$w/cache; TR=$T/$w/aggtrades; SYMS="$(cat ${SY[$w]:-/dev/null} 2>/dev/null)"; CUT=0
  if [ $w = fwd ]; then
    T0[fwd]=2026-11-05; CACHE=/data/tk855/bot/cache; TR=/data/tk855/bot/tree/aggtrades; CUT=$(( ($(date -u -d 2026-12-05 +%s) - $(date -u -d 2026-11-05 +%s)) * 1000 ))
    U=$(ls -d /data/p42-tk803/w-* | sort -r | while read x; do [ -s "$x/universe/symbols-crypto.txt" ] && [ -d "$x/n2/tree" ] && echo "$x/universe/symbols-crypto.txt" && break; done); SYMS="$(cat $U)"
    echo "c0 $K" > $ROOT.dump-variants; idle; rm -rf $ROOT/dump-fwd; s=$(date +%s)
    P42_T0=2026-11-05 P42_SIDES=short P42_SIGSX=0:79 P42_SIGSX_ONLY=1 $BIN breakout tick --cache $CACHE --trades $TR --variants $ROOT.dump-variants --out $ROOT/dump-fwd --symbols "$SYMS"       --threads 6 --cap-gb 20 --tick-store $TICKS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $GRAPH > $ROOT/dump-fwd.log 2>&1 || { say "FAIL dump fwd"; continue; }
    $PY -I $CODE/ftab.py $ROOT/dump-fwd/c0/short-sigsx.csv $CACHE $ROOT/ftab0_fwd.csv 2> $ROOT/ftab-fwd.log || { say "FAIL ftab fwd"; continue; }
    $PY -I $CODE/ftab_h3.py $ROOT/ftab0_fwd.csv 2026-11-05 $ROOT/ftab_fwd.csv 2>> $ROOT/ftab-fwd.log || { say "FAIL ftab_h3 fwd"; continue; }
    say "fwd dump+ftab+h3: $(( $(date +%s) - s )) s"
  fi
  for mode in tab hot; do
    O=$ROOT/$w-$mode; idle; rm -rf $O; s=$(date +%s)
    FT=$B8/ftab_$w.csv; [ $w = fwd ] && FT=$ROOT/ftab_fwd.csv; [ $mode = hot ] && FT=@hot
    P42_T0=${T0[$w]} P42_SIDES=short $BIN breakout tick --cache $CACHE --trades $TR --variants $ROOT.variants --out $O --symbols "$SYMS"       --threads 6 --cap-gb 20 --tick-store $TICKS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $GRAPH --keep-orders --ftab $FT > $O.log 2>&1 || { say "FAIL engine $w $mode"; continue; }
    say "$w $mode: $(( $(date +%s) - s )) s, $(( $(wc -l < $O/c5/short-trades.csv) - 1 )) trades"
  done
  if [ $w != fwd ]; then
    cmp -s $ROOT/$w-tab/c5/short-trades.csv $B8/hist/$w/c5/short-trades.csv && say "$w GATE-A new binary + table == TK-878 c5: byte-equal" || say "$w GATE-A DIFF"
  fi
  cmp -s $ROOT/$w-hot/c5/short-trades.csv $ROOT/$w-tab/c5/short-trades.csv && say "$w GATE-B live h3 == table h3: short-trades byte-equal" || say "$w GATE-B DIFF (see short-trades.csv of both)"
  $PY -I /data/tk883/code/live_parity.py $ROOT/$w-hot/ftab-live.csv ${FT_REF:-$([ $w = fwd ] && echo $ROOT/ftab_fwd.csv || echo $B8/ftab_$w.csv)} $CUT | tee -a $ROOT/parity.log
done
say done
