#!/usr/bin/env bash
# Glue: TK-1125 H-507 / PS-1513, blind stage - sequences the Rust binary (universe, fetch, the engine pass of cell 1504 on four grids, the blind table); it computes no number.
# systemd-run --unit=tk1125-bybit-<name> --collect -p MemoryMax=40G bash bybit_run.sh <name> <blocks> <ctx dirs to run: name,name>
#   <name> = the pass directory (nov, rest); <blocks> = key:first:last,...; the engine and the table run over the passes named in the third argument, merged.
# Neither stdout.json nor run.json of the engine (they carry money) is read here or by the table.
set -eu
NAME=$1; BLOCKS=$2; PASSES=$3
P=/data/tk1125/bybit; SHM=/dev/shm/tk1125-bybit; BIN=$P/alpha-wickentry; A=/data/tk1125/all-coins
U=/data/p42-tk621/universe; MAP=/data/tk1125/critic-recheck/bybit-map.json; BN=/data/p42-tk599/tick-store
mkdir -p $P $SHM
free() { f=$(df --output=avail -BG / | tail -1 | tr -dc 0-9); [ "$f" -ge 15 ] || { echo "only $f GB free on /"; exit 1; }; }
peak() { cat /sys/fs/cgroup$(cut -d: -f3 /proc/self/cgroup)/memory.peak 2>/dev/null || echo 0; }
md5sum $BIN; free
[ -s $P/u/symbols.tsv ] || $BIN bybit universe --contracts $U/contracts.csv --map $MAP --out $P/u
if [ ! -s $P/$NAME/files.tsv ]; then
  s=$(date +%s)
  $BIN bybit fetch --symbols $P/u/symbols.tsv --blocks $BLOCKS --out $P/$NAME --store $SHM/store --threads ${THREADS:-4} --cap-gb 16 --min-free-gb 4 > $P/$NAME.fetch.log.tmp 2> $P/$NAME.fetch.err || { tail -5 $P/$NAME.fetch.err; exit 1; }
  mv $P/$NAME.fetch.log.tmp $P/$NAME.fetch.log
  echo "fetch wall $(( $(date +%s) - s )) s store $(du -sh $SHM/store | cut -f1) peak_bytes $(peak)" | tee -a $P/$NAME.fetch.log
fi
cat $P/$NAME.fetch.log; free
# the passes merged: one context a block, the lists concatenated
M=$P/run-$NAME; rm -rf $M; mkdir -p $M/ctx $M/data
ALL=""
for pass in ${PASSES//,/ }; do
  cp -r $P/$pass/ctx/. $M/ctx/
  for f in levels.tsv days.tsv; do
    if [ -s $M/data/$f ]; then tail -n +2 $P/$pass/$f >> $M/data/$f; else cp $P/$pass/$f $M/data/$f; fi
  done
done
# a day both passes read (the day before a block) is one line
(head -1 $M/data/days.tsv; tail -n +2 $M/data/days.tsv | sort -u -t"$(printf '\t')" -k1,1 -k2,2n) > $M/data/days.u && mv $M/data/days.u $M/data/days.tsv
ALL=$(for d in $M/ctx/*/; do k=$(basename $d); case $k in 2026-10) echo "$k:2026-10-01:2026-10-31";; 2026-11) echo "$k:2026-11-01:2026-11-30";; 2026-12) echo "$k:2026-12-01:2026-12-18";; esac; done | paste -sd,)
echo "engine blocks $ALL"
. $A/engine-lock.sh
PRIORITY=research p42_lock_acquire || exit 1
echo "lock taken $(date -u +%T)"
for p in 0 500 250 750; do
  free; O=$M/p$p; mkdir -p $O; s=$(date +%s)
  awk -F'\t' 'NR==1||$1==1504' $A/run/p$p/cells.in > $O/cells.in
  [ "$(wc -l < $O/cells.in)" -eq 2 ]
  $BIN retune run --stage dump-site --cells $O/cells.in --ctx-root $M/ctx --root $SHM/store --blocks $ALL --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 1800 --out $O > $O/stdout.json 2> $O/stderr.log || { grep -iE "error|panic|no such" $O/stderr.log | head -5; exit 1; }
  find $O -maxdepth 1 -type f ! -name fills.tsv ! -name blow-orders.tsv ! -name cells.in ! -name stderr.log -delete
  echo "grid $p wall $(( $(date +%s) - s )) s"
done
p42_lock_release
$BIN bybit blind --dir $M/data --run $M --out $M/tables --symbols $P/u/symbols.tsv --binance-root $BN --binance-days /data/tk1125/blow-elsewhere/days.tsv --binance-run /data/tk1125/thin-window/run-db
du -sh $P $SHM; df -h / | tail -1
echo DONE
