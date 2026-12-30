#!/bin/bash
# Glue: TK-1125 `kb/task/TK-1125/robot-room.md`, gate 2, srv: master's alpha-rows (sources in $W/master) over the lots' tables
# alone, this branch's over lots and sends, the rows with `resting` off compared byte for byte. Computes nothing.
set -euo pipefail
export LC_ALL=C
W=/tmp/tk1125-room; T=$W/tables; G=$W/gate
export RUSTUP_HOME=/opt/rbuild/rustup CARGO_HOME=/opt/rbuild/cargo PATH=/opt/rbuild/cargo/bin:$PATH
export CARGO_INCREMENTAL=0 HOME=/root
(cd $W/master && CARGO_TARGET_DIR=$W/tgt-master nice -n 10 cargo build --release -p alpha-rows -j 6)
mkdir -p $G
grep -E '^(v4|C):' $W/rows > $G/rows-off

on() { # <out name> <--one-deposit or nothing> <range from>...
  local name=$1 one=$2; shift 2
  local lots= both= f
  for f in "$@"; do
    lots="$lots $(ls $T/lots-${f}_*-4ms.tsv.zst)"
    both="$both $(ls $T/lots-${f}_*-4ms.tsv.zst $T/sends-${f}_*-4ms.tsv.zst)"
  done
  $W/tgt-master/release/alpha-rows --threads 6 --extra $one --rows $G/rows-off $lots > $G/$name-master.tsv 2> $G/$name-master.err
  $W/tgt/release/alpha-rows --threads 6 --extra $one --rows $G/rows-off $both > $G/$name-new.tsv 2> $G/$name-new.err
  if cmp -s $G/$name-master.tsv $G/$name-new.tsv; then
    echo "gate $name EQUAL $(wc -l < $G/$name-new.tsv) lines $(sha256sum < $G/$name-new.tsv | cut -c1-16)"
  else
    echo "gate $name DIFFER"; diff $G/$name-master.tsv $G/$name-new.tsv | head -10 | cut -c1-200
  fi
}

on seen "" 2026-02-01 2026-10-01
on days72 --one-deposit 2026-08-01 2026-12-19
on year --one-deposit 2026-02-01 2026-08-01 2026-10-01 2026-12-19
