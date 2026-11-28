#!/usr/bin/env bash
# TK-749: гейт «воронка и ключи выключены — сделки побайтно прежние» (рефакторинг fw_parts; ключ P42_FUNNEL не задан). База шорта V0nt (TK-741, этап `nt`) на 10 окнах движком этой ветки (с `--keep-orders`, как TK-743)
# против файлов прогона TK-743 (бинарь /data/p42-tk743/bin/alpha-tk743): trades, orders, setup — `cmp`, все окна. Только srv, один движок за раз:
#   systemd-run --unit tk749-gate -p MemoryMax=40G -p CPUQuota=490% -p Nice=10 -p WorkingDirectory=/data/p42-tk749/code bash /data/p42-tk749/code/tk749_gate.sh <бинарь> <md5> [окна]
# Код — копия `tools/p42` в /data/p42-tk749/code (LF); результат — /data/p42-tk749/trades/tk749-nt-{h1,sel,n1}/<окно>/; итог — строка «гейт: …» в /data/p42-tk749/log/gate.log.
# [окна] — по умолчанию все десять (m01…m06, wa, wb, wc, n1); «m02» — только окно m02.
set -uo pipefail
BIN=${1:?бинарь}; BIN_MD5=${2:?md5}; WINS=${3:-all}
C=/data/p42-tk749/code; LOG=/data/p42-tk749/log; KEEP=/data/p42-tk749/trades; REF=/data/p42-tk743/trades
PY=/data/tk592/venv/bin/python; DB=/data/p42-tk749/mass741.sqlite
export PYTHONUTF8=1 TK674_REBASE=1 TK741_ROOT=/data/p42-tk749 TK736_ROOT=/data/p42-tk736
export P42_SIGSX=0:400 TK743_ORDERS=1
export TK700_ENGINE="$BIN" TK700_ENGINE_MD5="$BIN_MD5"
THR=${THR:-7}; CAP=${CAP:-12}
cd "$C" || exit 1
mkdir -p "$LOG" "$KEEP"
T0=$(date +%s)
say() { echo "$(date -u +%FT%TZ) [$(( $(date +%s) - T0 )) s] $*" | tee -a "$LOG/gate.log"; }
mass() {   # run-id, остальное — аргументы tk700_mass.py run
  local R=$1; shift
  $PY tk700_mass.py run --db "$DB" --run-id "$R" --class A --vmax 800 --sigmax 26 --threads "$THR" --cap-gb "$CAP" --keep-trades "$KEEP" "$@" >> "$LOG/$R.log" 2>&1
  local rc=$?; say "$R rc=$rc: $(tail -1 "$LOG/$R.log" | cut -c1-200)"; return $rc
}
say "старт гейта: V0nt, окна $WINS, движок $BIN md5 $BIN_MD5"
$PY tk741_cells.py build nt >> "$LOG/cells-nt.log" 2>&1 || { say "СТОП: набор nt"; exit 2; }
if [ "$WINS" = all ]; then
  mass "tk749-nt-h1"  --cellset "tk741-nt" --wins m01,m02,m03,m04,m05,m06 --sides short || exit 3
  mass "tk749-nt-sel" --cellset "tk741-nt" --dry --wins wa,wb,wc --sides short || exit 3
  TK700_WINSET=n1 mass "tk749-nt-n1" --cellset "tk741-nt" --wins n1 --sides short || exit 3
else
  mass "tk749-nt-h1" --cellset "tk741-nt" --wins "$WINS" --sides short || exit 3
fi
n=0; bad=0
for R in h1 sel n1; do
  for W in "$KEEP"/tk749-nt-$R/*/; do
    [ -d "$W" ] || continue
    w=$(basename "$W")
    for f in "$W"*.csv; do
      b=$(basename "$f"); g="$REF/tk743-nt-$R/$w/$b"
      case "$b" in *-trades.csv|*-orders.csv|*-setup.csv) ;; *) continue ;; esac
      if cmp -s "$f" "$g"; then n=$((n+1)); else bad=$((bad+1)); say "РАЗЛИЧИЕ: $f против $g"; fi
    done
  done
done
say "гейт: файлов равны $n, различий $bad (trades + orders + setup; эталон — прогон TK-743, /data/p42-tk743/bin/alpha-tk743)"
[ "$bad" -eq 0 ] && [ "$n" -gt 0 ]
