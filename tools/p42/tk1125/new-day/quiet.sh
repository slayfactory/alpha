#!/bin/bash
# Glue: TK-1129 (В-409), the living list of coins left out of the live pool, counted on the last new day: the tick store of this
# run, version 4's whole-range sends and lots of the exported site. Computes nothing: `alpha-bot-replay quiet` does.
# usage (srv, after `export.sh`): quiet.sh <first new day> <last new day>
set -euo pipefail
. "$(dirname "$0")/env.sh"
s=$(date +%s); R=$W/site-new/4/root
$BIN/alpha-bot-replay quiet --day $L --store $W/store --symbols /data/p42-tk621/universe/symbols-crypto.txt \
  --blows $R/dump/blow-orders.tsv --lots $R/lots.tsv --why $W/quiet-why-$L.tsv --out $W/quiet-$L.txt
sed -n '2,$p' $W/quiet-$L.txt | tr '\n' ' '; echo
wall quiet
