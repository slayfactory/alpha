#!/bin/bash
# TK-1108 part C: the rule columns (`xcols.json` + `xcols.bin`) beside every table of <tables root>/<window>/<entry id>/ — one `breakout xcols` call per window (not an engine run: no lock).
#   bash build_xcols.sh <binary> <tables root> [windows…]      env: THREADS (default 4), ENTRY (default x_e25_cn)
# The tick roots per window are the ones the engine read the tape from (`build_tables.sh`): y* = the 2025 farm, m0* = the TK-947 farm, the others the proven store; the other roots follow as fallbacks.
set -uo pipefail
BIN=${1:?binary}; ROOT=${2:?tables root}; shift 2
WINS=${*:-y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc n1 fwd}
T25=/data/tk1055/r/tk904w/ticks; T47=/data/tk1055/r/tk947w/ticks; T26=/data/p42-tk599/tick-store
s0=$(date +%s.%N)
for w in $WINS; do
  case $w in
    y*) R="--ticks $T25 --ticks $T26" ;;
    m0*) R="--ticks $T47 --ticks $T26 --ticks $T25" ;;
    *) R="--ticks $T26 --ticks $T25" ;;
  esac
  $BIN breakout xcols --table $ROOT/$w/${ENTRY:-x_e25_cn} $R --threads ${THREADS:-4} || echo "FAIL $w"
done
echo "all windows wall $(awk -v a="$s0" -v b="$(date +%s.%N)" "BEGIN{printf \"%.1f\", b-a}") s"
