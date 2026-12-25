#!/bin/sh
# Glue: TK-1125 H-572 (`kb/task/TK-1125/mark-open-lot.md`), the open lot and the mark over the stored lots of the live cell 3404, as
# `exit_clock.sh`. `make` = `alpha-look mark-open` writes the ways out and the blind counts (no money); `price` = `book walk --beyond-after`
# then `book flight --lots` per way, the fine step and every contract (500 $ deposit, as `one-clock/read.sh`); `read` = `mark-open --stage
# read` and `hand`. No engine run. Computes nothing.
# systemd-run --unit=tk1125-mark-open --collect -p MemoryMax=16G -p CPUQuota=600% -p EnvironmentFile=/root/.chft.env \
#   sh /data/tk1125/mark-open-lot/mark_open_lot.sh make   (then price, then read)
set -eu
X=/data/tk1125/mark-open-lot; R=/dev/shm/tk1125-mark-open-lot; LOOK=${LOOK:-$X/alpha-look}
B=/data/tk1125/lev2/bin/alpha-wickentry-site; T=/data/tk1125/thin-window; L=/data/tk1125/line-wait; C=/data/tk1125/blow-elsewhere/ctx
S=$R/store
NAMES="live L1 L2 L3 L4 E1 E2 cL1 cL2 cL3 cL4 cE1 cE2"

# `book flight --lots` over one way's four run directories and walk: $1 = way, $2 = set (fine | every)
flight() {
  D=$R/ways/$1/$2; mkdir -p $D
  V=$R/x/v/$1
  runs="$V/p0 $V/p500 $V/p250 $V/p750"
  step=""
  [ $2 = fine ] && step="--lots-step-under 0.0001 --lots-ticks $C/2026-10/ticks.tsv $C/2026-11/ticks.tsv $C/2026-12/ticks.tsv"
  $B book flight --run $runs --walk $V/walk.tsv --base-run $L/run/p0 $L/run/p500 $L/run/p250 $L/run/p750 --base-walk $L/walk.tsv --names $R/names.tsv \
    --store $S --threads 2 --out $D/flight --lots-cell 3404 --lots $D --beyond-after --lots-own $step --buying-power 500 > $D/flight.log 2> $D/flight.err || { tail -5 $D/flight.err; exit 1; }
}

case "${1:?make | price | one | read}" in
make)
  mkdir -p $R/runs
  [ -d $R/runs/x1 ] || tar xzf /data/tk1125/one-clock/runs.tgz -C $R/runs
  U=$R/runs/x1
  s=$(date +%s)
  $LOOK mark-open --stage make --runs $U/p0 $U/p500 $U/p250 $U/p750 --out $R/x --threads 6
  echo "make $(( $(date +%s) - s )) s" ;;
price)
  awk -F'\t' 'BEGIN{OFS="\t"} {print} $1==1504{$1=3404; print}' $T/names.tsv > $R/names.tsv
  rm -rf $S; cp -as /data/tk1125/book-store $S
  printf 'AKEUSDT\t1793897997398\n' > $R/arrival.tsv
  $B book store --list $R/arrival.tsv --store $S --threads 2 --streams 1
  s=$(date +%s)
  $B book walk --beyond-after --fills $R/x/comb/p0/fills.tsv $R/x/comb/p500/fills.tsv $R/x/comb/p250/fills.tsv $R/x/comb/p750/fills.tsv \
    --store $S --threads 6 --out $R/walk.tsv > $R/walk.summary 2> $R/walk.err || { tail -20 $R/walk.err; exit 1; }
  echo "walk $(( $(date +%s) - s )) s"
  # one walk.tsv a way out, its rows under the live cell's id (column 2 = cell)
  awk -F'\t' -v OFS='\t' -v d=$R/x/v -v list=$R/x/variants.tsv 'BEGIN{ while ((getline l < list) > 0) { split(l, f, "\t"); name[f[1]]=f[2] } }
    NR==1 { head=$0; next }
    { o=d "/" name[$2] "/walk.tsv"; if (!(o in seen)) { print head > o; seen[o]=1 }; $2=3404; print > o }' $R/walk.tsv
  s=$(date +%s)
  for n in $NAMES; do echo "$n fine"; echo "$n every"; done | xargs -P 4 -n 2 sh -c 'sh '"$0"' one "$0" "$1"'
  echo "flights $(( $(date +%s) - s )) s" ;;
one)
  flight $2 $3 ;;
read)
  rm -rf $R/tables; mkdir -p $R/tables
  $LOOK mark-open --stage read --ways $R/ways --out $R/tables
  $LOOK mark-open --stage hand --ways $R/ways --out $R/x --tables $R/tables
  $LOOK mark-open --stage third --ways $R/ways --out $R/tables
  du -sh $R; df -h / | tail -1 ;;
esac
