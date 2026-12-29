#!/bin/bash
# Glue: TK-1125 26 - 28.12, the minute bars the still-coin line of versions 3 and 4 reads: the coins with a lot on those days, their
# archive klines of 25 - 28.12 (checksummed) added by `breakout bars-add` to copies of their store files in a directory of links
# (`W/m42`; `/data/bars/m42` is not written). Gate: `bars-add` refuses a day that differs from the stored one, so 25.12 rebuilt by
# this road is equal when it counts one «already equal» a coin. usage (srv): bars.sh
set -euo pipefail
export LC_ALL=C
W=/dev/shm/tk1125-dec28; M=/data/bars/m42; ALPHA=/data/tk1125/ext1219/bin/alpha
export B=https://data.binance.vision/data/futures/um/daily/klines
cd $W; rm -rf m42 kz; mkdir -p m42 kz
from=$(( $(date -u -d 2026-12-26 +%s) * 1000 ))
awk -F'\t' -v t="$from" 'FNR==1{for(i=1;i<=NF;i++){if($i=="coin")c=i; if($i=="t_in_ms")m=i}; next} $m>=t{print $c}' pass/all/sn/p*/fills.tsv | sort -u > bars-coins.txt
: > bars-without-store.txt
while read -r s; do [ -f "$M/$s.m42" ] || echo "$s" >> bars-without-store.txt; done < bars-coins.txt
comm -23 bars-coins.txt bars-without-store.txt > bars-build.txt
echo "coins with a lot from 26.12: $(wc -l < bars-coins.txt), without a store file (the reader takes the tape): $(tr '\n' ' ' < bars-without-store.txt)"
get() {
  s=$1; mkdir -p "kz/$s"
  for d in 25 26 27 28; do
    f=$s-1m-2026-12-$d.zip
    code=$(curl -s -m 30 --retry 3 -o "kz/$s/$f" -w '%{http_code}' "$B/$s/1m/$f")
    # a day the archive has no klines of stays out of the file: the reader takes the tape for it
    if [ "$code" = 404 ]; then rm -f "kz/$s/$f"; echo "no archive klines: $f"; continue; fi
    [ "$code" = 200 ] && curl -sSf -m 30 --retry 3 "$B/$s/1m/$f.CHECKSUM" | (cd "kz/$s" && sha256sum -c --quiet -) || { echo "FAIL $f $code"; return 1; }
  done
}
export -f get
xargs -P 16 -I{} bash -c 'get "$1"' _ {} < bars-build.txt
find $M -maxdepth 1 -name '*.m42' -print0 | xargs -0 -I{} ln -s {} m42/
while read -r s; do cp --remove-destination "$M/$s.m42" "m42/$s.m42"; done < bars-build.txt
P42_T0=2026-12-25 $ALPHA breakout bars-add --src kz --store m42 --threads 4
du -sh m42 | cut -f1; rm -rf kz
