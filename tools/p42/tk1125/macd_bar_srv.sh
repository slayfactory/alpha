#!/usr/bin/env bash
# TK-1125 MACD on 0.1-s bars against 0.25-s bars, runs ON SRV (pre-registration kb/task/TK-1125/macd-exit/bar100-prereg.md § 7): the 8 passes of the main set and
# the 8 of the coin-out set (LYNUSDT, AKEUSDT out; `--only` = every other coin of the three blocks), each under /data/p42-engine.lock via macd_pass.sh with its
# stop rule; the gates (OFF c0 = run J's book; the 250-ms c0 rows = the stored combos grid; the coin-out fills = the main fills without the two coins); then the
# 6 views of each set through `retune combos-tables` and, when the binary has it, `retune offstop-tables --drop-day 2026-10-23` (no engine, no lock).
#   macd_bar_srv.sh <root> <bin>    <root> holds main/<host>-p<phase>/{cells.tsv,cellmap.tsv,views/}, views.txt, macd_pass.sh, combos_gate.py, macd_bar_gate.py, run-j-book.tsv
set -u
R=$1; BIN=$2
PASSES="H-J-p0 H-J-p250 H-J-p500 H-J-p750 H-H-p0 H-H-p250 H-H-p500 H-H-p750"
CTX=/data/tk1125/retune-v3/ctx/one
STORED=/data/tk1125/retune-macd/combos-grid
FREE=$(df --output=avail -BG /data | tail -1 | tr -dc 0-9)
[ "$FREE" -ge 5 ] || { echo "REFUSED: /data has ${FREE} GB free, the 16 passes need about 1.6 GB plus a reserve"; exit 5; }
echo "bin=$(readlink -f "$BIN") md5=$(md5sum < "$BIN" | cut -c1-8) start=$(date -u +%FT%TZ)" > "$R/run.log"
# the coin-out set: the same cells, every coin of the three blocks but the two (owner: no volume there)
ONLY=$(tail -q -n +2 "$CTX"/2026-10/windows.tsv "$CTX"/2026-11/windows.tsv "$CTX"/2026-12/windows.tsv | cut -f2 | sort -u | grep -v -x -e LYNUSDT -e AKEUSDT | paste -sd,)
echo "coin-out set: $(echo "$ONLY" | tr ',' '\n' | grep -c .) coins (LYNUSDT, AKEUSDT out)" | tee -a "$R/run.log"
mkdir -p "$R/coinout"
for P in $PASSES; do mkdir -p "$R/coinout/$P" && cp "$R/main/$P/cells.tsv" "$R/main/$P/cellmap.tsv" "$R/coinout/$P/" && cp -r "$R/main/$P/views" "$R/coinout/$P/"; done
# the stop rule of macd_pass.sh: a pass over 2 x (36 s + 0.91 s a row) = 176 s for 57 rows stops the run for a re-plan (the offstop model)
export MODEL_FIXED=36 MODEL_ROW=0.91
bash "$R/macd_pass.sh" "$R/main" "$BIN" $PASSES || { echo "PASSES FAILED main rc=$?" | tee -a "$R/run.log"; exit 3; }
python3 "$R/combos_gate.py" "$R/run-j-book.tsv" "$R/main" H-J H-H > "$R/gate-off.txt" 2>&1 || { echo "GATE FAILED (gate-off.txt)" | tee -a "$R/run.log"; exit 4; }
python3 "$R/macd_bar_gate.py" "$STORED" "$R/main" H-J H-H > "$R/gate-250.txt" 2>&1 || { echo "GATE FAILED (gate-250.txt)" | tee -a "$R/run.log"; exit 4; }
tail -1 "$R/gate-off.txt" "$R/gate-250.txt" >> "$R/run.log"
ONLY_COINS="$ONLY" bash "$R/macd_pass.sh" "$R/coinout" "$BIN" $PASSES || { echo "PASSES FAILED coinout rc=$?" | tee -a "$R/run.log"; exit 3; }
# the coin-out check (printed, not a stop): its fills equal the main fills without the two coins (column 5 = coin), in order; else sorted. Column 4 (`ep`, the window episode ordinal) is dropped on both sides:
# it renumbers when coins leave (run of 21.12: all 8 passes printed DIFFER on the whole line and were equal with `ep` dropped)
for P in $PASSES; do
  A="$R/main/$P/out/fills.tsv"; B="$R/coinout/$P/out/fills.tsv"
  if cmp -s <(awk -F'\t' '$5 != "LYNUSDT" && $5 != "AKEUSDT"' "$A" | cut --complement -f4) <(cut --complement -f4 "$B"); then echo "coinout $P: fills equal (ep dropped)"
  elif cmp -s <(awk -F'\t' '$5 != "LYNUSDT" && $5 != "AKEUSDT"' "$A" | cut --complement -f4 | sort) <(cut --complement -f4 "$B" | sort); then echo "coinout $P: fills equal as sets (order differs, ep dropped)"
  else echo "coinout $P: fills DIFFER (a code effect, printed before any reading)"; fi
done | tee -a "$R/run.log"
mkdir -p "$R/tables"
for S in main coinout; do
  for V in $(cat "$R/views.txt"); do
    for P in $PASSES; do
      mkdir -p "$R/views/$S/$V/$P"
      cp "$R/$S/$P/views/$V.tsv" "$R/views/$S/$V/$P/cellmap.tsv"
      ln -sfn "$R/$S/$P/out" "$R/views/$S/$V/$P/out"
    done
  done
  xargs -P 3 -I{} sh -c "'$BIN' retune combos-tables --dir '$R/views/$S/{}' --hosts H-J,H-H --out '$R/tables/$S/{}' > '$R/tables/$S-{}.log' 2>&1 || echo 'TABLES FAILED $S {}'" < "$R/views.txt" | tee -a "$R/run.log"
  if "$BIN" retune offstop-tables --help > /dev/null 2>&1; then
    "$BIN" retune offstop-tables --dir "$R/$S" --hosts H-J,H-H --drop-day 2026-10-23 --out "$R/tables/$S/offstop-tables" >> "$R/run.log" 2>&1 || echo "TABLES FAILED $S offstop-tables" | tee -a "$R/run.log"
  else
    echo "NOT RUN $S offstop-tables: not in this binary (the row without 2026-10-23 waits for it; no engine needed)" | tee -a "$R/run.log"
  fi
done
if grep -q "TABLES FAILED" "$R/run.log"; then echo "done with failed tables $(date -u +%FT%TZ)" | tee -a "$R/run.log"; exit 6; fi
echo "done $(date -u +%FT%TZ)" | tee -a "$R/run.log"
