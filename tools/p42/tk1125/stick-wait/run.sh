#!/bin/bash
# Glue: TK-1125 H-643 (`kb/task/TK-1125/stick-wait.md`), srv. Computes nothing: the walk and the reader do. The lots are
# H-639's stored ones (`box:offload-srv-2026-12-28/tk1125-double-set-lots.tar.zst` unpacked into $W/lots), the books its warm
# store. usage: run.sh build | walk <fj|oct> | dump <fj|oct> <clocks>...
set -euo pipefail
export LC_ALL=C
W=/tmp/tk1125-wait; L=$W/lots; TICKS=/data/p42-tk599/tick-store
NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a
STORES=${STORES:-/tmp/tk1125-dset}
STAGE=$1; R=${2:-}
range() {
  case $R in
    fj) N=/data/tk1125/newdays/2026-02-01_2026-07-31; FROM=2026-02-01; TO=2026-07-31; T=2026-02-01_2026-07-31 ;;
    oct) N=/data/tk1125/newdays/2026-10-01_2026-12-18-warm; FROM=2026-10-01; TO=2026-12-18; T=2026-10-01_2026-12-18 ;;
  esac
  V=$L/$R/v; ln -sfn $STORES/$R/books-read $V/store
}
s=$(date +%s)
if [ $STAGE = build ]; then
  B=/opt/rbuild; export RUSTUP_HOME=$B/rustup CARGO_HOME=$B/cargo PATH=$B/cargo/bin:$PATH
  cd $W/src/looks
  CARGO_INCREMENTAL=0 CARGO_PROFILE_RELEASE_DEBUG=0 cargo build --release --bin alpha-look --target-dir $W/tgt -j 4 > $W/build.log 2>&1 \
    && echo BUILD-OK || { grep -m20 -A14 "^error" $W/build.log; echo BUILD-FAIL; exit 1; }
elif [ $STAGE = walk ]; then
  range; fills=
  for p in 0 500 250 750; do
    mkdir -p $W/walkin/$R/p$p
    # the stopped lots of the sticks' cells alone: the other lots' sales are in the pass's walk.tsv
    awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; print; next} $h["cell"]~/^870[3468]$/ && $h["how"]==4' \
      $V/in/p$p/fills.tsv > $W/walkin/$R/p$p/fills.tsv
    cp $V/in/p$p/macd-shape.tsv $W/walkin/$R/p$p/
    fills="$fills $W/walkin/$R/p$p/fills.tsv"
  done
  python3 $W/pick.py /dev/shm/tk1125-rows/tables $W/walkin/$R $T
  # a sale after a wait X of a flight f is at X + 2f: X = 10, 20, 50, 100 ms, f = 3, 4, 6, 8 ms
  $NEW book walk --beyond-after --fills $fills --store $V/store --stored-only \
    --stop-at 3,4,6,8,16,18,22,26,28,32,36,56,58,62,66,106,108,112,116 --ticks $TICKS \
    --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" --grid-mo 0:125,250:187,500:0,750:62 \
    --threads 4 --out $V/walk-wait.tsv > $W/walk-$R.summary 2> $W/walk-$R.err || { tail -5 $W/walk-$R.err; exit 1; }
  wc -l $V/walk-wait.tsv
else
  # the lots' tables of `alpha-rows`, the pass's own and one set a wait (`wait-<ms>/`)
  range; O=$W/tables; mkdir -p $O; shift 2
  $W/tgt/release/alpha-look assembly --range $N $FROM $TO $V 0 0 0 --second-range $N $FROM $TO $V 0 0 0 --sticks double-dump \
    --stick-cells "$@" --stick-waits 0,10,20,50,100 --quotes $L/q/quotes-v4-$R.tsv --tape $TICKS --threads 4 --out $O \
    > $W/dump-$R-${1%%:*}.log 2>&1 || { tail -20 $W/dump-$R-${1%%:*}.log; exit 1; }
  grep -E "^(gate|wait-walk)" $W/dump-$R-${1%%:*}.log
fi
echo "wall $STAGE $R $(( $(date +%s) - s )) s"
echo DONE
