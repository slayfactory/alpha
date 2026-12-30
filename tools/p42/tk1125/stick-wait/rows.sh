#!/bin/bash
# Glue: TK-1125 H-643, srv: the rows of `c.rows` on each wait's tables by `alpha-rows`; first the method's two checks - the
# pass's tables and the 100 ms tables against the fast-rows tables. usage: rows.sh
set -euo pipefail
export LC_ALL=C
W=/tmp/tk1125-wait; T=$W/tables; F=/dev/shm/tk1125-rows/tables; ROWS=/dev/shm/tk1125-rows/bin/alpha-rows.961135f99
for f in $T/lots-*.tsv.zst; do
  n=${f##*/}
  for x in $T/$n $T/wait-100/$n; do
    if cmp -s <(zstd -dc $x) <(zstd -dc $F/$n); then echo "SAME ${x#$T/}"; else
      echo "DIFF ${x#$T/}: $(diff <(zstd -dc $x) <(zstd -dc $F/$n) | grep -c '^<') lines"; fi
  done
done
for ms in 0 10 20 50 100; do
  nice -n 5 $ROWS --threads 6 --extra --rows $W/c.rows $T/wait-$ms/*.tsv.zst > $W/rows-$ms.tsv
  echo "rows wait $ms: $(wc -l < $W/rows-$ms.tsv) lines"
done
echo DONE
