#!/bin/bash
# Glue: TK-1125 fast rows, srv: the page's rows (`c.rows`, `h642.rows` of `double-set`) again by `bin/alpha-rows`, each output
# against the committed tsv byte by byte. The files are in $W/pages. usage: pages.sh
set -euo pipefail
. /dev/shm/tk1125-rows/env.sh
cd $W/pages
T=$(ls $W/tables/lots-2026-02-01_2026-07-31-*ms.tsv.zst $W/tables/lots-2026-10-01_2026-12-18-*ms.tsv.zst)
# h642.rows holds three outputs, each section opened by its comment
awk '/^# drop one coin/ { out = "drop.rows" } /^# f with the still sticks/ { out = "fstill.rows" } { print > (out ? out : "rows.rows") }' h642.rows
rc=0
for x in c:c-rows rows:h642-rows drop:h642-drop fstill:h642-fstill; do
  rows=${x%:*}.rows; tsv=${x#*:}.tsv
  [ "$rows" = c.rows ] || [ -s "$rows" ]
  nice -n 5 $W/bin/alpha-rows --threads 4 --rows $rows $T > new-$tsv 2> new-$tsv.err || { cat new-$tsv.err; exit 1; }
  # the committed files may arrive with the PC's line ends
  if tr -d '\r' < $tsv | cmp -s - new-$tsv; then echo "SAME $tsv ($(wc -l < new-$tsv) lines)"; else
    echo "DIFF $tsv"; { diff <(tr -d '\r' < $tsv) new-$tsv || true; } | head -8 || true; rc=1
  fi
done
grep -P '^row\t[^\t]*\tC, 4ms\tall\t' new-c-rows.tsv | cut -f2,3,7,8,10
exit $rc
