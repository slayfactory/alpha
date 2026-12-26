B="https://api.cryptohftdata.com/v1/download?file=binance_futures"
get() { # <day> <HH> <coin> -> file or -
  local f=raw-$BASHPID-$3-$1-$2 r c
  r=$(printf 'X-API-Key: %s' "$CRYPTOHFTDATA_API_KEY" | curl -s -m 60 --retry 3 -o /dev/null -r 0-0 --max-filesize 10 -H @- -w '%{http_code} %{redirect_url}' "$B/$1/$2/$3_orderbook.parquet")
  c=${r%% *}
  [ "$c" = 302 ] || { [ "$c" = 404 ] && echo - || echo "ERR$c"; return; }
  curl -sf -m 300 --retry 3 -o "$f" "${r#* }" && echo "$f" || echo ERRget
}
