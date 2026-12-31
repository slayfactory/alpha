#!/bin/bash
# Glue: TK-1125 `kb/task/TK-1125/room-left.md`, srv: the rows without `beside=` from the program before this branch's key
# (sources of 1d43c3e5a in $W/base) and from this one, compared byte for byte. Computes nothing.
set -euo pipefail
export LC_ALL=C
W=/tmp/tk1125-rl; T=$W/tables; G=$W/gate
export RUSTUP_HOME=/opt/rbuild/rustup CARGO_HOME=/opt/rbuild/cargo PATH=/opt/rbuild/cargo/bin:$PATH
export CARGO_INCREMENTAL=0 HOME=/root
(cd $W/base && CARGO_TARGET_DIR=$W/tgt-base nice -n 10 cargo build --release -p alpha-rows -j 4 2>&1 | tail -2)
mkdir -p $G
grep -vh 'beside=' $W/rows $W/rows-stress > $G/rows-off
echo 'v4 rest: v4 road=4 resting=on' >> $G/rows-off
on() { # <out name> <--one-deposit or nothing> <range from>...
  local name=$1 one=$2; shift 2
  local files= f
  for f in "$@"; do files="$files $(ls $T/lots-${f}_*.tsv.zst $T/sends-${f}_*-4ms.tsv.zst)"; done
  nice -n 10 $W/tgt-base/release/alpha-rows --threads 4 --extra $one --rows $G/rows-off $files > $G/$name-base.tsv 2> $G/$name-base.err
  nice -n 10 $W/tgt/release/alpha-rows --threads 4 --extra $one --rows $G/rows-off $files > $G/$name-new.tsv 2> $G/$name-new.err
  if cmp -s $G/$name-base.tsv $G/$name-new.tsv; then
    echo "gate $name EQUAL $(wc -l < $G/$name-new.tsv) lines $(sha256sum < $G/$name-new.tsv | cut -c1-16)"
  else
    echo "gate $name DIFFER"; diff $G/$name-base.tsv $G/$name-new.tsv | head -10 | cut -c1-200
  fi
}
on seen "" 2026-02-01 2026-10-01
on days72 --one-deposit 2026-08-01 2026-12-19
on year --one-deposit 2026-02-01 2026-08-01 2026-10-01 2026-12-19
echo GATE-DONE
