#!/usr/bin/env bash
# TK-967: the page «Памп — промежуточно» on :8090/pump/ (static /data/pages/ml/pump/: index.html + data.json; the :8090 server and the other pages are not touched).
# Uploads tk967_pump.py / tk967_pump.html to srv and (re)creates the timer tk967-pump (every 5 min; Nice 19, CPUWeight 10, one core, ≤ 4 GB) that rewrites data.json
# from the running TK-965 run (read-only; the table — the TK-965 interim script itself from /data/tk965/rpt).
#   bash tools/p42/tk967_install.sh                      # run rl6 (default)
#   RUN=rl6 SEEDS=965,966,967,968,969 PAGE=pump bash tools/p42/tk967_install.sh
#   PAGE=pump-test RUN_DIR=/data/tk965/archive/<dir> UNIT_RUN=tk965-rl1b TIMER=0 bash tools/p42/tk967_install.sh   # a one-off copy for a click-test
# Stop: ssh srv systemctl stop tk967-pump.timer (the page keeps the last data.json).
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../_ssh.sh"
cd "$(dirname "$0")"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
HOST=root@5.231.25.224
RUN=${RUN:-rl6}; RUN_DIR=${RUN_DIR:-/data/tk965/$RUN}; UNIT_RUN=${UNIT_RUN:-tk965-$RUN}
SEEDS=${SEEDS:-965,966,967,968,969}; W0=${W0:-2026-11-28T22:00}; PAGE=${PAGE:-pump}; TIMER=${TIMER:-1}
TITLE=${TITLE:-TK-965 $RUN}
CODE=/data/tk967/code; STATE=/data/tk967/state/$PAGE-$(basename "$RUN_DIR"); OUT=/data/pages/ml/$PAGE
tar -c tk967_pump.py tk967_pump.html | ssh "${KEY[@]}" "$HOST" "mkdir -p $CODE $OUT && tar -x -C $CODE && cp $CODE/tk967_pump.html $OUT/index.html.new && mv -f $OUT/index.html.new $OUT/index.html"
ARGS="$CODE/tk967_pump.py --run $RUN_DIR --stream /data/tk965/stream --seeds $SEEDS --w0 $W0 --log $RUN_DIR/stage1_rl.log,$RUN_DIR/stage1_pl.log --unit $UNIT_RUN --title '$TITLE' --state $STATE --out $OUT/data.json"
PROPS="-p Nice=19 -p CPUWeight=10 -p CPUQuota=100% -p MemoryMax=4G -p RuntimeMaxSec=240 -E PYTHONDONTWRITEBYTECODE=1"
if [ "$TIMER" = 1 ]; then
  ssh "${KEY[@]}" "$HOST" "systemctl stop tk967-pump.timer tk967-pump.service 2>/dev/null; systemctl reset-failed tk967-pump.timer tk967-pump.service 2>/dev/null; \
    systemd-run --quiet --unit tk967-pump --on-calendar='*:0/5' --timer-property=AccuracySec=10s $PROPS bash -c \"/data/tk965/venv/bin/python $ARGS\" && \
    systemctl start tk967-pump.service; systemctl list-timers --no-legend tk967-pump.timer"
else
  ssh "${KEY[@]}" "$HOST" "systemd-run --quiet --wait --pipe $PROPS bash -c \"/data/tk965/venv/bin/python $ARGS\""
fi
echo "page: http://5.231.25.224:8090/$PAGE/"
