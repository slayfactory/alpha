#!/bin/bash
# TK-1110: the panel file of `alpha breakout xselect` for the 12 panels of protocol §8 from the run dirs of sweep.sh.
#   bash panels.sh <runs root> [r7 | no-r7]   > panels.txt
R=${1:?runs root}; B0=$R/r0a:0; B5=$R/r0b:0
p() { echo "panel $1 line=$2 base=$3 runs=$4"; }
p LAD_K0N K0N $B0 $R/r1;   p LAD_K5N K5N $B5 $R/r2
p RET_K0N K0N $B0 $R/r3a;  p RET_K5N K5N $B5 $R/r3b
p LOT_K0N K0N $B0 $R/r4a;  p LOT_K5N K5N $B5 $R/r4b
p RULE_K0N K0N $B0 $R/r5
p PORT_K0N K0N $B0 $R/r6a; p PORT_K5N K5N $B5 $R/r6b
p UNION_K0N K0N $B0 $R/r1,$R/r3a,$R/r4a,$R/r5,$R/r6a
p UNION_K5N K5N $B5 $R/r2,$R/r3b,$R/r4b,$R/r6b
if [ "${2:-}" = r7 ]; then
  e=""; for d in $(ls -d $R/r7_*/ | sed "s,/$,," | sort); do e="$e,$d"; done
  p ENTRY K0N $B0 ${e#,}
fi
