#!/bin/bash
# TK-1125 month C minute bars (glue only; the bar build is the Rust `alpha breakout bars-add`, src/breakout/bars42.rs).
#   monthc_bars.sh pairs <coins.txt> <first-day> <n-days>          -> "SYM DAY" lines on stdout
#   monthc_bars.sh dl <pairs.txt> <dest> <parallel>                -> <dest>/<SYM>/<SYM>-1m-<DAY>.zip, sha256 against .CHECKSUM; result lines OK|MISS|BAD to <dest>/dl.log
# Source: Binance USD-M daily 1m klines, https://data.binance.vision/data/futures/um/daily/klines/<SYM>/1m/ (the same files the earlier days of the store came from). Runs on srv.
set -u
URL=https://data.binance.vision/data/futures/um/daily/klines

fetch() {
  sym=$1; day=$2; dest=$3
  d=$dest/$sym; mkdir -p "$d"
  z=$d/$sym-1m-$day.zip
  if [ -s "$z" ] && [ -s "$z.CHECKSUM" ] && [ "$(sha256sum "$z" | cut -d' ' -f1)" = "$(cut -d' ' -f1 "$z.CHECKSUM")" ]; then
    echo "OK $sym $day cached" >> "$dest/dl.log"; return 0
  fi
  code=$(curl -s -m 60 --retry 3 -o "$z.tmp" -w '%{http_code}' "$URL/$sym/1m/$sym-1m-$day.zip")
  if [ "$code" = 404 ]; then rm -f "$z.tmp"; echo "MISS $sym $day" >> "$dest/dl.log"; return 0; fi
  if [ "$code" != 200 ]; then rm -f "$z.tmp"; echo "BAD $sym $day http $code" >> "$dest/dl.log"; return 0; fi
  curl -s -m 60 --retry 3 -o "$z.CHECKSUM" "$URL/$sym/1m/$sym-1m-$day.zip.CHECKSUM"
  if [ "$(sha256sum "$z.tmp" | cut -d' ' -f1)" = "$(cut -d' ' -f1 "$z.CHECKSUM")" ]; then
    mv "$z.tmp" "$z"; echo "OK $sym $day" >> "$dest/dl.log"
  else
    rm -f "$z.tmp"; echo "BAD $sym $day sha256" >> "$dest/dl.log"
  fi
}
export -f fetch
export URL

case "${1:-}" in
  pairs)
    while read -r s; do
      for i in $(seq 0 $(($4 - 1))); do echo "$s $(date -u -d "$3 +$i day" +%F)"; done
    done < "$2" ;;
  dl)
    mkdir -p "$3"; : > "$3/dl.log"
    xargs -a "$2" -P "$4" -L 1 bash -c 'fetch "$0" "$1" "'"$3"'"' ;;
  *) echo "usage: pairs <coins.txt> <first-day> <n-days> | dl <pairs.txt> <dest> <parallel>" >&2; exit 2 ;;
esac
