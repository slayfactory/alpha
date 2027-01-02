#!/bin/bash
# Glue (TK-1129, step (a) of the ladder), on srv: the dry run's record of one day, our replay of the same day over the store the new-day
# chain loaded, the engine's rows of it; live beside replay, replay beside engine, live beside engine (version 4, grid 0, 4 ms).
# Downloads nothing, prints no $, writes only under OUT and COUNT. A day from 31.12 on is closed: this script names that one date
# (`TK1129_DRY_DAY`) for its own calls of the binary. usage: day.sh <alpha-bot-replay> <DATE>
# env: REC = the record (/root/tk1129-dry), LOAD = the chain's run directory (searched if unset), OUT,
# COUNT = the running total (REC/dry-count.tsv: beside the record, not in a copy of the tree); a COUNT with no start gets START_MS,
# START_BUILD, START_WHY. BUILDS = the builds that count (builds.tsv beside this script). ARCHIVE = a directory of
# <SYM>-trades-<DATE>.csv or <SYM>-aggTrades-<DATE>.csv, the only proof of a claimed hole. ORDER_USD = every order is this flat
# one. A record with no sends- file is the real account's (REC=/root/bot-page/run/live): its sends are its rows- lines, ORDER_USD
# is 20, and its count is its own (OUT's folder/live-count.tsv, from the first live start of 1.01).
set -euo pipefail
B=$1
D=$2
REC=${REC:-/root/tk1129-dry}
OUT=${OUT:-/root/tk1129-day/$D}
if [ -f "$REC/sends-$D.tsv" ]; then
  COUNT=${COUNT:-$REC/dry-count.tsv}
  ORDER_USD=${ORDER_USD:-}
  START_MS=${START_MS:-1798770373278}
  START_BUILD=${START_BUILD:-271e21b7977be37c6df2e2ada6ea636491909e45}
  START_WHY=${START_WHY:-the joined program, its start line of 1.01 02:26:13 UTC}
else
  # the real account's folder is a pulled copy: nothing is written into it
  COUNT=${COUNT:-$(dirname "$OUT")/live-count.tsv}
  ORDER_USD=${ORDER_USD:-20}
  START_MS=${START_MS:-1798806034885}
  START_BUILD=${START_BUILD:-c5b132d00fd88ec25c649f6c07bbe1671529121d}
  START_WHY=${START_WHY:-real money, the first start line, 1.01 12:20:34 UTC}
fi
order=()
[ -n "$ORDER_USD" ] && order=(--order-usd "$ORDER_USD")
BEFORE=$(date -u -d "$D -1 day" +%F)
AFTER=$(date -u -d "$D +1 day" +%F)

# the chain's tables of sends or lots whose range holds the day
tables() { # <load dir> <sends|lots>
  local f r
  for f in "$1"/rows/tables/"$2"-*-4ms.tsv.zst; do
    r=${f##*/"$2"-}
    r=${r%-4ms.tsv.zst}
    [[ -f $f && ! $D < ${r%_*} && ! $D > ${r#*_} ]] && echo "$f"
  done
  return 0
}
loaded() { # <load dir>
  [ -e "$1/store/BTCUSDT/BTCUSDT-$D.tk" ] && [ -e "$1/store/BTCUSDT/BTCUSDT-$BEFORE.tk" ] &&
    [ -s "$1/pass/all/sn/p0/blow-orders.tsv" ] && [ -e "$1/pass/list1.tsv" ] &&
    [ -n "$(tables "$1" sends)" ] && [ -n "$(tables "$1" lots)" ]
}

L=${LOAD:-}
if [ -z "$L" ]; then
  for d in /data/tk1125/newdays/* /dev/shm/tk1125-day*; do
    if loaded "$d"; then L=$d; fi
  done
fi
if [ -z "$L" ] || ! loaded "$L"; then
  echo "DAY NOT LOADED: $D. Nothing compared. A run directory of the new-day chain (day.sh, then rows.sh) must hold:"
  echo "  store/<COIN>/<COIN>-$D.tk and -$BEFORE.tk"
  echo "  rows/tables/{sends,lots}-<first>_<last>-4ms.tsv.zst with $D in the range"
  echo "  pass/all/sn/p0/blow-orders.tsv, pass/list1.tsv"
  exit 3
fi
[ -s "$REC/events-$D.log" ] && { [ -f "$REC/sends-$D.tsv" ] || [ -f "$REC/rows-$D.tsv" ]; } ||
  { echo "NO RECORD of $D in $REC"; exit 3; }
echo "day $D, loaded in $L, record $REC"

mkdir -p "$OUT/record"
# the record of the day, with the day before (a run that began then) and the day after (a blow of the last ms of the day)
take() { # <name with @ for the date> <date>..
  local pattern=$1 d f
  shift
  for d in "$@"; do
    f=$REC/${pattern/@/$d}
    if [ -f "$f" ]; then
      cp "$f" "$OUT/record/"
      echo "$OUT/record/${f##*/}"
    fi
  done
}
mapfile -t events < <(take events-@.log "$BEFORE" "$D" "$AFTER")
# a program up for days wrote its start in an older file
for f in "$REC"/events-*.log; do
  day=${f##*events-}
  if [[ ${day%.log} < $BEFORE ]]; then grep -E $'\t(start|unit stopped)\t' "$f" || true; fi
done >"$OUT/record/events-starts.log"
events+=("$OUT/record/events-starts.log")
archive=()
if [ -n "${ARCHIVE:-}" ]; then
  for f in "$ARCHIVE"/*-{trades,aggTrades}-"$D".csv; do
    [ -f "$f" ] && archive+=("$f")
  done
fi
mapfile -t sends < <(take sends-@.tsv "$D" "$AFTER")
# the fills and exits of the dry run's lots, where it writes them
mapfile -t rows < <(take rows-@.tsv "$D")
# the exchange's tick of each coin as of the day
mapfile -t ticks < <(take ticks-@.tsv "$D")
# a made record holds the sends and the events only
if [ -f "$REC/minutes-$D.tsv" ]; then
  cp "$REC/minutes-$D.tsv" "$REC/missing-$D.tsv" "$OUT/record/"
  awk -F'\t' 'FNR>1 {m++; p+=$2; lost+=$4} END {printf "minutes-: %d minutes, %d prints, %d ids missing after both connections\n", m, p, lost}' \
    "$OUT/record/minutes-$D.tsv"
fi

books=()
for d in "$L/rows/dd/dec/books" /data/tk1125/print-by-print/p/dec/books; do
  [ -d "$d" ] && books+=("$d")
done
start=$(date +%s)
TK1129_DRY_DAY=$D "$B" run --live --day "$D" --grid 0 --store "$L/store" --books "${books[@]}" --refused "$L/pass/list1.tsv" \
  --walk whole --threads 6 --out "$OUT/bot.tsv"
# shellcheck disable=SC2046
zstdcat $(tables "$L" sends) >"$OUT/sends0.tsv"
# shellcheck disable=SC2046
zstdcat $(tables "$L" lots) >"$OUT/lots0.tsv"
TK1129_DRY_DAY=$D "$B" engine --live --day "$D" --grid 0 --store "$L/store" --sends "$OUT/sends0.tsv" --lots "$OUT/lots0.tsv" \
  --orders "$L/pass/all/sn/p0/blow-orders.tsv" --refused "$L/pass/list1.tsv" --out "$OUT/engine-all.tsv"
day_ms=$(($(date -u -d "$D" +%s) * 1000))
awk -F'\t' -v a=$day_ms 'NR==1 || ($9>=a && $9<a+86400000)' "$OUT/engine-all.tsv" >"$OUT/engine.tsv"
rm "$OUT/sends0.tsv" "$OUT/lots0.tsv" "$OUT/engine-all.tsv"

echo "== replay vs engine (whole report: $OUT/replay-engine.txt)"
"$B" diff --money no --store "$L/store" --books "${books[@]}" --engine "$OUT/engine.tsv" --bot "$OUT/bot.tsv" >"$OUT/replay-engine.txt" ||
  echo "replay vs engine: not compared"
head -n 7 "$OUT/replay-engine.txt"
grep -q $'^start\t' "$COUNT" 2>/dev/null ||
  "$B" start --count "$COUNT" --at "$START_MS" --build "$START_BUILD" --why "$START_WHY"
TK1129_DRY_DAY=$D "$B" live --day "$D" --sends "${sends[@]}" --events "${events[@]}" --rows "${rows[@]}" \
  --ticks "${ticks[@]}" --store "$L/store" \
  --books "${books[@]}" \
  --replay "$OUT/bot.tsv" --engine "$OUT/engine.tsv" --archive "${archive[@]}" --count "$COUNT" \
  --money "${order[@]}" --builds "${BUILDS:-$(dirname "$0")/builds.tsv}" >"$OUT/live.txt"
cat "$OUT/live.txt"
echo "wall $(($(date +%s) - start)) s; running total: $COUNT"
