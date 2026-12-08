#!/bin/bash
# TK-965 RL v1 under amendment 12 (PS-1264: death = Binance isolated liquidation, $1,500 wallet per life), unit tk965-rl6.
#   stage 1: RL seeds 965-969 (5 threads) and PLACEBO seeds 965-969 (5 threads) in parallel, per-round live outputs;
#   void list (post hoc): seeds whose calib.csv breaches |bias| > sd or |f_level| > sd for >= 3 rounds in a row in rl_* or pl_*;
#   stage 2: the rules (hold long short mom mr, greedy-median with the R_60m files);
#   stage 3: RND, 200 keyed seeds, marginals from the non-void RL seeds only.
B=${BIN:-/data/tk965/alpha-rl6}
O=${O:-/data/tk965/rl6}
STREAM=${STREAM_ARGS:---stream /data/tk965/stream --w0 2026-11-28T22:00 --w1 2026-12-03T08:00 --step-e8 100 --levels 1370500}
PREDS=${PREDS_ARGS:---mpreds /data/tk965/mfit/mpreds.bin --mpreds-placebo /data/tk965/mfit/mpreds_placebo.bin --mpreds-r60 /data/tk965/mfit/mpreds_r60.bin --mpreds-r60-placebo /data/tk965/mfit/mpreds_r60_placebo.bin}
EXTRA=${EXTRA_ARGS:-}
RND=${RND_SEEDS:-200}
LOGEVERY=${LOG_EVERY:-2000}
HERE=$(cd "$(dirname "$0")" && pwd)
S="$STREAM $PREDS $EXTRA"
mkdir -p "$O"
log() { date -u +"$1 %F %T" >> "$O/stages.log"; }
log "stage1 start (rl 965-969 x5 threads, placebo 965-969 x5 threads)"
$B pump rl2 $S --seeds 965,966,967,968,969 --arms rl --threads 5 --save-weights --log-every "$LOGEVERY" --out "$O" > "$O/stage1_rl.log" 2>&1 &
P1=$!
$B pump rl2 $S --seeds 965,966,967,968,969 --arms placebo --threads 5 --save-weights --log-every "$LOGEVERY" --out "$O" > "$O/stage1_pl.log" 2>&1 &
P2=$!
wait $P1; R1=$?
wait $P2; R2=$?
log "stage1 end rc rl=$R1 placebo=$R2; void list"
python3 "$HERE/void.py" "$O" "" > "$O/void.txt" 2> "$O/void.err"
GOOD=$(grep "^good=" "$O/void.txt" | cut -d= -f2)
log "void list: $(grep "^void=" "$O/void.txt"), $(grep "^good=" "$O/void.txt"); stage2 start"
$B pump rl2 $S --seeds 965,966,967,968,969 --arms rules --threads 8 --log-every 20000 --out "$O" > "$O/stage2.log" 2>&1
log "stage2 end rc=$?; stage3 start"
if [ -n "$GOOD" ]; then
  $B pump rl2 $S --seeds "$GOOD" --arms rnd --rnd-seeds "$RND" --threads 8 --out "$O" > "$O/stage3.log" 2>&1
  log "stage3 end rc=$? (marginals from RL seeds $GOOD)"
else
  log "stage3 skipped: no non-void RL seed for the RND marginals"
fi
log "all stages done"
