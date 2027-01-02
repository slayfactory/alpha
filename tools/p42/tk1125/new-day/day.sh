#!/bin/bash
# Glue: TK-1125 new-day chain, the one command: the new days `first` .. `last` from the archive to the STAGED site: data, the engine on
# December as one block 1 - `last` with the gate on the run before, walk, minute bars, the reading beside the site's count, export,
# stage. Nothing is published (publish.sh, after the verifier). A step done stays done (`W/done/`): the command run again goes on
# from the step that stopped. One line a step in `W/day.log`. usage (srv): day.sh <first new day> <last new day>
# systemd-run --unit=tk1125-day --collect -p MemoryMax=40G -p EnvironmentFile=/root/.chft.env bash day.sh 2026-12-29 2026-12-29
set -euo pipefail
. "$(dirname "$0")/env.sh"
mkdir -p $W/done $W/log
say() { echo "$(date -u '+%F %T') $*" | tee -a $W/day.log; }
step() { # <name> <script> [args]
  local name=$1 script=$2 t v rc=0; shift 2
  [ -e $W/done/$name ] && { say "$name: done before"; return 0; }
  say "$name: start"; t=$(date +%s)
  if bash $GLUE/$script $F $L "$@" > $W/log/$name.log 2>&1; then
    touch $W/done/$name; say "$name: ok, $(( $(date +%s) - t )) s | $(grep -vE '^\s*$' $W/log/$name.log | tail -1 | cut -c1-300)"
  else
    say "STOP: $name failed after $(( $(date +%s) - t )) s: $(tail -3 $W/log/$name.log | tr '\n' ' ' | cut -c1-300)"; rc=1
  fi
  # a step's verdict line (the bot's) on a line of its own, whole: no cut, whatever stood before it
  v=$(grep '^BOT ' $W/log/$name.log | tail -1) || true
  [ -z "$v" ] || say "$v"
  return $rc
}
beside() { # walk and bars side by side: <name> <script> <its argument> <name> <script>
  local a b bad=0
  step $1 $2 $1 & a=$!; step $3 $4 & b=$!
  wait $a || bad=1
  # the site does not wait on the bot's comparison (TK-1129): its STOP line stands in day.log, the chain goes on
  wait $b || { [ $3 = botday ] && say "botday: NOT COMPARED (above); read, export and stage go on" || bad=1; }
  return $bad
}
say "days $F .. $L, run before $PREV, run $W"
step data data.sh
step list run.sh list
[ "${UPTO:-}" != list ] || exit 0
step engine run.sh engine
step gate run.sh gate
step merge run.sh merge
# the minute bars need the merged lots alone: beside the walk
beside walk run.sh bars bars.sh
# beside the count: a day the bot has a record of is compared with it first (TK-1129), and the versions' table then comes after
# the stage (the memory does not hold all three); any other day the versions' table, which needs the walk and the bars alone
if [ -s ${LIVE_REC:-/root/bot-page/run/live}/events-$L.log ] || [ -s ${DRY_REC:-/root/tk1129-dry}/events-$L.log ]; then
  beside count count.sh botday bot_day.sh
else
  beside count count.sh versions versions.sh
fi
step read read.sh
step export export.sh
# the bot's left-out coins, counted on the last new day (TK-1129)
step quiet quiet.sh
step stage stage.sh
say "STAGED: http://5.231.25.224:8090/stage-$L/ ; nothing published"
step versions versions.sh
