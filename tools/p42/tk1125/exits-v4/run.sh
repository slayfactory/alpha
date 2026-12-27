#!/usr/bin/env bash
# Glue: TK-1125 H-620 (`kb/task/TK-1125/exits-v4.md`), one command from the PC: builds `alpha-look` of this checkout on srv, runs
# `assembly --exits` in a unit of its own, waits and brings the tables back. Computes nothing itself.
# usage: bash tools/p42/tk1125/exits-v4/run.sh <ranges file on srv> <name of the lots>
#   the ranges file: one line, twice `--range <look dir> <from> <to> <pass dir> <live usd> <live lots> <live fall>`
set -euo pipefail
RANGES="${1:?ranges file on srv}"; NAME="${2:?name of the lots}"
cd "$(dirname "$0")/../../../.."
. tools/_ssh.sh
H=root@5.231.25.224; D=/data/tk1125/exits-v4; OUT=$D/$NAME; UNIT=tk1125-exitsv4
ssh "${SSH_ID[@]}" "$H" "mkdir -p $OUT && test -s $RANGES"
BIN_NAME=alpha-look bash tools/p42/build-srv.sh $D/alpha-look build
ssh "${SSH_ID[@]}" -o ServerAliveInterval=30 "$H" "set -e; rm -f $OUT/run.log $OUT/run.err
systemd-run --unit=$UNIT --collect -p MemoryMax=16G -p CPUQuota=300% -p StandardOutput=file:$OUT/run.log -p StandardError=file:$OUT/run.err \
  $D/alpha-look assembly \$(cat $RANGES) --exits --threads 3 --out $OUT
while systemctl is-active -q $UNIT; do sleep 30; done
tail -n 20 $OUT/run.log; tail -n 5 $OUT/run.err; test -s $OUT/levers.tsv"
mkdir -p kb/task/TK-1125/exits-v4/$NAME
for f in exits.tsv exit-picks.txt falls.tsv levers.tsv lever-picks.txt; do
  scp -q "${SSH_ID[@]}" "$H:$OUT/$f" kb/task/TK-1125/exits-v4/$NAME/
done
ls -l kb/task/TK-1125/exits-v4/$NAME
