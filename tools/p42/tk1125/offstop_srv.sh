#!/usr/bin/env bash
# TK-1125 OFF + tight stop vs MACD C2 / C4 at equal drawdown, runs ON SRV (pre-registration kb/task/TK-1125/macd-exit/offstop-prereg.md § 7): the 8 passes (each under
# /data/p42-engine.lock via macd_pass.sh, with its stop rule), the OFF gate, then the 20 table views (`retune combos-tables`) and `retune offstop-tables`
# (the row without 2026-10-23, months, new highs, taker slip; and its check (a): a day outside the window = the full path); no engine, no lock after the passes.
#   offstop_srv.sh <root> <bin>        <root> holds <host>-p<phase>/{cells.tsv,cellmap.tsv,views/}, views.txt, macd_pass.sh, combos_gate.py, run-j-book.tsv
set -u
D=$1; BIN=$2
PASSES="H-J-p0 H-J-p250 H-J-p500 H-J-p750 H-H-p0 H-H-p250 H-H-p500 H-H-p750"
FREE=$(df --output=avail -BG /data | tail -1 | tr -dc 0-9)
[ "$FREE" -ge 5 ] || { echo "REFUSED: /data has ${FREE} GB free, the 8 passes need up to 2.6 GB plus a reserve"; exit 5; }
echo "bin=$(readlink -f "$BIN") md5=$(md5sum < "$BIN" | cut -c1-8) start=$(date -u +%FT%TZ)" > "$D/run.log"
# the stop rule of macd_pass.sh: a pass over 2 x (36 s + 0.91 s a row) = 312 s for 132 rows stops the run for a re-plan (the combos grids' measured worst marginal row)
export MODEL_FIXED=36 MODEL_ROW=0.91
bash "$D/macd_pass.sh" "$D" "$BIN" $PASSES || { echo "PASSES FAILED rc=$?" | tee -a "$D/run.log"; exit 3; }
python3 "$D/combos_gate.py" "$D/run-j-book.tsv" "$D" H-J H-H > "$D/gate.txt" 2>&1 || { echo "GATE FAILED (gate.txt)" | tee -a "$D/run.log"; exit 4; }
for V in $(cat "$D/views.txt"); do
  for P in $PASSES; do
    mkdir -p "$D/views/$V/$P"
    cp "$D/$P/views/$V.tsv" "$D/views/$V/$P/cellmap.tsv"
    ln -sfn "$D/$P/out" "$D/views/$V/$P/out"
  done
done
mkdir -p "$D/tables"
xargs -P 3 -I{} sh -c "'$BIN' retune combos-tables --dir '$D/views/{}' --hosts H-J,H-H --out '$D/tables/{}' > '$D/tables/{}.log' 2>&1 || echo 'TABLES FAILED {}'" < "$D/views.txt" | tee -a "$D/run.log"
"$BIN" retune offstop-tables --dir "$D" --hosts H-J,H-H --drop-day 2026-10-23 --out "$D/offstop-tables" >> "$D/run.log" 2>&1 || echo "TABLES FAILED offstop-tables" | tee -a "$D/run.log"
"$BIN" retune offstop-tables --dir "$D" --hosts H-J,H-H --drop-day 2026-12-31 --out "$D/offstop-tables-outside" >> "$D/run.log" 2>&1 || echo "TABLES FAILED offstop-tables-outside" | tee -a "$D/run.log"
if grep -q "TABLES FAILED" "$D/run.log"; then echo "done with failed tables $(date -u +%FT%TZ)" | tee -a "$D/run.log"; exit 6; fi
echo "done $(date -u +%FT%TZ)" | tee -a "$D/run.log"
