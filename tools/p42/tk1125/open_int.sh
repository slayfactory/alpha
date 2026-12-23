#!/bin/sh
# Glue: TK-1125 PS-1511 B, the open interest over the blow: list the coin-days, fetch the files the store lacks (8 at a time, each
# checked against the server's size), run the Rust reader. Computes nothing.
# systemd-run --unit=tk1125-openint --wait --collect -p MemoryMax=40G -p CPUQuota=200% sh /data/tk1125/open-interest/open_int.sh need|fetch|blind|all
set -eu
P=/data/tk1125/open-interest; R=/data/tk1125/recheck; S=/data/tk1125/micro/metrics
BASE=https://data.binance.vision/data/futures/um/daily
free=$(df --output=avail -BG / | tail -1 | tr -dc 0-9); [ "$free" -ge 16 ] || { echo "only $free GB free"; exit 1; }
mkdir -p $P/metrics $P/marks $P/out
s=$(date +%s)
read_() {
  $P/alpha-wickentry open-int --run $R/run/p0 $R/run/p500 $R/run/p250 $R/run/p750 --walk $R/walk.tsv \
    --days /data/tk1125/blow-elsewhere/days.tsv --books $R/thin/books.tsv --metrics $S $P/metrics --marks $P/marks --out $P/out "$@"
}
# one file: url, target; prints "<code> <target>" when it did not come whole
get_() {
  [ -s "$2" ] && return 0
  # a coin's name in another alphabet is percent-encoded
  set -- "$(python3 -I -c 'import sys,urllib.parse as u;print(u.quote(sys.argv[1],safe=":/-."))' "$1")" "$2"
  got=$(curl -s --retry 3 -o "$2.part" -w '%{http_code} %{size_download} %header{content-length}' "$1") || got="fail 0 0"
  set -- "$1" "$2" $got
  if [ "$3" = 200 ] && [ "$4" = "$5" ]; then mv "$2.part" "$2"; else rm -f "$2.part"; echo "$3 $2"; fi
}
case "${1:?need|fetch|blind|all}" in
  need) read_ --need ;;
  fetch)
    : > $P/jobs
    tail -n +2 $P/out/need.tsv | while IFS="$(printf '\t')" read -r coin day; do
      [ -s "$S/$coin-$day.zip" ] || [ -s "$P/metrics/$coin-$day.zip" ] ||
        echo "$BASE/metrics/$coin/$coin-metrics-$day.zip $P/metrics/$coin-$day.zip" >> $P/jobs
      [ -s "$P/marks/$coin-$day.zip" ] || echo "$BASE/markPriceKlines/$coin/1m/$coin-1m-$day.zip $P/marks/$coin-$day.zip" >> $P/jobs
    done
    echo "to fetch: $(wc -l < $P/jobs) files"
    fn=$(sed -n '/^get_() {/,/^}/p' "$0")
    xargs -a $P/jobs -n 2 -P 8 sh -c "$fn
get_ \"\$0\" \"\$1\"" > $P/fetch-failed.txt
    echo "did not come: $(wc -l < $P/fetch-failed.txt) ($(cut -d' ' -f1 $P/fetch-failed.txt | sort | uniq -c | tr '\n' ' '))"
    # the mark price has no daily file for some coins before mid-October: the public REST holds those minutes
    grep "^404 $P/marks/" $P/fetch-failed.txt | python3 -I $P/oi_mark_rest.py || true
    du -sh $P/metrics $P/marks ;;
  blind) read_ --blind ;;
  all) read_ ;;
esac
echo "wall $(( $(date +%s) - s )) s"
