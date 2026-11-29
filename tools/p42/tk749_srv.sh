#!/usr/bin/env bash
# TK-749: сторона srv — пакет прогонов воронки «30 дней» (база V0nt, лестница, «один вкл.», «один выкл.», пары). Только srv, один движок за раз; запускать юнитом (tk749_batch.sh делает сам):
#   systemd-run --unit tk749-run --wait --pipe -p MemoryMax=40G -p CPUQuota=490% -p Nice=10 -E THR=7 bash /data/p42-tk749/code/tk749_srv.sh <манифест.tsv> <бинарь> <от ISO> <до ISO> [id,id…]
# Манифест — строки `<id>\t<keep 0|1>\t<ключи клетки k=v …>` (пустые ключи — ровно V0nt; `#` — комментарий). Каждый прогон: клетка → движок на окнах wc и n1 с `P42_FUNNEL` (сутки периода внутри окна)
# → `tk749_funnel.py summary` → <каталог>/f749.json; готовый прогон (есть f749.json) пропускается (не пересчитывать). keep = 1 — оставить файлы воронки и список сетапов для вкладки.
set -uo pipefail
MAN=${1:?манифест}; BIN=${2:?бинарь}; LO=${3:?от}; HI=${4:?до}; ONLY=${5:-}
C=/data/p42-tk749/code; ROOT=/data/p42-tk749/runs
PY=/data/tk592/venv/bin/python; PYV=/opt/venv/bin/python
export PYTHONUTF8=1 PYTHONDONTWRITEBYTECODE=1 TK674_REBASE=1 TK741_ROOT=/data/p42-tk741 TK736_ROOT=/data/p42-tk736
THR=${THR:-7}; CAP=${CAP:-12}
die() { echo "СТОП: $*"; exit "${2:-1}"; }
busy=$(systemctl list-units --no-legend --state=active 'tk7*-run*' 'rv-run*' 2>/dev/null | awk '{print $1}' | grep -v '^tk749-run' | tr '\n' ' ')
[ -z "$busy" ] || die "идёт счёт другого движка ($busy) — один движок за раз; ждать, не останавливать" 4
[ -x "$BIN" ] || die "нет бинаря $BIN" 2
MD5=$(md5sum "$BIN" | cut -d' ' -f1)
export TK700_ENGINE="$BIN" TK700_ENGINE_MD5="$MD5"
cd "$C" || die "нет $C" 2
[ -f selection_bias.py ] || die "нет selection_bias.py — выкладка кладёт его из репо (.claude/skills/alpha-research/scripts, TK-765)" 2
# периоды воронки внутри окон: wc — до 13.11, n1 — с 14.11 (иначе общие сутки считались бы в обоих окнах)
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
  if [ -s "$R/f749.json" ]; then echo "$ID: готов, пропуск"; continue; fi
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
  if [ "${KEEP:-0}" != 1 ]; then rm -rf "$R/trades" "$R/mass.sqlite"; fi
  n=$((n+1)); echo "$ID: $(( $(date +%s) - S )) с (ключи «$KEYS»)"
done < "$MAN"
echo "пакет: прогонов $n, ошибок $bad, $(( $(date +%s) - T0 )) с"
[ "$bad" -eq 0 ]
