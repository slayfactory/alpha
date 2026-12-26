# <label> <coin> <day> <hour>: two hours in a row, kept in /dev/shm while they are read; the key goes to the vendor's host only
set -u; cd /dev/shm/vq-ks; B="https://api.cryptohftdata.com/v1/download?file=binance_futures"
get() { # <day> <HH> <coin> -> file or -
  local f=raw-$BASHPID-$3-$1-$2 r c
  r=$(printf 'X-API-Key: %s' "$CRYPTOHFTDATA_API_KEY" | curl -s -m 60 --retry 3 -o /dev/null -r 0-0 --max-filesize 10 -H @- -w '%{http_code} %{redirect_url}' "$B/$1/$2/$3_orderbook.parquet")
  c=${r%% *}
  [ "$c" = 302 ] || { [ "$c" = 404 ] && echo - || echo "ERR$c"; return; }
  curl -sf -m 300 --retry 3 -o "$f" "${r#* }" && echo "$f" || echo ERRget
}
h=$(printf %02d "$4"); g=$(printf %02d $(( $4 - 1 )))
p=$(get "$3" "$g" "$2"); q=$(get "$3" "$h" "$2")
case "$p$q" in *ERR*) echo "$1 $2 $3 $h	$p $q" ;; *) ./target/release/ks "$1 $2 $3 $h" "$p" "$q" || echo "$1 $2 $3 $h	unread" ;; esac
[ "$p" = - ] || rm -f "$p"; [ "$q" = - ] || rm -f "$q"
