#!/usr/bin/env bash
# TK-855: the forward tree of day D cut at a moment — as the paper bot sees the live day at that moment (srv only).
#   tk855_cut.sh <tree n2 dir> <day YYYY-MM-DD> <cut HH:MM:SS UTC> <out dir> [trades]
# klines: the tree's links copied as links; day D — rows of closed minutes only (close_time < cut). funding.csv — link.
# trades (optional): links to the zips; day D — `<SYM>-aggTrades-<D>.csv` with the rows transact_time < cut, read until the first row at or
# after the cut (Binance aggTrades rows go in time order; the gate compares the result with the zip run byte for byte); no zip of day D — the
# engine reads the .csv fallback. Then `breakout convert` → <out>/cache. Needs BIN and P42_T0. Run inside a systemd-run unit.
set -euo pipefail
N2="${1:?n2 dir}"; D="${2:?day}"; CUT="${3:?cut}"; O="${4:?out}"; TR="${5:-}"
: "${BIN:?BIN}" "${P42_T0:?P42_T0}"
CUT_MS=$(( $(date -u -d "$D" +%s) * 1000 + $(echo "$CUT" | awk -F: '{print ($1 * 3600 + $2 * 60 + $3) * 1000}') ))  # 24:00:00 = the whole day
mkdir -p "$O/tree"
cp -a "$N2/tree/klines" "$O/tree/"
export CUT_MS D O
ls "$N2/tree/klines" | xargs -P 6 -I{} sh -c '
  f="$O/tree/klines/{}/$D.csv"; [ -e "$f" ] || exit 0
  src=$(readlink -f "$f"); rm -f "$f"
  awk -F, -v c="$CUT_MS" "NR==1 || \$7 < c" "$src" > "$f"'
if [ "$TR" = trades ]; then
  cp -a "$N2/tree/aggtrades" "$O/tree/"
  ls "$N2/tree/aggtrades" | xargs -P 6 -I{} sh -c '
    z="$O/tree/aggtrades/{}/{}-aggTrades-$D.zip"; [ -e "$z" ] || exit 0
    src=$(readlink -f "$z"); rm -f "$z"
    unzip -p "$src" | awk -F, -v c="$CUT_MS" "NR==1 && \$6 !~ /^[0-9]+\$/ {print; next} \$6 >= c {exit} {print}" > "$O/tree/aggtrades/{}/{}-aggTrades-$D.csv"'
fi
"$BIN" breakout convert --src "$O/tree/klines" --out "$O/cache" --threads 4 > "$O/convert.log" 2>&1
tail -1 "$O/convert.log"
