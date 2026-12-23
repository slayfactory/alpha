#!/bin/sh
# Glue: TK-1125 H-505, the blind pass `blow-money` on the four grids of the re-check map, then the second path of 20 blows. Computes nothing.
# systemd-run --unit=tk1125-blow-money --wait --collect -p MemoryMax=40G -p CPUQuota=300% sh /data/tk1125/blow-money/blow_money.sh
set -eu
P=/data/tk1125/blow-money; R=/data/tk1125/recheck
free=$(df --output=avail -BG / | tail -1 | tr -dc 0-9); [ "$free" -ge 16 ] || { echo "only $free GB free"; exit 1; }
s=$(date +%s)
$P/alpha-wickentry blow-money --run $R/run/p0 $R/run/p500 $R/run/p250 $R/run/p750 --days /data/tk1125/blow-elsewhere/days.tsv --books $R/thin/books.tsv --threads 3 --out $P
echo "reader wall $(( $(date +%s) - s )) s"
python3 -I $P/blow_money_check.py $P/blows.tsv $P/raw > $P/check.tsv
tail -1 $P/check.tsv
echo "wall $(( $(date +%s) - s )) s"
echo DONE
