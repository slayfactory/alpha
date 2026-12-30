#!/bin/bash
# Glue: TK-1125 new-day chain, the minute bars the still-coin line of versions 3 and 4 reads (`week-dec28/bars.sh`): the coins with a
# lot after the stored bars' last day, their archive klines from that day to `last` (checksummed) added by `breakout bars-add` to
# copies of their store files in a directory of links (`W/m42`; `/data/bars/m42` is not written). Gate: `bars-add` refuses a day
# that differs from the stored one. Klines of `last` not out yet are asked every 5 minutes until 12:00 UTC of the day after it,
# then the reader takes the tape for them; an older day the archive has no klines of is left to the tape at once.
# usage (srv): bars.sh <first> <last>
set -euo pipefail
. "$(dirname "$0")/env.sh"
M=/data/bars/m42; ALPHA=/data/tk1125/ext1219/bin/alpha
# the last day of the stored bars: a constant of /data/bars/m42
BARS_END=2026-12-25
export B=https://data.binance.vision/data/futures/um/daily/klines BARS_END L
KLINES_BY=$(date -u -d "$L +1 day 12:00" +%s)
cd "${W:?}"; rm -rf m42 kz; mkdir -p m42 kz; s=$(date +%s)
from=$(( $(date -u -d "$BARS_END +1 day" +%s) * 1000 ))
awk -F'\t' -v t="$from" 'FNR==1{for(i=1;i<=NF;i++){if($i=="coin")c=i; if($i=="t_in_ms")m=i}; next} $m>=t{print $c}' pass/all/sn/p*/fills.tsv | sort -u > bars-coins.txt
: > bars-without-store.txt
while read -r c; do [ -f "$M/$c.m42" ] || echo "$c" >> bars-without-store.txt; done < bars-coins.txt
comm -23 bars-coins.txt bars-without-store.txt > bars-build.txt
echo "coins with a lot after $BARS_END: $(wc -l < bars-coins.txt), without a store file (the reader takes the tape): $(tr '\n' ' ' < bars-without-store.txt)"
get() {
  local c=$1 d f code; mkdir -p "kz/$c"; d=$BARS_END
  while [[ ! $d > $L ]]; do
    f=$c-1m-$d.zip
    if [ ! -s "kz/$c/$f.ok" ]; then
      code=$(curl -s -m 30 --retry 3 -o "kz/$c/$f" -w '%{http_code}' "$B/$c/1m/$f")
      if [ "$code" = 200 ] && curl -sSf -m 30 --retry 3 "$B/$c/1m/$f.CHECKSUM" | (cd "kz/$c" && sha256sum -c --quiet -); then echo ok > "kz/$c/$f.ok"
      elif [ "$code" = 404 ] || [ "$d" = "$L" ]; then rm -f "kz/$c/$f"; echo "$d $c" >> "kz/absent.$c"
      else echo "FAIL $f $code"; return 1; fi
    fi
    d=$(date -u -d "$d +1 day" +%F)
  done
}
export -f get
while :; do
  rm -f kz/absent.*
  xargs -P 16 -I{} bash -c 'get "$1"' _ {} < bars-build.txt
  find kz -maxdepth 1 -name 'absent.*' -exec cat {} + | sort > bars-absent.txt
  late=$(grep -c "^$L " bars-absent.txt || true)
  [ "$late" -gt 0 ] && [ "$(date +%s)" -lt $KLINES_BY ] || break
  echo "klines of $L not out for $late coins at $(date -u +%T), asked again in 5 min"; sleep 300
done
echo "no archive klines (the tape is read): $(tr '\n' ';' < bars-absent.txt)"
rm -f kz/*/*.ok kz/absent.*
find $M -maxdepth 1 -name '*.m42' -print0 | xargs -0 -I{} ln -s {} m42/
while read -r c; do cp --remove-destination "$M/$c.m42" "m42/$c.m42"; done < bars-build.txt
P42_T0=$BARS_END $ALPHA breakout bars-add --src kz --store m42 --threads 4
du -sh m42 | cut -f1; rm -rf kz; wall bars
