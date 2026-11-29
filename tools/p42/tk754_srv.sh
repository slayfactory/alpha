#!/usr/bin/env bash
# TK-754: сторона srv — вселенная интерактивной «Воронки» (`P42_UNIVERSE`) и прогоны движка для гейта точности. Только srv, один движок за раз; запускать юнитом (tk754_batch.sh делает сам):
#   systemd-run --unit tk754-run --wait --pipe -p MemoryMax=40G -p CPUQuota=490% -p Nice=10 -E THR=7 bash /data/p42-tk754/code/tk754_srv.sh <манифест.tsv> <бинарь> <от ISO> <до ISO> [id,id…]
# Манифест — строки `<id>\t<режим u|e|s>\t<ключи клетки k=v …>`: `u` — вселенная (движок с `P42_UNIVERSE`, файлы `<cid>-universe*.csv`), `e` — обычный прогон движка (сделки для сверки), `s` — замер размера вселенной (`P42_UNIVERSE_STAT`, без исходов), `w` — «раньше»: окна wa, wb, m02…m06.
# Периоды — как у воронки TK-749: окно wc до 13.11, окно n1 с 14.11 (иначе общие сутки считались бы дважды). Готовый прогон (есть файл `.done`) пропускается (не пересчитывать).
set -uo pipefail
MAN=${1:?манифест}; BIN=${2:?бинарь}; LO=${3:?от}; HI=${4:?до}; ONLY=${5:-}
C=/data/p42-tk754/code; ROOT=/data/p42-tk754/runs
PY=/data/tk592/venv/bin/python
export PYTHONUTF8=1 PYTHONDONTWRITEBYTECODE=1 TK674_REBASE=1 TK741_ROOT=/data/p42-tk741 TK736_ROOT=/data/p42-tk736
THR=${THR:-7}; CAP=${CAP:-12}
die() { echo "СТОП: $*"; exit "${2:-1}"; }
busy=$(systemctl list-units --no-legend --state=active 'tk7*-run*' 'rv-run*' 2>/dev/null | awk '{print $1}' | grep -v '^tk754-run' | tr '\n' ' ')
[ -z "$busy" ] || die "идёт счёт другого движка ($busy) — один движок за раз; ждать, не останавливать" 4
[ -x "$BIN" ] || die "нет бинаря $BIN" 2
MD5=$(md5sum "$BIN" | cut -d' ' -f1)
export TK700_ENGINE="$BIN" TK700_ENGINE_MD5="$MD5"
cd "$C" || die "нет $C" 2
[ -f selection_bias.py ] || die "нет selection_bias.py — выкладка кладёт его из репо (.claude/skills/alpha-research/scripts, TK-765)" 2
WC_HI=2026-11-13; N1_LO=2026-11-14
fmin() { [[ "$1" < "$2" ]] && echo "$1" || echo "$2"; }
fmax() { [[ "$1" > "$2" ]] && echo "$1" || echo "$2"; }
# вселенная пишет минуты с начала сетки окна (wc — 01.09, n1 — 25.10; движок сам обрезает дату началом сетки): сетап, торговавшийся до периода, расходует уровень — как в движке; в итог идут сутки входа периода (tk754_pack.py)
WIN_ALL=2026-01-01    # любая дата раньше начала сетки окна: период обрезается началом сетки (`funnel::period`)
FWC="$WIN_ALL:$(fmin "$HI" "$WC_HI")"; FN1="$WIN_ALL:$HI"
echo "пакет: движок $BIN md5 $MD5; сутки $LO … $HI (вселенная wc $FWC, n1 $FN1)"
T0=$(date +%s); n=0; bad=0
while IFS=$'\t' read -r ID MODE KEYS; do
  [ -z "${ID:-}" ] && continue
  case $ID in \#*) continue;; esac
  if [ -n "$ONLY" ] && ! echo ",$ONLY," | grep -q ",$ID,"; then continue; fi
  R=$ROOT/$ID
  if [ -e "$R/.done" ]; then echo "$ID: готов, пропуск"; continue; fi
  rm -rf "$R" && mkdir -p "$R/log" "$R/trades" || die "каталог $R" 2
  S=$(date +%s)
  mass() {   # run-id, остальное — аргументы mass.py run
    local RID=$1; shift
    $PY mass.py run --db "$R/mass.sqlite" --run-id "$RID" --class A --vmax 800 --sigmax 26 --threads "$THR" --cap-gb "$CAP" --keep-trades "$R/trades" "$@" >> "$R/log/$RID.log" 2>&1
    local rc=$?; [ $rc -eq 0 ] || echo "$RID rc=$rc: $(tail -1 "$R/log/$RID.log" | cut -c1-200)"; return $rc
  }
  $PY review_cells.py build "$R" "$ID" "$KEYS" > "$R/log/cells.log" 2>&1 || { cat "$R/log/cells.log"; echo "$ID: клетка не построена"; bad=$((bad+1)); continue; }
  case $MODE in
    w) # «раньше» (проверка): окна wa, wb и m02…m06 — вселенная с начала сетки до конца зачётных суток окна; wc и n1 берутся из режима u
       ( export P42_UNIVERSE=$WIN_ALL:2026-10-02; mass "$ID-sel" --cellset "rv-$ID" --dry --wins wa,wb --sides short ) || { echo "$ID: движок wa,wb"; bad=$((bad+1)); continue; }
       ( export P42_UNIVERSE=$WIN_ALL:2026-06-30; mass "$ID-h1" --cellset "rv-$ID" --wins m02,m03,m04,m05,m06 --sides short ) || { echo "$ID: движок m02…m06"; bad=$((bad+1)); continue; };;
    *) case $MODE in
         u) EW="P42_UNIVERSE=$FWC"; EN="P42_UNIVERSE=$FN1";;
         s) EW="P42_UNIVERSE=$FWC P42_UNIVERSE_STAT=1"; EN="P42_UNIVERSE=$FN1 P42_UNIVERSE_STAT=1";;
         *) EW="P42_X=1"; EN="P42_X=1";;
       esac
       ( export $EW; mass "$ID-sel" --cellset "rv-$ID" --dry --wins wc --sides short ) || { echo "$ID: движок wc"; bad=$((bad+1)); continue; }
       ( export $EN TK700_WINSET=n1; mass "$ID-n1" --cellset "rv-$ID" --wins n1 --sides short ) || { echo "$ID: движок n1"; bad=$((bad+1)); continue; };;
  esac
  grep -h "вселенная" "$R"/trades/*/*.log "$R"/log/*.log 2>/dev/null | tail -8
  grep -h "вселенная" /data/p42-tk754/runs/$ID/*.log 2>/dev/null | tail -5
  touch "$R/.done"; n=$((n+1)); echo "$ID: $(( $(date +%s) - S )) с (режим $MODE, ключи «$KEYS»)"
done < "$MAN"
echo "пакет: прогонов $n, ошибок $bad, $(( $(date +%s) - T0 )) с"
[ "$bad" -eq 0 ]
