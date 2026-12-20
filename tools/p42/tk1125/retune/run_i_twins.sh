#!/usr/bin/env bash
# TK-1125 retune run I, FIX 6 (the turbo-critic: «his notion is топ 20; a value other than 20 is ours: show the N = 20 row beside every finalist»): the cells of run I's finalists with E9 (topn) = 20 instead of 25,
# one engine run (stage label `edge`, dir $I/edgeb) and the reducer over it (run_i.sh reduce with EDGE=$I/edgeb OUT=$I/n20). Kept windows, 4 phases, tune months only. Glue only.
# usage (srv): flock /data/p42-engine.lock systemd-run --unit=tk1125-retune-i-n20 --collect --wait -p MemoryMax=40G -E BE=<alpha-wickentry> bash run_i_twins.sh <cells-n20.tsv>
set -u
CELLS=${1:?cells-n20.tsv}
BE=${BE:?BE: the alpha-wickentry binary}
I=${I:-/data/tk1125/retune-i}; CTX=${CTX:-/data/tk1125/retune-v3/ctx/one}; TH=${THREADS:-8}; O=$I/edgeb
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
mkdir -p "$O"; s=$(date +%s.%N)
"$BE" retune run --stage edge --cells "$CELLS" --ctx-root "$CTX" --blocks "$BLOCKS" --phases 0,250,500,750 --threads "$TH" --d0 10000 --out "$O" > "$O/stdout.json" 2> "$O/stderr.log"; rc=$?
echo "WALL n20 rc=$rc $(awk -v a=$s -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}') s" | tee -a "$I/n20-wall.txt"
exit $rc
