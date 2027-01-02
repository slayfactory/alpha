#!/bin/bash
# Glue: TK-1129 `chat-checks.md` items 4 - 5, srv: `alpha-rows --runs` over the stored lot tables of the door 4 / 11 ms with the
# engine's exits, version 4 and C, one deposit a span (February - July; October - 18 December). Computes nothing itself.
# usage: chat-runs.sh <alpha-rows built from this branch> <out dir>
set -euo pipefail
R=$1; O=$2; W=/root/tk1129-xq2/money/engine-4,11,294
mkdir -p $O
echo 'V v4: v4 road=4' > $O/v4.rows
echo 'V c: d4 life=40 caps=300 room=500 road=4' > $O/c.rows
for span in "feb-jul 02 03 04 05 06 07" "oct-18dec 10 11 12a"; do
  set -- $span; s=$1; shift
  for a in v4 c; do
    files=""; for p in "$@"; do files="$files $(ls $W/p$p/door-lim-$a/lots-*.tsv.zst)"; done
    $R --threads 2 --one-deposit --runs --rows $O/$a.rows $files > $O/$a-$s.tsv 2> $O/$a-$s.err &
  done
  wait
done
