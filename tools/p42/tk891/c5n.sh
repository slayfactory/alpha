#!/bin/bash
# TK-891 (В-257): «Сделки» · «База + ночь + перегретая · 2,5 % · плечо 5» (c5n = TK-886 K5N = the line f190c of the paper bot: В-254 + В-255 stop 2,5 % lev 5 + night skip В-256 + overheated-coin skip В-257)
# + the «Эквити» line c5n, 01.01 … the last closed day, extended every day by the timer tk891-c5n (tk891-c5n.{service,timer}; the pattern of tk861-b25).
#   1. history 01.01–24.11 = the gated TK-886 cell c5n without an engine run (seed.py: orders of each trade from b25 by trade key, rows checked identical) — only on the first call;
#   2. tools/p42/tk856/run.sh with env (KEYX, FTAB, BOTLINE, BIN): engine on the forward window of the day D (tk803_day.sh tree n2, T0 05.11) with the bot's binary alpha-live.tk885 `--ftab @hot` — only when D advances;
#      the days after D = the paper bot's closed trades of line f190c (live rows, replaced by the archive when D advances); build (МПП / МПУ, charts, fills, tick files) = tk856_build.py as b25 / K0N;
#   3. the equity line (tk887_eq.py, data/equity/runs/c5n.json + runs.json first) whenever the page data are newer; 4. parity of the archive forward run against the bot's f190c (parity.log).
# env of the service: ROOT STOP LINE PAGE_SUB PER PNAME LEV BIN FTAB KEYX BOTLINE CODE TK_NOTE (tk891-c5n.service); code dir = /data/tk891/code (flat copy of tools/p42/{tk856,tk887,tk891} + fill_px, tk816/tape, tk753_book).
set -uo pipefail
ROOT=${ROOT:-/data/tk891/c5n}; C=${CODE:-/data/tk891/code}; PAGE=${PAGE:-/data/pages/ml}; B25=/data/tk861/b25
SUB=${PAGE_SUB:-trades-c5n}; TAG=${LINE:-c5n}
BASEKEYS="tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=${STOP:-2.5} ${KEYX:-fa=h3n fo=hi fv=0.5 fu=1}"
mkdir -p "$ROOT/hist" "$ROOT/fwd"
LOG=$ROOT/run.log
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
python3 -I "$C/seed.py" "$ROOT" "$BASEKEYS" >> "$ROOT/seed.log" 2>&1 || { say "FAIL seed, see $ROOT/seed.log (run.sh falls back to the engine for the history)"; }
[ -e "$ROOT/mpp2.json" ] || cp -p "$B25/mpp2.json" "$ROOT/mpp2.json"
[ -d "$ROOT/charts" ] || cp -al "$B25/charts" "$ROOT/charts"
bash "$C/run.sh" "$@"; rc=$?
IDX=$PAGE/data/$SUB/index.json
if [ -s "$IDX" ] && { [ ! -e "$PAGE/data/equity/runs/$TAG.json" ] || [ "$IDX" -nt "$PAGE/data/equity/runs/$TAG.json" ]; }; then
  python3 -I "$C/tk887_eq.py" "$PAGE" "$TAG" "База + ночь + перегретая · 2,5 % · плечо 5 · 01.01–{hi}" >> "$LOG" 2>&1 || say "FAIL equity run"
fi
# TK-942: the line 2025 + 2026 (c5n-2025-26.json = the fixed 2025 line c5n-2025.json + c5n.json) follows the 2026 line
EQ=$PAGE/data/equity/runs
if [ -s "$EQ/c5n-2025.json" ] && [ -s "$EQ/$TAG.json" ] && { [ ! -e "$EQ/c5n-2025-26.json" ] || [ "$EQ/$TAG.json" -nt "$EQ/c5n-2025-26.json" ]; }; then
  python3 -I "$C/eq25.py" "$PAGE" join >> "$LOG" 2>&1 || say "FAIL equity 2025-26"
fi
D=$(ls -d "$ROOT"/fwd/w-* 2>/dev/null | sed 's/.*w-//' | sort | tail -1)
if [ -n "$D" ] && [ -s "/data/tk855/bot/run/f190c/short-trades.csv" ] && { [ ! -e "$ROOT/parity-$D.log" ] || [ "/data/tk855/bot/run/f190c/short-trades.csv" -nt "$ROOT/parity-$D.log" ]; }; then
  python3 -I "$C/parity.py" "$ROOT/fwd/w-$D/$TAG" /data/tk855/bot/run/f190c 2026-11-05 "$D" > "$ROOT/parity-$D.log" 2>&1
fi
exit $rc
