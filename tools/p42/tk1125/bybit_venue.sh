#!/usr/bin/env bash
# Glue: TK-1125 H-511 / PS-1519 stage 2 (1 October - 18 December) - sequences the Rust binary (`bybit fetch / blind / venue-*`) and the engine pass
# of cell 1504 on four grids, at 4 ms and at 8 ms (page row 5); it computes no number. Stage 1's steps: this file at ffceb75b2.
# systemd-run --unit=tk1125-byvenue-<step> --collect -p MemoryMax=12G -p CPUQuota=300% bash bybit_venue.sh <step>
#   <step> = fetch | engine [8] | lots [8] | books [8] | price [8] | read
#   | alone (H-527 / PS-1530: stored lots and prices, Binance's stored blow list; its own binary)
set -eu
STEP=$1; MS=${2:-4}
P=/data/tk1125/bybit; V=/data/tk1125/bybit-venue; SHM=/dev/shm/tk1125-byvenue; STORE=/dev/shm/tk1125-bybit2/store
BIN=$V/alpha-wickentry; OLD=$P/alpha-wickentry.5d2d228b; A=/data/tk1125/all-coins; F=$V/all; M=$V/run-all; R=$V/run2-$MS
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
L=$V/lots2-$MS.tsv; X=$V/prices2-$MS.tsv
mkdir -p $V $SHM/raw $STORE
free() { f=$(df --output=avail -BG / | tail -1 | tr -dc 0-9); [ "$f" -ge 15 ] || { echo "only $f GB free on /"; exit 1; }; }
peak() { cat /sys/fs/cgroup$(cut -d: -f3 /proc/self/cgroup)/memory.peak 2>/dev/null || echo 0; }
floor() { [ "$(df --output=avail -BG / | tail -1 | tr -dc 0-9)" -ge 15 ]; }
[ $STEP = fetch ] || free
case $STEP in
fetch)
  # the one-minute candle cache is grown in memory: nothing of it lands on / (a build beside takes / under the floor and back)
  C=/dev/shm/tk1125-bybit2/candles; mkdir -p $C; cp -rn $P/candles/. $C/
  for i in $(seq 90); do floor && break; sleep 60; done; free
  set -a; . /root/.chft.env; set +a
  s=$(date +%s)
  $BIN bybit fetch --symbols $P/u2/symbols.tsv --blocks $BLOCKS --out $F --store $STORE --candles $C --cache $SHM/sample --threads 16 --cap-gb 12 --min-free-gb 4 --read-days 2026-10-01:2026-12-18 --minutes-with-coins
  echo "fetch wall $(( $(date +%s) - s )) s store $(du -sh $STORE | cut -f1) peak_bytes $(peak)"; free ;;
engine)
  if [ $MS = 4 ]; then
    rm -rf $M; mkdir -p $M/data; cp -r $F/ctx $M/ctx
    cp $F/levels.tsv $F/days.tsv $F/minutes.tsv $F/no-candles.txt $M/data/
  fi
  . $A/engine-lock.sh
  PRIORITY=research p42_lock_acquire || exit 1
  echo "lock taken $(date -u +%T)"; md5sum $OLD
  for p in 0 500 250 750; do
    free; O=$R/p$p; mkdir -p $O; s=$(date +%s)
    awk -F'\t' 'NR==1||$1==1504' $A/run/p$p/cells.in | sed "s/;bf=4;/;bf=$MS;/g; s/;ml=4;/;ml=$MS;/g" > $O/cells.in
    [ "$(wc -l < $O/cells.in)" -eq 2 ] && grep -q ";bf=$MS;" $O/cells.in && grep -q ";ml=$MS;" $O/cells.in
    $OLD retune run --stage dump-site --cells $O/cells.in --ctx-root $M/ctx --root $STORE --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 1800 --out $O > $O/stdout.json 2> $O/stderr.log || { grep -iE "error|panic|no such" $O/stderr.log | head -5; exit 1; }
    find $O -maxdepth 1 -type f ! -name fills.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name cells.in ! -name stderr.log -delete
    echo "grid $p wall $(( $(date +%s) - s )) s"
  done
  p42_lock_release
  [ $MS = 4 ] && $BIN bybit blind --dir $M/data --run $R --out $M/tables --symbols $P/u2/symbols.tsv --binance-root /data/p42-tk599/tick-store --binance-days /data/tk1125/blow-elsewhere/days.tsv --binance-run /data/tk1125/thin-window/run-db ;;
lots)
  $BIN bybit venue-lots --run $R --days $M/data/days.tsv --tape $STORE --out $L --lat-ms $MS ;;
books)
  set -a; . /root/.chft.env; set +a
  s=$(date +%s)
  $BIN bybit venue-books --lots $L --raw $SHM/raw
  echo "books wall $(( $(date +%s) - s )) s, $(du -sh $SHM/raw | cut -f1)" ;;
price)
  $BIN bybit venue-price --lots $L --raw $SHM/raw --tape $STORE --out $X ;;
read)
  $BIN bybit venue-read --lots $V/lots2-4.tsv --prices $V/prices2-4.tsv --lots8 $V/lots2-8.tsv --prices8 $V/prices2-8.tsv --ake /data/bybit-tape/raw/AKEUSDT/AKEUSDT2026-11-13.csv.gz --binance /data/tk1125/thin-window --symbols $P/u2/symbols.tsv --levels $M/data --days $M/data/days.tsv --binance-root /data/p42-tk599/tick-store --binance-days /data/tk1125/blow-elsewhere/days.tsv --tape $STORE --out $V/tables2 ;;
alone)
  BIN=$V/alpha-wickentry-alone; s=$(date +%s)
  $BIN bybit alone --lots $V/lots2-4.tsv --prices $V/prices2-4.tsv --binance /data/tk1125/thin-window --symbols $P/u2/symbols.tsv --binance-root /data/p42-tk599/tick-store --out $V/alone --threads 4
  echo "alone wall $(( $(date +%s) - s )) s peak_bytes $(peak)" ;;
*) echo "unknown step $STEP"; exit 1 ;;
esac
md5sum $BIN
du -sh $V $SHM; df -h / | tail -1
echo DONE
