#!/bin/bash
# Glue (TK-1129 M8), on srv: the engine's table of the three seen days, the diff tried on the engine against itself and against one spoiled
# ms, and the bot's replay of each day. compare.sh <alpha-bot-replay> <out dir>
# The engine's files are copies under /root/tk1129-tape/engine: sends0.tsv, lots0.tsv (version 4, grid 0), orders-{fj,oct,dec}.tsv (the
# header and cell 7101 of `blow-orders.tsv`, grid 0), list-{fj,oct,dec}.tsv (the refused sends of the last pass).
set -eu
B=$1
O=$2
E=/root/tk1129-tape/engine
TICKS=/data/p42-tk599/tick-store
# 27 and 28 December are not in the tick store: the link store of the period run holds them.
DEC=/dev/shm/tk1125-day30/store
mkdir -p "$O"

"$B" engine --day 2026-04-14 2026-12-04 --grid 0 --store $TICKS --sends $E/sends0.tsv --lots $E/lots0.tsv \
  --orders $E/orders-fj.tsv $E/orders-oct.tsv --refused $E/list-fj.tsv $E/list-oct.tsv --out "$O/engine-a.tsv"
"$B" engine --day 2026-12-28 --grid 0 --store $DEC --sends $E/sends0.tsv --lots $E/lots0.tsv \
  --orders $E/orders-dec.tsv --refused $E/list-dec.tsv --out "$O/engine-b.tsv"

echo "== the engine against itself"
"$B" diff --store $TICKS --engine "$O/engine-a.tsv" "$O/engine-b.tsv" --bot "$O/engine-a.tsv" "$O/engine-b.tsv"
echo "== one ms spoiled"
awk -F'\t' 'BEGIN{OFS="\t"} $4=="fill" && !done {$5=$5+1; done=1} {print}' "$O/engine-a.tsv" >"$O/spoiled.tsv"
"$B" diff --store $TICKS --engine "$O/engine-a.tsv" --bot "$O/spoiled.tsv"

W=/data/tk1125
for day in 2026-12-28:$DEC:dec 2026-04-14:$TICKS:fj 2026-12-04:$TICKS:oct; do
  IFS=: read -r d store list <<<"$day"
  case $list in
  fj) books="$W/ramout/tk1125-po/fj/books" ;;
  oct) books="$W/ramout/tk1125-po/oct/books $W/week1225/bstore $W/book-store" ;;
  dec) books="$W/print-by-print/p/dec/books /dev/shm/tk1125-day30/rows/dd/dec/books" ;;
  esac
  echo "== replay $d"
  # shellcheck disable=SC2086
  SECONDS=0
  "$B" run --day "$d" --grid 0 --store "$store" --books $books \
    --refused "$E/list-$list.tsv" --walk whole --threads 6 --out "$O/bot-$d.tsv"
  echo "wall ${SECONDS}s"
  case $list in
  dec) engine="$O/engine-b.tsv" ;;
  *) engine="$O/engine-a.tsv" ;;
  esac
  day_ms=$(($(date -u -d "$d" +%s) * 1000))
  awk -F'\t' -v a=$day_ms 'NR==1 || ($9>=a && $9<a+86400000)' $engine >"$O/engine-$d.tsv"
  # shellcheck disable=SC2086
  "$B" diff --store "$store" --books $books --engine "$O/engine-$d.tsv" --bot "$O/bot-$d.tsv" >"$O/diff-$d.txt"
  head -n 8 "$O/diff-$d.txt"
done

# Grids 250 / 500 / 750: the engine's stored files hold the lots (to 18 December: 14 April and 4 December) and no send table, so only the
# sends that filled are compared. The lots file stands in for the sends (send, arrival); size 0 = not stored.
P=$W/ramout/tk1125-po
cat $W/sfv/ref/v4-2026-02-01_2026-07-31.tsv $W/sfv/ref/v4-2026-10-01_2026-12-18.tsv >"$O/lots-grids.tsv"
awk -F'\t' 'BEGIN{OFS="\t"} {print $1,$2,$3,$4,$5,$6,0,1,$8,0}' "$O/lots-grids.tsv" >"$O/sends-grids.tsv"
for g in 250 500 750; do
  for split in fj oct; do
    f=$P/$split/new4/sn/p$g/blow-orders.tsv
    { head -1 "$f"; awk -F'\t' '$1==7101' "$f"; } >"$O/orders-$split-$g.tsv"
  done
  "$B" engine --day 2026-04-14 2026-12-04 --grid $g --store $TICKS --sends "$O/sends-grids.tsv" --lots "$O/lots-grids.tsv" \
    --orders "$O/orders-fj-$g.tsv" "$O/orders-oct-$g.tsv" --refused $E/list-fj.tsv $E/list-oct.tsv --out "$O/engine-g$g.tsv"
  for day in 2026-04-14:fj 2026-12-04:oct; do
    IFS=: read -r d list <<<"$day"
    case $list in
    fj) books="$P/fj/books" ;;
    oct) books="$P/oct/books $W/week1225/bstore $W/book-store" ;;
    esac
    echo "== replay $d grid $g"
    # shellcheck disable=SC2086
    "$B" run --day "$d" --grid $g --store $TICKS --books $books --refused "$E/list-$list.tsv" --walk whole --threads 6 \
      --out "$O/bot-$d-$g.tsv"
    day_ms=$(($(date -u -d "$d" +%s) * 1000))
    awk -F'\t' -v a=$day_ms 'NR==1 || ($9>=a && $9<a+86400000)' "$O/engine-g$g.tsv" >"$O/engine-$d-$g.tsv"
    # shellcheck disable=SC2086
    "$B" diff --store $TICKS --books $books --engine "$O/engine-$d-$g.tsv" --bot "$O/bot-$d-$g.tsv" --lots only >"$O/diff-$d-$g.txt"
    head -n 8 "$O/diff-$d-$g.txt"
  done
done
