#!/bin/bash
# Glue: TK-1125, the inputs of August and September 2026 for one later pass (В-389, `kb/task/TK-1125/aug-sep.md`). No engine pass, no
# lot, no $: file names, the engine's own list (the sticks' windows and the price step of each day), contexts, the pass's live cell
# as text, and how much of the vendor's book files exists (a size from one byte, nothing kept). usage: prep.sh cover|list|books
#   systemd-run --unit=tk1125-augsep --collect -p MemoryMax=20G -p EnvironmentFile=/root/.chft.env bash .../prep.sh <stage>
set -euo pipefail
export LC_ALL=C
O=/data/tk1125/augsep; P=/data/tk1125/newdays; A=/data/tk1125/all-coins; TICKS=/data/p42-tk599/tick-store
JULY=/data/tk1125/newdays/2026-02-01_2026-07-31/list/ctx/2026-07
ENGINE=/data/tk1125/thin-window/alpha-wickentry.1ac79503
FROM=2026-08-01; TO=2026-09-30; BLOCKS=2026-08:2026-08-01:2026-08-31,2026-09:2026-09-01:2026-09-30
free_mb() { df --output=avail -BM /data | tail -1 | tr -dc 0-9; }
wall() { echo "wall $1 $(( $(date +%s) - s )) s" | tee -a $O/wall.tsv; }
mkdir -p $O; [ "$(free_mb)" -ge 120 ] || { echo "STOP: under 120 MB free on /data"; exit 1; }
s=$(date +%s)
case ${1:?cover|list|books} in
cover)
  bash $P/coverage.sh $FROM $TO $O/coverage
  mkdir -p $O/list; cp $O/coverage/symbols-list.txt $O/list/symbols.txt
  wall coverage ;;
list)
  [ "$(sha256sum $ENGINE | cut -c1-8)" = ae7a1d0a ] || { echo "not the frozen engine of the list"; exit 1; }
  . $A/engine-lock.sh
  PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
  $ENGINE blow-list --root $TICKS --symbols $O/list/symbols.txt --blocks $BLOCKS --contracts $O/coverage/contracts.csv --out $O/list --threads 8 > $O/list.log
  p42_lock_release
  wall list
  # contexts with the step of the day before; July's block is beside them only so that 1 August takes 31 July's step
  rm -rf $O/ctx-src $O/ctx-db; mkdir -p $O/ctx-src; ln -s $JULY $O/list/ctx/2026-08 $O/list/ctx/2026-09 $O/ctx-src/
  python3 -I $P/ctx_db.py $O/ctx-src $O/ctx-db > $O/ctx-db.log; rm -rf $O/ctx-db/2026-07 $O/ctx-src
  python3 -I $P/read_share.py $O/coverage/archive.tsv $O/list/days.tsv $O/coverage/engine-missing.tsv >> $O/coverage/coverage.tsv
  for p in 0 500 250 750; do mkdir -p $O/run/p$p; awk -F'\t' 'NR==1||$1==1504' $A/run/p$p/cells.in > $O/run/p$p/cells.in; done
  mkdir -p $O/warm-store
  cat $O/ctx-db.log; cat $O/coverage/coverage.tsv
  wall contexts ;;
books)
  : "${CRYPTOHFTDATA_API_KEY:?not set}"
  # 40 coins spread over the names x every day, and every coin on 15.08 and 15.09: the hour 12 UTC of each
  awk 'NR%13==1' $O/coverage/names.txt > $O/sample.txt
  { for d in $(seq 0 60); do day=$(date -u -d "$FROM +$d day" +%F); for c in $(cat $O/sample.txt); do echo "$day $c"; done; done
    for day in 2026-08-15 2026-09-15; do for c in $(cat $O/coverage/names.txt); do echo "$day $c"; done; done; } | sort -u > $O/asked.txt
  one() { # <day> <coin>: "day coin status bytes"; the key goes to the vendor's host alone, its redirect is a signed link
    local u h loc r
    u="https://api.cryptohftdata.com/v1/download?file=binance_futures/$1/12/$(python3 -c 'import sys,urllib.parse; print(urllib.parse.quote(sys.argv[1]))' "$2")_orderbook.parquet"
    h=$(curl -sS -m 60 --retry 3 -r 0-0 -D - -o /dev/null -H "X-API-Key: $CRYPTOHFTDATA_API_KEY" "$u" | tr -d '\r') || { echo "$1 $2 failed 0"; return; }
    loc=$(sed -n 's/^location: //Ip' <<<"$h")
    if [ -n "$loc" ]; then r=$(curl -sS -m 60 --retry 3 -r 0-0 -D - -o /dev/null "$loc" | tr -d '\r') || { echo "$1 $2 failed 0"; return; }; else r=$h; fi
    echo "$1 $2 $(awk 'toupper($1)~/^HTTP/{s=$2} tolower($1)=="content-range:"{split($3,x,"/"); n=x[2]} END{print s, n+0}' <<<"$r")"
  }
  export -f one; xargs -P 8 -n 2 bash -c 'one "$@"' _ < $O/asked.txt > $O/availability.txt
  awk '{m=substr($1,1,7); n[m]++; st[m" "$3]++; if($3==206){got[m]++; mb[m]+=$4/1048576}}
    END{for(m in n) printf "%s asked %d, present %d, mean %.1f MB\n", m, n[m], got[m], got[m]?mb[m]/got[m]:0; for(k in st) print "  status", k, st[k]}' $O/availability.txt | sort
  wall books ;;
*) exit 2 ;;
esac
du -sh $O | tail -1; echo "free on /data $(free_mb) MB"
