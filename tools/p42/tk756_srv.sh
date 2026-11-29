#!/usr/bin/env bash
# TK-756: сторона srv — пакет прогонов «сжатие NATR вместо порога» на «30 днях» (v1-own, ключи nq/nr/nb) + прежние окна m01…m06. Только srv, один движок за раз; юнитом (tk756_batch.sh делает сам):
#   systemd-run --unit tk756-run --wait --pipe -p MemoryMax=40G -p CPUQuota=490% -p Nice=10 -E THR=7 bash /data/p42-tk756/code/tk756_srv.sh <манифест.tsv> <бинарь> <от ISO> <до ISO> [id,id…]
# Манифест — строки `<id>\t<keep 0|1>\t<ключи клетки k=v …>`. Прогон: клетка `rv-<id>` → движок на wc и n1 (P42_FUNNEL на сутки периода) → воронка (f749.json: сетапов, кандидатов) → движок на m01…m06 (`<id>-h1`).
# Готовый прогон (есть f749.json и каталог <id>-h1) пропускается. Отчёт — `tk756_report.py` (/opt/venv/bin/python).
set -uo pipefail
MAN=${1:?манифест}; BIN=${2:?бинарь}; LO=${3:?от}; HI=${4:?до}; ONLY=${5:-}
C=/data/p42-tk756/code; ROOT=/data/p42-tk756/runs
PY=/data/tk592/venv/bin/python; PYV=/opt/venv/bin/python
export PYTHONUTF8=1 PYTHONDONTWRITEBYTECODE=1 TK674_REBASE=1 TK741_ROOT=/data/p42-tk741 TK736_ROOT=/data/p42-tk736
export P42_SIGSX=0:400 TK743_ORDERS=1
THR=${THR:-7}; CAP=${CAP:-12}
die() { echo "СТОП: $*"; exit "${2:-1}"; }
busy=$(systemctl list-units --no-legend --state=active 'tk7*-run*' 'rv-run*' 2>/dev/null | awk '{print $1}' | grep -v '^tk756-run' | tr '\n' ' ')
[ -z "$busy" ] || die "идёт счёт другого движка ($busy) — один движок за раз; ждать, не останавливать" 4
[ -x "$BIN" ] || die "нет бинаря $BIN" 2
MD5=$(md5sum "$BIN" | cut -d' ' -f1)
export TK700_ENGINE="$BIN" TK700_ENGINE_MD5="$MD5"
cd "$C" || die "нет $C" 2
[ -f selection_bias.py ] || die "нет selection_bias.py — выкладка кладёт его из репо (.claude/skills/alpha-research/scripts, TK-765)" 2
WC_HI=2026-11-13; N1_LO=2026-11-14
fmin() { [[ "$1" < "$2" ]] && echo "$1" || echo "$2"; }
fmax() { [[ "$1" > "$2" ]] && echo "$1" || echo "$2"; }
FWC="$LO:$(fmin "$HI" "$WC_HI")"; FN1="$(fmax "$LO" "$N1_LO"):$HI"
echo "пакет: движок $BIN md5 $MD5; сутки $LO … $HI (воронка wc $FWC, n1 $FN1)"
T0=$(date +%s); n=0; bad=0
while IFS=$'\t' read -r ID KEEP KEYS; do
  [ -z "${ID:-}" ] && continue
  case $ID in \#*) continue;; esac
  if [ -n "$ONLY" ] && ! echo ",$ONLY," | grep -q ",$ID,"; then continue; fi
  R=$ROOT/$ID
  if [ -s "$R/f749.json" ] && [ -d "$R/trades/$ID-h1" ]; then echo "$ID: готов, пропуск"; continue; fi
  rm -rf "$R" && mkdir -p "$R/log" "$R/trades" || die "каталог $R" 2
  S=$(date +%s)
  mass() {   # run-id, остальное — аргументы mass.py run
    local RID=$1; shift
    $PY mass.py run --db "$R/mass.sqlite" --run-id "$RID" --class A --vmax 800 --sigmax 26 --threads "$THR" --cap-gb "$CAP" --keep-trades "$R/trades" "$@" >> "$R/log/$RID.log" 2>&1
    local rc=$?; [ $rc -eq 0 ] || echo "$RID rc=$rc: $(tail -1 "$R/log/$RID.log" | cut -c1-200)"; return $rc
  }
  $PY review_cells.py build "$R" "$ID" "$KEYS" > "$R/log/cells.log" 2>&1 || { cat "$R/log/cells.log"; echo "$ID: клетка не построена"; bad=$((bad+1)); continue; }
  P42_FUNNEL=$FWC mass "$ID-sel" --cellset "rv-$ID" --dry --wins wc --sides short || { echo "$ID: движок wc"; bad=$((bad+1)); continue; }
  P42_FUNNEL=$FN1 TK700_WINSET=n1 mass "$ID-n1" --cellset "rv-$ID" --wins n1 --sides short || { echo "$ID: движок n1"; bad=$((bad+1)); continue; }
  K=; [ "${KEEP:-0}" = 1 ] && K=keep
  $PYV tk749_funnel.py summary "$R" "$ID" "$LO" "$HI" $K 2>&1 | tail -3 | tee "$R/log/summary.log"
  [ -s "$R/f749.json" ] || { echo "$ID: нет f749.json"; bad=$((bad+1)); continue; }
  mass "$ID-h1" --cellset "rv-$ID" --wins m01,m02,m03,m04,m05,m06 --sides short || { echo "$ID: движок m01…m06"; bad=$((bad+1)); continue; }
  n=$((n+1)); echo "$ID: $(( $(date +%s) - S )) с (ключи «$KEYS»)"
done < "$MAN"
echo "пакет: прогонов $n, ошибок $bad, $(( $(date +%s) - T0 )) с"
[ "$bad" -eq 0 ]
