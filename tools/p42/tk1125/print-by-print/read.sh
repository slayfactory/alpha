#!/bin/bash
# Glue: TK-1125 print by print, items 3: the two rows by `alpha-rows`, the present tables beside P's. Computes nothing.
# One range = its own deposit; several = one deposit dealt over them in date order. usage: read.sh <name> <fj|oct|as|dec>...
set -euo pipefail
export LC_ALL=C
NAME=$1; shift
W=/data/tk1125/print-by-print; O=$W/rows; B=/dev/shm/tk1125-rows/bin/alpha-rows.961135f99
table() { case $1 in fj) echo lots-2026-02-01_2026-07-31-4ms.tsv.zst ;; oct) echo lots-2026-10-01_2026-12-18-4ms.tsv.zst ;; as) echo lots-2026-08-01_2026-09-30-4ms.tsv.zst ;; dec) echo lots-2026-12-19_2026-12-29-4ms.tsv.zst ;; *) echo "range $1" >&2; exit 2 ;; esac; }
now() { case $1 in fj|oct) echo /dev/shm/tk1125-rows/tables ;; *) echo /tmp/tk1125-dd/tables ;; esac; }
mkdir -p $O
N=(); P=()
for r in "$@"; do N+=("$(now $r)/$(table $r)"); P+=("$W/p/tables/$(table $r)"); done
one=(); [ $# = 1 ] || one=(--one-deposit)
for who in now p; do
  if [ $who = now ]; then T=("${N[@]}"); else T=("${P[@]}"); fi
  $B --threads 6 "${one[@]}" --rows $W/glue/pbp.rows "${T[@]}" > $O/$who-$NAME.tsv
  echo "== $who $NAME"; awk -F'\t' '$1=="row"' $O/$who-$NAME.tsv | cut -f3,4,7,9,10,12
done
