#!/bin/bash
# TK-986: fetch the small public data.binance.vision daily files used by mark_pub.py into a NEW empty dir (untrusted data; read with python -I).
#   mark_pub_fetch.sh <pub dir> <day> <SYM> [<SYM> ...]
# markPriceKlines / indexPriceKlines / premiumIndexKlines 1 m (a few tens of KB per coin-day) and metrics (5-min open interest + ratios).
set -u
pub=$1; day=$2; shift 2
base=https://data.binance.vision/data/futures/um/daily
for sym in "$@"; do
  for kind in markPriceKlines indexPriceKlines premiumIndexKlines; do
    mkdir -p "$pub/$kind"
    curl -sfS --max-time 60 -o "$pub/$kind/$sym-$day.zip" "$base/$kind/$sym/1m/$sym-1m-$day.zip" || echo "FAIL $kind $sym $day"
  done
  mkdir -p "$pub/metrics"
  curl -sfS --max-time 60 -o "$pub/metrics/$sym-$day.zip" "$base/metrics/$sym/$sym-metrics-$day.zip" || echo "FAIL metrics $sym $day"
done
du -sh "$pub" 2>/dev/null
