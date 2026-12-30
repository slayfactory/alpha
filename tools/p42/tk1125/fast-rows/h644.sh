#!/bin/bash
# Glue: TK-1125 H-644, srv: `check.sh`; the head's program as `bin/alpha-rows.<tag>`; the rows of `h644.rows` into
# `h644-rows.tsv`; the gate: its lines of C and version 4 are `send-rows.tsv`'s byte for byte, `c.rows` with `judge=fill` is
# `c-rows.tsv`, the extra measures at the fill are the reader's. usage: h644.sh <tag>
set -euo pipefail
. /dev/shm/tk1125-rows/env.sh
TAG=$1
bash $W/check.sh
cd $W/src
nice -n 5 cargo build --release -p alpha-rows --target-dir $W/tgt -j 4
[ ! -e $W/bin/alpha-rows.$TAG ] || { echo "STOP: bin/alpha-rows.$TAG exists"; exit 1; }
cp $W/tgt/release/alpha-rows $W/bin/alpha-rows.$TAG
cd $W/pages
T=$(ls $W/tables/lots-2026-02-01_2026-07-31-*ms.tsv.zst $W/tables/lots-2026-10-01_2026-12-18-*ms.tsv.zst)
P=(nice -n 5 $W/bin/alpha-rows.$TAG --threads 6)
"${P[@]}" --extra --rows $W/src/h644.rows $T > $W/h644-rows.tsv
pick() { grep -P '^(row|month|worst)\t[^\t]*\t(C|version 4), (4ms|3ms|6ms|8ms|life 0\.6|life 1\.5|life 3|first ms missed|half of fast winners missed|stop at market) \[send\]\t' "$1"; }
if pick $W/h644-rows.tsv | sort | cmp -s - <(pick $W/send-rows.tsv | sort); then echo "SAME C and version 4 as send-rows.tsv ($(pick $W/h644-rows.tsv | wc -l) lines)"; else
  echo "DIFF C / version 4 against send-rows.tsv"; { diff <(pick $W/send-rows.tsv | sort) <(pick $W/h644-rows.tsv | sort) || true; } | head -6 || true; exit 1
fi
tr -d '\r' < c.rows | sed -E '/^[[:space:]]*(#|$)/!s/$/ judge=fill/' > c-fill.rows
"${P[@]}" --rows c-fill.rows $T > c-rows-fill.tsv
sed 's/ \[fill\]//' c-rows-fill.tsv | cmp - <(tr -d '\r' < c-rows.tsv) && echo "SAME c-rows.tsv at the fill"
echo "== extra at the fill (version 4 8 4120 4176 493 | 10; D4 11 9782 9552 973; f 300 11 9001 8923 998)"
"${P[@]}" --extra --row "v4 judge=fill" --row "d4 judge=fill" --row "f caps=300 judge=fill" $T | grep '^extra' | cut -f2- | sed 's/^2026-02[^\t]*/FJ/; s/^2026-10[^\t]*/OD/'
echo "== 4ms and the two stresses: range row fall% bad% risk-reward usd lots"
grep -P '^row\t[^\t]*\t[^\t]*, (4ms|first ms missed|half of fast winners missed|stop at market) \[send\]\tall\t' $W/h644-rows.tsv | cut -f2,3,7,8,9,10,12 | grep -v '^all ranges' | sed 's/^2026-02[^\t]*/FJ/; s/^2026-10[^\t]*/OD/; s/ \[send\]//'
echo "== extra, 4ms: range row run no10 nocoin most over_ms longest both_lots both_usd"
grep '^extra' $W/h644-rows.tsv | grep -P ', 4ms \[send\]\t' | cut -f2- | sed 's/^2026-02[^\t]*/FJ/; s/^2026-10[^\t]*/OD/; s/ \[send\]//'
wc -l $W/h644-rows.tsv
echo H644-OK
