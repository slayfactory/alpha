#!/bin/bash
# Glue: TK-1125 H-528 (PS-1531 and amendment 1), the engine turn: cell 1504, 8 copies with `hd=<ms>` (the order leaves that long after the
# bounce; cell 3000 + ms) and 11 copies with the network's delay in `bf` / `ml` on four grids, context thin-window/ctx-db, as delay/run.sh. Gate: 1504 = thin-window/run-db byte for byte. The pass
# writes into /dev/shm; fills, lots and tables alone are copied to `/`. Computes nothing.
# GRIDS picks the grids; KEEP=/dev/shm/... keeps them off `/` when it stands under the 15 GB floor (nothing is added to `/` then).
# systemd-run --unit=tk1125-hold --collect -p MemoryMax=40G -p CPUWeight=1000 bash /data/tk1125/hold/run.sh
set -eu
P=/data/tk1125/hold; T=/data/tk1125/thin-window; A=/data/tk1125/all-coins; CTX=$T/ctx-db; BIN=$P/alpha-wickentry-hd; S=/dev/shm/tk1125-hold
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
HOLDS="16 50 100 250 500 1000 2000 5000"
# cell:bf:ml, the network's delay (amendment 1): the stored 8 - 40 ms cells of PS-1518 anew, 60 - 500 ms, one leg at 100 ms
NET="1808:8:8 1812:12:12 1820:20:20 1840:40:40 9060:60:60 9100:100:100 9200:200:200 9300:300:300 9500:500:500 9601:100:4 9602:4:100"
GRIDS=${GRIDS:-0 500 250 750}; KEEP=${KEEP:-$P/run}
cd $P
. $A/engine-lock.sh
PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
echo "lock taken $(date -u +%T)"; md5sum $BIN
rm -rf $S
for p in $GRIDS; do
  free=$(df --output=avail -BG / | tail -1 | tr -dc 0-9)
  case $KEEP in /dev/shm/*) ;; *) [ "$free" -ge 15 ] || { echo "only $free GB free"; exit 1; } ;; esac
  O=$S/p$p; mkdir -p $O $KEEP/p$p; s=$(date +%s)
  awk -F'\t' -v holds="$HOLDS" -v net="$NET" 'BEGIN{OFS="\t"} NR==1{print} $1==1504{print; row=$0; n=split(holds, h, " ");
    for(i=1;i<=n;i++){$0=row; $1=3000+h[i]; $3=$3";hd="h[i]; $4=$4";hd="h[i]; $7="hold-" h[i]; print}
    m=split(net, c, " "); for(i=1;i<=m;i++){split(c[i],x,":"); $0=row; k=$3; a=sub(/;bf=4;/, ";bf=" x[2] ";", k); b=sub(/;ml=4;/, ";ml=" x[3] ";", k);
      q=$4; a+=sub(/;bf=4;/, ";bf=" x[2] ";", q); b+=sub(/;ml=4;/, ";ml=" x[3] ";", q);
      if(a!=2||b!=2) exit 1; $1=x[1]; $3=k; $4=q; $7="net-" x[2] "-" x[3]; print}}' $A/run/p$p/cells.in > $O/cells.in
  [ "$(wc -l < $O/cells.in)" -eq 21 ]
  $BIN retune run --stage dump-site --cells $O/cells.in --ctx-root $CTX --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 1800 --out $O > $O/stdout.json 2> $O/stderr.log || { tail -5 $O/stderr.log; exit 1; }
  for f in fills.tsv fills-parts.tsv fills-cap.tsv blow-orders.tsv rr-lots.tsv run.json cells.tsv cells.in stderr.log; do
    [ ! -e $O/$f ] || cp $O/$f $KEEP/p$p/
  done
  raw=$(du -sm $O | cut -f1); rm -rf $O; O=$KEEP/p$p
  echo "grid $p wall $(( $(date +%s) - s )) s shm $raw MB kept $(du -sm $O | cut -f1) MB lots $(awk -F'\t' 'NR>1{c[$1]++} END{for(k in c)printf "%s:%d ", k, c[k]}' $O/fills.tsv)"
  a=$(awk -F'\t' 'NR==1||$1==1504' $O/fills.tsv | md5sum | cut -c1-32); b=$(md5sum < $T/run-db/p$p/fills.tsv | cut -c1-32)
  echo "grid $p gate1504 $([ $a = $b ] && echo equal || echo DIFFER) rows $(awk -F'\t' '$1==1504' $O/fills.tsv | wc -l) of $(awk -F'\t' '$1==1504' $T/run-db/p$p/fills.tsv | wc -l)"
  for c in 1808 1812 1820 1840; do
    a=$(awk -F'\t' -v c=$c '$1==c' $O/fills.tsv | cut -f2- | md5sum | cut -c1-32)
    b=$(awk -F'\t' -v c=$c '$1==c' /data/tk1125/delay/run/p$p/fills.tsv | cut -f2- | md5sum | cut -c1-32)
    echo "grid $p gate$c $([ $a = $b ] && echo equal || echo DIFFER)"
  done
done
p42_lock_release
rm -rf $S
du -sh $P; df -h / | tail -1
echo DONE
