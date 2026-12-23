#!/bin/sh
# Glue: TK-1125 PS-1495, the $ tables of the wx cells by the existing reader (`book flight`), written to files; nothing of them is printed while gate 2 is open.
set -eu
P=/data/tk1125/next-extreme; cd $P
printf 'cell\tname\tlabel\tbase\n' > names.tsv
for s in q-be5-w1000-bb2:401 q-be4-w1000-bb2:421; do n=${s%%:*}; c=${s#*:}
  printf '%s\t%s\twx1\t%s\n%s\t%s\twx2\t%s\n%s\t%s\twx12\t%s\n' $c $n $c $((1000+c)) $n $c $((2000+c)) $n $c >> names.tsv
done
{ cat walk5.tsv; tail -n +2 walk4.tsv; } > walk-all.tsv
./alpha-wickentry book flight --run run/p0 run/p500 run/p250 run/p750 --names names.tsv --walk walk-all.tsv --store /data/tk1125/book-store --threads 4 --out out > flight.log 2> flight.err || { tail -n 5 flight.err; exit 1; }
