#!/bin/bash
# Glue: TK-1125 `kb/task/TK-1125/robot-room.md`, srv: the sent-orders tables of the four blocks (the reader, `--sends`) from the
# stored order lists, and the rows (`alpha-rows`). Computes nothing: the programs do. No engine pass.
# Inputs: the engine's order lists of 4 ms (`blow-orders.tsv`, cells 8504 / 8704): February - July and October in
# /tmp/tk1125-dset, the 72 days in box:offload-srv-2026-12-30/tk1125-double-days-lots.tar.zst; the lots' tables in
# box:offload-srv-2026-12-30/tk1125-double-days-tables/.
# usage: run.sh <get|sends|rows>...
set -euo pipefail
export LC_ALL=C
W=/tmp/tk1125-room; R=$W/tgt/release
BOX="rclone --config /etc/rclone/box.conf"
DSET=/tmp/tk1125-dset; DD=$W/dd; T=$W/tables; O=$W/out
TICKS=/data/p42-tk599/tick-store; DAY=/dev/shm/tk1125-day29
ND=/data/tk1125/newdays

get() {
  mkdir -p $W/box $DD $T
  $BOX copy box:offload-srv-2026-12-30/tk1125-double-days-lots.tar.zst $W/box/
  tar -I zstd -xf $W/box/tk1125-double-days-lots.tar.zst -C $DD --wildcards '*/v/sn/p*/blow-orders.tsv'
  $BOX copy box:offload-srv-2026-12-30/tk1125-double-days-tables/ $T/
  (cd $T && sha256sum -c --quiet SHA256SUMS)
  rm -f $T/*-3ms.* $T/*-6ms.* $T/*-8ms.* $T/SHA256SUMS
}

one() { # <range dir> <from> <to> <work dir of sn/> <tick store> [minute bars, else the full history's]
  local s=$(date +%s)
  $R/alpha-look assembly --range $1 $2 $3 $4 0 0 0 --sends --stick-cells 4:8504:8704 --tape $5 ${6:+--bars $6} --threads 4 --out $T \
    > $W/sends-$2.log 2>&1 || { tail -20 $W/sends-$2.log; exit 1; }
  grep -E '^sends' $W/sends-$2.log
  echo "wall sends $2 $(( $(date +%s) - s )) s"
}

sends() {
  one $ND/2026-02-01_2026-07-31 2026-02-01 2026-07-31 $DSET/fj/v $TICKS
  one $ND/2026-10-01_2026-12-18-warm 2026-10-01 2026-12-18 $DSET/oct/v $TICKS
  one /data/tk1125/augsep 2026-08-01 2026-09-30 $DD/as/v $TICKS
  one $DAY/range 2026-12-19 2026-12-29 $DD/dec/v $DAY/store $DAY/m42
}

# the rows of `rows` on a set of ranges: <out name> <--one-deposit or nothing> <range from>...
on() {
  local name=$1 one=$2; shift 2
  local files= f
  for f in "$@"; do files="$files $(ls $T/lots-${f}_*-4ms.tsv.zst $T/sends-${f}_*-4ms.tsv.zst)"; done
  local s=$(date +%s)
  $R/alpha-rows --threads 2 --extra $one --rows $W/rows $files > $O/$name.tsv 2> $O/$name.err || { tail -20 $O/$name.err; exit 1; }
  echo "wall rows $name $(( $(date +%s) - s )) s"
}

rows() {
  mkdir -p $O
  # February - July and 1 October - 18 December, a range each
  on seen "" 2026-02-01 2026-10-01
  # the 72 days on one deposit, then every day from 1 February to 29 December on one
  on days72 --one-deposit 2026-08-01 2026-12-19
  on year --one-deposit 2026-02-01 2026-08-01 2026-10-01 2026-12-19
}

for x in "$@"; do $x; done
