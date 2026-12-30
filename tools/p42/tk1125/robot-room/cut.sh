#!/bin/bash
# Glue: TK-1125 `kb/task/TK-1125/robot-room.md`, the re-read of gate 1, srv: the same rows with every UNFILLED list order of the
# sent-orders tables held at the book rule's mean cut of the filled lots (S 0.752, version 4 0.885; still coins untouched).
# A bound beside the reading, not the reading. Rewrites one column of a copy of the tables; alpha-rows computes. No engine pass.
set -euo pipefail
export LC_ALL=C
W=/tmp/tk1125-room; T=$W/tables; C=$W/cut
mkdir -p $C
for f in $T/sends-*-4ms.tsv.zst; do
  zstd -dcq $f | awk -F'\t' -v OFS='\t' 'NF==10 && $8==0 && $9==0 && $1=="s" {$10=$10*0.752} NF==10 && $8==0 && $9==0 && $1=="v4" {$10=$10*0.885} {print}' \
    | zstd -qf -o $C/$(basename $f)
  cmp -s <(zstd -dcq $f) <(zstd -dcq $C/$(basename $f)) && { echo "nothing cut in $f"; exit 1; }
done

on() { # <out name> <--one-deposit or nothing> <range from>...
  local name=$1 one=$2; shift 2
  local files= f
  for f in "$@"; do files="$files $(ls $T/lots-${f}_*-4ms.tsv.zst $C/sends-${f}_*-4ms.tsv.zst)"; done
  $W/tgt/release/alpha-rows --threads 6 --extra $one --rows $W/rows $files > $C/$name.tsv 2> $C/$name.err || { tail -20 $C/$name.err; exit 1; }
  awk -F'\t' '$1=="row" && $4=="all"{print $2"|"$3"|fall%="$7"|rr="$9"|usd="$10"|lots="$12}' $C/$name.tsv
}

on seen "" 2026-02-01 2026-10-01
on days72 --one-deposit 2026-08-01 2026-12-19
