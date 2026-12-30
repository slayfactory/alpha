#!/bin/bash
# Glue: TK-1125 H-641 (`kb/task/TK-1125/double-add.md`), on srv: `alpha-look assembly --add-count` (item 1) or `--add` (item 3) on the
# stored lots of one road, both ranges. Computes nothing. usage: run.sh count | rows <3|4|7> ... | left <3|4|7> ...   (several words = one after another)
# The binary: `BUILD_ON=auto BIN_NAME=alpha-look bash tools/p42/build-srv.sh /tmp/tk1125-add/alpha-look build` from the PC.
# systemd-run --unit=tk1125-add --collect -p Nice=10 -p MemoryMax=24G -p EnvironmentFile=/root/.chft.env bash run.sh rows 3 7
# (the key file is needed by road 3 alone: its books are warmed from the vendor, as `neighbours/chain.sh` does it)
set -euo pipefail
export LC_ALL=C
W=/tmp/tk1125-add; N=/data/tk1125/newdays
NF=$N/2026-02-01_2026-07-31; NO=$N/2026-10-01_2026-12-18-warm
BIN=$W/alpha-look; WARM=$N/alpha-wickentry.b48be59a

# the neighbours' 3 ms lots of one range and a copy of the 4 ms store with the 3 ms exits' and sends' moments added to it
road3() {
  local d=$W/ms3/d23/$1/ms3 b=$W/ms3/store-$1
  [ -f $b.done ] && return 0
  [ -f $d/walk.tsv ] || { mkdir -p $W/ms3; zstd -dcq /box/offload-srv-2026-12-28/tk1125-neighbours-lots.tar.zst | tar -xf - -C $W/ms3 d23/$1/ms3; }
  rm -rf $b; cp -a /tmp/tk1125-po/$1/new4/store $b
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("coin" in h) || !("t_out_ms" in h)) exit 1; next} {k=$h["coin"] OFS $h["t_out_ms"]; if(!(k in seen)){seen[k]=1; print k}}' $d/sn/p*/fills.tsv > $W/ms3/exits-$1.tsv
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("t_order_ms" in h) || !("gone" in h)) exit 1; next} $h["gone"]=="filled"{k=$h["coin"] OFS $h["t_order_ms"]; if(!(k in seen)){seen[k]=1; print k}}' $d/sn/p*/blow-orders.tsv > $W/ms3/sends-$1.tsv
  for l in exits sends; do
    $WARM book warm --list $W/ms3/$l-$1.tsv --store $b --warm-min 90 --threads 6 > $W/ms3/warm-$l-$1.tsv 2> $W/ms3/warm-$l-$1.err || { tail -5 $W/ms3/warm-$l-$1.err; exit 1; }
  done
  ln -sfn $b $d/store
  touch $b.done
}

# the lots' directory of one range (fj | oct) at one road
lots() {
  case $1 in
    4) echo /tmp/tk1125-po/$2/new4 ;;
    7) echo /tmp/tk1125-dt7/$2/new7 ;;
    3) echo $W/ms3/d23/$2/ms3 ;;
  esac
}

read_road() { # <out> <road> <flags...>
  local out=$1 road=$2; shift 2
  mkdir -p $W/$out
  $BIN assembly --range $NF 2026-02-01 2026-07-31 "$(lots $road fj)" 0 0 0 --range $NO 2026-10-01 2026-12-18 "$(lots $road oct)" 0 0 0 \
    --tape /data/p42-tk599/tick-store --threads 3 --flights $road --out $W/$out "$@" > $W/$out/run.log 2>&1 ||
    { tail -5 $W/$out/run.log; exit 1; }
}

case ${1:?count | rows | left} in
  count) read_road count 4 --add-count ;;
  rows)
    shift
    for F in "$@"; do
      s=$(date +%s)
      [ $F = 3 ] && { road3 fj; road3 oct; }
      cell=710$F; [ $F = 4 ] && cell=7101
      read_road rows$F $F --add $F:$cell
      echo "wall rows $F $(($(date +%s) - s)) s"
    done ;;
  left) # item 6: the add with the lot's stop left (its build lies at $W/left/)
    shift
    BIN=$W/left/alpha-look
    for F in "$@"; do
      s=$(date +%s)
      [ $F = 3 ] && { road3 fj; road3 oct; }
      cell=710$F; [ $F = 4 ] && cell=7101
      read_road left$F $F --add left:$F:$cell
      echo "wall left $F $(($(date +%s) - s)) s"
    done ;;
esac
echo DONE
