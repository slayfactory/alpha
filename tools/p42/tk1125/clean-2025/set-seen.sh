#!/bin/bash
# Glue: TK-1125 `clean-2025.md`, H-633's sticks on the seen days (February - July, 1 October - 18 December 2026) in the clean
# reader: S's stored lots at 4 and 6 ms and set 2's at 6 ms in one work, their walk at the clean stops, then each range's clean
# reading with rows SET and H, and the paired redraws against set 2 and G. Computes nothing: the walk and the reader do; the
# stored lots and books are read only.
# usage: set-seen.sh <bin> <out> <fj work> <oct work>    <fj work> / <oct work> = version 4's at 4 ms, as `clean` reads them
set -euo pipefail
export LC_ALL=C
B=$1; O=$2; FJ=$3; OCT=$4; N=/data/tk1125/newdays; T=/data/p42-tk599/tick-store; SS=/tmp/tk1125-ss; ES=/tmp/tk1125-es
NF=$N/2026-02-01_2026-07-31; NO=$N/2026-10-01_2026-12-18-warm
CELLS="--set-cells 4:8704 6:8506:8706"
GRIDS="0 500 250 750"
mkdir -p $O/widths
range() {
  if [ $1 = fj ]; then R=($NF 2026-02-01 2026-07-31); V=$FJ; else R=($NO 2026-10-01 2026-12-18); V=$OCT; fi
  W=$O/work/$1
}
for r in fj oct; do
  range $r; mkdir -p $O/$r; rm -rf $W; mkdir -p $W; s=$(date +%s)
  for p in $GRIDS; do
    mkdir -p $W/sn/p$p
    for x in $SS/$r/v/sn/p$p/*.tsv; do
      y=$ES/$r/v/sn/p$p/${x##*/}
      [ "$(head -1 $x)" = "$(head -1 $y)" ] || { echo "header differs: $x $y"; exit 1; }
      at=$(head -1 $x | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'); at=${at:-1}
      awk -F'\t' -v c=$at 'NR==1 || $c==8704 || $c==8706' $x > $W/sn/p$p/${x##*/}
      awk -F'\t' -v c=$at 'NR>1 && $c==8506' $y >> $W/sn/p$p/${x##*/}
    done
  done
  # one book store of both readings' hours, by hard links
  mkdir $W/store; cp -al $SS/$r/v/store/. $W/store/; cp -aln $ES/$r/v/store/. $W/store/ 2>/dev/null || true
  nice -n 15 $B/alpha-look assembly --range "${R[@]}" $W 0 0 0 --gaps --no-crossing-ok $CELLS --tape $T --out $W/gaps > $W/gaps.log 2>&1 || { tail -5 $W/gaps.log; exit 1; }
  pids=()
  for p in $GRIDS; do
    # the live cell's lots (1504) are no part of this reading: not walked
    for f in fills macd-shape; do awk -F'\t' 'NR==1 || $1!=1504' $W/in/p$p/$f.tsv > $W/in/p$p/$f.part; mv $W/in/p$p/$f.part $W/in/p$p/$f.tsv; done
    (cd $W && nice -n 15 $B/alpha-wickentry book walk --beyond-after --fills in/p$p/fills.tsv --store store --stored-only \
      --stop-at 0,1,4,6,8,12,16,28,36,108,112,116,132,508,516 --tape $T --ticks $T \
      --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" --grid-mo 0:125,250:187,500:0,750:62 --threads 2 --out walk-p$p.tsv > walk-p$p.summary 2> walk-p$p.err) &
    pids+=($!)
  done
  for x in "${pids[@]}"; do wait $x || { tail -5 $W/walk-p*.err; exit 1; }; done
  head -1 $W/walk-p0.tsv > $W/walk.tsv
  for p in $GRIDS; do
    [ "$(head -1 $W/walk-p$p.tsv)" = "$(head -1 $W/walk.tsv)" ] || { echo "walk headers differ: p$p"; exit 1; }
    tail -n +2 $W/walk-p$p.tsv >> $W/walk.tsv; rm $W/walk-p$p.tsv
  done
  echo "walk $r $(( $(date +%s) - s )) s"; s=$(date +%s)
  nice -n 15 $B/alpha-look assembly --clean --flights 4 --threads 3 --tape $T --out $O/$r --range "${R[@]}" $V 0 0 0 \
    --second-range "${R[@]}" $W 0 0 0 $CELLS > $O/$r.log 2>&1 || { tail -5 $O/$r.log; exit 1; }
  echo "clean $r $(( $(date +%s) - s )) s"
done
s=$(date +%s)
nice -n 15 $B/alpha-look assembly --forward --widths --flights 4 --threads 4 --tape $T --out $O/widths $CELLS \
  --range $NF 2026-02-01 2026-07-31 $FJ 0 0 0 --range $NO 2026-10-01 2026-12-18 $OCT 0 0 0 \
  --second-range $NF 2026-02-01 2026-07-31 $O/work/fj 0 0 0 --second-range $NO 2026-10-01 2026-12-18 $O/work/oct 0 0 0 > $O/widths.log 2>&1 || { tail -5 $O/widths.log; exit 1; }
echo "widths $(( $(date +%s) - s )) s"
echo DONE
