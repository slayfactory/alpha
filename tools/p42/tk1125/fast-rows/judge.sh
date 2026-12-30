#!/bin/bash
# Glue: TK-1125 fast rows, srv, the refusal judged at the send: `check.sh`; the head's program as `bin/alpha-rows.<tag>`
# (`bin/alpha-rows` is not touched); the gate: with `judge=fill` every committed output again, byte for byte but the printed
# name, and the reader's extra measures; then the rows of `send.rows` into `send-rows.tsv`. usage: judge.sh <tag>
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
awk '/^# drop one coin/ { out = "drop.rows" } /^# f with the still sticks/ { out = "fstill.rows" } { print > (out ? out : "rows.rows") }' h642.rows
filled() { tr -d '\r' < "$1" | sed -E '/^[[:space:]]*(#|$)/!s/$/ judge=fill/' > "$2"; }
# $1 = the committed output, $2 = the new one
same() {
  if sed 's/ \[fill\]//' "$2" | cmp -s - <(tr -d '\r' < "$1"); then echo "SAME $(basename "$1") ($(wc -l < "$2") lines)"; else
    echo "DIFF $(basename "$1")"; { diff <(tr -d '\r' < "$1") <(sed 's/ \[fill\]//' "$2") || true; } | head -6 || true; exit 1
  fi
}
filled $W/first.rows first-fill.rows
"${P[@]}" --gate --rows first-fill.rows $T > first-fill.tsv
same $W/first.tsv first-fill.tsv
for x in c:c-rows rows:h642-rows drop:h642-drop fstill:h642-fstill; do
  filled ${x%:*}.rows ${x%:*}-fill.rows
  "${P[@]}" --rows ${x%:*}-fill.rows $T > ${x#*:}-fill.tsv
  same ${x#*:}.tsv ${x#*:}-fill.tsv
done
echo "== extra at the fill (the reader: version 4 run 8, 4120, 4176, 493; D4 11, 9782, 9552, 973; f 300: 11, 9001, 8923, 998 on February - July)"
"${P[@]}" --extra --row "v4 judge=fill" --row "d4 judge=fill" --row "f caps=300 judge=fill" $T | grep '^extra'
"${P[@]}" --extra --rows $W/src/send.rows $T > $W/send-rows.tsv
echo "== the head rows at the send and at the fill, all sides: range row fall% bad% usd lots"
grep -P '^row\t[^\t]*\t[^\t]*, (3ms|4ms|6ms|8ms) \[send\]\tall\t' $W/send-rows.tsv | cut -f2,3,7,8,10,12 | sed 's/^2026-02[^\t]*/FJ/; s/^2026-10[^\t]*/OD/; s/^all ranges/ALL/' | grep -v '^ALL'
grep '^extra' $W/send-rows.tsv | grep -P ', 4ms \[send\]\t' | cut -f2- | sed 's/^2026-02[^\t]*/FJ/; s/^2026-10[^\t]*/OD/'
wc -l $W/send-rows.tsv
echo JUDGE-OK
