#!/usr/bin/env bash
# TK-776 M2: пробный прогон вкладки «Конструктор» на srv — граф → review_srv.sh с NOPAGE=1 («Сделки» страницы не трогаются) → сделки прогона в data/runs/<метка>/trades/
# («Сделки» #trades/<метка>), линия «Эквити» data/equity/runs/<метка>.json (без записи в runs.json), тики окон новых сделок в общий data/book (готовые файлы не пересчитываются).
#   bash ctor_run.sh --probe                      — код 0: движок и review_srv.sh принимают граф (TK-776a: `--graph`)
#   bash ctor_run.sh <метка> <граф.json>          — ставит насос ctor_api.py юнитом rv-run-<метка>; коды: 0 готово, 4 занято (review_srv.sh), 5 ждёт движок TK-776a, 6 «Эквити», 7 упаковка, иначе — шаг review_srv.sh
# Код счёта — свой каталог /data/p42-ctor/code (кладёт publish.sh из того же коммита, что страница): /data/p42-review/code перезаписывают круги review_loop.sh других веток.
# Сутки входа — два месяца 2026-09-25 … 2026-11-24 (как review_loop.sh по умолчанию; ctor_api.LO/HI — те же).
set -uo pipefail
C=${P42_CODE:-/data/p42-ctor/code}; BIN=${P42_BIN:-/data/p42-live/bin/alpha}; REVIEW=${CTOR_REVIEW:-/data/p42-review}; PAGE=${CTOR_PAGE:-/data/pages/ml}; EQ=${CTOR_EQ:-$PAGE/data/equity}
PYV=${PYV:-/opt/venv/bin/python}
LO=2026-09-25; HI=2026-11-24
probe() { grep -q P42_GRAPH "$C/review_srv.sh" 2>/dev/null && "$BIN" breakout graph --help > /dev/null 2>&1; }      # движок с подкомандой `breakout graph` (TK-776a)
if [ "${1:-}" = --probe ]; then probe; exit $?; fi
TAG=${1:?метка}; G=${2:?граф}
probe || { echo "ждёт движок TK-776a: $C/review_srv.sh или $BIN без графа"; exit 5; }
S=$(date +%s)
step() { local n=$(date +%s); echo "ШАГ $1: $(( n - S )) с"; S=$n; }
echo "прогон $TAG: граф $G, движок $BIN"
P42_CODE="$C" P42_GRAPH="$G" NOPAGE=1 bash "$C/review_srv.sh" "$TAG" "$BIN" "" "$LO" "$HI" || exit $?
S=$(date +%s)
R=$REVIEW/$TAG; RD=$PAGE/data/runs/$TAG; PK=$RD/.pack
export PYTHONUTF8=1 PYTHONDONTWRITEBYTECODE=1 TK674_REBASE=1 TK741_ROOT=/data/p42-tk741 TK736_ROOT=/data/p42-tk736 P42_SIGSX=0:400 TK743_ORDERS=1      # как review_srv.sh
rm -rf "$PK" && mkdir -p "$PK" || exit 7
( cd "$C" && TK745_REVIEW="$R" $PYV tk741_pagedata.py trades "$PK" ) 2>&1 | tail -3
[ -s "$PK/data/trades/index.json" ] || { echo "СТОП: упаковка сделок"; exit 7; }
rm -rf "$RD/trades" && mv "$PK/data/trades" "$RD/trades" && rm -rf "$PK" || exit 7
step "упаковка сделок → data/runs/$TAG/trades"
python3 -I -c 'import sys; sys.path.insert(0, sys.argv[1]); import eq_runs; sys.argv = ["eq_runs"] + sys.argv[2:]; exec(eq_runs.REMOTE)' \
  "$(dirname "$0")" "$EQ" put "$TAG" "конструктор: $TAG" 0 "$REVIEW" || { echo "СТОП: «Эквити» — линия прогона не записана"; exit 6; }
step "эквити → data/equity/runs/$TAG.json"
python3 -I "$C/tk753_book.py" plan "$RD/trades" D30 "$R/book-windows.json" 2>&1 | tail -1 && python3 -I "$C/tk753_book.py" build "$R/book-windows.json" "$PAGE/data/book" 2>&1 | tail -2 \
  || echo "тики окон сделок: не собраны (см. tk753_book.py)"
step "тики окон сделок (data/book)"
echo "готово: $TAG — «Сделки» #trades/$TAG, «Эквити» data/equity/runs/$TAG.json; «Сделки» страницы не тронуты"
