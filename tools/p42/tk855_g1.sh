#!/bin/bash
# TK-855 gate G1 (srv, inside systemd-run): day 02.12 cut at every full hour (HOURS, default 1..24; 24 = the whole day), engine without the tick
# store on the cut tree, trades vs the archive run /data/tk855/keep (tk855_g1cmp.py). Result lines → $G/result.txt.
# CUTS="HH:MM …" — cuts at any minutes instead (e.g. inside a trade: its position must come out `forced`).
set -uo pipefail
export P42_T0=2026-11-05 P42_SIDES=short BIN=/data/tk855/bin/alpha-live.417ab984
N2=/data/p42-tk803/w-2026-12-02/n2; G=${G:-/data/tk855/g1}; K=/data/tk855/keep/w/f190/short-trades.csv; C0=/data/tk855/code
S=$(cat /data/p42-tk803/w-2026-12-02/universe/symbols-crypto.txt)
BASE=$(( $(date -u -d 2026-11-05 +%s) * 1000 )); D0=$(( $(date -u -d 2026-12-02 +%s) * 1000 ))
mkdir -p "$G"
exec 9>>/data/p42-engine.lock      # the shared engine lock (one engine at a time): wait for the paper bot's pass instead of refusing
flock -w 1800 9 || { echo "engine lock busy > 30 min" | tee -a "$G/result.txt"; exit 1; }
for x in ${CUTS:-$(for h in ${HOURS:-$(seq 1 24)}; do printf "%02d:00 " "$h"; done)}; do
  hh=${x%%:*}; mm=${x#*:}; h=$((10#$hh)); O=$G/c$hh$mm
  pgrep -af "breakout tick" | grep -v pgrep >/dev/null && { echo "another engine runs" | tee -a "$G/result.txt"; exit 1; }
  rm -rf "$O"; mkdir -p "$O"
  t0=$(date +%s)
  bash $C0/tk855_cut.sh $N2 2026-12-02 "$hh:$mm:00" "$O" trades > "$O/cut.log" 2>&1 || { echo "$hh cut FAIL" | tee -a "$G/result.txt"; continue; }
  $BIN breakout tick --cache "$O/cache" --trades "$O/tree/aggtrades" --variants /data/tk855/keep/variants.txt --out "$O/r" --symbols $S --threads 6 \
    --cap-gb 6 --graph /data/p42-review/fx300rk-jw33-0221/graph.json --keep-orders > "$O/run.log" 2>&1 || { echo "$hh engine FAIL" | tee -a "$G/result.txt"; continue; }
  python3 $C0/tk855_g1cmp.py $K "$O/r/f190/short-trades.csv" $(( D0 + (h * 60 + 10#$mm) * 60000 - BASE )) "cut $hh:$mm" | sed "s/\$/ ($(( $(date +%s) - t0 )) s)/" >> "$G/result.txt"
  [ "$x" = 24:00 ] && { cmp "$O/r/f190/short-trades.csv" $K && echo "cut 24:00 whole file byte-equal" || echo "cut 24:00 whole file DIFF"; } >> "$G/result.txt"
  rm -rf "$O/tree" "$O/cache"
done
echo done >> "$G/result.txt"
