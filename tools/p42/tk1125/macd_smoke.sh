#!/usr/bin/env bash
# TK-1125 MACD exit, smoke: ONE cell (run J row 32 = run H best, edge:32), phase 0, tune months Oct 1 - Dec 18 2026 only (Feb - Jul are never read), one engine pass per exit setting.
#   bash tools/p42/tk1125/macd_smoke.sh <tag> '<extras tail>'      e.g.  off ''   |   r ';mx=1;mr=R'   |   t ';mx=1;mr=T'   |   ti ';mx=1;mr=T;mi=1'
# The cell file: the header and row 32 of run J's cells-j.tsv with the tail appended to the base and canon columns. Output: /data/tk1125/retune-macd/<tag>/ (book.tsv, fills.tsv, positions-all.tsv, macd-shape.tsv).
# Unit tk1125-macd-<tag> under flock /data/p42-engine.lock, MemoryMax 40G. BIN: the alpha-wickentry binary on srv (build-srv.sh).
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../_ssh.sh"
TAG=${1:?tag}; TAIL=${2-}
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
HOST=root@5.231.25.224
R=/data/tk1125/retune-macd; BIN=${BIN:-$R/bin/alpha-wickentry}
ROOT=$(cd "$(dirname "$0")/../../.." && pwd); RJ=$ROOT/kb/task/TK-1125/retune/result/run-j
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
ssh "${KEY[@]}" "$HOST" "mkdir -p $R/$TAG"
awk -F'\t' -v t="$TAIL" 'BEGIN{OFS="\t"} NR==1{print;next} $1==32{$3=$3 t; $4=$4 t; print}' "$RJ/cells-j.tsv" | ssh "${KEY[@]}" "$HOST" "cat > $R/$TAG/cells.tsv"
ssh "${KEY[@]}" "$HOST" "systemctl reset-failed tk1125-macd-$TAG 2>/dev/null; cd $R/$TAG && flock /data/p42-engine.lock systemd-run --quiet --unit=tk1125-macd-$TAG --collect --wait --pipe -p MemoryMax=40G \
  $BIN retune run --stage dump-site --cells $R/$TAG/cells.tsv --ctx-root /data/tk1125/retune-v3/ctx/one --blocks $BLOCKS --phases 0 --threads 8 --d0 10000 --marks --dump-fills --timeout-s 600 --out $R/$TAG/out > $R/$TAG/stdout.json 2> $R/$TAG/stderr.log; echo rc=\$?; tail -2 $R/$TAG/stderr.log; wc -l $R/$TAG/out/fills.tsv"
