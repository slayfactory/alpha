#!/usr/bin/env bash
# TK-745: сторона srv цикла `review_loop.sh` — прогон движка на «30 днях», строки сделок, упаковка заявок и уровней, выкладка «Сделок» на :8090. Запускать юнитом (review_loop.sh делает сам):
#   systemd-run --unit rv-run --wait --pipe -p MemoryMax=40G -p CPUQuota=490% -p Nice=10 bash /data/p42-review/code/review_srv.sh <метка> <бинарь> "<ключи k=v …>" <первые сутки ISO> <последние сутки ISO>
# Шаги: клетка V0nt (+ключи) → движок на окнах wc и n1 (`--keep-trades`, `TK743_ORDERS=1`: заявки и уровни сетапа) → строки сделок набора (review_rows.py) → data/trades страницы (tk741_pagedata.py, TK745_REVIEW).
# TK-776 M2: `P42_CODE=<каталог кода>` — свой код счёта (ctor_run.sh: /data/p42-ctor/code), по умолчанию /data/p42-review/code.
# TK-778: окна wc и n1 считаются одновременно; `P42_ENGINE_SERVE=<каталог сокетов>` — движок резидентным процессом (`tk700_holdout.served`), без переменной — прежний вызов.
# TK-778: байт-код Python — в /var/cache/p42-pyc (PYTHONPYCACHEPREFIX; каталог кода чистый, без __pycache__): без него каждый вызов компилирует ~120 файлов (0,4 с на прогон).
# TK-776: `P42_GRAPH=<файл на srv>` — граф блоков v1 (`docs/findings/p42-graph-v1-2026-11-29.md`) база клетки, ключи — поверх; копия — <каталог>/graph.json.
# TK-805: `P42_WINRANGE=<окно:первые:последние,…>` (wa / wb / wc) — свои окна вместо wc + n1 (один вызов движка, часть «sel»), период строк `P42_PER`, каталог страницы `P42_OUT` (data/<имя>, по умолчанию trades).
# Один движок счёта за раз (AGENTS.md): если идёт юнит tk7*-run — отказ (код 4, строка BUSY). Каждый круг начисто: каталог прогона /data/p42-review/<метка> пересоздаётся (готовые партии mass.py иначе пропускаются).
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
if [ -n "${P42_GRAPH:-}" ]; then   # TK-776: граф блоков — база клетки; ключи `--keys` поверх; проверка графа движком до счёта (ошибка — сразу)
  [ -f "$P42_GRAPH" ] || die "нет графа $P42_GRAPH" 2
  cp "$P42_GRAPH" "$R/graph.json" && export P42_GRAPH="$R/graph.json"
  "$BIN" breakout graph lower "$P42_GRAPH" --keys "$KEYS" > "$R/log/graph.log" 2>&1 || { cat "$R/log/graph.log"; die "граф" 2; }
  echo "граф: ключи «$(head -1 "$R/log/graph.log")»"
  GFL=--graph
fi
$PY review_cells.py build "$R" "$TAG" "$KEYS" $GFL > "$R/log/cells.log" 2>&1 || { cat "$R/log/cells.log"; die "клетка" 2; }
tail -1 "$R/log/cells.log" | cut -c1-300
step "клетка"
mass() {   # run-id, остальное — аргументы mass.py run
  local RID=$1; shift
  $PY mass.py run --db "$R/mass.sqlite" --run-id "$RID" --class A --vmax 800 --sigmax 26 --threads "$THR" --cap-gb "$CAP" --keep-trades "$R/trades" "$@" >> "$R/log/$RID.log" 2>&1
  local rc=$?; echo "$RID rc=$rc: $(tail -1 "$R/log/$RID.log" | cut -c1-200)"; return $rc
}
# TK-778: процесс строк сделок стартует вместе с движком (импорты numpy и библиотек — 0,3–0,4 с) и читает сделки по строке «go» из канала $R/rows.go
# (дескриптор 3 держит канал открытым: запись не блокируется, если процесс уже упал)
mkfifo "$R/rows.go" && exec 3<> "$R/rows.go" || die "канал $R/rows.go" 2
REVIEW_ROWS_GO="$R/rows.go" $PYV review_rows.py "$R" "$TAG" "$LO" "$HI" "$KEYS" "$BIN" "$MD5" > "$R/log/rows.log" 2>&1 & PR=$!
if [ -n "${P42_WINRANGE:-}" ]; then      # TK-805: только окна диапазона (часть «sel»), n1 не считается
  WR=$(echo "$P42_WINRANGE" | sed 's/:[^,]*//g')
  mass "$TAG-sel" --cellset "rv-$TAG" --dry --wins "$WR" --sides short; RW=$?; RN=0
else
mass "$TAG-sel" --cellset "rv-$TAG" --dry --wins wc --sides short & PW=$!      # TK-778: окна wc и n1 — одновременно (свои run-id, замки и каталоги; mass.sqlite — WAL)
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
if [ "${P42_SW:-0}" = 1 ]; then   # TK-775: переключатели правил входа — res/sw.json и гейт «свои значения = набор движка»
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
  [ ! -s "$R/res/sw.json" ] || cp "$R/res/sw.json" "$PAGE/data/$OUTN/sw.json"   # TK-775: переключатели «Сделок» (каталог data/trades только что подменён)
  step "упаковка и выкладка data/trades"
  # TK-753: тики Binance (склад) и bid/ask (живой коллектор, если есть записи) в окне каждой сделки → data/book/<МОНЕТА>-<вход_мс>.json; готовые файлы не пересчитываются
  python3 -I "$C/tk753_book.py" plan "$PAGE/data/$OUTN" "${P42_PER:-D30}" "$R/book-windows.json" 2>&1 | tail -1     && python3 -I "$C/tk753_book.py" build "$R/book-windows.json" "$PAGE/data/book" 2>&1 | tail -2 || echo "тики окон сделок: не собраны (см. tk753_book.py)"
  step "тики и стакан окон сделок (data/book)"
fi
echo "ИТОГ $(cat "$R/summary.json") ; всего $(( $(date +%s) - S0 )) с"
