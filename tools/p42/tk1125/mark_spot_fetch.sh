#!/bin/sh
# Glue: TK-1125 F3, srv. Downloads public files for `alpha-look mark-spot`: the vendor's symbol lists, Gate's monthly and KuCoin's daily trade archives, one day-candle list a venue and symbol (turnover). Computes nothing.
# sh mark_spot_fetch.sh symbols|archives|klines <work dir> <tape dir>
set -eu
what=$1 W=$2 T=$3
UA=research-client

# get <url> <file>: 200 keeps the file, 404 leaves a mark, a refusal (403 / 418 / 429) stops the whole run.
get() {
  [ -s "$2" ] && return 0
  [ -e "$2.missing" ] && return 0
  code=$(curl -s -m 120 -A "$UA" -o "$2.part" -w '%{http_code}' "$1" || echo 000)
  case "$code" in
    200) mv "$2.part" "$2" ;;
    403|418|429) echo "refused: $code $1"; rm -f "$2.part"; exit 1 ;;
    *) echo "$code" > "$2.missing"; rm -f "$2.part" ;;
  esac
}

case "$what" in
symbols)
  . /root/.chft.env
  mkdir -p "$W/symbols"
  for x in binance_spot okx_spot bybit_spot bitget_spot kraken_spot; do
    curl -sf -m 60 -H "X-API-Key: $CRYPTOHFTDATA_API_KEY" -o "$W/symbols/$x.json" "https://api.cryptohftdata.com/v1/symbols?exchange=$x"
  done
  ;;
archives)
  mkdir -p "$T/raw/gate" "$T/raw/kucoin"
  while IFS="$(printf '\t')" read -r v s d; do
    case "$v" in
      gate) get "https://download.gatedata.org/spot/deals/$d/$s-$d.csv.gz" "$T/raw/gate/$s-$d.csv.gz" ;;
      kucoin) n=$(echo "$s" | tr -d '-'); get "https://historical-data.kucoin.com/data/spot/daily/trades/$n/$n-trades-$d.zip" "$T/raw/kucoin/$s-$d.zip" ;;
    esac
    [ "$(du -sm "$T" | cut -f1)" -lt 5000 ] || { echo "over 5 GB"; exit 1; }
  done < "$W/arch.tsv"
  ;;
klines)
  while IFS="$(printf '\t')" read -r v s; do
    mkdir -p "$W/klines/$v"
    f="$W/klines/$v/$s.json"
    case "$v" in
      binance_spot) u="https://api.binance.com/api/v3/klines?symbol=$s&interval=1d&startTime=1790467200000&limit=100" ;;
      okx_spot) u="https://www.okx.com/api/v5/market/history-candles?instId=$s&bar=1Dutc&after=1797724800000&limit=100" ;;
      bybit_spot) u="https://api.bybit.com/v5/market/kline?category=spot&symbol=$s&interval=D&start=1790467200000&limit=100" ;;
      bitget_spot) u="https://api.bitget.com/api/v2/spot/market/history-candles?symbol=$s&granularity=1Dutc&endTime=1797724800000&limit=100" ;;
      gate) u="https://api.gateio.ws/api/v4/spot/candlesticks?currency_pair=$s&interval=1d&from=1790467200&to=1797724800" ;;
      kucoin) u="https://api.kucoin.com/api/v1/market/candles?symbol=$s&type=1day&startAt=1790467200&endAt=1797724800" ;;
      *) continue ;;
    esac
    get "$u" "$f"
    sleep 0.15
  done < "$W/klines.tsv"
  ;;
*) echo "symbols|archives|klines"; exit 2 ;;
esac
echo "done $what"
