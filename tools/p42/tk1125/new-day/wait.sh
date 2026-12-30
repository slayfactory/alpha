#!/bin/bash
# Glue: TK-1125 new-day chain, the unit's script: asks the archive every 5 minutes whether every contract that traded the day before
# has its aggTrades file of `last`, then runs `day.sh`. A contract no longer TRADING at the exchange is excused and named. Files
# still missing at 14:00 UTC of the day after `last` stop the unit loudly. (The minute klines are waited for by `bars.sh`.)
# usage (srv): systemd-run --unit=tk1125-dec29 --collect -p MemoryMax=40G -p EnvironmentFile=/root/.chft.env bash wait.sh <first> <last>
set -euo pipefail
. "$(dirname "$0")/env.sh"
mkdir -p $W/wait
say() { echo "$(date -u '+%F %T') $*" | tee -a $W/day.log; }
FILES_BY=$(date -u -d "$L +1 day 14:00" +%s)
before=$(date -u -d "$F -1 day" +%F)
C=$W/wait/cov
while :; do
  if bash $GLUE/coverage.sh $before $L $C > $W/wait/coverage.log 2>&1; then
    # names with a file the day before the first new one and a new day without a file
    d=$F; : > $W/wait/missing.txt
    while [[ ! $d > $L ]]; do
      comm -23 <(awk -F'\t' -v d=$before '$2==d{print $1}' $C/archive.tsv | sort) <(awk -F'\t' -v d=$d '$2==d{print $1}' $C/archive.tsv | sort) | sed "s/\$/ $d/" >> $W/wait/missing.txt
      d=$(date -u -d "$d +1 day" +%F)
    done
    have=$(awk -F'\t' -v a=$F '$2>=a' $C/archive.tsv | wc -l)
    if curl -sSf -m 30 --retry 3 https://fapi.binance.com/fapi/v1/exchangeInfo | python3 -I -c 'import json,sys; print("\n".join(s["symbol"] for s in json.load(sys.stdin)["symbols"] if s["status"]=="TRADING"))' > $W/wait/trading.txt; then
      awk 'NR==FNR{t[$1]=1; next} ($1 in t)' $W/wait/trading.txt $W/wait/missing.txt > $W/wait/short.txt
      short=$(wc -l < $W/wait/short.txt)
      say "archive: $have files of $F .. $L, missing of trading contracts $short, of others $(( $(wc -l < $W/wait/missing.txt) - short ))"
      if [ "$short" = 0 ] && [ "$have" -gt 0 ]; then break; fi
    else say "archive: exchangeInfo not answered"; fi
  else say "archive: listing failed: $(tail -1 $W/wait/coverage.log | cut -c1-200)"; fi
  if [ "$(date +%s)" -gt $FILES_BY ]; then say "STOP: files still missing: $(head -20 $W/wait/short.txt 2>/dev/null | tr '\n' ';')"; exit 1; fi
  sleep 300
done
say "excused (not trading): $(tr '\n' ';' < $W/wait/missing.txt | cut -c1-300)"
exec bash $GLUE/day.sh $F $L
