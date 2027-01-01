#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/queue-exact.md`, srv: the year month by month by `queue-exact.sh`. One engine step at a time
# (four grids of one month, ~10 GB), the walk and the tables of the months before beside it, at most two at once.
set -euo pipefail
W=/root/tk1129-xq2; cd $W
export CELLS="3504 3511 3711 3516 3716 3811 3904 3911" JUDGED="3511 3711 3811 3516 3716 3504"
export POSTCELLS=${POSTCELLS:-"3504 3511 3711"} DUMPS=${DUMPS:-$'4 8504:8704 e4x4\n8 8511:8711 e11x8\n4 8511:8711 e11x4\n8 8504:8704 e4x8'}
export ENGINE=$W/alpha-wickentry.xf STOPS=0,4,6,8,100,104,106,108 QSTOPS=4,8
chunks=${CHUNKS:-"oct:2026-10 fj:2026-02 fj:2026-03 fj:2026-04 fj:2026-05 fj:2026-06 fj:2026-07 as:2026-08 as:2026-09 oct:2026-11 oct:2026-12 dec:"}
# two of these run at once: the first takes the engine lock and walks the months forward, `SECOND=1` walks them backward under it;
# a month is claimed by a directory
mkdir -p $W/claim
if [ -z "${SECOND:-}" ]; then
  A=/data/tk1125/all-coins; . $A/engine-lock.sh
  PRIORITY=research LOCK_WAIT=7200 P42_LOCKPY=$A/engine_lock.py p42_lock_acquire
  echo "lock taken $(date -u +%T)"
else chunks=$(echo $chunks | tr ' ' '\n' | tac | tr '\n' ' '); fi
s0=$(date +%s)
post() { # <range> <month> <log>
  { M=$2 WALK_THREADS=2 THREADS=3 bash queue-exact.sh $1 news walk quotes dump >> $3 2>&1 && echo "done $1 $2 $(date -u +%T)"; } || echo "FAIL post $1 $2"
}
for c in $chunks; do
  R=${c%:*}; m=${c#*:}; L=$W/$R-${m:-all}.log
  mkdir $W/claim/$R-${m:-all} 2>/dev/null || continue
  { M=$m PAR=$([ $R = dec ] && echo 2 || echo ${PAR:-4}) THREADS=3 bash queue-exact.sh $R prep pass1 gate1 > $L 2>&1 && M=$m THREADS=6 bash queue-exact.sh $R judge1 >> $L 2>&1 &&
    M=$m THREADS=3 bash queue-exact.sh $R splice2 gate2 >> $L 2>&1 && echo 2 > $W/$R${m:+-$m}/last && M=$m THREADS=6 bash queue-exact.sh $R judge2 >> $L 2>&1; } || { echo "FAIL $R $m"; tail -8 $L; exit 1; }
  grep -E '^(gate .* pass 1:|LIST|splice)|DIFFER' $L || true
  echo "pass $R $m $(date -u +%T)"
  while [ $(jobs -rp | wc -l) -ge 1 ]; do wait -n; done
  post $R "$m" $L &
done
wait
echo "YEAR-DONE wall $(( $(date +%s) - s0 )) s"
