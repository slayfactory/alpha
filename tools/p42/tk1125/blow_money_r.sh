#!/bin/sh
# Glue: TK-1125 H-505, PS-1511 part A: `blow-money` again with R joined, after the blind counts; checks that the blind files are the same.
# systemd-run --unit=tk1125-blow-money-r --collect -p MemoryMax=40G -p CPUQuota=300% sh /data/tk1125/blow-money/blow_money_r.sh
set -eu
P=/data/tk1125/blow-money; R=/data/tk1125/recheck
s=$(date +%s)
$P/alpha-wickentry blow-money --run $R/run/p0 $R/run/p500 $R/run/p250 $R/run/p750 --days /data/tk1125/blow-elsewhere/days.tsv --books $R/thin/books.tsv --walk $R/walk.tsv --thin $R/thin/thin.tsv --ages $R/ages.json --threads 3 --out $P/r
cmp $P/blows.tsv $P/r/blows.tsv && cmp $P/blind.tsv $P/r/blind.tsv && echo "blind files: same"
echo "wall $(( $(date +%s) - s )) s"
echo DONE
