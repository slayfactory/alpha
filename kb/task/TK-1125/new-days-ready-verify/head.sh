# existence of the vendor's hour files by name: status of the first answer only, the redirect to the file is not followed, 0 bytes of a file read
for k in orderbook mark_price; do for x in 2026-10-05/08/BTCUSDT 2026-02-03/08/BTCUSDT 2026-02-20/03/PIPPINUSDT 2026-03-05/08/TONUSDT 2026-04-05/09/BTCUSDT 2026-05-05/08/COSUSDT 2026-06-05/08/BTCUSDT 2026-07-05/08/BTCUSDT 2026-07-20/02/NOSUCHUSDT; do
  c=$(printf 'X-API-Key: %s' "$CRYPTOHFTDATA_API_KEY" | curl -s -m 20 -o /dev/null -r 0-0 --max-filesize 10 -H @- -w '%{http_code} %{size_download}' "https://api.cryptohftdata.com/v1/download?file=binance_futures/${x}_${k}.parquet")
  echo "$k $x $c"
done; done
