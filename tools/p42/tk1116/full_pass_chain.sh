#!/bin/bash
# TK-1116: the whole full screen pass = two halves of 8 windows, each under its OWN engine-lock hold (run_locked.sh, exclusive), so other timing jobs interleave between the halves.
#   systemd-run --unit=<own> --collect -p MemoryMax=30G -p Nice=10 -E PRIORITY=speed bash full_pass_chain.sh <bin> <tools dir> <out root>
# Half A: wa y08 y10 y12 m01 m02 n1 fwd (235 days) · half B: wc m03 m05 y09 y11 m04 m06 wb (262 days). `--resume` skips tasks finished by an earlier try of the same half.
set -uo pipefail
BIN=${1:?bin}; T=${2:?tools dir}; OUT=${3:?out root}
rc=0
t0=$(date +%s.%N)
bash "$T/run_locked.sh" bash "$T/full_pass_half.sh" "$BIN" "$T" "$OUT" A wa,y08,y10,y12,m01,m02,n1,fwd || rc=1
bash "$T/run_locked.sh" bash "$T/full_pass_half.sh" "$BIN" "$T" "$OUT" B wc,m03,m05,y09,y11,m04,m06,wb || rc=1
echo "WALL chain (both halves, lock waits included) $(awk -v a="$t0" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s rc=$rc"
exit $rc
