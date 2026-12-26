#!/bin/bash
# Glue: TK-1125 H-601, the take on a late clock: the engine turn of `life-flight/run.sh` (same binary and context) with live (1504, `bl=w`)
# and the 1 s life at flights 5, 6, 8 ms (`bf` = `ml` = d), cell 1504 at 4 ms as the gate; then per flight `book stop-news` d / d (one
# clock), one walk and `book flight --lots` of `data.sh`, the flights side by side. Computes nothing.
# systemd-run --unit=tk1125-risk-set-late --collect -p MemoryMax=40G -p EnvironmentFile=/root/.chft.env bash late.sh
# Then the reader, a flight d at a time: `alpha-look risk-set --stage late|read --flight-ms d --base c42<d> --life c43<d>` (read: `--stored` none).
set -eu
P=/data/tk1125/risk-set-late; S=/dev/shm/tk1125-risk-set-late
T=/data/tk1125/thin-window; A=/data/tk1125/all-coins; CTX=$T/ctx-db; BIN=/data/tk1125/reject/alpha-wickentry-nr
SITE=/data/tk1125/lev2/bin/alpha-wickentry-site; L=/data/tk1125/line-wait; TICKS=/data/p42-tk599/tick-store
C=/data/tk1125/blow-elsewhere/ctx; ticks="$C/2026-10/ticks.tsv $C/2026-11/ticks.tsv $C/2026-12/ticks.tsv"
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
GRIDS="0 500 250 750"
# cell:life:d of the engine turn
SPEC="4005:w:5 4006:w:6 4008:w:8 4105:1000:5 4106:1000:6 4108:1000:8"
mkdir -p $P $S; cd $P
s=$(date +%s)
wall() { echo "wall $1 $(( $(date +%s) - s )) s"; s=$(date +%s); }
runs() { for p in $GRIDS; do printf '%s ' "$1/p$p"; done; }
if [ ! -s engine.done ]; then
  . $A/engine-lock.sh
  PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
  echo "lock taken $(date -u +%T)"; md5sum $BIN
  for p in $GRIDS; do
    O=$P/run/p$p; mkdir -p $O
    awk -F'\t' -v spec="$SPEC" 'BEGIN{OFS="\t"} NR==1{print} $1==1504{print; row=$0; n=split(spec, c, " ");
      for(i=1;i<=n;i++){split(c[i],x,":"); $0=row; k=$3; q=$4;
        if(x[2]!="w"){a=sub(/;bl=w;/, ";bl=" x[2] ";", k)+sub(/;bl=w;/, ";bl=" x[2] ";", q); if(a!=2) exit 1}
        a=sub(/;bf=4;/, ";bf=" x[3] ";", k)+sub(/;ml=4;/, ";ml=" x[3] ";", k)+sub(/;bf=4;/, ";bf=" x[3] ";", q)+sub(/;ml=4;/, ";ml=" x[3] ";", q); if(a!=4) exit 1
        $1=x[1]; $3=k; $4=q; $7="rsl-bl" x[2] "-" x[3] "ms"; print}}' $A/run/p$p/cells.in > $O/cells.in
    [ "$(wc -l < $O/cells.in)" -eq 8 ]
    $BIN retune run --stage dump-site --cells $O/cells.in --ctx-root $CTX --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 1800 --out $O > $O/stdout.json 2> $O/stderr.log || { tail -5 $O/stderr.log; exit 1; }
    find $O -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name macd-shape.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
    a=$(awk -F'\t' 'NR==1||$1==1504' $O/fills.tsv | md5sum | cut -c1-32); b=$(md5sum < $T/run-db/p$p/fills.tsv | cut -c1-32)
    echo "grid $p gate1504 $([ $a = $b ] && echo equal || echo DIFFER) lots $(awk -F'\t' 'NR>1{c[$1]++} END{for(k in c)printf "%s:%d ", k, c[k]}' $O/fills.tsv)"
    [ $a = $b ]
    wall "engine grid $p"
  done
  p42_lock_release
  echo 1 > engine.done
fi
# the one-clock copies, a flight at a time: live 42dd, the 1 s life 43dd
for d in 5 6 8; do
  l=$((4000 + d)); o=$((4100 + d))
  for p in $GRIDS; do
    mkdir -p $S/in$d/p$p
    for f in fills.tsv blow-orders.tsv rr-lots.tsv cells.tsv fills-parts.tsv macd-shape.tsv; do
      awk -F'\t' -v l=$l -v o=$o 'NR==1{for(i=1;i<=NF;i++) if($i=="cell") c=i; if(!c) c=1; print; next} $c==l||$c==o' $P/run/p$p/$f > $S/in$d/p$p/$f
    done
  done
  rm -rf $S/sn$d
  $BIN book stop-news --run $(runs $S/in$d) --cell $((4200 + d)):$l:$d:$d --cell $((4300 + d)):$o:$d:$d --ticks $TICKS --out $S/sn$d --threads 6 > stop-news-$d.tsv
  cat stop-news-$d.tsv
  for cell in $((4200 + d)) $((4300 + d)); do
    src=$((cell - 200))
    for p in $GRIDS; do
      O=$S/x$cell/p$p; mkdir -p $O
      for f in fills.tsv blow-orders.tsv cells.tsv; do
        awk -F'\t' -v c0=$cell 'NR==1{for(i=1;i<=NF;i++) if($i=="cell") c=i; if(!c) c=1; print; next} $c==c0' $S/sn$d/p$p/$f > $O/$f
      done
      cp $S/sn$d/p$p/fills-parts.tsv $O/
      # `stop-news` writes neither of these: the source cell's rows under the new id
      for f in rr-lots.tsv macd-shape.tsv; do
        awk -F'\t' -v s=$src -v c0=$cell 'BEGIN{OFS="\t"} NR==1{print; next} $1==s{$1=c0; print}' $S/in$d/p$p/$f > $O/$f
      done
    done
  done
  rm -rf $S/in$d $S/sn$d
  wall "stop-news $d"
done
awk -F'\t' 'BEGIN{OFS="\t"} {print} $1==1504{split("4205 4206 4208 4305 4306 4308", c, " "); for(i=1;i<=6;i++){$1=c[i]; print}}' $T/names.tsv > names.tsv
base=""; for p in $GRIDS; do base="$base $L/run/p$p"; done
# one walk over the three flights: the store is the week book's (the hours of these lots are there), so it takes on almost nothing;
# three walks over their own copies of the bare store filled /dev/shm on 27.12
store=$S/store; rm -rf $store; cp -as /data/tk1125/week1225/bstore $store
fills=""; for d in 5 6 8; do for cell in $((4200 + d)) $((4300 + d)); do for r in $(runs $S/x$cell); do fills="$fills $r/fills.tsv"; done; done; done
$SITE book walk --beyond-after --fills $fills --store $store --threads 6 --out $S/walk.tsv > walk.summary 2> walk.err &
w=$!
while kill -0 $w 2>/dev/null; do
  have=$(du -sm $S | cut -f1); [ $have -lt 1200 ] || { kill $w; echo "stopped: my scratch $have MB"; exit 1; }
  sleep 3
done
wait $w || { tail -20 walk.err; exit 1; }
echo "walk rows $(( $(wc -l < $S/walk.tsv) - 1 )), scratch $(du -sm $S | cut -f1) MB"
wall walk
flight() { # <d>
  d=$1
  for cell in $((4200 + d)) $((4300 + d)); do
    D=$P/c$cell; mkdir -p $D
    $SITE book flight --run $(runs $S/x$cell) --walk $S/walk.tsv --base-run $base --base-walk $L/walk.tsv --names $P/names.tsv --store $store --threads 2 --out $D/flight \
      --lots-cell $cell --lots $D --beyond-after --lots-own --lots-ticks $ticks --lots-step-under 1 --buying-power 1000000000 > $D/flight.log 2> $D/flight.err || { tail -5 $D/flight.err; return 1; }
    echo "c$cell lots $(( $(wc -l < $D/lots.tsv) - 1 ))"
    i=0; for r in $(runs $S/x$cell); do mkdir -p $D/runs/p$i; cp $r/blow-orders.tsv $r/rr-lots.tsv $D/runs/p$i/; i=$((i + 1)); done
  done
  echo "flight $d done"
}
pids=""
for d in 5 6 8; do flight $d > flight-$d.out 2>&1 & pids="$pids $!"; done
for x in $pids; do wait $x || { tail -5 flight-*.out; exit 1; }; done
cat flight-5.out flight-6.out flight-8.out
wall "walks + flights"
rm -rf $S
du -sh $P; df -h /data /dev/shm | tail -2
echo DONE
