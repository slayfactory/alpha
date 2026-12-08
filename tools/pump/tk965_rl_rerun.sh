#!/bin/bash
# TK-965 RL v1 RERUN (unit tk965-rl1b; amendments 8-11a, same learner and arguments as run.sh; rl_965 of the first run is kept untouched):
#   stage 1: two parallel invocations - RL seeds 966-969 (4 threads) and PLACEBO seeds 965-969 (5 threads), per-round live outputs;
#   void list (post hoc, nothing is stopped): seeds whose calib.csv breaches |bias| > sd or |f_level| > sd for >= 3 rounds in a row in rl_* or pl_*;
#   stage 2: the rules (hold long short mom mr, greedy-median with the R_60m files);
#   stage 3: RND, 200 keyed seeds, marginals from the non-void RL seeds only.
# Every setting can be overridden from the environment (the dry run on the smoke slice uses the same script).
B=${BIN:-/data/tk965/alpha-rl5}
O=${O:-/data/tk965/rl1}
STREAM=${STREAM_ARGS:---stream /data/tk965/stream --w0 2026-11-28T22:00 --w1 2026-12-03T08:00 --step-e8 100 --levels 1370500}
PREDS=${PREDS_ARGS:---mpreds /data/tk965/mfit/mpreds.bin --mpreds-placebo /data/tk965/mfit/mpreds_placebo.bin --mpreds-r60 /data/tk965/mfit/mpreds_r60.bin --mpreds-r60-placebo /data/tk965/mfit/mpreds_r60_placebo.bin}
EXTRA=${EXTRA_ARGS:-}
RND=${RND_SEEDS:-200}
PRESET=${PRESET_VOID-965}
LOGEVERY=${LOG_EVERY:-2000}
HERE=$(cd "$(dirname "$0")" && pwd)
S="$STREAM $PREDS $EXTRA"
mkdir -p "$O"
[ -f "$O/stages.log" ] && mv "$O/stages.log" "$O/stages_previous_run.log"
log() { date -u +"$1 %F %T" >> "$O/stages.log"; }
# the arms of the aborted first run (all but rl_965) left a partial weights.bin that --save-weights would append to
for d in pl_965 pl_966 pl_967 pl_968 pl_969 rl_966 rl_967 rl_968 rl_969; do rm -f "$O/$d/weights.bin"; done
log "stage1 start (rl 966-969 x4 threads, placebo 965-969 x5 threads)"
$B pump rl2 $S --seeds 966,967,968,969 --arms rl --threads 4 --save-weights --log-every "$LOGEVERY" --out "$O" > "$O/stage1_rl.log" 2>&1 &
P1=$!
$B pump rl2 $S --seeds 965,966,967,968,969 --arms placebo --threads 5 --save-weights --log-every "$LOGEVERY" --out "$O" > "$O/stage1_pl.log" 2>&1 &
P2=$!
wait $P1; R1=$?
wait $P2; R2=$?
log "stage1 end rc rl=$R1 placebo=$R2; void list"
python3 "$HERE/void.py" "$O" "$PRESET" > "$O/void.txt" 2> "$O/void.err"
GOOD=$(grep '^good=' "$O/void.txt" | cut -d= -f2)
log "void list: $(grep '^void=' "$O/void.txt"), $(grep '^good=' "$O/void.txt"); stage2 start"
$B pump rl2 $S --seeds 965,966,967,968,969 --arms rules --threads 7 --log-every 20000 --out "$O" > "$O/stage2.log" 2>&1
log "stage2 end rc=$?; stage3 start"
if [ -n "$GOOD" ]; then
  $B pump rl2 $S --seeds "$GOOD" --arms rnd --rnd-seeds "$RND" --threads 8 --out "$O" > "$O/stage3.log" 2>&1
  log "stage3 end rc=$? (marginals from RL seeds $GOOD)"
else
  log "stage3 skipped: no non-void RL seed for the RND marginals"
fi
log "all stages done"
