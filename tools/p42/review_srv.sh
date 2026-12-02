#!/usr/bin/env bash
# TK-745: the srv side of the `review_loop.sh` loop — an engine run on the «30 days», trade rows, packing of orders and levels, upload of «Trades» to :8090. Run it as a unit (review_loop.sh does so itself):
#   systemd-run --unit rv-run --wait --pipe -p MemoryMax=40G -p CPUQuota=490% -p Nice=10 bash /data/p42-review/code/review_srv.sh <label> <binary> "<keys k=v …>" <first day ISO> <last day ISO>
# Steps: the V0nt cell (+keys) → the engine on the windows wc and n1 (`--keep-trades`, `TK743_ORDERS=1`: orders and setup levels) → the set's trade rows (review_rows.py) → the page's data/trades (tk741_pagedata.py, TK745_REVIEW).
# TK-776 M2: `P42_CODE=<каталог кода>` — its own run code (ctor_run.sh: /data/p42-ctor/code), by default /data/p42-review/code.
# TK-778: the windows wc and n1 are computed simultaneously; `P42_ENGINE_SERVE=<каталог сокетов>` — the engine as a resident process (`tk700_holdout.served`), without the variable — the old call.
# TK-778: Python bytecode — in /var/cache/p42-pyc (PYTHONPYCACHEPREFIX; the code directory is clean, no __pycache__): without it each call compiles ~120 files (0.4 s per run).
# TK-776: `P42_GRAPH=<файл на srv>` — the v1 block graph (`docs/findings/p42-graph-v1-2026-11-29.md`) is the cell's base, the keys go on top; the copy — <directory>/graph.json.
# TK-805: `P42_WINRANGE=<окно:первые:последние,…>` (wa / wb / wc) — own windows instead of wc + n1 (one engine call, the «sel» part), the row period `P42_PER`, the page directory `P42_OUT` (data/<имя>, default trades).
# One run engine at a time (AGENTS.md): if a tk7*-run unit is running — refusal (code 4, a BUSY line). Every lap from scratch: the run directory /data/p42-review/<метка> is recreated (the ready batches of mass.py would otherwise be skipped).
set -uo pipefail
TAG=${1:?метка}; BIN=${2:?бинарь}; KEYS=${3:-}; LO=${4:?первые сутки}; HI=${5:?последние сутки}
C=${P42_CODE:-/data/p42-review/code}; R=/data/p42-review/$TAG; PAGE=${PAGE:-/data/pages/ml}
PY=/data/tk592/venv/bin/python; PYV=/opt/venv/bin/python
unset PYTHONDONTWRITEBYTECODE; export PYTHONUTF8=1 PYTHONPYCACHEPREFIX=${PYTHONPYCACHEPREFIX:-/var/cache/p42-pyc} TK674_REBASE=1 TK741_ROOT=/data/p42-tk741 TK736_ROOT=/data/p42-tk736
export P42_SIGSX=0:400 TK743_ORDERS=1
THR=${THR:-7}; CAP=${CAP:-12}
S0=$(date +%s); S=$S0
step() { local n=$(date +%s); echo "ШАГ $1: $(( n - S )) с"; S=$n; }
die() { echo "СТОП: $*"; exit "${2:-1}"; }
busy=$(systemctl list-units --no-legend --state=active 'tk7*-run*' 2>/dev/null | awk '{print $1}' | tr '\n' ' ')
[ -z "$busy" ] || die "BUSY: идёт счёт другого движка ($busy) — один движок за раз; ждать, не останавливать" 4
[ -x "$BIN" ] || die "нет бинаря $BIN" 2
MD5=$(md5sum "$BIN" | cut -d' ' -f1)
export TK700_ENGINE="$BIN" TK700_ENGINE_MD5="$MD5"
cd "$C" || die "нет $C" 2
[ -f selection_bias.py ] || die "нет selection_bias.py — выкладка кладёт его из репо (.claude/skills/alpha-research/scripts, TK-765)" 2
rm -rf "$R" && mkdir -p "$R/log" "$R/trades" || die "каталог $R" 2
echo "прогон $TAG: движок $BIN md5 $MD5; ключи «$KEYS»; сутки $LO … $HI${P42_GRAPH:+; граф $P42_GRAPH}"
GFL=""
if [ -n "${P42_GRAPH:-}" ]; then   # TK-776: the block graph — the cell's base; the `--keys` keys go on top; the graph is checked by the engine before the run (an error — at once)
  [ -f "$P42_GRAPH" ] || die "нет графа $P42_GRAPH" 2
  cp "$P42_GRAPH" "$R/graph.json" && export P42_GRAPH="$R/graph.json"
  "$BIN" breakout graph lower "$P42_GRAPH" --keys "$KEYS" > "$R/log/graph.log" 2>&1 || { cat "$R/log/graph.log"; die "граф" 2; }
  echo "граф: ключи «$(head -1 "$R/log/graph.log")»"
  GFL=--graph
fi
$PY review_cells.py build "$R" "$TAG" "$KEYS" $GFL > "$R/log/cells.log" 2>&1 || { cat "$R/log/cells.log"; die "клетка" 2; }
tail -1 "$R/log/cells.log" | cut -c1-300
step "клетка"
mass() {   # run-id, the rest are arguments of mass.py run
  local RID=$1; shift
  $PY mass.py run --db "$R/mass.sqlite" --run-id "$RID" --class A --vmax 800 --sigmax 26 --threads "$THR" --cap-gb "$CAP" --keep-trades "$R/trades" "$@" >> "$R/log/$RID.log" 2>&1
  local rc=$?; echo "$RID rc=$rc: $(tail -1 "$R/log/$RID.log" | cut -c1-200)"; return $rc
}
# TK-778: the trade-rows process starts together with the engine (numpy and library imports — 0.3–0.4 s) and reads trades on the «go» line from the pipe $R/rows.go
# (descriptor 3 keeps the pipe open: a write does not block if the process has already died)
mkfifo "$R/rows.go" && exec 3<> "$R/rows.go" || die "канал $R/rows.go" 2
REVIEW_ROWS_GO="$R/rows.go" $PYV review_rows.py "$R" "$TAG" "$LO" "$HI" "$KEYS" "$BIN" "$MD5" > "$R/log/rows.log" 2>&1 & PR=$!
if [ -n "${P42_WINRANGE:-}" ]; then      # TK-805: only the windows of the range (the «sel» part), n1 is not computed
  WR=$(echo "$P42_WINRANGE" | sed 's/:[^,]*//g')
  mass "$TAG-sel" --cellset "rv-$TAG" --dry --wins "$WR" --sides short; RW=$?; RN=0
else
mass "$TAG-sel" --cellset "rv-$TAG" --dry --wins wc --sides short & PW=$!      # TK-778: windows wc and n1 — simultaneously (own run-ids, locks and directories; mass.sqlite — WAL)
TK700_WINSET=n1 mass "$TAG-n1" --cellset "rv-$TAG" --wins n1 --sides short & PN=$!
wait $PW; RW=$?; wait $PN; RN=$?
fi
if [ $RW = 0 ] && [ $RN = 0 ]; then echo go >&3; else echo stop >&3; fi
[ $RW = 0 ] || { wait $PR; die "движок wc" 3; }
[ $RN = 0 ] || { wait $PR; die "движок n1" 3; }
step "движок (wc, n1)"
wait $PR; exec 3>&-; rm -f "$R/rows.go"
tail -3 "$R/log/rows.log"
[ -s "$R/res/trades.json" ] || die "нет строк сделок (см. $R/log/rows.log)" 3
step "строки сделок"
if [ "${P42_SW:-0}" = 1 ]; then   # TK-775: the entry-rule switches — res/sw.json and the gate «own values = the engine's set»
  $PYV tk775_pack.py "$R" 2>&1 | tee "$R/log/sw.log" | tail -4
  [ -s "$R/res/sw.json" ] || die "нет res/sw.json (см. $R/log/sw.log)" 3
  step "переключатели (sw.json)"
fi
if [ "${NOPAGE:-0}" = 1 ]; then
  echo "выкладка data/trades пропущена (NOPAGE=1)"
else
  mkdir -p "$PAGE/data"
  OUTN=${P42_OUT:-trades}
  TK745_REVIEW="$R" TK745_OUT="$OUTN" $PYV tk741_pagedata.py trades "$PAGE" 2>&1 | tail -3
  [ ! -s "$R/res/sw.json" ] || cp "$R/res/sw.json" "$PAGE/data/$OUTN/sw.json"   # TK-775: the «Trades» switches (the data/trades directory has just been swapped)
  step "упаковка и выкладка data/trades"
  # TK-753: Binance ticks (store) and bid/ask (the live collector, if there are records) in the window of each trade → data/book/<МОНЕТА>-<вход_мс>.json; ready files are not recomputed
  python3 -I "$C/tk753_book.py" plan "$PAGE/data/$OUTN" "${P42_PER:-D30}" "$R/book-windows.json" 2>&1 | tail -1     && python3 -I "$C/tk753_book.py" build "$R/book-windows.json" "$PAGE/data/book" 2>&1 | tail -2 || echo "тики окон сделок: не собраны (см. tk753_book.py)"
  step "тики и стакан окон сделок (data/book)"
fi
echo "ИТОГ $(cat "$R/summary.json") ; всего $(( $(date +%s) - S0 )) с"
