#!/bin/bash
# Glue: TK-1125 `clean-2025.md`, H-633's sticks on the seen days (February - July, 1 October - 18 December 2026) in the clean
# reader: their walk at the clean stops (H-633's stored lots and books, read only), then each range's clean reading with them and
# the paired redraws of SET against set 2 and G. Computes nothing: the walk and the reader do.
# usage: set-seen.sh <bin> <out> <fj work> <oct work>    <fj work> / <oct work> = version 4's, as `clean --widths` reads them
set -euo pipefail
export LC_ALL=C
B=$1; O=$2; FJ=$3; OCT=$4; N=/data/tk1125/newdays; T=/data/p42-tk599/tick-store; SS=/tmp/tk1125-ss
NF=$N/2026-02-01_2026-07-31; NO=$N/2026-10-01_2026-12-18-warm
mkdir -p $O/widths
range() {
  if [ $1 = fj ]; then R=($NF 2026-02-01 2026-07-31); V=$FJ; else R=($NO 2026-10-01 2026-12-18); V=$OCT; fi
  W=$O/work/$1
}
for r in fj oct; do
  range $r; mkdir -p $W $O/$r; s=$(date +%s)
  ln -sfn $SS/$r/v/sn $W/sn; ln -sfn $SS/$r/v/store $W/store
  nice -n 15 $B/alpha-look assembly --range "${R[@]}" $W 0 0 0 --gaps --no-crossing-ok --set-cell 4:8704 --tape $T --out $W/gaps > $W/gaps.log 2>&1 || { tail -5 $W/gaps.log; exit 1; }
  (cd $W && nice -n 15 $B/alpha-wickentry book walk --beyond-after --fills in/p0/fills.tsv in/p500/fills.tsv in/p250/fills.tsv in/p750/fills.tsv \
    --store store --stored-only --stop-at 0,1,4,8,16,28,36,108,116,132,508,516 --tape $T --ticks $T \
    --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" --grid-mo 0:125,250:187,500:0,750:62 --threads 3 --out walk.tsv > walk.summary 2> walk.err) || { tail -5 $W/walk.err; exit 1; }
  echo "walk $r $(( $(date +%s) - s )) s"; s=$(date +%s)
  nice -n 15 $B/alpha-look assembly --clean --flights 4 --threads 3 --tape $T --out $O/$r --range "${R[@]}" $V 0 0 0 \
    --second-range "${R[@]}" $W 0 0 0 --set-cell 4:8704 > $O/$r.log 2>&1 || { tail -5 $O/$r.log; exit 1; }
  echo "clean $r $(( $(date +%s) - s )) s"
done
s=$(date +%s)
nice -n 15 $B/alpha-look assembly --forward --widths --flights 4 --threads 4 --tape $T --out $O/widths --set-cell 4:8704 \
  --range $NF 2026-02-01 2026-07-31 $FJ 0 0 0 --range $NO 2026-10-01 2026-12-18 $OCT 0 0 0 \
  --second-range $NF 2026-02-01 2026-07-31 $O/work/fj 0 0 0 --second-range $NO 2026-10-01 2026-12-18 $O/work/oct 0 0 0 > $O/widths.log 2>&1 || { tail -5 $O/widths.log; exit 1; }
echo "widths $(( $(date +%s) - s )) s"
echo DONE
