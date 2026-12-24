#!/bin/sh
# Glue: TK-1125 mark study, srv. Saves the public answer of /fapi/v1/constituents of every contract once (today's venues and weights of the index; the only copy). Computes nothing.
# systemd-run --unit=tk1125-mmk-const --collect sh constituents.sh
set -eu
W=/data/tk1125/constituents-20261224; mkdir -p $W
for s in $(tr ',\r\n' '   ' < /data/p42-tk621/universe/symbols-crypto.txt); do
  [ -s $W/$s.json ] && continue
  curl -s -m 20 -w '\n%{http_code}\n' "https://fapi.binance.com/fapi/v1/constituents?symbol=$s" > $W/$s.tmp || true
  code=$(tail -n 1 $W/$s.tmp)
  if [ "$code" = 429 ] || [ "$code" = 418 ]; then echo "rate limited at $s ($code)"; exit 1; fi
  head -n 1 $W/$s.tmp > $W/$s.json; echo "$s $code" >> $W/codes.txt; rm -f $W/$s.tmp
  sleep 1
done
echo done
