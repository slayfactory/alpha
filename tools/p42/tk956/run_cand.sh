#!/bin/bash
# TK-956 amendment 4 (PS-1272, critic review 4 FIX 1): the K0z CANDIDATE set — one engine run of c0z in signal mode
# (p=1000 busy=0 c=0 mm=0 ww=0 reentry=2: every portfolio limit off and exits do not use up the level → every signal any skip pattern could
# admit; PS-1272 + 4b), short, --keep-orders
# (setup.csv → dist_bps), the x0 windows (2025 y08–y12, 2026 m01…n1; m01–m06 = the TK-947 rebuilt trees, as TK-957), TK-954 binary.
# Out: <root>/run/<w>/c0z (read by `TK956_CAND=<root>/run outcome_rows.py`). No gate (a new cell); check = the x0all traded keys outside the candidate set (cand_keys.py).
#   systemd-run --unit=tk956-cand --collect -p MemoryMax=24G -p CPUQuota=300% -p Nice=15 bash /data/tk956/code/tk956/run_cand.sh [root] [c0z|c5n]
# Amendment 6 (critic review 7): `c5n` = the same signal-mode run with the K5N cell (the levers' signal filters on) → the lever-skipped
# candidates = cand(c0z) − cand(c5n) per month (null_c5.py nlev count). Out dir <root>/run/<w>/<cell>.
set -uo pipefail
. /data/tk957/code/windows.sh
BIN=/data/tk954/bin/alpha
ROOT=${1:-/data/tk956/cand}
CELLS=$ROOT/cells.txt
LOG=$ROOT/run.log
# = build_x.py C5N without fu=1: the engine refuses fu with reentry ≠ 0, and with reentry=2 a level is never used up, so fu (a dropped candidate
# uses up its level) has no object here; the fa filter itself still drops
C5N="tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5 fa=h3n fo=hi fv=0.5"
C0Z="tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0 t24=0 fw=30 fx=240 nc24=0 s=2.5"  # = build_x.py C0Z = /data/tk957/cells.txt c0z
mkdir -p $ROOT
B=${2:-c0z}
# c5f = c5n without the fa filter (amendment 7, Fable D3): fa-rejected candidates = cand(c5f) − cand(c5n); other filter rejections = cand(c0z) − cand(c5f)
C5F="tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5"
case $B in c0z) SPEC=$C0Z ;; c5n) SPEC=$C5N ;; c5f) SPEC=$C5F ;; *) echo "base c0z | c5n | c5f"; exit 1 ;; esac
echo "$B $SPEC p=1000 busy=0 c=0 mm=0 ww=0 reentry=2" > $CELLS
unset P42_XE
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
[ "$(md5sum < $BIN | cut -c1-8)" = 8a9ce172 ] || fail "binary md5"
exec 9>>/data/p42-engine.lock
flock -w 36000 9 || fail "lock busy"
for w in m01 m02 m03 m04 m05 m06 wa wb wc n1 y08 y09 y10 y11 y12; do
  case $w in
    m0*) CA=/data/tk947/w/$w/cache; TR=/data/tk947/w/$w/aggtrades; SY=/data/tk947/w/$w/symbols.txt; TS=/data/tk947/w/ticks ;;
    y*) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=${P42_SYMS[$w]}; TS=$P42_TICKS25 ;;
    *) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=${P42_SYMS[$w]}; TS=$P42_TICKS ;;
  esac
  O=$ROOT/run/$w
  if [ ! -s "$O/$B/short-setup.csv" ]; then
    idle; rm -rf $O; mkdir -p $(dirname $O); s=$(date +%s)
    P42_T0=${P42_WT0[$w]} P42_SIDES=short $BIN breakout tick --cache $CA --trades $TR --variants $CELLS --out $O --symbols "$(cat $SY)" \
      --threads 3 --cap-gb 17 --tick-store $TS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH --keep-orders --ftab @hot > $O.log 2>&1 || fail "engine $w"
    say "$w: $(( $(date +%s) - s )) s, cand $(( $(wc -l < $O/$B/short-trades.csv) - 1 )), tk957 c0z $(( $(wc -l < /data/tk957/run/$w/c0z/short-trades.csv) - 1 ))"
  fi
done
exec 9>&-
say "run done"
