#!/usr/bin/env bash
# TK-754: «пересчитать движком» — один набор правил интерактивной «Воронки» штатным движком (настоящий портфель: занятая монета, пауза, лимит мест) на «30 днях» (окна wc + n1) с воронкой уровней (причины отказов).
# Запускает страница-сервер (ml_page_server.py, POST /api/recalc) юнитом rv-run-ui-<хэш>; ключи собраны сервером из белого списка, сюда приходят уже проверенными. Только srv, один движок за раз:
#   systemd-run --unit rv-run-ui-<хэш> -p MemoryMax=40G -p CPUQuota=490% -p Nice=10 -E THR=7 bash /data/p42-tk754/code/tk754_recalc.sh <хэш> "<ключи клетки k=v …>"
# Результат — /data/p42-tk754/recalc/<хэш>/result.json (сделки, Σ $, причины отказов по сетапам); при ошибке — error.txt. Кэш по хэшу ключей: готовый результат не пересчитывается (В-213).
set -uo pipefail
H=${1:?хэш}; KEYS=${2:?ключи}
case $H in *[!a-f0-9]*|"") echo "хэш — hex"; exit 2;; esac
ROOT=/data/p42-tk754/recalc; R=$ROOT/$H; C=/data/p42-tk754/code
BIN=${BIN:-/data/p42-tk756/bin/alpha-tk756u}; LO=2026-10-26; HI=2026-11-24
PY=/data/tk592/venv/bin/python; PYV=/opt/venv/bin/python
export PYTHONUTF8=1 PYTHONDONTWRITEBYTECODE=1 TK674_REBASE=1 TK741_ROOT=/data/p42-tk741 TK736_ROOT=/data/p42-tk736
THR=${THR:-7}; CAP=${CAP:-12}
mkdir -p "$ROOT"
fail() { echo "$*" > "$R/error.txt"; echo "СТОП: $*"; exit "${2:-1}"; }
[ -s "$R/result.json" ] && { echo "готов (кэш)"; exit 0; }
busy=$(systemctl list-units --no-legend --state=active 'tk7*-run*' 'rv-run*' 2>/dev/null | awk '{print $1}' | grep -v "^rv-run-ui-$H" | tr '\n' ' ')
rm -rf "$R"; mkdir -p "$R/log" "$R/trades"
[ -z "$busy" ] || fail "занято: $busy" 4
[ -x "$BIN" ] || fail "нет бинаря $BIN" 2
MD5=$(md5sum "$BIN" | cut -d' ' -f1)
export TK700_ENGINE="$BIN" TK700_ENGINE_MD5="$MD5"
cd "$C" || fail "нет $C" 2
[ -f selection_bias.py ] || fail "нет selection_bias.py — выкладка кладёт его из репо (.claude/skills/alpha-research/scripts, TK-765)" 2
$PY review_cells.py build "$R" "ui$H" "$KEYS" > "$R/log/cells.log" 2>&1 || fail "клетка не построена: $(tail -1 "$R/log/cells.log" | cut -c1-200)"
mass() {
  local RID=$1; shift
  $PY mass.py run --db "$R/mass.sqlite" --run-id "$RID" --class A --vmax 800 --sigmax 26 --threads "$THR" --cap-gb "$CAP" --keep-trades "$R/trades" "$@" >> "$R/log/$RID.log" 2>&1
}
( export P42_FUNNEL=$LO:2026-11-13; mass "ui$H-sel" --cellset "rv-ui$H" --dry --wins wc --sides short ) || fail "движок wc: $(tail -1 "$R/log/ui$H-sel.log" | cut -c1-200)"
( export P42_FUNNEL=2026-11-14:$HI TK700_WINSET=n1; mass "ui$H-n1" --cellset "rv-ui$H" --wins n1 --sides short ) || fail "движок n1: $(tail -1 "$R/log/ui$H-n1.log" | cut -c1-200)"
$PYV tk754_recalc_res.py "$R" "ui$H" "$LO" "$HI" "$KEYS" "$MD5" > "$R/log/res.log" 2>&1 || fail "результат: $(tail -1 "$R/log/res.log" | cut -c1-200)"
[ -s "$R/result.json" ] || fail "нет result.json"
rm -rf "$R/trades" "$R/mass.sqlite"
echo "готово: $(head -c 200 "$R/result.json" | cut -c1-120)"
