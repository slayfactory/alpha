#!/bin/bash
# TK-965: download Binance USDT-M daily aggTrades / metrics / bookDepth for one symbol and a day range; funding history via REST.
# Usage (srv): dl.sh SYM 2026-11-28 2026-12-03 /data/tk965/raw
set -e
S=$1; D0=$2; D1=$3; OUT=$4; mkdir -p $OUT
d=$D0
while [[ "$d" < "$D1" || "$d" == "$D1" ]]; do
  for k in aggTrades metrics bookDepth; do
    f=$OUT/$S-$k-$d.zip
    [ -s $f ] || curl -sf -o $f https://data.binance.vision/data/futures/um/daily/$k/$S/$S-$k-$d.zip
  done
  d=$(date -u -d "$d + 1 day" +%F)
done
curl -sf -o $OUT/funding.json "https://fapi.binance.com/fapi/v1/fundingRate?symbol=$S&limit=1000&startTime=$(date -u -d "$D0 -3 day" +%s)000"
ls -la $OUT | tail -20
