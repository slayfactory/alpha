#!/bin/bash
# TK-952 part 1 runner (srv unit): decode our extracted rows per day, build coin-day jobs, compare.
set -euo pipefail
R=/data/tk952; PY=/data/tk931/venv/bin/python; SRC=$R/src/tools/data/tk952
set -a; . /root/.chft.env; set +a
# BTC / ETH / ZEC: bookTicker rows only in the sampled book hours and the hour before each (memory); 06.12 also keeps 23 h for 07.12 00 h
K06='{"BTCUSDT":[1,2,7,8,13,14,15,19,20,23],"ETHUSDT":[1,2,7,8,13,14,15,19,20,23],"ZECUSDT":[1,2,7,8,13,14,15,19,20,23]}'
K07='{"BTCUSDT":[1,2,7,8,9,10,11,13,14,15],"ETHUSDT":[1,2,7,8,9,10,11,13,14,15],"ZECUSDT":[1,2,7,8,9,10,11,13,14,15]}'
[ -f $R/ours-npz/2026-12-06/_conn.json ] || $PY $SRC/ours.py $R/ours/2026-12-06 $R/ours-npz/2026-12-06 "$K06"
[ -f $R/ours-npz/2026-12-07/_conn.json ] || $PY $SRC/ours.py $R/ours/2026-12-07 $R/ours-npz/2026-12-07 "$K07"
$PY - <<'PY'
import json
coins = open("/data/tk952/src/tools/data/tk952/coins.txt").read().split()
heavy = {"BTCUSDT", "ETHUSDT", "ZECUSDT"}
H = {"2026-12-06": (list(range(24)), [2, 8, 14, 15, 20]), "2026-12-07": (list(range(16)), [2, 8, 10, 11, 14, 15])}
jobs = []
for d, (full, part) in H.items():
    for s in coins:
        h = part if s in heavy else full
        jobs.append({"sym": s, "day": d, "book_hours": h, "trade_hours": h})
jobs.sort(key=lambda j: j["sym"] not in heavy)
json.dump(jobs, open("/data/tk952/jobs1.json", "w"))
PY
$PY $SRC/overlap.py $R/jobs1.json $R/ours-npz $R/raw1 $R/out1.jsonl $R/ticks.json /data/collect/binance/data/series-minutes.jsonl ${PROCS:-6}
