#!/bin/bash
# Glue: TK-1125 H-497, the lot-by-lot walk table of the delay curve made again (the first lay in /dev/shm and was removed): the walk of
# money.sh on the same fills with only the coin-hours the book store lacks fetched (16 streams, the walk's default), the table packed beside
# run/, the list of the fetched hours, and `book delay --walk` on it, its books compared with the stored ones. Computes nothing.
# BIN=... systemd-run --unit=tk1125-delay-walk --collect -p MemoryMax=24G -p CPUQuota=600% -p EnvironmentFile=/root/.chft.env bash /data/tk1125/delay/walk_again.sh
set -eu
P=/data/tk1125/delay; S=/dev/shm/tk1125-delay-store; W=/dev/shm/tk1125-delay-walk.tsv; BIN=${BIN:?the md5-named binary}
CELLS=1504,1801,1802,1803,1805,1806,1808,1812,1820,1840,1902,1908,1920,2002,2008,2020
cd $P
rm -rf $S; cp -as /data/tk1125/book-store $S
fills=
for p in 0 500 250 750; do fills="$fills run/p$p/fills.tsv"; done
s=$(date +%s)
$BIN book walk --fills $fills --cells $CELLS --store $S --threads 6 --streams 16 --out $W > walk-again.summary 2> walk-again.err || { tail -20 walk-again.err; exit 1; }
echo "walk wall $(( $(date +%s) - s )) s rows $(( $(wc -l < $W) - 1 ))"
(cd $S && find . -type f | sed 's|^\./||' | sort) > fetched-hours.txt
echo "fetched coin-hours $(wc -l < fetched-hours.txt)"
gzip -9 -c $W > walk.tsv.gz
echo "stored $(stat -c %s walk.tsv.gz) bytes walk.tsv.gz md5 $(md5sum < walk.tsv.gz | cut -c1-32) table md5 $(md5sum < $W | cut -c1-32)"
grep '^cell [0-9]*: lots' walk.summary > /dev/shm/tk1125-delay-a; grep '^cell [0-9]*: lots' walk-again.summary > /dev/shm/tk1125-delay-b
echo "walk lines by cell $(cmp -s /dev/shm/tk1125-delay-a /dev/shm/tk1125-delay-b && echo equal || echo DIFFER)"
diff /dev/shm/tk1125-delay-a /dev/shm/tk1125-delay-b || true
$BIN book delay --run run/p0 run/p500 run/p250 run/p750 --days /data/tk1125/blow-elsewhere/days.tsv --walk $W --out /dev/shm/tk1125-delay-again --threads 6
for f in tables/*.tsv; do n=$(basename $f); echo "$n $(cmp -s $f /dev/shm/tk1125-delay-again/$n && echo equal || echo DIFFER)"; done
# the $ of every cell's book, stored against made again
awk -F'\t' 'FNR==1{next} NR==FNR{a[$1" "$2]=$4; next} {d=$4-a[$1" "$2]; if (d<0) d=-d; n++; if (d>=0.005) {m++; print "cell differs", $1, $2, a[$1" "$2], $4}} END{print "books compared", n, "differ by a cent or more", m+0}' tables/delay-books.tsv /dev/shm/tk1125-delay-again/delay-books.tsv
rm -rf $S $W /dev/shm/tk1125-delay-again /dev/shm/tk1125-delay-a /dev/shm/tk1125-delay-b
du -sh $P; df -BM / | tail -1
echo DONE
