#!/bin/bash
# TK-879: parse-validation of all cells on 2 symbols (seconds, no P&L read): the engine rejects an invalid key combination before any work.
set -u
mkdir -p /data/tk879/val; cd /data/tk879/val; rm -rf out
T=/data/p42-tk621
exec 9>>/data/p42-engine.lock; flock -w 600 9 || exit 1
P42_T0=2026-10-25 P42_SIDES=short timeout 300 /data/tk874/bin/alpha-tk870.afd18163 breakout tick --cache $T/n1/cache --trades $T/n1/aggtrades --variants /data/tk879/code/cells-variants.txt --out out --symbols BTCUSDT,ETHUSDT --threads 2 --cap-gb 5 --tick-store /data/p42-tk599/tick-store --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph /data/p42-review/fx300rk-jw33-0221/graph.json --keep-orders --ftab /data/tk879/batch/ftab_n1.csv > val.log 2>&1
echo rc=$?; grep -E "Error|Caused|требует|готово" val.log | head -5 | cut -c1-300
