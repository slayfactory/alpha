#!/bin/bash
# TK-1116 win-par-builds: the md5 gate and the PAIRED timing of WIN_PAR = 1 / 2 / 4 for a KEY-VALUE build (build_set.sh WITHOUT a signal list: phase 1 + signal cache per window).
#   srv:  copy tools/p42/{tk1108,tk1115,tk1116} to <code dir>/tools/p42/, then
#   systemd-run --unit=tk1116-wp --collect -p MemoryMax=40G bash <code dir>/tools/p42/tk1116/winpar_timing.sh <bin> <code dir> <out dir>      (env ROUNDS=3, WINS=<16 windows>, MODES="cold warm")
# One cell = one build_set.sh call (the whole set: batches + native columns + check), the engine lock taken by THIS script (exclusive, PRIORITY=speed) for the cell only, so the wall holds no lock wait and no other
#   engine runs beside it; build_set.sh gets NO_LOCK=1 / LOCK_HELD=1 (its own lock code is not the thing timed). The set and the signal cache live on tmpfs (/dev/shm), deleted after the md5 list is taken.
#   cold = a fresh empty signal cache and the level value d=0.87 (the fresh row-8 level value of the TK-1116 rehearsal; a NEW phase-1 key: phase 1 runs in every window);
#   warm = the SAME line on the signal cache of the first cold run copied in (phase 1 is a hit in every window: the cached-phase-1 case); its tables must equal the cold ones, so it is gated against the cold reference.
#   (a first warm design changed e=0.25 to 0.29: the signal key holds e, so every window missed — that was a second cold value, not a hit; dropped.)
# Per cell: wall, our CPU (the unit's cpu.stat), foreign CPU (system busy jiffies minus ours; over 6 % of ours = CONTAMINATED, the cell is repeated up to 2 times), peak RSS (sampled every 0.5 s over the unit's processes:
#   anonymous, and the plain VmRSS sum), the md5 of the 6 files of every window (+ the signal-cache files) against the first WIN_PAR=1 cold cell.
# Cell order is rotated per round (1 2 4 / 2 4 1 / 4 1 2) so a drift of the box does not sit on one WIN_PAR.
set -uo pipefail
BIN=${1:?binary}; CODE=${2:?code dir (holds tools/p42/...)}; OUTD=${3:?out dir}
ROUNDS=${ROUNDS:-3}; MODES=${MODES:-"cold warm"}
WINS=${WINS:-"y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc n1 fwd"}
export ENGINE_LOCK_SH=${ENGINE_LOCK_SH:-/data/tk1107c/code/tk1054/engine-lock.sh}
T=/dev/shm/tk1116-wp; mkdir -p "$T" "$OUTD"
CG=/sys/fs/cgroup$(cut -d: -f3 /proc/self/cgroup)
FILES="batch/xbatch.json batch/xmask.bin batch/super/xtable.bin batch/super/xtable.json batch/super/xcols.bin batch/super/xcols.json"
# the base config of the u16 set (x_e25_cn without its engine filter) with ONE level value changed
BASE="a tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.25 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5"
echo "${BASE/d=0.8 /d=0.87 }" > "$T/cold.line"; cp "$T/cold.line" "$T/warm.line"
cpu_busy() { read -r _ a b c d e f g h _ < /proc/stat; t1=$((a+b+c+d+e+f+g+h)); i1=$((d+e)); sleep 5; read -r _ a b c d e f g h _ < /proc/stat; t2=$((a+b+c+d+e+f+g+h)); i2=$((d+e)); echo $(( 100*((t2-t1)-(i2-i1))/(t2-t1) )); }
quiet() { local ok=0 b i n=${1:-24}; for i in $(seq 1 "$n"); do b=$(cpu_busy); if [ "$b" -lt 8 ]; then ok=$((ok+1)); [ $ok -ge 2 ] && return 0; else ok=0; fi; done; echo "NOT QUIET (busy $b %)"; return 1; }   # 5 s a sample; other jobs' builds (cargo) are no engine runs and do not take the lock: wait for them BEFORE the lock
busy_j() { read -r _ a b c d e f g h i _ < /proc/stat; echo $((a+b+c+f+g+h)); }   # user nice system irq softirq steal (no idle / iowait)
cpu_usec() { awk '/^usage_usec/{print $2}' "$CG/cpu.stat"; }
sampler() {   # $1 out file: "max anon kB, max VmRSS-sum kB, max cgroup memory.current kB", rewritten every 0.5 s until killed
  local ma=0 mr=0 mc=0 a r c
  while :; do
    read -r a r < <(for p in $(<"$CG/cgroup.procs"); do grep -hE '^(RssAnon|VmRSS):' "/proc/$p/status" 2>/dev/null; done | awk '/^RssAnon/{a+=$2} /^VmRSS/{r+=$2} END{print a+0, r+0}')
    c=$(( $(<"$CG/memory.current") / 1024 ))
    [ "${a:-0}" -gt "$ma" ] && ma=$a; [ "${r:-0}" -gt "$mr" ] && mr=$r; [ "$c" -gt "$mc" ] && mc=$c
    echo "$ma $mr $mc" > "$1"; sleep 0.5
  done
}
md5list() {   # <set dir> <signal cache dir>: one line per file, window order
  local w f
  for w in $WINS; do for f in $FILES; do [ -f "$1/$w/$f" ] && echo "$w/$f $(md5sum "$1/$w/$f" | cut -c1-32)" || echo "$w/$f absent"; done; done
  (cd "$2" && ls | LC_ALL=C sort | while read -r f; do echo "sig/$f $(md5sum "$f" | cut -c1-32)"; done)
}
WARMSRC=$T/warmsrc
cell1() {   # label wp mode [engine threads per window] → one cell, prints CELL line, returns 1 when contaminated
  local L=$1 WP=$2 MODE=$3 SG=$T/sig_$1 REF=$OUTD/ref-cold.md5 LINE=$T/$3.line rc lb s e j1 j2 u1 u2 w mine foreign bad=0 spid
  rm -rf "$T/$L" "$SG"; mkdir -p "$SG"; [ "$MODE" = warm ] && cp -r "$WARMSRC/." "$SG/"
  quiet 240 || { echo "!! cell $L: the machine never went quiet in 20 min"; return 2; }   # waits OUTSIDE the lock, so the others are not kept out meanwhile
  . "$ENGINE_LOCK_SH"; PRIORITY=speed p42_lock_acquire || { echo "!! lock not taken"; return 2; }
  quiet 12 || { echo "!! cell $L: not quiet after the lock"; exec 9>&-; p42_lock_release; return 2; }
  lb=$(cut -d' ' -f1-3 /proc/loadavg); : > "$T/$L.mem"
  sampler "$T/$L.mem" & spid=$!
  s=$(date +%s.%N); j1=$(busy_j); u1=$(cpu_usec)
  SETS_ROOT=$T SIGC=$SG THREADS=8 JOB_THREADS=${4:-} WIN_PAR=$WP NO_LOCK=1 LOCK_HELD=1 bash "$CODE/tools/p42/tk1115/build_set.sh" "$BIN" "$L" "$LINE" $WINS > "$T/$L.log" 2>&1; rc=$?
  e=$(date +%s.%N); j2=$(busy_j); u2=$(cpu_usec)
  kill "$spid" 2>/dev/null; wait "$spid" 2>/dev/null
  exec 9>&-; p42_lock_release
  w=$(awk -v a="$s" -v b="$e" 'BEGIN{printf "%.1f", b-a}'); mine=$(awk -v a="$u1" -v b="$u2" 'BEGIN{printf "%.1f", (b-a)/1e6}')
  foreign=$(awk -v j1="$j1" -v j2="$j2" -v m="$mine" 'BEGIN{f=(j2-j1)/100-m; if (f<0) f=0; printf "%.1f", f}')
  awk -v f="$foreign" -v m="$mine" 'BEGIN{exit !(f > 0.06*m)}' && bad=1
  md5list "$T/$L" "$SG" > "$T/$L.md5"
  if grep -q absent "$T/$L.md5"; then echo "FAIL cell $L: a table file is absent ($(grep -c absent "$T/$L.md5") of $(wc -l < "$T/$L.md5")), the gate would be empty: $(grep -hE 'Error|Caused|FAIL' "$T/$L".log | head -2 | cut -c1-160 | tr '\n' ' ')"; cp -f "$T/$L.log" "$OUTD/$L.log"; exit 3; fi
  [ -f "$REF" ] || cp "$T/$L.md5" "$REF"
  local n eq; n=$(wc -l < "$REF"); eq=$(comm -12 <(LC_ALL=C sort "$REF") <(LC_ALL=C sort "$T/$L.md5") | wc -l)
  local mem; mem=$(cat "$T/$L.mem")
  echo "CELL $L wp=$WP $MODE rc=$rc wall $w s; our CPU $mine s = $(awk -v m="$mine" -v w="$w" 'BEGIN{printf "%.2f", m/w}') cores, idle share of 8 $(awk -v m="$mine" -v w="$w" 'BEGIN{printf "%.0f", 100*(1-m/(8*w))}') %; foreign CPU $foreign s ($([ $bad = 1 ] && echo CONTAMINATED || echo alone)); peak anon $(awk -v k="${mem%% *}" 'BEGIN{printf "%.1f", k/1048576}') GB, RSS-sum $(echo "$mem" | awk '{printf "%.1f", $2/1048576}') GB, cgroup $(echo "$mem" | awk '{printf "%.1f", $3/1048576}') GB; md5 equal $eq of $n; load before $lb"
  grep -E 'batches wall|native columns wall|FAIL|rc=[1-9]' "$T/$L.log" | cut -c1-200 | head -4
  [ -d "$WARMSRC" ] || { [ "$MODE" = cold ] && mkdir -p "$WARMSRC" && cp -r "$SG/." "$WARMSRC/"; }   # the first cold cell's signal cache is the source of every warm cell
  cp -f "$T/$L.log" "$OUTD/$L.log"; cp -f "$T/$L.md5" "$OUTD/$L.md5"
  rm -rf "$T/$L" "$SG"   # tmpfs only
  return $bad
}
cell() { local n; for n in 1 2 3 4 5; do cell1 "$@" && return 0; echo "-- cell $1 try $n was contaminated or failed, repeating"; done; return 1; }
prime() {   # warm mode on its own (the cold run's cache is gone): one UNTIMED cold build at WIN_PAR=4 fills the cache; its sig files must equal the cold reference's
  rm -rf "$WARMSRC" "$T/prime"; mkdir -p "$WARMSRC"
  quiet 240 || return 2; . "$ENGINE_LOCK_SH"; PRIORITY=speed p42_lock_acquire || return 2
  SETS_ROOT=$T SIGC=$WARMSRC THREADS=8 WIN_PAR=4 NO_LOCK=1 LOCK_HELD=1 bash "$CODE/tools/p42/tk1115/build_set.sh" "$BIN" prime "$T/cold.line" $WINS > "$T/prime.log" 2>&1
  exec 9>&-; p42_lock_release
  local n; n=$(comm -12 <(grep '^sig/' "$OUTD/ref-cold.md5" | LC_ALL=C sort) <(cd "$WARMSRC" && ls | LC_ALL=C sort | while read -r f; do echo "sig/$f $(md5sum "$f" | cut -c1-32)"; done | LC_ALL=C sort) | wc -l)
  echo "prime: cache of $(ls "$WARMSRC" | wc -l) files, $n equal to the cold reference's $(grep -c '^sig/' "$OUTD/ref-cold.md5")"; rm -rf "$T/prime"
  [ "$n" = "$(grep -c '^sig/' "$OUTD/ref-cold.md5")" ]
}
echo "binary $(md5sum "$BIN" | cut -c1-12), cold line «$(cat "$T/cold.line" | cut -d' ' -f1-4)…», windows $(echo $WINS | wc -w), rounds $ROUNDS, modes $MODES, $(date -u +%FT%TZ)"
for MODE in $MODES; do
  [ "$MODE" = warm ] && [ "$(ls "$WARMSRC" 2>/dev/null | wc -l)" -lt 1 ] && { [ -f "$OUTD/ref-cold.md5" ] || { echo "FAIL warm needs ref-cold.md5"; exit 3; }; prime || { echo "FAIL prime (the warm cache was not built)"; exit 3; }; }
  [ "$MODE" != warm ] || [ "$(ls "$WARMSRC" 2>/dev/null | wc -l)" -ge 1 ] || { echo "FAIL warm cache empty"; exit 3; }
  r=1
  while [ $r -le "$ROUNDS" ]; do
    case $(( (r-1) % 3 )) in 0) ord="1 2 4" ;; 1) ord="2 4 1" ;; *) ord="4 1 2" ;; esac
    for wp in $ord; do cell "${MODE:0:1}${r}_$wp" "$wp" "$MODE"; done
    r=$((r+1))
  done
done
# EXTRA="4:4 4:2": cells WIN_PAR:JOB_THREADS (engine threads per window; the default is 8 per window = 32 threads on 8 cores at 4 windows), cold cache, EXTRA_ROUNDS (default 1), gated like the others
for ((r=1; r<=${EXTRA_ROUNDS:-1}; r++)); do for spec in ${EXTRA:-}; do cell "x${r}_${spec%%:*}t${spec##*:}" "${spec%%:*}" cold "${spec##*:}"; done; done
echo WINPAR-DONE
