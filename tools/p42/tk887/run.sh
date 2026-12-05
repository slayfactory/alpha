#!/bin/bash
# TK-887 (В-256): «Сделки» · «База + ночь · 2,5 % · плечо 5» — the frozen base K0N (В-254 + В-255 stop 2,5 % lev 5 + skip of signals 00:00–03:59 GMT+4) over 01.01 … 05.12.
# No engine run (В-213): the trade files are the gated TK-886 step-1 engine run `cn` (/data/tk886/gate/{hist/<w>,fwd}/cn, = /data/tk861/b25 minus night trades, 401 = 401 rows,
# kb/task/TK-886/gate.txt). The page data are built by the same tk856_build.py as /data/tk861/b25 (МПП / МПУ from the tick store, charts, fills); the caches of b25 (mpp2.json, charts) are reused
# — the key is the trade itself (sym | signal ms | exit ms | net). Then the tick files (tk753_book.py, ready ones skipped) and the equity run (tk887_eq.py).
#   systemd-run --unit=tk887-build --collect -p MemoryMax=20G -p CPUQuota=300% -p Nice=15 bash /data/tk887/code/run.sh
set -uo pipefail
ROOT=/data/tk887/root; C=/data/tk887/code; G=/data/tk886/gate; B25=/data/tk861/b25; PAGE=/data/pages/ml
D=${1:-2026-12-04}      # last archive day of the forward window (tree /data/p42-tk803/w-D/n2); later days — the bot's data (live rows), as in b25
LOG=$ROOT/run.log
mkdir -p "$ROOT/hist" "$ROOT/fwd/w-$D" "$ROOT/live"
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
for w in m01 m02 m03 m04 m05 m06 wa wb wc n1; do
  [ -s "$G/hist/$w/cn/short-orders.csv" ] || { say "FAIL no $G/hist/$w/cn"; exit 1; }
  mkdir -p "$ROOT/hist/$w"; ln -sfn "$G/hist/$w/cn" "$ROOT/hist/$w/cn"
done
[ -s "$G/fwd/cn/short-orders.csv" ] || { say "FAIL no $G/fwd/cn"; exit 1; }
ln -sfn "$G/fwd/cn" "$ROOT/fwd/w-$D/cn"
for f in short-trades.csv short-orders.csv short-setup.csv meta.json; do cp -p "$G/fwd/cn/$f" "$ROOT/live/$f.new" && mv -f "$ROOT/live/$f.new" "$ROOT/live/$f"; done
[ -e "$ROOT/mpp2.json" ] || cp -p "$B25/mpp2.json" "$ROOT/mpp2.json"
[ -d "$ROOT/charts" ] || cp -al "$B25/charts" "$ROOT/charts"
export TK_LINE=cn TK_SUB=trades-k0n TK_PER=K0N TK_PNAME='База + ночь · 2,5 % · плечо 5' TK_LEV=5 TK_STOP=2.5
export TK_NOTE='база + ночной фильтр (В-254 + В-255 + пропуск сигналов 00:00–03:59 GMT+4, В-256), стоп 2,5 %, плечо 5; Binance; 01.01–24.11 — окна TK-847, 25.11 — окно вперёд TK-803, далее данные бота; сделки — прогон движка TK-886 cn'
flock -w 900 "$ROOT/.build.lock" /data/tk592/venv/bin/python "$C/tk856_build.py" "$ROOT" "$D" "$PAGE" >> "$LOG" 2>&1 || { say "FAIL build"; exit 1; }
say "build: $(tail -2 "$LOG" | cut -c1-200 | tr '\n' ' ')"
W=$ROOT/book-windows.json
python3 -I "$C/tk753_book.py" plan "$PAGE/data/trades-k0n" ALL "$W" >> "$ROOT/books.log" 2>&1 &&
  flock -w 3000 "$PAGE/data/.book.lock" env TK753_JOBS=3 python3 -I "$C/tk753_book.py" build "$W" "$PAGE/data/book" >> "$ROOT/books.log" 2>&1 || { say "FAIL books, see $ROOT/books.log"; exit 1; }
python3 -I "$C/tk887_eq.py" "$PAGE" k0n "База + ночь · 2,5 % · плечо 5 · 01.01–05.12" >> "$LOG" 2>&1 || { say "FAIL equity run"; exit 1; }
say "done"
