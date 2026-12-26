#!/usr/bin/env bash
# TK-1125 H-591, srv: cut the whole book of each coin-day 1 - 10 Nov. usage: fresh_book.sh <alpha-look> <work dir> [threads]
# H-593: AFTER=65000 (the book past the last moment, ms), KEEPQ=1 (keep the best quotes, no trades cut: H-591 kept them).
# The day files are only read from the Storage Box; each is copied to memory, cut and dropped.
set -euo pipefail
B=$(readlink -f "$1"); W=$2; P=${3:-8}
BOX='u677479@u677479.your-storagebox.de:tk1125-tardis-2026-11/days'
mkdir -p "$W/bk" "$W/q" "$W/tmp" "$W/log"
# coin, day; the big ones spread among the small ones
awk -F'\t' '$3 == "incremental_book_L2" {print $4 "\t" $1 " " $2}' /data/tk1125/tardis/sizes.tsv | sort -n \
  > "$W/bysize.tsv"
# files over 200 MB two at a time, the rest beside them: at most about 5 GB of memory
awk -F'\t' '$1 > 200000000 {print $2}' "$W/bysize.tsv" > "$W/big.tsv"
awk -F'\t' '$1 <= 200000000 {print $2}' "$W/bysize.tsv" > "$W/small.tsv"
one() {
  local coin=$1 day=$2 kind date got="$W/tmp/$1-$2"
  date=$(date -u -d "@$((day * 86400))" +%F)
  [ -s "$W/bk/$coin-$date.gate" ] && return 0
  mkdir -p "$got"
  # the day files stay in memory while cut: wait for room
  while [ "$(df --output=avail -B1M /dev/shm | tail -1)" -lt 3000 ]; do sleep 5; done
  for kind in $KINDS; do
    if ! rsync -q -e "ssh -p 23 -i /root/.ssh/id_box -o BatchMode=yes" "$BOX/$kind-$coin-$day.csv.gz" "$got/" 2>>"$W/log/copy.err"; then
      echo -e "$coin\t$day\t$kind\tcopy" >> "$W/failed.tsv"; rm -rf "$got"; return 0
    fi
  done
  gunzip -c "$got/book_ticker-$coin-$day.csv.gz" | "$B" tip-quotes --stage cut-quotes --coin "$coin" --day "$day" --out "$W/q" 2>>"$W/log/cut.err" \
    || echo -e "$coin\t$day\tquotes\tcut" >> "$W/failed.tsv"
  [ -n "$KEEPQ" ] || gunzip -c "$got/trades-$coin-$day.csv.gz" | "$B" tip-quotes --stage cut-trades --coin "$coin" --day "$day" --out "$W/q" 2>>"$W/log/cut.err" \
    || echo -e "$coin\t$day\ttrades\tcut" >> "$W/failed.tsv"
  # the reader stops after the last window: gunzip's broken pipe is not a failure
  ( set +o pipefail; gunzip -c "$got/incremental_book_L2-$coin-$day.csv.gz" 2>/dev/null | "$B" tip-quotes --stage book-cut --coin "$coin" --day "$day" --quotes "$W/q" --out "$W/bk" --after "$AFTER" 2>>"$W/log/cut.err" ) \
    || echo -e "$coin\t$day\tbook\tcut" >> "$W/failed.tsv"
  rm -rf "$got"
  [ -n "$KEEPQ" ] || rm -f "$W/q/$coin-$date.q"
}
AFTER=${AFTER:-10000}; KEEPQ=${KEEPQ:-}
KINDS="book_ticker trades incremental_book_L2"; [ -z "$KEEPQ" ] || KINDS="book_ticker incremental_book_L2"
export -f one; export B W BOX AFTER KEEPQ KINDS
: > "$W/failed.tsv"
xargs -r -P "${BIGP:-2}" -n 2 bash -c 'set -o pipefail; one "$@"' _ < "$W/big.tsv" &
xargs -r -P "$P" -n 2 bash -c 'set -o pipefail; one "$@"' _ < "$W/small.tsv"
wait
cat "$W"/bk/*.gate > "$W/gate.tsv"
echo "coin-days $(wc -l < "$W/bysize.tsv"), cut $(ls "$W"/bk/*.bk | wc -l), $(du -sh "$W/bk" | cut -f1), failed $(wc -l < "$W/failed.tsv")"
awk -F'\t' '{m += $4; k += $5; c += $6; b += $7; a += $8; s += $9; x += $10; br += $11} END {printf "messages %d, kept %d, compared %d, bid same %.2f %%, ask same %.2f %%, both %.2f %%, crossed %d, breaks %d\n", m, k, c, 100*b/c, 100*a/c, 100*s/c, x, br}' "$W/gate.tsv"
