# Glue: public files of data.binance.vision of the days before the post (minute candles) and the funding file; no key, nothing after the stamp's day is asked but the funding month
set -u; D=/data/tk1127/critic-delist; mkdir -p $D/k $D/f; cd $D; mv /tmp/fd-pairs.tsv pairs.tsv
awk -F'\t' '{n=split($4,d,","); for(i=1;i<=n;i++) print "https://data.binance.vision/data/futures/um/daily/klines/"$3"USDT/1m/"$3"USDT-1m-"d[i]".zip k/"$3"USDT-1m-"d[i]".zip"}' pairs.tsv > want
awk -F'\t' '{m=substr($1,1,7); print "https://data.binance.vision/data/futures/um/monthly/fundingRate/"$3"USDT/"$3"USDT-fundingRate-"m".zip f/"$3"-"m".zip"}' pairs.tsv >> want
sort -u want | xargs -P 12 -n 2 sh -c '[ -s "$1" ] || curl -sf --max-time 20 -o "$1" "$0"' ; ls k | wc -l; ls f | wc -l; wc -l < want; du -sh .
