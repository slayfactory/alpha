#!/bin/bash
# Glue: TK-1125 H-631 (`kb/task/TK-1125/after-fill.md`): builds the reader from /tmp/tk1125-af/src into tmpfs and reads version 4's
# stored lots (H-621's, /tmp/tk1125-po, read only). Computes nothing.
# systemd-run --unit=tk1125-af-run --collect -p MemoryMax=20G bash /tmp/tk1125-af/src/tools/p42/tk1125/after-fill/srv.sh [build] [read] [flight]
set -euo pipefail
export LC_ALL=C
W=/tmp/tk1125-af; H=/tmp/tk1125-po; B=/opt/rbuild; export RUSTUP_HOME=$B/rustup CARGO_HOME=$B/cargo PATH=$B/cargo/bin:$PATH
NF=/data/tk1125/newdays/2026-02-01_2026-07-31; NO=/data/tk1125/newdays/2026-10-01_2026-12-18-warm
F=4; for s in "$@"; do [[ $s =~ ^[0-9]+$ ]] && F=$s; done
for STAGE in "$@"; do
  s=$(date +%s)
  if [ $STAGE = build ]; then
    cd $W/src
    CARGO_INCREMENTAL=0 cargo build --release --bin alpha-look --target-dir $W/tgt -j 3 > $W/build.log 2>&1 || { grep -m20 -A12 '^error' $W/build.log; exit 1; }
    mkdir -p $W/bin && cp $W/tgt/release/alpha-look $W/bin/
  elif [ $STAGE = read ]; then
    mkdir -p $W/out$F
    suffix=$F; [ $F = 8 ] && suffix=8c
    $W/bin/alpha-look assembly --after-fill --flights $F \
      --range $NF 2026-02-01 2026-07-31 $H/fj/new$suffix 0 0 0 \
      --range $NO 2026-10-01 2026-12-18 $H/oct/new$suffix 0 0 0 \
      --tape /data/p42-tk599/tick-store --threads 3 --out $W/out$F > $W/out$F/run.log 2>&1 || { tail -5 $W/out$F/run.log; exit 1; }
  else
    continue
  fi
  echo "wall $STAGE $(( $(date +%s) - s )) s"
done
echo DONE
