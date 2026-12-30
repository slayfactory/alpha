#!/bin/bash
# Glue: TK-1125 H-643 (`kb/task/TK-1125/stick-wait.md`), srv. Computes nothing: the walk and the reader do. The lots are
# H-639's stored ones (`box:offload-srv-2026-12-28/tk1125-double-set-lots.tar.zst` unpacked into $W/lots), the books its warm
# store. usage: run.sh build | walk <fj|oct> | read <fj|oct> <out name>
set -euo pipefail
export LC_ALL=C
W=/tmp/tk1125-wait; L=$W/lots; TICKS=/data/p42-tk599/tick-store
NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a
STORES=${STORES:-/tmp/tk1125-dset}
STAGE=$1; R=${2:-}
range() {
  case $R in
    fj) N=/data/tk1125/newdays/2026-02-01_2026-07-31; FROM=2026-02-01; TO=2026-07-31 ;;
    oct) N=/data/tk1125/newdays/2026-10-01_2026-12-18-warm; FROM=2026-10-01; TO=2026-12-18 ;;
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
  wc -l $fills
  # a sale after a wait X of a flight f is at X + 2f: X = 10, 20, 50, 100 ms, f = 3, 4, 6, 8 ms
  $NEW book walk --beyond-after --fills $fills --store $V/store --stored-only \
    --stop-at 3,4,6,8,16,18,22,26,28,32,36,56,58,62,66,106,108,112,116 --ticks $TICKS \
    --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" --grid-mo 0:125,250:187,500:0,750:62 \
    --threads 8 --out $V/walk-wait.tsv > $W/walk-$R.summary 2> $W/walk-$R.err || { tail -5 $W/walk-$R.err; exit 1; }
  wc -l $V/walk-wait.tsv
else
  range; O=$W/out-$R${3:+-$3}; mkdir -p $O
  A="--range $N $FROM $TO $V 0 0 0"; B="--second-range $N $FROM $TO $V 0 0 0"
  $W/tgt/release/alpha-look assembly $A $B --sticks double-wait --stick-cells 3:7103:8703 4:8504:8704 6:8506:8706 8:8508:8708 \
    --stick-waits 0,10,20,50,100 --tape $TICKS --threads 8 --out $O > $O/run.log 2>&1 || { tail -20 $O/run.log; exit 1; }
fi
echo "wall $STAGE $R $(( $(date +%s) - s )) s"
echo DONE
