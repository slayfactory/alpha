#!/usr/bin/env bash
# TK-855: the forward tree of day D cut at a moment — as the paper bot sees the live day at that moment (srv only).
#   tk855_cut.sh <tree n2 dir> <day YYYY-MM-DD> <cut HH:MM:SS UTC> <out dir> [trades]
# klines: earlier days — links; day D — rows of closed minutes only (close_time < cut). funding.csv — link.
# trades (optional): earlier days — links to the zips; day D — `<SYM>-aggTrades-<D>.csv` with rows transact_time < cut (no zip:
# the engine reads the .csv fallback). The cut tree is then converted (`breakout convert`) into <out>/cache.
# Needs BIN (engine binary) and P42_T0 in the environment. Run inside a systemd-run unit.
set -euo pipefail
N2="${1:?n2 dir}"; D="${2:?day}"; CUT="${3:?cut}"; O="${4:?out}"; TR="${5:-}"
: "${BIN:?BIN}" "${P42_T0:?P42_T0}"
CUT_MS=$(( $(date -u -d "$D $CUT" +%s) * 1000 ))
mkdir -p "$O/tree/klines"
for d in "$N2"/tree/klines/*/; do
  s=$(basename "$d"); mkdir -p "$O/tree/klines/$s"
  for f in "$d"*; do
    b=$(basename "$f")
    if [ "$b" = "$D.csv" ]; then
      awk -F, -v c="$CUT_MS" 'NR==1 || $7 < c' "$f" > "$O/tree/klines/$s/$b"
    else
      ln -sfn "$(readlink -f "$f")" "$O/tree/klines/$s/$b"
    fi
  done
done
if [ "$TR" = trades ]; then
  for d in "$N2"/tree/aggtrades/*/; do
    s=$(basename "$d"); mkdir -p "$O/tree/aggtrades/$s"
    for f in "$d"*; do
      b=$(basename "$f")
      if [ "$b" = "$s-aggTrades-$D.zip" ]; then
        unzip -p "$f" | awk -F, -v c="$CUT_MS" 'NR==1 || $6 < c' > "$O/tree/aggtrades/$s/$s-aggTrades-$D.csv"
      else
        ln -sfn "$(readlink -f "$f")" "$O/tree/aggtrades/$s/$b"
      fi
    done
  done
fi
"$BIN" breakout convert --src "$O/tree/klines" --out "$O/cache" --threads 4 > "$O/convert.log" 2>&1
tail -1 "$O/convert.log"
