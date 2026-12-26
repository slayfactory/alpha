#!/bin/bash
# Glue: TK-1125 week 19 - 25.12, the walks and the stored reader for the page's two books. «4 мс»: the stored walk rows stay as they are,
# only the lots entered from 19.12 are walked (cell 504 with the vendor's hours, the other cells over what the store then holds).
# «Мелкий шаг»: `../lev2/read.sh` as for the stored book (run.sh's header), base = the new wait run and walk.
# systemd-run --unit=tk1125-week-read --collect -p MemoryMax=24G -p CPUQuota=600% -p EnvironmentFile=/root/.chft.env bash read.sh
set -eu
W=/data/tk1125/week1225; L=/data/tk1125/line-wait; S=$W/bstore; CUT=1797638400000
cd $W
[ -d $S ] || cp -as /data/tk1125/book-store $S   # old hours missing there were linked from the finished run /dev/shm/tk1125-mark-open-lot/store
mkdir -p new n504
all=""; own=""; s=$(date +%s)
for p in 0 250 500 750; do
  awk -F'\t' -v cut=$CUT 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; print; next} $h["t_in_ms"]>=cut' line-wait/run/p$p/fills.tsv > new/p$p.tsv
  awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; print; next} $h["cell"]==504' new/p$p.tsv > n504/p$p.tsv
  all="$all new/p$p.tsv"; own="$own n504/p$p.tsv"
done
$L/alpha-wickentry book walk --fills $own --store $S --threads 3 --out walk-504.tsv > walk-504.summary 2> walk-504.err || { tail -20 walk-504.err; exit 1; }
$L/alpha-wickentry book walk --fills $all --store $S --stored-only --threads 3 --out walk-new.tsv > walk-new.summary 2> walk-new.err || { tail -20 walk-new.err; exit 1; }
[ "$(head -1 $L/walk.tsv)" = "$(head -1 walk-new.tsv)" ] || { echo "walk columns differ"; exit 1; }
{ cat $L/walk.tsv; tail -n +2 walk-new.tsv; } > line-wait/walk.tsv
echo "4 ms walk $(( $(date +%s) - s )) s; new rows $(( $(wc -l < walk-new.tsv) - 1 )), of cell 504 $(( $(wc -l < walk-504.tsv) - 1 ))"
cp /data/tk1125/lev2/lib.sh $W/
P=$W CELL=3404 NAMES=$W/names-step.tsv S=$S KEEP_S=1 L=$W/line-wait C=$W/list/ctx BIN=/data/tk1125/lev2/bin/alpha-wickentry-site WALK=--beyond-after OUT=out sh $W/lev2-read.sh
echo READ-DONE
