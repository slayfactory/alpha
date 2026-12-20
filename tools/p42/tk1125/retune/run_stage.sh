#!/usr/bin/env bash
# TK-1125 retune run A: one stage of the retune = one `alpha-wickentry retune run` over the three calendar tune blocks (Oct 1-31, Nov 1-30, Dec 1-18 2026).
# Glue only: every computation is the Rust command. Run on srv under the engine lock as an own unit, one stage at a time:
#   flock /data/p42-engine.lock systemd-run --unit=tk1125-retune-<stage> --collect --wait -p MemoryMax=40G \
#     bash /data/tk1125/retune/run_stage.sh <stage> <cells.tsv> <phases> [pilot] [only]
# stage = a label (pilot, controls, stage1, stage1b-<centre>, stage2-<k>, ...); outputs /data/tk1125/retune/<stage>/ (book.tsv, run.json, log).
# Stage 3 (check months Feb-Jul) is the same command with BLOCKS and CTX overridden.
set -u
STAGE=${1:?stage}; CELLS=${2:?cells.tsv}; PHASES=${3:?phases e.g. 0,500}; PILOT=${4:-}; ONLY=${5:-}
R=${R:-/data/tk1125/retune}; BE=${BE:-$R/bin/alpha-wickentry}
CTX=${CTX:-/data/tk1125/retune-v3/ctx/one}; TH=${THREADS:-8}
BLOCKS=${BLOCKS:-2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18}
case "$PILOT" in pilot) PF=--pilot;; *) PF=;; esac
O=$R/$STAGE; mkdir -p $O
s=$(date +%s.%N)
$BE retune run --stage $STAGE --cells $CELLS --ctx-root $CTX --blocks $BLOCKS --phases $PHASES --threads $TH --d0 10000 --out $O $PF ${ONLY:+--only $ONLY} > $O/stdout.json 2> $O/stderr.log
rc=$?
echo "WALL $STAGE rc=$rc threads=$TH $(awk -v a=$s -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}') s" | tee -a $R/wall.txt
exit $rc
