#!/bin/bash
# Glue: TK-1125 new-day chain, the bot's day beside the backtest (TK-1129), as soon as the walk and the bars are done: the new
# day's own tables (`rows_quick.sh`), `bot/replay/day.sh` for the live and the dry record of `last` side by side, each result
# onto the page (`page_link.sh`). A record that is not there is skipped. The states of each bot, all in the last line
# (`BOT live: ...;dry: ...`, which `day.sh` writes whole into day.log, however the step ends): compared (no STOPS) · STOPS
# (compared, the step is done) · NOT COMPARED, NO VERDICT, NOT ON THE PAGE (the step fails, the chain goes on). A failed
# step runs whole again with `day.sh`: the quick tables have their own directory, `W/rows` is never touched. A claimed hole is proven only with ARCHIVE (the coin's
# aggTrades CSV of the day): not fetched here. env: REPLAY (the program; the one built beside this tree), LIVE_REC, DRY_REC,
# OUTS. usage (srv, a unit with -p EnvironmentFile=/root/.chft.env): bot_day.sh <first new day> <last new day>
set -euo pipefail
. "$(dirname "$0")/env.sh"
REPLAY=${REPLAY:-$BIN/alpha-bot-replay}; OUTS=${OUTS:-/root/tk1129-day}
declare -A REC=([live]=${LIVE_REC:-/root/bot-page/run/live} [dry]=${DRY_REC:-/root/tk1129-dry})
names=(); for n in live dry; do [ -s "${REC[$n]}/events-$L.log" ] && names+=($n); done
[ ${#names[@]} -gt 0 ] || { echo "no bot record of $L"; exit 0; }
# from the start each time: a run before may have left half tables
rm -rf "${W:?}/rows-quick"
if ! bash "$GLUE/rows_quick.sh" $F $L; then
  said=(); for n in "${names[@]}"; do said+=("$n: NOT COMPARED, the quick tables failed"); done
  (IFS=';'; echo "BOT ${said[*]}"); exit 1
fi
load=$W/bot-load; mkdir -p $load $W/log
ln -sfn $W/store $load/store; ln -sfn $W/pass $load/pass; ln -sfn $W/rows-quick $load/rows
declare -A job
for n in "${names[@]}"; do
  BUILDS=${BUILDS:-$SRC/bot/replay/builds.tsv} REC=${REC[$n]} OUT=$OUTS/$n-$L LOAD=$load \
    bash $SRC/bot/replay/day.sh "$REPLAY" $L > $W/log/bot-$n.log 2>&1 & job[$n]=$!
done
# the last line holds both verdicts: `day.sh` copies it into day.log
bad=0; said=()
for n in "${names[@]}"; do
  out=$OUTS/$n-$L
  if wait ${job[$n]}; then
    v=$(grep -m1 '^STEP (a) STOPS' $out/live.txt) ||
      { u=$(grep '^unexplained: ' $out/live.txt | cut -d' ' -f2 | paste -sd+) && v="no STOPS, unexplained $u"; } ||
      { v="NO VERDICT in $out/live.txt"; bad=1; }
    bash "$GLUE/page_link.sh" $n $out $L $W || { v="$v, NOT ON THE PAGE"; bad=1; }
  else
    echo "STOP: $n not compared: $(tail -3 $W/log/bot-$n.log | tr '\n' ' ')"; v="NOT COMPARED"; bad=1
  fi
  said+=("$n: $v")
done
(IFS=';'; echo "BOT ${said[*]}")
exit $bad
