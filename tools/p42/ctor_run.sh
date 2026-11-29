#!/usr/bin/env bash
# TK-776 M2: пробный прогон вкладки «Конструктор» на srv — граф → review_srv.sh с NOPAGE=1 («Сделки» страницы не трогаются) → сделки прогона в data/runs/<метка>/trades/
# («Сделки» #trades/<метка>), линия «Эквити» data/equity/runs/<метка>.json (без записи в runs.json), тики окон новых сделок в общий data/book (готовые файлы не пересчитываются).
#   bash ctor_run.sh --probe                      — код 0: движок и review_srv.sh принимают граф (TK-776a: `--graph`)
#   bash ctor_run.sh <метка> <граф.json>          — ставит насос ctor_api.py юнитом rv-run-<метка>; коды: 0 готово, 4 занято (review_srv.sh), 5 ждёт движок TK-776a, 6 «Эквити», 7 упаковка, иначе — шаг review_srv.sh
#   bash ctor_run.sh --pack <метка>               — TK-778: упаковка сделок прогона и тики окон сделок (после «Эквити», журнал <CTOR_ROOT>/runs/<метка>/pack.log)
# TK-778: прогон готов после «Эквити» (числа и линия — из res/trades.json); упаковка «Сделок» и тики окон — следом отдельным юнитом rv-pack-<метка>
# (не держит замок движка: следующий прогон очереди не ждёт упаковку); CTOR_PACK=sync — в этом же процессе (проверки). Движок — резидентный
# (`alpha breakout serve`, P42_ENGINE_SERVE=/run/p42-eng; пусто — прежний вызов на каждое окно): минутки и сигналы между прогонами в памяти.
# Код счёта — свой каталог /data/p42-ctor/code (кладёт publish.sh из того же коммита, что страница): /data/p42-review/code перезаписывают круги review_loop.sh других веток.
# Сутки входа — два месяца 2026-09-25 … 2026-11-24 (как review_loop.sh по умолчанию; ctor_api.LO/HI — те же).
set -uo pipefail
C=${P42_CODE:-/data/p42-ctor/code}; BIN=${P42_BIN:-/data/p42-live/bin/alpha}; REVIEW=${CTOR_REVIEW:-/data/p42-review}; PAGE=${CTOR_PAGE:-/data/pages/ml}; EQ=${CTOR_EQ:-$PAGE/data/equity}
PYV=${PYV:-/opt/venv/bin/python}; CROOT=${CTOR_ROOT:-/data/p42-ctor}
LO=2026-09-25; HI=2026-11-24
probe() { grep -q P42_GRAPH "$C/review_srv.sh" 2>/dev/null && "$BIN" breakout graph --help > /dev/null 2>&1; }      # движок с подкомандой `breakout graph` (TK-776a)
if [ "${1:-}" = --probe ]; then probe; exit $?; fi
S=$(date +%s)
step() { local n=$(date +%s); echo "ШАГ $1: $(( n - S )) с"; S=$n; }
unset PYTHONDONTWRITEBYTECODE; export PYTHONUTF8=1 PYTHONPYCACHEPREFIX=${PYTHONPYCACHEPREFIX:-/var/cache/p42-pyc} TK674_REBASE=1 TK741_ROOT=/data/p42-tk741 TK736_ROOT=/data/p42-tk736 P42_SIGSX=0:400 TK743_ORDERS=1      # как review_srv.sh
pack() {   # упаковка сделок прогона → data/runs/<метка>/trades, тики окон сделок → data/book
  local TAG=$1 R=$REVIEW/$1 RD=$PAGE/data/runs/$1; local PK=$RD/.pack
  S=$(date +%s)
  rm -rf "$PK" && mkdir -p "$PK" || return 7
  ( cd "$C" && TK745_REVIEW="$R" $PYV tk741_pagedata.py trades "$PK" ) 2>&1 | tail -3
  [ -s "$PK/data/trades/index.json" ] || { echo "СТОП: упаковка сделок"; return 7; }
  rm -rf "$RD/trades" && mv "$PK/data/trades" "$RD/trades" && rm -rf "$PK" || return 7
  step "упаковка сделок → data/runs/$TAG/trades"
  python3 -I "$C/tk753_book.py" plan "$RD/trades" D30 "$R/book-windows.json" 2>&1 | tail -1 && python3 -I "$C/tk753_book.py" build "$R/book-windows.json" "$PAGE/data/book" 2>&1 | tail -2 \
    || echo "тики окон сделок: не собраны (см. tk753_book.py)"
  step "тики окон сделок (data/book)"
}
if [ "${1:-}" = --pack ]; then pack "${2:?метка}"; exit $?; fi
TAG=${1:?метка}; G=${2:?граф}
probe || { echo "ждёт движок TK-776a: $C/review_srv.sh или $BIN без графа"; exit 5; }
echo "прогон $TAG: граф $G, движок $BIN"
P42_ENGINE_SERVE=${P42_ENGINE_SERVE-/run/p42-eng} P42_CODE="$C" P42_GRAPH="$G" NOPAGE=1 bash "$C/review_srv.sh" "$TAG" "$BIN" "" "$LO" "$HI" || exit $?
S=$(date +%s)
mkdir -p "$PAGE/data/runs/$TAG" || exit 7
python3 -I -c 'import sys; sys.path.insert(0, sys.argv[1]); import eq_runs; sys.argv = ["eq_runs"] + sys.argv[2:]; exec(eq_runs.REMOTE)' \
  "$(dirname "$0")" "$EQ" put "$TAG" "конструктор: $TAG" 0 "$REVIEW" || { echo "СТОП: «Эквити» — линия прогона не записана"; exit 6; }
step "эквити → data/equity/runs/$TAG.json"
PL=$CROOT/runs/$TAG/pack.log; mkdir -p "$(dirname "$PL")"
if [ "${CTOR_PACK:-unit}" = sync ]; then
  pack "$TAG" > "$PL" 2>&1 || { cat "$PL"; exit 7; }
  echo "упаковка и тики окон: готово (см. $PL)"
else
  systemctl reset-failed "rv-pack-$TAG" 2>/dev/null
  systemd-run --quiet --no-block --unit "rv-pack-$TAG" -p MemoryMax=16G -p CPUQuota=490% -p Nice=10 -p RuntimeMaxSec=3600 \
    -E P42_CODE="$C" -E P42_BIN="$BIN" -E CTOR_REVIEW="$REVIEW" -E CTOR_PAGE="$PAGE" -E CTOR_EQ="$EQ" -E CTOR_ROOT="$CROOT" -E PYV="$PYV" \
    bash -c 'bash "$0" --pack "$1" > "$2" 2>&1' "$0" "$TAG" "$PL" || { echo "СТОП: юнит упаковки rv-pack-$TAG не поставлен"; exit 7; }
  echo "упаковка «Сделок» и тики окон — юнит rv-pack-$TAG (журнал $PL)"
fi
echo "готово: $TAG — «Эквити» data/equity/runs/$TAG.json, «Сделки» #trades/$TAG (после упаковки); «Сделки» страницы не тронуты"
