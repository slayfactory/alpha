#!/bin/bash
# Glue: TK-1125 print by print, the readers of mode `p` beside the engine passes: each range in the order given, as soon as
# `engine.sh` has written its ENGINE-DONE line. usage: readers.sh <fj|oct|as|dec>...   (cwd: this directory)
set -euo pipefail
for R in "$@"; do
  until grep -q "ENGINE-DONE p $R\$" ../p-engine.log; do
    systemctl is-active -q tk1125-pbp-engine || systemctl is-active -q tk1125-pbp-p || grep -q "ENGINE-DONE p $R\$" ../p-engine.log || { echo "STOP: no engine for $R"; exit 1; }
    sleep 10
  done
  MODE=p bash reader.sh $R
done
echo READERS-DONE
