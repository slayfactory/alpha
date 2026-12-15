#!/bin/bash
# TK-1107 wave 2C: the P-SIG dump = ONE campaign of the TK-1054 part 2 driver (pool 2 x 4 threads, the resident `--jobs` call per window, --sig-cache ON) over the 16 windows,
# one cell file per window (cells_<w>.txt, built by p2c_cells.py: the `lw` of the weekly level source depends on the window T0).
#   systemd-run --unit=tk1107-2c-run --collect -p MemoryMax=40G -p Nice=10 bash /data/tk1107_2c/code/p2c_run.sh [out dir]
# Driver = the 1C driver (tools/p42/tk1054/driver.sh with the m01-m06 path rewritten) + ONE more rewrite: the cells-file path of a batch may carry the placeholder @W@ (the window).
# The stub link trees of 1C (/data/tk1107c/r) are reused through windows1107.sh; the signal cache is the shared /data/p42-sigcache; P42_SIGSX dumps every phase-1 signal of every cell.
set -uo pipefail
R=/data/tk1107_2c; CODE=$R/code; C1=/data/tk1107c; OUT=${1:-$R/run}
mkdir -p $OUT $R/cells
sed -e 's#/data/tk947/w#/data/tk1055/r/tk947w#g' \
    -e 's#echo "${CELLS\[$n\]} $R/$n/run/$w"#echo "${CELLS[$n]//@W@/$w} $R/$n/run/$w"#' \
    -e 's#\[ -s "$2" \] || { say "FAIL no cells file#[ -s "${2//@W@/y08}" ] || { say "FAIL no cells file#' \
    -e 's#cells=${CELLS\[$1\]}#cells=${CELLS[$1]//@W@/$2}#' $C1/code/tk1054/driver.sh > $CODE/driver.sh
[ "$(grep -c '@W@' $CODE/driver.sh)" = 3 ] || { echo "FAIL driver rewrite (@W@ count $(grep -c '@W@' $CODE/driver.sh))"; exit 1; }
cp $C1/code/tk1054/engine-lock.sh $CODE/engine-lock.sh
cp $C1/code/windows1107.sh $CODE/windows1107.sh
. $CODE/windows1107.sh
WL=${WINS:-y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc n1 fwd}
for w in $WL; do python3 $CODE/p2c_cells.py $CODE/cells3.txt ${P42_WT0[$w]} > $R/cells/cells_$w.txt || exit 1; done
echo "s2c $R/cells/cells_@W@.txt" > $OUT/campaign.txt
export WINDOWS_SH=$CODE/windows1107.sh JOBS=${JOBS:-2} THREADS=${THREADS:-4} REF=${REF:-/box/srv-cold/tk1024/run} OFFS="x_e25_cn k5n_e25" EMPTY= SIGC=${SIGC-/data/p42-sigcache} WINS="$WL"
export P42_SIGSX=${P42_SIGSX:-0:9999}
exec bash $CODE/driver.sh ${BIN:-/data/tk1054/p2b/bin/alpha-p2b-plain} $OUT/campaign.txt $OUT
