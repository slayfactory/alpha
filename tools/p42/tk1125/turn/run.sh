#!/bin/bash
# Glue: TK-1125 (PS-1524), the engine turn of the S2 cell: cell 1504 (the key off), its copies with `bh=1` (1951, S1) and `bh=2` (1952) on four
# grids with the contexts of the step of the day before (thin-window/ctx-db); the gates (1504 = thin-window/run-db byte for byte, 1951 and 1504 =
# the stored S1 run quiet/run byte for byte), the blind part (`book turn` without --walk: no $) and the second reading of every hold by the
# critic's own MACD (critic-recheck/hold, built into $P/hold with its own target). Computes nothing itself.
# BIN=... systemd-run --unit=tk1125-quiet2 --collect -p MemoryMax=40G bash /data/tk1125/quiet2/run.sh
set -eu
P=/data/tk1125/quiet2; S1=/data/tk1125/quiet; T=/data/tk1125/thin-window; A=/data/tk1125/all-coins; CTX=$T/ctx-db; BIN=${BIN:?the md5-named binary}
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
cd $P
mkdir -p blind
. $A/engine-lock.sh
PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
echo "lock taken $(date -u +%T)"; md5sum $BIN; df -h / | tail -1
for p in 0 500 250 750; do
  free=$(df --output=avail -BG / | tail -1 | tr -dc 0-9); [ "$free" -ge 15 ] || { echo "only $free GB free"; exit 1; }
  O=$P/run/p$p; mkdir -p $O; s=$(date +%s)
  awk -F'\t' 'BEGIN{OFS="\t"} NR==1{print} $1==1504{print; row=$0; base=$3
    $0=row; $1=1951; $3=base ";bh=1"; $7="quiet-state"; print
    $0=row; $1=1952; $3=base ";bh=2"; $7="turn-state"; print}' $A/run/p$p/cells.in > $O/cells.in
  [ "$(wc -l < $O/cells.in)" -eq 4 ]
  $BIN retune run --stage dump-site --cells $O/cells.in --ctx-root $CTX --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 1800 --out $O > $O/stdout.json 2> $O/stderr.log &
  e=$!; low=999
  while kill -0 $e 2>/dev/null; do
    free=$(df --output=avail -BG / | tail -1 | tr -dc 0-9); [ "$free" -lt "$low" ] && low=$free
    if [ "$free" -lt 15 ]; then kill $e; echo "stopped: $free GB free"; exit 1; fi
    sleep 2
  done
  wait $e || { tail -5 $O/stderr.log; exit 1; }
  find $O -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
  echo "grid $p wall $(( $(date +%s) - s )) s kept $(du -sm $O | cut -f1) MB low $low GB lots $(awk -F'\t' 'NR>1{c[$1]++} END{for(k in c)printf "%s:%d ", k, c[k]}' $O/fills.tsv)"
  a=$(awk -F'\t' 'NR==1||$1==1504' $O/fills.tsv | md5sum | cut -c1-32); b=$(md5sum < $T/run-db/p$p/fills.tsv | cut -c1-32)
  echo "grid $p gate_off_1504 $([ $a = $b ] && echo equal || echo DIFFER) rows $(awk -F'\t' '$1==1504' $O/fills.tsv | wc -l) of $(awk -F'\t' '$1==1504' $T/run-db/p$p/fills.tsv | wc -l)"
  for c in 1504 1951; do
    for f in fills.tsv blow-orders.tsv rr-lots.tsv; do
      a=$(awk -F'\t' -v c=$c 'NR==1||$1==c' $O/$f | md5sum | cut -c1-32); b=$(awk -F'\t' -v c=$c 'NR==1||$1==c' $S1/run/p$p/$f | md5sum | cut -c1-32)
      echo "grid $p gate_s1_run $c $f $([ $a = $b ] && echo equal || echo DIFFER) rows $(awk -F'\t' -v c=$c '$1==c' $O/$f | wc -l)"
    done
  done
done
p42_lock_release
s=$(date +%s)
$BIN book turn --run run/p0 run/p500 run/p250 run/p750 --days /data/tk1125/blow-elsewhere/days.tsv --out blind
# the second reading of every hold after a stop: the critic's own EMAs over the tick store; its column 2 is the turn bar's end (-1 = none in an hour)
H=$P/hold
tail -n +2 blind/turn-holds.tsv > holds.in
for i in 0 1 2 3; do $H holds.in own 4 $i & done; wait
cat own.0 own.1 own.2 own.3 > own.tsv; rm -f own.[0-3]
awk -F'\t' 'NR==FNR{t2[$1]=$2; next} {n++; if(!($1 in t2)){miss++; next} t=t2[$1]; x=$5; if(t<0){never++; next} want=(t>x?t:x)+4; if($8==want) ok++; else {bad++; if(bad<=10) print "differs", $0, "own_turn", t > "/dev/stderr"}}
  END{printf "holds %d equal %d differ %d no_turn_in_an_hour %d no_day_in_my_reading %d\n", n, ok, bad, never, miss}' own.tsv holds.in | tee blind/turn-own-check.txt
rm -f holds.in own.tsv
echo "blind wall $(( $(date +%s) - s )) s"
du -sh $P; df -h / | tail -1
echo DONE
