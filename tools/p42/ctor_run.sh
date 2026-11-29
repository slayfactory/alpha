#!/usr/bin/env bash
# TK-776b: «Прогнать» вкладки «Конструктор» на srv — граф → прогон review_srv.sh (как review_loop.sh, без выкладки кода) → «Сделки» (data/trades) и «Эквити» (data/equity/runs, первым).
#   bash ctor_run.sh --probe                      — код 0: движок страницы и review_srv.sh принимают граф (TK-776a: `--graph`)
#   bash ctor_run.sh <метка> <граф.json>          — ставит ctor_api.py юнитом rv-run-<метка>; коды: 0 готово, 4 занято (review_srv.sh), 5 ждёт движок TK-776a, иначе — сбой шага
# Сутки входа — два месяца 2026-09-25 … 2026-11-24 (как review_loop.sh по умолчанию). Граф — review_srv.sh переменной P42_GRAPH (TK-776a; копию в каталог прогона кладёт review_srv.sh).
set -uo pipefail
C=${P42_CODE:-/data/p42-review/code}; BIN=${P42_BIN:-/data/p42-live/bin/alpha}; REVIEW=${CTOR_REVIEW:-/data/p42-review}; EQ=${CTOR_EQ:-/data/pages/ml/data/equity}
LO=2026-09-25; HI=2026-11-24
probe() { grep -q P42_GRAPH "$C/review_srv.sh" 2>/dev/null && grep -qaE -- '--graph|graph lower' "$BIN" 2>/dev/null; }
if [ "${1:-}" = --probe ]; then probe; exit $?; fi
TAG=${1:?метка}; G=${2:?граф}
probe || { echo "ждёт движок TK-776a: $C/review_srv.sh или $BIN без графа"; exit 5; }
echo "прогон $TAG: граф $G"
P42_GRAPH="$G" NOPAGE=0 bash "$C/review_srv.sh" "$TAG" "$BIN" "" "$LO" "$HI" || exit $?
python3 -I -c 'import sys; sys.path.insert(0, sys.argv[1]); import eq_runs; sys.argv = ["eq_runs", sys.argv[5], "add", sys.argv[2], sys.argv[3], "1", sys.argv[4]]; exec(eq_runs.REMOTE)' \
  "$(dirname "$0")" "$TAG" "конструктор: $TAG" "$REVIEW" "$EQ" || { echo "«Эквити»: прогон не добавлен"; exit 6; }
echo "готово: «Сделки» и «Эквити» — $TAG"
