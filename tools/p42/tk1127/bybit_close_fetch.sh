#!/usr/bin/env bash
# Glue: fetch the seen days' public files for `alpha-look bybit-close` (H-579): the last hour of each tape, index minutes.
#   bybit_close_fetch.sh <seen.tsv: symbol <TAB> T_utc> <dir>
set -euo pipefail
export out=$2
mkdir -p "$out"
one() {
  set -euo pipefail
  local s=$1 t day from
  t=$(date -u -d "$2Z" +%s); from=$((t - 3600))
  day=$(date -u -d "@$from" +%F)
  [ "$day" = "$(date -u -d "@$t" +%F)" ] || { echo "$s: the hour crosses midnight" >&2; return 1; }
  curl -sfS --retry 3 "https://public.bybit.com/trading/$s/$s$day.csv.gz" | gunzip \
    | awk -F, -v a="$from" -v b="$((t + 600))" 'NR > 1 && $1 >= a && $1 <= b' > "$out/$s.tape.csv"
  curl -sfS --retry 3 -o "$out/$s.index.json" \
    "https://api.bybit.com/v5/market/index-price-kline?category=linear&symbol=$s&interval=1&start=$(((t - 5400) * 1000))&end=$(((t + 120) * 1000))&limit=200"
}
export -f one
xargs -P 8 -n 2 bash -c 'one "$0" "$1"' < "$1"
