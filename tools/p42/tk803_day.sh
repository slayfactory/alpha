#!/usr/bin/env bash
# TK-803: добавить сутки к наблюдению вперёд R2 (L-567) и базы 0221 на живом движке. Одна команда на сутки (srv):
#   systemd-run --unit=tk803-day --collect -p Nice=10 -p CPUQuota=600% -p MemoryMax=40G bash /data/p42-tk803/code/tk803_day.sh [D]
# D — последние ЗАВЕРШЁННЫЕ сутки UTC (по умолчанию вчера). Окно растёт: T0 05.11 … D (дерево и кэш — заново, `tk794_n2_prep.sh`), счёт — `breakout tick` одним бинарём
# (TK-848: закреплён файлом alpha-master.2f4ffd57e — master с ключом nc24; ссылка /data/p42-live/bin/alpha — движок страницы, её не трогаем), четыре линии base / r2 / f190 / f225
# (PS-1146), отчёт 25.11 … D → <окно>/out/report.md, /data/p42-tk803/report-latest.md, /data/p42-tk803/tk803.sqlite (tk803_tot / _day / _trade / _line).
# Кэш и дерево предыдущих окон удаляются после успеха (out/ остаётся). Один движок счёта за раз: счёт идёт под общим замком /data/p42-engine.lock
# (flock, TK-855: бумажный бот p42-fwdbot считает под ним раз в 5 мин ~1 мин — счёт суток ждёт его прохода, а не падает); при чужом `breakout tick`
# вне замка (не бот /data/tk855/bot) — отказ.
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
PREP=$HERE/tk794_n2_prep.sh; [ -e "$PREP" ] || PREP=$HERE/archive/tk794_n2_prep.sh       # на srv код лежит одним каталогом
ROOT=${ROOT:-/data/p42-tk803}
BIN=${BIN:-/data/p42-live/bin/alpha-master.2f4ffd57e}      # md5 d1d571d8… (= /data/p42-tk848/bin/alpha-nc24.d1d571d8); ворота TK-848: base и r2 байт в байт со счётом 02.12
LO=${LO:-2026-11-25}
T0=${T0:-2026-11-05}
D=${1:-$(date -u -d yesterday +%F)}
W=$ROOT/w-$D
LOG=$ROOT/day.log
mkdir -p "$ROOT"
say() { echo "$(date -u +%FT%TZ) $D $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
[ -s "$W/out/report.md" ] && { say "уже посчитано: $W/out/report.md"; exit 0; }
LOCK=${LOCK:-/data/p42-engine.lock}
other() { pgrep -af "breakout tick" | grep -v -e "/data/tk855/bot/" -e pgrep > /dev/null; }      # чужой движок; проход бота ждём на замке
other && fail "идёт чужой счёт (breakout tick) — один движок за раз"
rm -rf "$W"
say "подготовка окна $T0 … $D"
T0=$T0 R=$W bash "$PREP" "$D" || fail "prep: $(grep FAIL "$W/prep.log" | tail -1)"
say "счёт: $(readlink -f "$BIN")"
exec 9>>"$LOCK"
flock -w 1800 9 || fail "замок $LOCK занят дольше 30 мин"
other && fail "идёт чужой счёт (breakout tick) — один движок за раз"
python3 "$HERE/tk803_fwd.py" run "$BIN" "$W" "$T0" || fail "run"
# TK-899: the new day's aggTrades zips → the tick store + stubs of the same size and mtime (as every older day); still under the engine lock
PACK=$HERE/fwd_pack.py; [ -e "$PACK" ] || PACK=$HERE/tk899/fwd_pack.py
python3 "$PACK" --go >> "$ROOT/pack.log" 2>&1 || say "pack failed (zips stay real, see $ROOT/pack.log)"
exec 9>&-
python3 "$HERE/tk803_fwd.py" report "$W" "$LO" "$D" "$ROOT/tk803.sqlite" > /dev/null || fail "report"
cp "$W/out/report.md" "$ROOT/report-latest.md"
for old in "$ROOT"/w-*; do
  [ "$old" != "$W" ] && [ -d "$old/n2" ] && rm -rf "$old/n2" "$old/list"
done
say "готово: $ROOT/report-latest.md ($(python3 -c 'import json,sys; m=json.load(open(sys.argv[1])); print(m["md5"][:8], m["sec"], "s")' "$W/out/run.json"))"
