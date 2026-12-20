#!/bin/bash
# TK-1125 data to 19.12 (glue; srv): Binance USD-M daily aggTrades zips -> the shared download dir of the forward flow (same layout and sidecar as tk621_dl.py).
#   ext_dl.sh pairs <coins.txt> <first-day> <n-days>        -> "SYM DAY" lines on stdout
#   ext_dl.sh dl <pairs.txt> <dest> <parallel>              -> <dest>/<SYM>/<SYM>-aggTrades-<DAY>.zip + .sha256 (the Binance .CHECKSUM line, verified); result lines OK|MISS|BAD to <dest>/../ext_dl.log
# Non-ASCII contract names (哈基米USDT ...) are percent-encoded in the URL, the directory keeps the raw name.
set -u
URL=https://data.binance.vision/data/futures/um/daily/aggTrades

enc() {
  local s=$1 i c out=
  local LC_ALL=C
  for ((i = 0; i < ${#s}; i++)); do
    c=${s:i:1}
    case $c in
      [a-zA-Z0-9._~-]) out+=$c ;;
      *) out+=$(printf '%%%02X' "'$c" | tail -c 3) ;;
    esac
  done
  echo "$out"
}

fetch() {
  sym=$1; day=$2; dest=$3
  e=$(enc "$sym")
  d=$dest/$sym; mkdir -p "$d"
  z=$d/$sym-aggTrades-$day.zip
  log=${EXT_LOG:-$dest/../ext_dl.log}
  if [ -e "$z" ] && [ -s "$z.sha256" ]; then echo "OK $sym $day cached" >> "$log"; return 0; fi
  code=$(curl -s -m 300 --retry 3 -o "$z.tmp" -w '%{http_code}' "$URL/$e/$e-aggTrades-$day.zip")
  if [ "$code" = 404 ]; then rm -f "$z.tmp"; echo "MISS $sym $day" >> "$log"; return 0; fi
  if [ "$code" != 200 ]; then rm -f "$z.tmp"; echo "BAD $sym $day http $code" >> "$log"; return 0; fi
  curl -s -m 60 --retry 3 -o "$z.CHECKSUM" "$URL/$e/$e-aggTrades-$day.zip.CHECKSUM"
  if [ "$(sha256sum "$z.tmp" | cut -d' ' -f1)" = "$(cut -d' ' -f1 "$z.CHECKSUM")" ]; then
    mv "$z.tmp" "$z"; mv "$z.CHECKSUM" "$z.sha256"; echo "OK $sym $day" >> "$log"
  else
    rm -f "$z.tmp" "$z.CHECKSUM"; echo "BAD $sym $day sha256" >> "$log"
  fi
}
export -f fetch enc
export URL EXT_LOG

case "${1:-}" in
  pairs)
    while read -r s; do
      for i in $(seq 0 $(($4 - 1))); do echo "$s $(date -u -d "$3 +$i day" +%F)"; done
    done < "$2" ;;
  dl)
    mkdir -p "$3"
    xargs -a "$2" -P "$4" -L 1 bash -c 'fetch "$0" "$1" "'"$3"'"' ;;
  *) echo "usage: pairs <coins.txt> <first-day> <n-days> | dl <pairs.txt> <dest> <parallel>" >&2; exit 2 ;;
esac
