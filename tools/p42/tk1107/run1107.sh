#!/bin/bash
# TK-1107 wave 1C: the five engine batches as ONE campaign on the resident engine (TK-1054 part 2 driver, GROUP=win: per window one `breakout tick --jobs` call, all batches in order entry, return, ladder, lot, stop).
#   systemd-run --unit=tk1107c-run --collect -p MemoryMax=40G -p Nice=10 env WINS="y08 ..." bash /data/tk1107c/code/run1107.sh [out dir]
# Driver = tools/p42/tk1054/driver.sh with ONE path rewritten (the m01-m06 trees live in /data/tk1055/r/tk947w since the TK-1035 move); no other change.
# Gate G-off: the stored base / ladder cells present in a batch against the stored TK-1024 run (Storage Box mount, 16 windows); fwd = the stored list is a byte prefix of ours (driver rule).
set -uo pipefail
R=/data/tk1107c; CODE=$R/code; OUT=${1:-$R/run}
mkdir -p $OUT
sed -e 's#/data/tk947/w#/data/tk1055/r/tk947w#g' $CODE/tk1054/driver.sh > $CODE/driver.sh
cp $CODE/tk1054/engine-lock.sh $CODE/engine-lock.sh
sed "s#{CELLS}#$R/cells#" $R/cells/campaign.txt > $OUT/campaign.txt
# wa / wb: own link trees from stubs1107.py (their links into /data/p42-past died when TK-1035 moved it to the Storage Box on 14.12, after the TK-1055 run); built once: python3 stubs1107.py <src> <dst> <stub root>
# n1 / fwd (the 17th bucket, 14.11-10.12): the same stubs from the tick store for the old n1 tree and the bot tree (its links into /data/aggtrades/binance died with the prune); the fwd tree stops at 10.12 (reserved from 11.12: the engine never sees later days)
sed -e "s#/data/tk1055/r/tk897/fix-wa/#$R/r/fix-wa/#; s#/data/tk1055/r/tk897/fix-wb/#$R/r/fix-wb/#; s#/data/tk1055/r/tk897/fix-n1/#$R/r/fix-n1/#; s#/data/tk855/bot/tree/aggtrades#$R/r/fwdtree/aggtrades#" /data/tk1055/r/windows55.sh > $CODE/windows1107.sh
export WINDOWS_SH=$CODE/windows1107.sh JOBS=${JOBS:-2} THREADS=${THREADS:-4} REF=${REF:-/box/srv-cold/tk1024/run}
export OFFS="${OFFS-x_e25_cn k5n_e25 cn_s10p0_m1 cn_s10p0_m2 cn_s6p0_m2 cn_s8p0_m2 k5_s10p0_m1 k5_s10p0_m2 k5_s6p0_m2 k5_s8p0_m2}" EMPTY=
export WINS=${WINS:-y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc n1 fwd}
exec bash $CODE/driver.sh ${BIN:-/data/tk1054/p2b/bin/alpha-p2b-plain} $OUT/campaign.txt $OUT
