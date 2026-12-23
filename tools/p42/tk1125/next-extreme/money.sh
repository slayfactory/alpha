#!/bin/sh
# Glue: TK-1125 PS-1495 / PS-1503, the money tables of the wx cells by `book flight` with `--next-events` (next.tsv, deposit.tsv).
set -eu
cd /data/tk1125/next-extreme
printf "cell\tname\tlabel\tbase\n" > names-bx2.tsv
for s in q-be5-w1000-bb2:401:s5 q-be4-w1000-bb2:421:s4; do n=${s%%:*}; r=${s#*:}; c=${r%%:*}; p=${r#*:}
  printf "%s\t%s\t%s-bx2-wx1\t%s\n%s\t%s\t%s-bx2-wx2\t%s\n%s\t%s\t%s-bx2-wx12\t%s\n" $c $n $p $c $((1000+c)) $n $p $c $((2000+c)) $n $p $c >> names-bx2.tsv
done
./alpha-wickentry book flight --run run/p0 run/p500 run/p250 run/p750 --names names-bx2.tsv --walk walk-all.tsv --store /data/tk1125/book-store \
  --next-events reader/events.tsv --next-ctx /data/tk1125/blow-elsewhere/ctx --threads 3 --out money > money.log 2> money.err || { tail -n 5 money.err; exit 1; }
