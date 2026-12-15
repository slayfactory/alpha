#!/bin/bash
# TK-1112 part B (F3): filters on value columns (`from=` entry lines of `breakout xgrid --entries`) against the engine's own ftab reader, ONE window.
#   systemd-run --unit=tk1112-vf --collect -p MemoryMax=40G -p Nice=10 bash mask_filter_proof.sh <bin> <window> <out dir> <entry line file> <exit spec file>
# steps (the out dir keeps every step; STEP=n starts at step n):
#   1  ONE engine run (`breakout tick`, P42_XBATCH) of the first line of the file, no filter       -> <out>/b1/batch
#   2  `breakout xcols` on <out>/b1/batch/super, the value columns pre_atr1m_bps / pre_flow15_kusd exported as the engine's `--ftab` CSV (`--ftab-cols`) -> <out>/ftab/ftab-<window>.csv
#   3  ONE engine run with `--ftab <that csv>`: the unfiltered config and four filtered twins (fa fo fv fu), built by the engine's own reader (`ftab::skip_set` / `filter_sigs`) -> <out>/b2/batch
#   4  `breakout xgrid --entries`: the 5 batch configs and 4 `from=` lines (the same filters on the unfiltered config, read from the columns of the superset), `en = all`, one run -> <out>/run1 (no fu axis),
#      <out>/run2 (the `fu` axis, the fu = 1 configs); mask_pairs.py compares every twin with its `from=` line
# env: THREADS (8), SIGC (signal cache dir), ENGINE_LOCK_SH, HORIZON_H (72), CAP_GB (8), STEP (1)
set -uo pipefail
BIN=${1:?binary}; w=${2:?window}; OUT=${3:?out dir}; LINES=${4:?entry line file}; SPEC=${5:?exit spec file}
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
. /data/tk1107c/code/windows1107.sh
. ${ENGINE_LOCK_SH:-/data/tk1107c/code/tk1054/engine-lock.sh}
declare -A OWN=([y08]=2025-08-01,2025-08-31 [y09]=2025-09-01,2025-09-30 [y10]=2025-10-01,2025-10-31 [y11]=2025-11-01,2025-11-30 [y12]=2025-12-01,2025-12-31
  [m01]=2026-01-01,2026-01-31 [m02]=2026-02-01,2026-02-28 [m03]=2026-03-01,2026-03-31 [m04]=2026-04-01,2026-04-30 [m05]=2026-05-01,2026-05-31 [m06]=2026-06-01,2026-06-30
  [wa]=2026-07-01,2026-08-25 [wb]=2026-08-26,2026-09-24 [wc]=2026-09-25,2026-11-13 [n1]=2026-11-14,2026-11-24 [fwd]=2026-11-25,2026-12-10)
THREADS=${THREADS:-8}; SIGC=${SIGC-/data/tk1108b/sigcache}; STEP=${STEP:-1}
T25=/data/tk1055/r/tk904w/ticks; T47=/data/tk1055/r/tk947w/ticks; T26=/data/p42-tk599/tick-store
case $w in
  m0*) CA=/data/tk1055/r/tk947w/$w/cache; TR=/data/tk1055/r/tk947w/$w/aggtrades; SY=$(cat /data/tk1055/r/tk947w/$w/symbols.txt); TS=/data/tk1055/r/tk947w/ticks; XR="--ticks $T47 --ticks $T26 --ticks $T25" ;;
  y*) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=$(cat ${P42_SYMS[$w]}); TS=$P42_TICKS25; XR="--ticks $T25 --ticks $T26" ;;
  fwd) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=$(cat $(p42_fwd_syms)); TS=$P42_TICKS; XR="--ticks $T26 --ticks $T25" ;;
  *) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=$(cat ${P42_SYMS[$w]}); TS=$P42_TICKS; XR="--ticks $T26 --ticks $T25" ;;
esac
mkdir -p "$OUT" ${SIGC:+"$SIGC"}
PRIORITY=speed p42_lock_acquire || { echo "FAIL lock busy"; exit 1; }
BASE_LINE=$(grep -vE '^\s*(#|$)' "$LINES" | head -1)
KEYS=${BASE_LINE#* }          # the keys of the unfiltered config (its line without the id)
# one engine call: <variants file> <out dir> <ftab arg>
engine() {
  local var=$1 out=$2 ftab=$3
  env P42_T0=${P42_WT0[$w]} P42_SIDES=short P42_XWIN=$w P42_XOWN=${OWN[$w]} P42_XGRAPH=$P42_GRAPH P42_XHORIZON_H=${HORIZON_H:-72} P42_XBATCH=$out/batch P42_SIGSX_ONLY=1 \
    $BIN breakout tick --cache $CA --trades $TR --variants $var --out $out/engine --symbols "$SY" --threads $THREADS --cap-gb ${CAP_GB:-8} \
      --tick-store $TS --tick-store-cap-gb 2 --tick-store-min-free-gb 5 --graph $P42_GRAPH --ftab $ftab ${SIGC:+--sig-cache $SIGC} > $out/log 2>&1
  echo "engine rc=$? ($out)"; grep -E "xgrid batch" $out/log | cut -c1-300 | head -3
}
T=$(date +%s.%N)
if [ "$STEP" -le 1 ]; then
  echo "== 1 engine run, the unfiltered config"
  mkdir -p "$OUT/b1"; echo "a $KEYS" > "$OUT/variants1.txt"
  engine "$OUT/variants1.txt" "$OUT/b1" @hot
fi
if [ "$STEP" -le 2 ]; then
  echo "== 2 xcols on the superset, value columns exported as the engine's ftab csv"
  $BIN breakout xcols --table "$OUT/b1/batch/super" $XR --threads 4 > "$OUT/xcols.log" 2>&1; echo "xcols rc=$?"; tail -n 2 "$OUT/xcols.log" | cut -c1-300
  mkdir -p "$OUT/ftab"
  $BIN breakout xcols --table "$OUT/b1/batch/super" --ftab-cols pre_atr1m_bps,pre_flow15_kusd --out "$OUT/ftab" 2>&1 | tail -n 2
  ls -la "$OUT/ftab"
fi
CSV=$(ls "$OUT"/ftab/ftab-*.csv | head -1)
# thresholds: the 60 % quantile of the atr column (`hi` drops the values above: about 40 % of the rows), the 30 % quantile of the flow column (`lo` drops the values below: about 30 %)
read -r FV_HI FV_LO < <(python3 - "$CSV" <<'PY'
import csv, sys
rows = list(csv.DictReader(open(sys.argv[1])))
def q(name, p):
    v = sorted(float(r[name]) for r in rows if r[name] != "")
    return v[int(p * (len(v) - 1))]
print(q("pre_atr1m_bps", 0.6), q("pre_flow15_kusd", 0.3))
PY
)
echo "thresholds: atr hi $FV_HI, flow lo $FV_LO (csv $CSV)"
YH="fa=pre_atr1m_bps fo=hi fv=$FV_HI"; ZL="fa=pre_flow15_kusd fo=lo fv=$FV_LO"
if [ "$STEP" -le 3 ]; then
  echo "== 3 ONE engine run with --ftab <csv>: the config and four filtered twins"
  mkdir -p "$OUT/b2"
  { echo "a $KEYS"; echo "yh1 $KEYS $YH fu=1"; echo "yh0 $KEYS $YH fu=0"; echo "zl1 $KEYS $ZL fu=1"; echo "zl0 $KEYS $ZL fu=0"; } > "$OUT/variants2.txt"
  engine "$OUT/variants2.txt" "$OUT/b2" "$CSV"
  cp "$OUT/b1/batch/super/xcols.json" "$OUT/b1/batch/super/xcols.bin" "$OUT/b2/batch/super/"
fi
if [ "$STEP" -le 4 ]; then
  echo "== 4 one xgrid run over the batch: twins and from= lines"
  { cat "$OUT/variants2.txt"
    echo "dyh1 from=a $KEYS $YH fu=1"; echo "dyh0 from=a $KEYS $YH fu=0"; echo "dzl1 from=a $KEYS $ZL fu=1"; echo "dzl0 from=a $KEYS $ZL fu=0"
    # negative control: the threshold of the atr filter 10 % lower — a filter that is not the engine's must be found
    echo "xh1 from=a $KEYS fa=pre_atr1m_bps fo=hi fv=$(python3 -c "print($FV_HI*0.9)") fu=1"; } > "$OUT/entries1.txt"
  grep -E '^(a|yh1|zl1|dyh1|dzl1) ' "$OUT/entries1.txt" > "$OUT/entries2.txt"
  { cat "$SPEC"; echo "c = 0 3 30"; echo "m = 2 3"; echo "en = all"; } > "$OUT/spec1.txt"
  { cat "$OUT/spec1.txt"; echo "fu = 0 1"; } > "$OUT/spec2.txt"
  for r in 1 2; do
    $BIN breakout xgrid --table "$OUT/b2/batch" --graph $P42_GRAPH --entries "$OUT/entries$r.txt" --spec "$OUT/spec$r.txt" --out "$OUT/run$r" --threads $THREADS --rung ${RUNG:-10} --topk 100 --dump --verify-boxes 2 > "$OUT/run$r.log" 2>&1
    echo "xgrid run$r rc=$?"; grep -E "^xgrid: .* variants in|rc=" "$OUT/run$r.log" | cut -c1-260 | head -2
    python3 "$HERE/mask_pairs.py" "$OUT/run$r" "$OUT/entries$r.txt" yh1=dyh1 zl1=dzl1 $( [ $r = 1 ] && echo yh0=dyh0 zl0=dzl0 !yh1=xh1 )
  done
fi
echo "wall $(awk -v a="$T" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s"
