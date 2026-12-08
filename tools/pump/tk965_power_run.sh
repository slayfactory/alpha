#!/bin/bash
# TK-965 POWER transfer runs (PS-1266), after prep.sh and after the FIGHT rl6 report names the carried seeds (PS-1265 §3):
#   CARRIED=966,968 bash run.sh
#   stage 1: carried rl + PLACEBO (from /data/tk965/rl6 final nets, pooled market models) and the fresh-start control rl arms
#            (no carried weights, POWER-only market models; separate out dir: same arm names);
#   void list (post hoc, as FIGHT); stage 2 rules; stage 3 RND 200 from the non-void carried RL seeds.
: "${CARRIED:?CARRIED=<comma list of carried seeds>}"
B=${BIN:-/data/tk965/alpha-rl6}
P=/data/tk965/power
O=$P/rl; OF=$P/rl_fresh
STREAM="--stream $P/stream --w0 2026-12-04T23:00 --w1 2026-12-08T01:00 --step-e8 1000 --levels 20000000"
MP="--mpreds $P/mfit/mpreds.bin --mpreds-placebo $P/mfit/mpreds_placebo.bin --mpreds-r60 $P/mfit/mpreds_r60.bin --mpreds-r60-placebo $P/mfit/mpreds_r60_placebo.bin"
MF="--mpreds $P/mfit_fresh/mpreds.bin --mpreds-r60 $P/mfit_fresh/mpreds_r60.bin"
NC=$(echo "$CARRIED" | tr , "\n" | wc -l)
mkdir -p $O $OF
log() { date -u +"$1 %F %T" >> "$O/stages.log"; }
log "stage1 start (carried $CARRIED: rl + placebo from /data/tk965/rl6; fresh control rl)"
$B pump rl2 $STREAM $MP --init-net /data/tk965/rl6 --seeds "$CARRIED" --arms rl --threads $NC --save-weights --log-every 2000 --out $O > $O/stage1_rl.log 2>&1 &
P1=$!
$B pump rl2 $STREAM $MP --init-net /data/tk965/rl6 --seeds "$CARRIED" --arms placebo --threads $NC --save-weights --log-every 2000 --out $O > $O/stage1_pl.log 2>&1 &
P2=$!
$B pump rl2 $STREAM $MF --seeds "$CARRIED" --arms rl --threads $NC --save-weights --log-every 2000 --out $OF > $OF/stage1_rl.log 2>&1 &
P3=$!
wait $P1; R1=$?; wait $P2; R2=$?; wait $P3; R3=$?
log "stage1 end rc rl=$R1 placebo=$R2 fresh=$R3; void list"
python3 /data/tk965/rl6/void.py $O "" "$CARRIED" > $O/void.txt 2> $O/void.err
GOOD=$(grep "^good=" $O/void.txt | cut -d= -f2)
log "void list: $(grep "^void=" $O/void.txt), $(grep "^good=" $O/void.txt); stage2 start"
$B pump rl2 $STREAM $MP --seeds "$CARRIED" --arms rules --threads 8 --log-every 20000 --out $O > $O/stage2.log 2>&1
log "stage2 end rc=$?; stage3 start"
if [ -n "$GOOD" ]; then
  $B pump rl2 $STREAM $MP --seeds "$GOOD" --arms rnd --rnd-seeds 200 --threads 8 --out $O > $O/stage3.log 2>&1
  log "stage3 end rc=$? (marginals from carried RL seeds $GOOD)"
else
  log "stage3 skipped: no non-void carried RL seed"
fi
log "all stages done"
