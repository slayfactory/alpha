#!/bin/sh
# Glue: TK-1125 H-563, srv. Lists and downloads Binance's public archive files for `alpha-look spot-market`. Computes nothing.
# sh spot_market_fetch.sh symbols <work>            -> spot.txt, futures.txt (every symbol of the archive), exchangeInfo.json
# sh spot_market_fetch.sh keys <work>               -> keys.txt: the 1m kline files of 2026-10..12 of the symbols of work/wanted.txt
# sh spot_market_fetch.sh get <work> <list> <dir>   -> <list> lines "url<TAB>file name"; a 404 leaves <name>.missing
# A refusal (403 / 418 / 429) stops the whole run.
set -eu
what=$1 W=$2
UA=research-client
S3=https://s3-ap-northeast-1.amazonaws.com/data.binance.vision
P=8

# one <url> <file>
one() {
  [ -s "$2" ] && return 0
  [ -e "$2.missing" ] && return 0
  tries=0
  while :; do
    code=$(curl -s -m 300 -A research-client -o "$2.part" -w '%{http_code}' "$1" || true)
    case "$code" in
      200) mv "$2.part" "$2"; return 0 ;;
      404) : > "$2.missing"; rm -f "$2.part"; return 0 ;;
      403|418|429) echo "refused: $code $1" >&2; rm -f "$2.part"; exit 255 ;;
    esac
    tries=$((tries + 1)); rm -f "$2.part"
    [ "$tries" -lt 4 ] || { echo "failed: $code $1" >&2; exit 255; }
    sleep 3
  done
}

# prefixes <prefix> : every CommonPrefix name under it, all pages
prefixes() {
  marker=
  while :; do
    one "$S3?delimiter=/&prefix=$1&marker=$marker" "$W/page.xml"
    grep -o "<Prefix>$1[^<]*</Prefix>" "$W/page.xml" | sed "s#<Prefix>$1##; s#/</Prefix>##" | grep -v '^<' || true
    marker=$(grep -o '<NextMarker>[^<]*</NextMarker>' "$W/page.xml" | sed 's#<[^>]*>##g' || true)
    rm -f "$W/page.xml"
    [ -n "$marker" ] || break
  done
}

mkdir -p "$W"
case "$what" in
symbols)
  prefixes data/spot/daily/klines/ > "$W/spot.txt"
  prefixes data/futures/um/daily/aggTrades/ > "$W/futures.txt"
  rm -f "$W/exchangeInfo.json"
  one https://api.binance.com/api/v3/exchangeInfo "$W/exchangeInfo.json"
  wc -l "$W/spot.txt" "$W/futures.txt"
  ;;
keys)
  mkdir -p "$W/keys"
  xargs -P $P -I{} sh "$0" listkeys "$W" {} < "$W/wanted.txt"
  cat "$W"/keys/*.txt > "$W/keys.txt"
  wc -l "$W/keys.txt"
  ;;
listkeys)
  s=$3
  [ -e "$W/keys/$s.txt" ] && exit 0
  : > "$W/keys/$s.part"
  for k in monthly daily; do
    one "$S3?prefix=data/spot/$k/klines/$s/1m/$s-1m-2026-1" "$W/keys/$s.$k.xml"
    grep -o '<Key>[^<]*\.zip</Key>' "$W/keys/$s.$k.xml" | sed 's#<[^>]*>##g' >> "$W/keys/$s.part" || true
    rm -f "$W/keys/$s.$k.xml"
  done
  mv "$W/keys/$s.part" "$W/keys/$s.txt"
  ;;
get)
  list=$3 D=$4
  mkdir -p "$D"
  tr '\t' ' ' < "$list" | xargs -P $P -n 2 sh "$0" one "$W" "$D"
  echo "files: $(find "$D" -name '*.zip' | wc -l), missing: $(find "$D" -name '*.missing' | wc -l), $(du -sm "$D" | cut -f1) MB"
  ;;
one)
  one "$4" "$3/$5"
  ;;
*) echo "symbols|keys|get"; exit 2 ;;
esac
