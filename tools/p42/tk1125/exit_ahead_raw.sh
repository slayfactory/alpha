#!/bin/bash
# Glue: TK-1125 H-581, the venue's raw trades of the coin-days of `days.tsv`: download, pipe into the Rust cut to the orders'
# windows, delete the file. Computes nothing. Usage: exit_ahead_raw.sh <alpha-look> <out dir with days.tsv and orders.tsv> <raw dir>
set -u
export B=$1 O=$2 RAW=$3
export W=$RAW/dl
mkdir -p "$W"
one() {
  coin=$1 day=$2 date=$3
  [ -e "$RAW/$coin-$day.tsv" ] && return 0
  enc=$(printf %s "$coin" | od -An -tx1 | tr -d ' \n' | sed 's/../%&/g')
  f=$W/$day-$$-$RANDOM.zip
  if ! curl -sf --retry 5 -o "$f" "https://data.binance.vision/data/futures/um/daily/trades/$enc/$enc-trades-$date.zip"; then
    echo "NOFILE $coin $date"
    rm -f "$f"
    return 0
  fi
  unzip -p "$f" | "$B" exit-ahead --stage cut --coin "$coin" --day "$day" --raw "$RAW" --out "$O" > /dev/null || echo "CUTFAIL $coin $date"
  rm -f "$f"
}
export -f one
start=$(date +%s)
tr '\t' '\n' < "$O/days.tsv" | xargs -d '\n' -P 8 -n 3 bash -c 'one "$@"' _
echo "coin-days $(wc -l < "$O/days.tsv"), cut $(ls "$RAW" | grep -c '\.tsv$'), $(du -sh "$RAW" | cut -f1), wall $(( $(date +%s) - start )) s"
