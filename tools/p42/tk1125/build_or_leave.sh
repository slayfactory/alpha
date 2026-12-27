#!/bin/sh
# Glue: TK-1125 H-618 (`kb/task/TK-1125/build-or-leave.md`): list the metrics files the stores lack, fetch them and the funding
# months from the public archive (8 at a time, each checked against the server's size), run the Rust reader. Computes nothing.
# systemd-run --unit=tk1125-bol-<mode> --collect -p MemoryMax=8G -p CPUQuota=200% --nice=10 sh /data/tk1125/build-or-leave/run.sh need|fetch|all
set -eu
D=/data/tk1125; P=$D/build-or-leave
BASE=https://data.binance.vision/data/futures/um
BIN=${BIN:-$P/alpha-look}
free=$(df --output=avail -BM / | tail -1 | tr -dc 0-9); [ "$free" -ge 700 ] || { echo "only $free MB free"; exit 1; }
mkdir -p $P/metrics $P/fund-month $P/out
s=$(date +%s)
read_() {
  $BIN build-leave --feb-list $D/newdays/2026-02-01_2026-07-31/list --feb-ticks $D/newdays/2026-02-01_2026-07-31/ctx-db \
    --feb-lots $D/newdays/2026-02-01_2026-07-31 --oct-list $D/week1225/list --oct-ticks $D/week1225/list/ctx \
    --oct-lots $D/newdays/2026-10-01_2026-12-18 \
    --metrics $D/passport/metrics $D/micro/metrics $D/open-interest/metrics /data/p42-tk599/metrics-jun-jul $P/metrics \
    --spot $D/constituents-20261224 --threads 2 --out $P/out "$@"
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
fetch_() {
  echo "to fetch ($1): $(wc -l < $P/jobs) files"
  fn=$(sed -n '/^get_() {/,/^}/p' "$P/run.sh")
  xargs -a $P/jobs -n 2 -P 8 sh -c "$fn
get_ \"\$0\" \"\$1\"" > $P/fetch-failed.$1.txt
  echo "did not come: $(wc -l < $P/fetch-failed.$1.txt) ($(cut -d' ' -f1 $P/fetch-failed.$1.txt | sort | uniq -c | tr '\n' ' '))"
}
case "${1:?need|fetch|all}" in
  need) read_ --need ;;
  fetch)
    : > $P/jobs
    tail -n +2 $P/out/need.tsv | while IFS="$(printf '\t')" read -r sym day; do
      echo "$BASE/daily/metrics/$sym/$sym-metrics-$day.zip $P/metrics/$sym-$day.zip" >> $P/jobs
    done
    fetch_ metrics
    # the funding months of 1 February - 31 July for the coins of that list without them (January is never fetched)
    : > $P/jobs
    tr ',' '\n' < $D/newdays/2026-02-01_2026-07-31/list/symbols.txt | while read -r sym; do
      [ -n "$sym" ] || continue
      for m in 02 03 04 05 06 07; do
        f=$sym-fundingRate-2026-$m.zip
        [ -s "$D/fund-month/$f" ] || echo "$BASE/monthly/fundingRate/$sym/$f $P/fund-month/$f" >> $P/jobs
      done
    done
    fetch_ funding
    du -sh $P/metrics $P/fund-month ;;
  all) read_ --funds $D/fund-month $P/fund-month --caps /data/tk1127/funding-look/fundingInfo.json ;;
esac
echo "wall $(( $(date +%s) - s )) s"
