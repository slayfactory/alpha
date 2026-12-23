#!/usr/bin/env bash
# Glue: TK-1125 H-511 / PS-1519 - sequences the Rust binary (`bybit venue-*`) and the engine pass of November again for `rr-lots.tsv`, which
# the blind stage's script removed; it computes no number.
# systemd-run --unit=tk1125-byvenue-<step> --collect -p MemoryMax=12G -p CPUQuota=300% bash bybit_venue.sh <step>
#   <step> = engine | lots | books | price | read
set -eu
STEP=$1
P=/data/tk1125/bybit; V=/data/tk1125/bybit-venue; SHM=/dev/shm/tk1125-byvenue; STORE=/dev/shm/tk1125-bybit/store
BIN=$V/alpha-wickentry; OLD=$P/alpha-wickentry.5d2d228b; A=/data/tk1125/all-coins; M=$P/run-nov; R=$V/run
mkdir -p $V $SHM/raw
free() { f=$(df --output=avail -BG / | tail -1 | tr -dc 0-9); [ "$f" -ge 15 ] || { echo "only $f GB free on /"; exit 1; }; }
free
case $STEP in
engine)
  . $A/engine-lock.sh
  PRIORITY=research p42_lock_acquire || exit 1
  echo "lock taken $(date -u +%T)"; md5sum $OLD
  for p in 0 500 250 750; do
    free; O=$R/p$p; mkdir -p $O
    cp $M/p$p/cells.in $O/cells.in
    $OLD retune run --stage dump-site --cells $O/cells.in --ctx-root $M/ctx --root $STORE --blocks 2026-11:2026-11-01:2026-11-30 --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 1800 --out $O > $O/stdout.json 2> $O/stderr.log || { grep -iE "error|panic|no such" $O/stderr.log | head -5; exit 1; }
    find $O -maxdepth 1 -type f ! -name fills.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name cells.in ! -name stderr.log -delete
    cmp $O/fills.tsv $M/p$p/fills.tsv && cmp $O/blow-orders.tsv $M/p$p/blow-orders.tsv && echo "grid $p: fills and orders byte-equal to the stored pass"
  done
  p42_lock_release ;;
lots)
  $BIN bybit venue-lots --run $R --days $M/data/days.tsv --tape $STORE --out $V/lots.tsv ;;
books)
  set -a; . /root/.chft.env; set +a
  s=$(date +%s)
  $BIN bybit venue-books --lots $V/lots.tsv --raw $SHM/raw ${2:-}
  echo "books wall $(( $(date +%s) - s )) s, $(du -sh $SHM/raw | cut -f1)" ;;
price)
  $BIN bybit venue-price --lots $V/lots.tsv --raw $SHM/raw --tape $STORE --out $V/prices.tsv ${2:-} ;;
read)
  $BIN bybit venue-read --lots $V/lots.tsv --prices $V/prices.tsv --binance /data/tk1125/thin-window --symbols $P/u2/symbols.tsv --levels $M/data --days $M/data/days.tsv --binance-root /data/p42-tk599/tick-store --binance-days /data/tk1125/blow-elsewhere/days.tsv --tape $STORE --out $V/tables ;;
*) echo "unknown step $STEP"; exit 1 ;;
esac
md5sum $BIN
du -sh $V $SHM; df -h / | tail -1
echo DONE
