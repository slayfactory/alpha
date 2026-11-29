#!/usr/bin/env bash
# TK-761: прогоны движка этой ветки по клеткам «V0nt + ключи» на окнах SEL (wa, wb, wc) и N1 (n1) — по одному, подряд; сделки, заявки, setup.csv и журнал движка — в /data/p42-tk761/runs/<метка>.
#   systemd-run --unit tk761-run --wait --pipe -p MemoryMax=40G -p CPUQuota=600% -p Nice=10 bash /data/p42-review/code/tk761_srv.sh <бинарь> "<метка>|<окна sel>|<ключи>" …
# <окна sel> — окна прогона «sel» через запятую (wa,wb,wc или wc); окно n1 — всегда. Один движок счёта за раз: идёт юнит tk7*-run / rv-run* — отказ.
set -uo pipefail
BIN=${1:?бинарь}; shift
C=/data/p42-review/code; ROOT=/data/p42-tk761/runs; PY=/data/tk592/venv/bin/python
export PYTHONUTF8=1 PYTHONDONTWRITEBYTECODE=1 TK674_REBASE=1 TK741_ROOT=/data/p42-tk741 TK736_ROOT=/data/p42-tk736
export P42_SIGSX=0:400 TK743_ORDERS=1 TK761_ENGLOG=1
THR=${THR:-6}; CAP=${CAP:-12}
die() { echo "СТОП: $*"; exit "${2:-1}"; }
busy=$(systemctl list-units --no-legend --state=active 'tk7*-run*' 'rv-run*' 2>/dev/null | awk '{print $1}' | grep -v '^tk761-run' | tr '\n' ' ')
[ -z "$busy" ] || die "идёт счёт другого движка ($busy) — один движок за раз" 4
[ -x "$BIN" ] || die "нет бинаря $BIN" 2
MD5=$(md5sum "$BIN" | cut -d' ' -f1); export TK700_ENGINE="$BIN" TK700_ENGINE_MD5="$MD5"
cd "$C" || die "нет $C" 2
[ -f selection_bias.py ] || die "нет selection_bias.py — выкладка кладёт его из репо (.claude/skills/alpha-research/scripts, TK-765)" 2
for spec in "$@"; do
  IFS='|' read -r TAG WINS KEYS <<< "$spec"
  R=$ROOT/$TAG; rm -rf "$R" && mkdir -p "$R/log" "$R/trades" || die "каталог $R" 2
  S=$(date +%s)
  echo "$TAG: движок $BIN md5 $MD5; окна $WINS + n1; ключи «$KEYS»"
  printf '%s\n' "$KEYS" > "$R/keys.txt"
  $PY review_cells.py build "$R" "$TAG" "$KEYS" > "$R/log/cells.log" 2>&1 || { cat "$R/log/cells.log"; die "клетка $TAG" 2; }
  for part in sel n1; do
    if [ $part = sel ]; then W=$WINS; ENV=(); else W=n1; ENV=(TK700_WINSET=n1); fi
    env "${ENV[@]}" $PY mass.py run --db "$R/mass.sqlite" --run-id "$TAG-$part" --class A --vmax 800 --sigmax 26 --threads "$THR" --cap-gb "$CAP" \
      --keep-trades "$R/trades" --cellset "rv-$TAG" $([ $part = sel ] && echo --dry) --wins "$W" --sides short >> "$R/log/$part.log" 2>&1 || { tail -5 "$R/log/$part.log"; die "движок $TAG $part" 3; }
  done
  echo "$TAG: готово за $(( $(date +%s) - S )) с"
done
