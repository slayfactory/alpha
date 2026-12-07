#!/bin/bash
# TK-952: copy the records of the sample coins out of our Binance collector day files (book* = bookTicker, trade* = aggTrade),
# before the hourly prune deletes the day. Output per shard file: "<rx_ns since file start>\t<raw line>" for b/t rows of the coins
# and every c (connected/closed) row; the first line "#BASE\t<abs rx ns of the first record>". Raw lines keep their per-symbol deltas.
# usage: ours_extract.sh <collector day dir> <out dir> <coins file> [jobs]
set -euo pipefail
DD=$1; OUT=$2; COINS=$(tr -s ' \n' ',' < "$3" | sed 's/,$//'); J=${4:-6}
mkdir -p "$OUT"
export OUT COINS
one() {
  f=$1; b=$(basename "$f" .tsv.zst)
  zstd -dc --long=27 "$f" 2>/dev/null | LC_ALL=C awk -v S="$COINS" 'BEGIN{FS="\t"; n=split(S,a,","); for(i=1;i<=n;i++) w[a[i]]=1; t=0}
    NR==1{printf "#BASE\t%s\n", $2}
    NR>1{t+=$2}
    ($1=="b" || $1=="t") && ($5 in w){printf "%.0f\t%s\n", t, $0; next}
    $1=="rt" && ($3 in w){printf "0\t%s\n", $0; next}
    $1=="c"{printf "%.0f\t%s\n", t, $0}' | zstd -q -3 -o "$OUT/$b.txt.zst" -f
  echo "$b done"
}
export -f one
ls "$DD"/book*.tsv.zst "$DD"/trade*.tsv.zst "$DD"/backfill*.tsv.zst 2>/dev/null | xargs -P "$J" -I{} bash -c 'one {}'
