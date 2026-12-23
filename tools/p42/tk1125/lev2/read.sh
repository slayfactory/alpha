#!/bin/sh
# Glue: TK-1125 leverage 2 and reinvestment, the walk and the stored reader `book flight --lots` over the passes of run.sh, as site-step:
# the price steps under 0.01 % only, our own side's exit price. Four books: f1 / f2 = the engine's sizes on a 500 $ deposit with 500 / 1 000 $
# of buying power; r1 / r2 = the sizes follow the deposit (`--reinvest-lev`), walked again until no size moves by more than 1 $. `gate` =
# `--reinvest-frozen` at leverage 1, which must give the engine's sizes back. Computes nothing. A later round walks only the lots whose size
# is more than 1 $ away from the size it was last walked at, and r1 / r2 run side by side (3 threads each). OUT = the output dir (default out).
# systemd-run --unit=tk1125-lev2-read --collect -p MemoryMax=24G -p CPUQuota=300% -p EnvironmentFile=/root/.chft.env sh /data/tk1125/lev2/read.sh
set -eu
P=/data/tk1125/lev2; T=/data/tk1125/thin-window; L=/data/tk1125/line-wait; BIN=$P/bin/alpha-wickentry; S=/dev/shm/tk1125-lev2-store
cd $P
O=${OUT:-out}
rm -rf $S $O
cp -as /data/tk1125/book-store $S
printf 'AKEUSDT\t1793897997398\n' > arrival.tsv
$BIN book store --list arrival.tsv --store $S --threads 2 --streams 1
# the step filter reads the day before itself, so it takes the own-day tick files (ctx-db holds them already shifted)
C=/data/tk1125/blow-elsewhere/ctx
ticks="$C/2026-10/ticks.tsv $C/2026-11/ticks.tsv $C/2026-12/ticks.tsv"
base=""
for p in 0 500 250 750; do base="$base $L/run/p$p"; done
# one walk and one reading: $1 = out dir, $2 = the four run dirs, rest = the reader's own flags
read_() {
  D=$1; runs=$2; shift 2
  mkdir -p $D
  fills=""
  for r in $runs; do fills="$fills $r/fills.tsv"; done
  if [ -z "${PREV:-}" ]; then
    $BIN book walk --fills $fills --store $S --threads 3 --out $D/walk.tsv > $D/walk.summary 2> $D/walk.err || { tail -20 $D/walk.err; exit 1; }
  else
    again "$D" $fills
  fi
  $BIN book flight --run $runs --walk $D/walk.tsv --base-run $base --base-walk $L/walk.tsv --names $T/names.tsv --store $S --threads 3 --out $D/flight \
    --lots-cell 1504 --lots $D --lots-own --lots-step-under 0.0001 --lots-ticks $ticks "$@" > $D/flight.log 2> $D/flight.err || { tail -5 $D/flight.err; exit 1; }
}
# $1 = out dir, then the four fills.tsv: walk the lots that moved since PREV (a walk.tsv; its `notional_usd` is the size walked) and put them
# into it. A row's key is (file, phase, job, coin, pos, lot, side, fill time)
again() {
  D=$1; shift
  n=0; sub=""
  for f in "$@"; do
    [ "$(cat ${f%fills.tsv}fills-parts.tsv 2>/dev/null | wc -l)" -le 1 ] || { echo "$f: lots in parts, the subset walk does not carry them"; exit 4; }
    mkdir -p $D/moved/$n
    awk -F'\t' -v n=$n '
      FNR==1 { delete c; for (i=1;i<=NF;i++) c[$i]=i; if (NR!=1) print; next }
      NR==FNR { if ($c["file"]==n) was[$c["phase"],$c["job"],$c["coin"],$c["pos"],$c["lot"],$c["sd"],$c["t_in_ms"]]=$c["notional_usd"]; next }
      { k=$c["phase"] SUBSEP $c["job"] SUBSEP $c["coin"] SUBSEP $c["pos"] SUBSEP $c["lot"] SUBSEP $c["sd"] SUBSEP $c["t_in_ms"]
        d=$c["size_usd"]-was[k]; if (!(k in was) || d>1 || d<-1) print }' $PREV $f > $D/moved/$n/fills.tsv
    sub="$sub $D/moved/$n/fills.tsv"; n=$((n + 1))
  done
  moved=$(cat $sub | grep -vc "^cell" || true)
  echo "$D walks $moved of $(( $(wc -l < $PREV) - 1 )) lots"
  if [ "$moved" = 0 ]; then cp $PREV $D/walk.tsv; return; fi
  $BIN book walk --fills $sub --store $S --threads 3 --out $D/moved/walk.tsv > $D/walk.summary 2> $D/walk.err || { tail -20 $D/walk.err; exit 1; }
  awk -F'\t' 'FNR==1 { delete c; for (i=1;i<=NF;i++) c[$i]=i; if (NR==1) head=$0; else if ($0!=head) exit 3; if (NR!=FNR) print; next }
    { k=$c["file"] SUBSEP $c["phase"] SUBSEP $c["job"] SUBSEP $c["coin"] SUBSEP $c["pos"] SUBSEP $c["lot"] SUBSEP $c["sd"] SUBSEP $c["t_in_ms"] }
    NR==FNR { new[k]=$0; next }
    { print (k in new) ? new[k] : $0 }' $D/moved/walk.tsv $PREV > $D/walk.tsv
}
runs_of() { echo "$P/x$1/p0 $P/x$1/p500 $P/x$1/p250 $P/x$1/p750"; }
for name in f1 f2; do
  lev=${name#f}; s=$(date +%s)
  read_ $O/$name "$(runs_of $lev)" --buying-power $((500 * lev))
  echo "$name wall $(( $(date +%s) - s )) s"
done
read_ $O/gate "$(runs_of 1)" --reinvest-lev 1 --reinvest-frozen
echo "gate $(grep -h 'largest move' $O/gate/flight.log)"
rein() (
  name=$1
  lev=${name#r}; runs=$(runs_of $lev); k=0; s=$(date +%s)
  while :; do
    D=$O/$name/k$k
    read_ $D "$runs" --reinvest-lev $lev
    PREV=$D/walk.tsv
    moved=$(grep -h 'largest move' $D/flight.log | awk '{print $(NF-1)}')
    echo "$name round $k largest move $moved \$"
    if awk -v m="$moved" 'BEGIN{exit !(m<=1)}'; then break; fi
    [ $k -lt 15 ] || { echo "$name does not settle"; exit 1; }
    next=""; n=0
    for r in $runs; do
      for f in blow-orders.tsv rr-lots.tsv fills-cap.tsv; do ln -sfn $(readlink -f $r/$f) $D/next/$n/$f; done
      next="$next $P/$D/next/$n"; n=$((n + 1))
    done
    runs=$next; k=$((k + 1))
  done
  rm -rf $O/$name/last; cp -r $O/$name/k$k $O/$name/last
  echo "$name rounds $((k + 1)) wall $(( $(date +%s) - s )) s"
)
s=$(date +%s)
rein r1 > $O-r1.log 2>&1 & p1=$!
rein r2 > $O-r2.log 2>&1 & p2=$!
wait $p1 || { cat $O-r1.log; exit 1; }
wait $p2 || { cat $O-r2.log; exit 1; }
cat $O-r1.log $O-r2.log
echo "r1 + r2 wall $(( $(date +%s) - s )) s"
rm -rf $S
du -sh $P; df -h / | tail -1
echo DONE
