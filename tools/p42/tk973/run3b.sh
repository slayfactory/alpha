#!/bin/bash
# TK-973 v3 delta (owner 10.12 «вход и выход лимитками»): after run3.sh, the limit-in / limit-out rows on the same events.
cd /data/tk973
PY=/data/tk592/venv/bin/python
C=/data/tk973/code/tools/p42/tk973
while ! grep -q V3-DONE ev3/log 2>/dev/null; do sleep 30; done
echo BTCUSDT ETHUSDT SOLUSDT BNBUSDT HYPEUSDT | tr " " "\n" | xargs -P 3 -I{} sh -c "$PY $C/tk973.py mm {} ev3/{}.npz ev3 >> ev3/log 2>&1 || echo FAIL mm {} >> ev3/log"
$PY $C/a6.py ev3 v3-mm.md >> ev3/log 2>&1 || echo FAIL a6 >> ev3/log
echo MM-DONE >> ev3/log
