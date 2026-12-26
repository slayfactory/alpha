#!/bin/bash
# Glue: TK-1125 week 19 - 25.12, the minute bars of 19 - 25.12 into /data/bars/m42 (`alpha breakout bars-add`, the 18.12 zips are its
# equality gate), 100 coins at a time on hard links so the disk holds one batch of new files; `monthc_bars_check.py` before each swap.
# systemd-run --unit=tk1125-week-m42 --collect -p MemoryMax=20G bash m42.sh
set -eu
W=/data/tk1125/week1225; X=/data/tk1125/ext1219; cd $W
n=0; rm -rf m42; mkdir -p m42; split -l 100 cov/names.txt m42/b-
for b in m42/b-*; do
  rm -rf m42/old m42/new m42/src; mkdir -p m42/old m42/new m42/src
  while read -r s; do
    [ -f /data/bars/m42/$s.m42 ] || { echo "no bars file: $s"; continue; }
    ln /data/bars/m42/$s.m42 m42/old/; ln /data/bars/m42/$s.m42 m42/new/; ln -s $W/kzips/$s m42/src/$s
  done < $b
  P42_T0=2026-12-18 $X/bin/alpha breakout bars-add --src m42/src --store m42/new --threads 6 >> m42-add.log 2>&1
  FUND_EXT= python3 -I $X/monthc_bars_check.py m42/old m42/new 2026-12-19 7 m42/changed.txt > m42/check.txt || { cat m42/check.txt; echo STOP; exit 1; }
  head -2 m42/check.txt; n=$((n + $(wc -l < m42/changed.txt)))
  flock /data/p42-engine.lock sh -c 'while read -r f; do mv -f "m42/new/$f" "/data/bars/m42/$f"; done < m42/changed.txt'
done
rm -rf m42/old m42/new m42/src
echo "files changed $n"; grep -h -E "coins|days added|lines" m42-add.log | tail -8; df -h / | tail -1
echo DONE
