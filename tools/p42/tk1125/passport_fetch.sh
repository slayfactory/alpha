#!/bin/sh
# Glue: TK-1125 H-517 .. H-524, fetch the public daily files the coin passport reads: `metrics` for every coin with a lot of cell 1700,
# from 14 days before its first lot to its last one, and the 1-minute mark price of the same days (the stamp rule of
# open-interest.md reads each file). Files already in the two older stores are not fetched again. Computes nothing.
# systemd-run --unit=tk1125-passport-fetch --collect -p MemoryMax=4G -p CPUQuota=100% sh /data/tk1125/passport/fetch.sh
set -eu
P=/data/tk1125/passport; BASE=https://data.binance.vision/data/futures/um/daily
OLD="/data/tk1125/micro/metrics /data/tk1125/open-interest/metrics"
free=$(df --output=avail -BG / | tail -1 | tr -dc 0-9); [ "$free" -ge 16 ] || { echo "only $free GB free"; exit 1; }
mkdir -p $P/metrics $P/marks
cd $P
s=$(date +%s)
# coin, first and last day number of its lots
awk -F'\t' 'NR==1{for(i=1;i<=NF;i++)h[$i]=i; next}
  $h["cell"]==1700 && $h["coin"]!="LYNUSDT"{c=$h["coin"]; d=int($h["t_in_ms"]/86400000); if(!(c in lo)||d<lo[c])lo[c]=d; if(d>hi[c])hi[c]=d}
  END{for(c in lo) print c "\t" lo[c]-14 "\t" hi[c]}' /data/tk1125/recheck/walk.tsv > coins.tsv
: > jobs
tab=$(printf '\t')
while IFS="$tab" read -r coin a b; do
  x=$a
  while [ "$x" -le "$b" ]; do
    day=$(date -u -d "@$((x * 86400))" +%F)
    have=
    for d in $OLD $P/metrics; do [ -s "$d/$coin-$day.zip" ] && have=1; done
    [ -n "$have" ] || echo "$BASE/metrics/$coin/$coin-metrics-$day.zip $P/metrics/$coin-$day.zip" >> jobs
    { [ -s "$P/marks/$coin-$day.zip" ] || [ -s "/data/tk1125/open-interest/marks/$coin-$day.zip" ]; } ||
      echo "$BASE/markPriceKlines/$coin/1m/$coin-1m-$day.zip $P/marks/$coin-$day.zip" >> jobs
    x=$((x + 1))
  done
done < coins.tsv
echo "coins $(wc -l < coins.tsv), to fetch: $(wc -l < jobs) files"
# one file: url, target; prints "<code> <target>" when it did not come whole
get_() {
  [ -s "$2" ] && return 0
  # a coin's name in another alphabet is percent-encoded
  set -- "$(python3 -I -c 'import sys,urllib.parse as u;print(u.quote(sys.argv[1],safe=":/-."))' "$1")" "$2"
  got=$(curl -s --retry 3 -o "$2.part" -w '%{http_code} %{size_download} %header{content-length}' "$1") || got="fail 0 0"
  set -- "$1" "$2" $got
  if [ "$3" = 200 ] && [ "$4" = "$5" ]; then mv "$2.part" "$2"; else rm -f "$2.part"; echo "$3 $2"; fi
}
fn=$(sed -n '/^get_() {/,/^}/p' "$0")
xargs -a jobs -n 2 -P 8 sh -c "$fn
get_ \"\$0\" \"\$1\"" > fetch-failed.txt || true
echo "did not come: $(wc -l < fetch-failed.txt) ($(cut -d' ' -f1 fetch-failed.txt | sort | uniq -c | tr '\n' ' '))"
du -sh metrics marks
echo "wall $(( $(date +%s) - s )) s"
