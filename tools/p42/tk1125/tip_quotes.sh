#!/usr/bin/env bash
# TK-1125 H-586, srv: keep the quotes of the stick windows. usage: tip_quotes.sh <alpha-look> <work dir>
# Tardis first-of-month files (no key; at most 4 at once, streamed: the raw file never lands on disk), then our recording of 8 and 9 Dec.
set -euo pipefail
B=$(readlink -f "$1"); W=$2
mkdir -p "$W/q" "$W/log"
"$B" tip-quotes --stage list --out "$W/q" > "$W/coindays.tsv"
one() {
  local day=$1 date=$2 coin=$3 kind stage enc url rc
  enc=$(python3 -I -c 'import sys,urllib.parse;print(urllib.parse.quote(sys.argv[1]))' "$coin")
  for kind in book_ticker trades; do
    stage=cut-quotes; [ "$kind" = trades ] && stage=cut-trades
    url="https://datasets.tardis.dev/v1/binance-futures/$kind/${date:0:4}/${date:5:2}/${date:8:2}/$enc.csv.gz"
    if ! curl -sfL --retry 3 --retry-delay 5 -m 900 "$url" | gunzip | "$B" tip-quotes --stage "$stage" --coin "$coin" --day "$day" --out "$W/q" 2>>"$W/log/cut.err"; then
      echo -e "$date\t$coin\t$kind" >> "$W/missing.tsv"
    fi
  done
}
export -f one; export B W
: > "$W/missing.tsv"
awk -F'\t' '$1 != 20795 && $1 != 20796 {print $1 " " $2 " " $3}' "$W/coindays.tsv" | xargs -P 4 -n 3 bash -c 'set -o pipefail; one "$@"' _
echo "tardis done: $(ls "$W/q" | wc -l) files, $(du -sh "$W/q" | cut -f1), missing $(wc -l < "$W/missing.tsv")"
for d in 20795:2026-12-08 20796:2026-12-09; do
  "$B" tip-quotes --stage cut-recording --day "${d%:*}" --recording "/data/collect/binance/data/${d#*:}" --out "$W/q" --threads 4 2>>"$W/log/rec.err"
done
echo "recording done: $(ls "$W/q" | wc -l) files, $(du -sh "$W/q" | cut -f1)"
