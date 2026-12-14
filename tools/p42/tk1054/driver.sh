#!/bin/bash
# TK-1054 part 2: continuous cell-queue driver. A campaign = a file of lines `<name> <cells file>` (one batch each); jobs = batches x windows, run batch-major through a pool of JOBS engine
# processes (THREADS each, JOBS*THREADS = 8 cores): when a process ends the next job starts at once - no idle engine between batches or windows, no waiting for the executor to read tables.
# The engine lock /data/p42-engine.lock is held for the WHOLE campaign (one flock, children inherit it); nothing else may run an engine meanwhile. PRIORITY=speed (speed / build / byte-equal proof work) queues before research jobs (engine-lock.sh). --sig-cache is ON by default.
# A job = the old run.sh / run52.sh call of one window: same engine command line, same output layout  <out>/<name>/run/<w>/<cell>/...  (byte-identical to the old scripts), same gates.
# Read finished cells while the rest run: <out>/<name>/log/<w>.done exists = window <w> of batch <name> is complete and gated (its dir is final); <out>/<name>/BATCH_DONE = all windows of the batch;
#   progress: tail -f <out>/campaign.log; per-batch log <out>/<name>/run.log (line `run done` when the batch is complete, as before); engine logs <out>/<name>/log/<w>.log.
#   bash driver.sh <bin> <campaign file> <out root>            (srv)  as a unit:  systemd-run --unit=<own> --collect -p MemoryMax=40G -p Nice=10 bash driver.sh ...
# env: PRIORITY (speed | research, default research), WINS (default the 16 windows of run.sh; m01-m06, wa, wb, wc, n1 are off srv since TK-1035 - the driver stops at a window without data; y01-y12 are there), JOBS (default 2) x THREADS (default 4), SIGC (default /data/p42-sigcache; empty = off; a batch with ` lq=N` turns it off itself: no ladder pivot in the cache),
#   KEEP=1 (--keep-orders), CAP_GB (per process, default 8), OFFS (cells compared with the stored TK-1024 cell, only those present in the batch; default x_e25_cn cn_s6p0_m2; empty = no gate),
#   REF (default /data/tk1024/run), EMPTY (empty-key cells compared with x_e25_cn, default g0_empty), WINDOWS_SH, P42_XE etc. pass through to the engine. Rerun = resume (done windows are skipped).
set -uo pipefail
BIN=${1:?binary}; CAMP=${2:?campaign file}; R=${3:?out root}
. ${WINDOWS_SH:-/data/tk957/code/windows.sh}
JOBS=${JOBS:-2}; THREADS=${THREADS:-4}; CAP_GB=${CAP_GB:-8}
SIGC=${SIGC-/data/p42-sigcache}
REF=${REF:-/data/tk1024/run}
OFFS="${OFFS-x_e25_cn cn_s6p0_m2}"; EMPTY="${EMPTY-g0_empty}"
WL=${WINS:-y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc n1 fwd}
KO=""; [ "${KEEP:-0}" = 1 ] && KO="--keep-orders"
mkdir -p $R; CL=$R/campaign.log
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$CL"; }
sayb() { local b=$1; shift; echo "$(date -u +%FT%TZ) $*" | tee -a "$R/$b/run.log" >> "$CL"; }   # per-batch line, also in the campaign log
[ -x "$BIN" ] || { say "FAIL no binary $BIN"; exit 1; }
mapfile -t BATCHES < <(grep -v -e '^#' -e '^$' "$CAMP")
for l in "${BATCHES[@]}"; do set -- $l; [ -s "$2" ] || { say "FAIL no cells file $2 (line: $l)"; exit 1; }; done
NW=$(echo $WL | wc -w)
for w in $WL; do   # preflight: the window data of this window must be on srv (TK-1035 moved tk947 = m01-m06 and tk897 = wa/wb/wc/n1 to the Storage Box on 13.12; restore before using them)
  case $w in m0*) d1=/data/tk947/w/$w/cache; d2=/data/tk947/w/$w/aggtrades ;; *) d1=${P42_CACHE[$w]:-/nonexistent}; d2=${P42_TRADES[$w]:-/nonexistent} ;; esac
  [ -d $d1 ] && [ -d $d2 ] || { say "FAIL window $w: data missing on srv ($d1 / $d2); moved to the Storage Box? choose WINS=... of existing windows"; exit 1; }
done
say "start bin=$BIN md5=$(md5sum < $BIN | cut -c1-8) batches=${#BATCHES[@]} windows=$NW pool=${JOBS}x${THREADS} sigc=${SIGC:-off}"
. $(dirname "${BASH_SOURCE[0]}")/engine-lock.sh
say "waiting for the engine lock (PRIORITY=${PRIORITY:-research}; speed / build / byte-equal proof work = PRIORITY=speed goes first)"
p42_lock_acquire || { say "FAIL lock busy"; exit 1; }
while ps -eo args | grep -E '^[^ ]*/alpha[^ ]* breakout tick' | grep -v "/data/tk855/bot/" > /dev/null; do sleep 5; done   # an engine of another script (not in the queue)
say "lock held, pool ${JOBS}x${THREADS}"

declare -A CELLS GRP   # batch name -> cells file, signal-cache group (a batch with ` lq=N` cannot use the sig-cache: no ladder pivot in it)
for l in "${BATCHES[@]}"; do
  set -- $l; [ -z "${CELLS[$1]:-}" ] || { say "FAIL batch name $1 twice"; exit 1; }
  CELLS[$1]=$2; if grep -qE " lq=[1-9]" $2; then GRP[$1]=lq; else GRP[$1]=plain; fi
done

gate() {  # <name> <w>: the G-off / G0-a gates of run.sh / run52.sh on the finished window dir of one batch; 0 = pass
  local name=$1 w=$2 cells=${CELLS[$1]} O=$R/$1/run/$2 c X
  for c in $OFFS; do
    grep -q "^$c " $cells || continue
    X=$REF/$w/$c/short-trades.csv
    [ -s $X ] || { sayb $name "FAIL no reference $X"; return 1; }
    if [ $w = fwd ]; then head -c $(stat -c %s $X) $O/$c/short-trades.csv | cmp - $X >> $R/$name/run.log 2>&1   # fwd: the stored list is a byte prefix
    else cmp $O/$c/short-trades.csv $X >> $R/$name/run.log 2>&1; fi || { sayb $name "FAIL gate G-off $w $c != $X"; return 1; }
  done
  for c in $EMPTY; do
    [ -d $O/$c ] && [ -d $O/x_e25_cn ] && { cmp $O/$c/short-trades.csv $O/x_e25_cn/short-trades.csv >> $R/$name/run.log 2>&1 || { sayb $name "FAIL gate G0-a $w $c != x_e25_cn"; return 1; }; }
  done
  return 0
}

unit() {  # <group> <w> <batch names...>: ONE engine process = one window of one signal-cache group. GROUP=win: all the batches as `--jobs` (window loaded once, phase 1 shared); GROUP=batch: one batch, the old `--variants --out` call
  local grp=$1 w=$2; shift 2; local -a nm=("$@"); local names="${nm[*]}" CA TR SY TS s sc=$SIGC n jf rc tf lg
  [ $grp = lq ] && sc=
  case $w in
    m0*) CA=/data/tk947/w/$w/cache; TR=/data/tk947/w/$w/aggtrades; SY=$(cat /data/tk947/w/$w/symbols.txt); TS=/data/tk947/w/ticks ;;
    y*) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=$(cat ${P42_SYMS[$w]}); TS=$P42_TICKS25 ;;
    fwd) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=$(cat $(p42_fwd_syms)); TS=$P42_TICKS ;;
    *) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=$(cat ${P42_SYMS[$w]}); TS=$P42_TICKS ;;
  esac
  mkdir -p $R/_unit; local uid=$grp-$w-${names// /+}; lg=$R/_unit/$uid.log; tf=$R/_unit/$uid.time; jf=$R/_unit/$uid.jobs; : > $jf
  for n in $names; do rm -rf $R/$n/run/$w; mkdir -p $R/$n/run $R/$n/log; echo "${CELLS[$n]} $R/$n/run/$w" >> $jf; done
  local sel="--jobs $jf"; [ $GROUP = batch ] && sel="--variants ${CELLS[$names]} --out $R/$names/run/$w"
  s=$(date +%s)
  ( TIMEFORMAT='%R %U %S'; time P42_T0=${P42_WT0[$w]} P42_SIDES=short $BIN breakout tick --cache $CA --trades $TR $sel --symbols "$SY" \
      --threads $THREADS --cap-gb $CAP_GB --tick-store $TS --tick-store-cap-gb 2 --tick-store-min-free-gb 5 --graph $P42_GRAPH $KO --ftab @hot ${sc:+--sig-cache $sc} > $lg 2>&1 ) 2> $tf
  rc=$?
  [ $rc = 0 ] || { for n in $names; do sayb $n "FAIL engine $w (rc $rc, log $lg)"; done; return 1; }
  for n in $names; do
    ln -f $lg $R/$n/log/$w.log; gate $n $w || return 1
    : > $R/$n/log/$w.done
    sayb $n "$w: $(( $(date +%s) - s )) s ($grp unit of ${#nm[@]} batches), gates PASS; out $(du -sk $R/$n/run/$w | cut -f1) KB; free $(df -BG --output=avail /data | tail -1 | tr -d " G") GB"
    [ $(ls $R/$n/log/*.done | wc -l) -ge $NW ] && { : > $R/$n/BATCH_DONE; sayb $n "run done"; }
  done
  [ $(df -BG --output=avail /data | tail -1 | tr -d " G") -lt 15 ] && { say "FAIL free space under 15 GB"; return 1; }
  return 0
}

GROUP=${GROUP:-win}; [ $GROUP = win ] || [ $GROUP = batch ] || { say "FAIL GROUP=$GROUP (win|batch)"; exit 1; }
# queue of units, window-major: win = (group, window) with every pending batch of the group; batch = (batch, window), batch-major as the old scripts
declare -a Q
if [ $GROUP = win ]; then
  for w in $WL; do for g in plain lq; do
    p=""; for l in "${BATCHES[@]}"; do set -- $l; [ ${GRP[$1]} = $g ] && [ ! -f $R/$1/log/$w.done ] && p="$p $1"; done
    [ -n "$p" ] && Q+=("$g $w$p")
  done; done
else
  for l in "${BATCHES[@]}"; do set -- $l; for w in $WL; do [ -f $R/$1/log/$w.done ] || Q+=("${GRP[$1]} $w $1"); done; done
fi
for l in "${BATCHES[@]}"; do set -- $l; mkdir -p $R/$1/log; done
TOTAL=${#Q[@]}; T0=$(date +%s); n=0; run=0; bad=0
say "queue: $TOTAL units (GROUP=$GROUP, $(( ${#BATCHES[@]} * NW - TOTAL )) batch-windows already done in the old queue shape)"
for u in "${Q[@]}"; do
  while [ $run -ge $JOBS ]; do wait -n || bad=1; run=$((run-1)); done
  [ $bad = 1 ] && break
  n=$((n+1)); run=$((run+1)); say "unit $n/$TOTAL $u"
  unit $u &
done
while [ $run -gt 0 ]; do wait -n || bad=1; run=$((run-1)); done
[ $bad = 1 ] && { say "FAIL campaign (a unit failed; rerun resumes)"; exit 1; }
W=$(( $(date +%s) - T0 ))
read -r SW SU SS < <(cat $R/_unit/*.time 2>/dev/null | awk '{w+=$1;u+=$2;s+=$3} END{printf "%.1f %.1f %.1f\n",w,u,s}')
say "campaign done: $TOTAL units, wall $W s; engine processes ran $SW s of $(( W * JOBS )) pool-seconds (idle share $(awk -v a=$SW -v b=$(( W * JOBS )) 'BEGIN{printf "%.0f", (b>0) ? 100*(1-a/b) : 0}') %), cpu user+sys $(awk -v u=$SU -v s=$SS 'BEGIN{printf "%.0f", u+s}') s of $(( W * 8 )) core-seconds"
