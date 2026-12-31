#!/bin/bash
# Glue: TK-1125 print by print, srv: the reader that made the February - July and October tables, rebuilt with one change for
# mode `p`: its written $ of the present rule is printed against, not stopped at (`double.rs`, `gate`). Copies of fast-rows'
# source and warm target are bound over the paths the library was built at (as `fast-rows/look.sh`), so only the reader
# compiles. usage: build.sh   (starts its own unit tk1125-pbp-build and returns)
set -euo pipefail
export LC_ALL=C
OUT=/dev/shm/tk1125-pbp-build
if [ "${1:-}" != inside ]; then
  [ ! -e $OUT ] || { echo "STOP: $OUT exists"; exit 1; }
  mkdir -p $OUT
  cp -a /dev/shm/tk1125-rows/src $OUT/src; cp -a /dev/shm/tk1125-rows/tgt/. $OUT/tgt/
  F=$OUT/src/looks/src/assembly/rows/sticks/double.rs
  awk '/^    ensure!\($/ {held=$0; getline; if ($0 ~ /\(made - asked\)\.abs\(\) < 1\.0,/) { print "    if (made - asked).abs() >= 1.0 {"; print "        println!(\"gate\\t{}\\tnot the written sum, gone on\", g.name);"; print "    }"; while ($0 !~ /^    \);$/) getline; done++; next } print held } {print} END{exit done!=1}' $F > $F.new
  mv $F.new $F
  diff /dev/shm/tk1125-rows/src/looks/src/assembly/rows/sticks/double.rs $F > $OUT/gate.diff || true
  cat $OUT/gate.diff
  exec systemd-run --unit=tk1125-pbp-build --collect -p MemoryMax=16G -p BindPaths=$OUT/src:/tmp/tk1125-dset/src5 -p BindPaths=$OUT/tgt:/dev/shm/tk1125-dset/tgt bash "$(readlink -f "$0")" inside
fi
. /dev/shm/tk1125-rows/env.sh
cd /tmp/tk1125-dset/src5
[ -f looks/lots/Cargo.toml ] && [ -f /dev/shm/tk1125-dset/tgt/.tk1125-rows ] || { echo "STOP: not bound"; exit 1; }
cargo build --release --bin alpha-look --target-dir /dev/shm/tk1125-dset/tgt -j 6 > $OUT/build.log 2>&1 || { tail -20 $OUT/build.log; echo "BUILD-RC 1" >> $OUT/build.log; exit 1; }
mkdir -p /data/tk1125/print-by-print/bin
cp /dev/shm/tk1125-dset/tgt/release/alpha-look /data/tk1125/print-by-print/bin/alpha-look.gate
echo "BUILD-RC 0" >> $OUT/build.log
