#!/bin/bash
# TK-986: L2 book audit (cadence, chain, trade -> book delay, staleness at a sweep) on the cascade hours and three calm days; srv, one core.
# usage: run_book.sh   (reads /data/tk986/dl, writes /data/tk986/out/book-*.json)
set -u
DL=/data/tk986/dl; OUT=/data/tk986/out; PY=/data/tk931/venv/bin/python
run() { day=$1; hours=$2; sym=$3; shift 3; $PY /data/tk986/code/book_audit.py $DL $day $hours $sym $OUT/book-$day-$sym.json "$@" > /dev/null 2>> $OUT/book.err; echo done $day $sym; }
for s in BTCUSDT SOLUSDT ATOMUSDT; do
  run 2025-10-10 21 $s --from 1760130600000 --to 1760131500000 --stale 1500
  run 2025-11-05 14 $s
  run 2026-03-10 14 $s
  run 2026-09-15 14 $s
done
