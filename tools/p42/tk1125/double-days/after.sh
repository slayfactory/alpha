#!/bin/bash
# Glue: TK-1125 В-402, what follows the August - September engine pass: its books, walk and month rows, then both blocks.
set -euo pipefail
export LC_ALL=C
W=/tmp/tk1125-dd
until grep -q "ENGINE-DONE as" $W/engine.log; do
  ! grep -q "STOP" $W/engine.log && systemctl is-active -q tk1125-dd-engine || { sleep 5; grep -q "ENGINE-DONE as" $W/engine.log && break; echo "STOP: the engine did not finish"; exit 1; }
  sleep 10
done
while systemctl is-active -q tk1125-dd-ahead; do sleep 10; done
cp -an $W/as/books-ahead/. $W/as/books/ || true
echo "books merged $(date -u +%T)"
RANGES=as bash $W/reader.sh news walk quotes months
RANGES="as dec" bash $W/reader.sh months
echo MONTHS-DONE $(date -u +%T)
bash $W/reader.sh read
echo AFTER-DONE $(date -u +%T)
