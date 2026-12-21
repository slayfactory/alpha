#!/usr/bin/env bash
# TK-1125 liquidity labels (В-352): the turnover and raggedness of the coin's prints around every lot of the wk-rh layer (`alpha-wickentry retune liquidity`), glue only.
#   bash tools/p42/tk1125/liquidity.sh build   # the binary on srv -> /data/tk1125/liquidity/bin/alpha-wickentry (the srv build queue)
#   bash tools/p42/tk1125/liquidity.sh run     # one pass over the stored fills.tsv (the run H best dump of wick_trades_rh.sh) -> /data/tk1125/liquidity/out, under flock /data/p42-engine.lock (waits, never kills)
#   bash tools/p42/tk1125/liquidity.sh fetch   # the small result files -> kb/task/TK-1125/liquidity/
# Env: FILLS (default /data/tk1125/retune-site-rh/dump/fills.tsv), THREADS (8), BARS (the turnover bars in $: the owner's 1000 and 2000, ours 5000 / 10000 and a longer curve so that any unit he meant is on it). Unit tk1125-liquidity (MemoryMax 40G). Labels only: nothing in the layer is removed.
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../_ssh.sh"
cd "$(dirname "$0")"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
HOST=root@5.231.25.224
ROOT=$(cd ../../.. && pwd)
W=/data/tk1125/liquidity
FILLS=${FILLS:-/data/tk1125/retune-site-rh/dump/fills.tsv}
THREADS=${THREADS:-8}
BARS=${BARS:-1000,2000,5000,10000,20000,50000,100000,200000,500000,1000000}
DEST=$ROOT/kb/task/TK-1125/liquidity
step=${1:-run}
case $step in
  build) BIN_NAME=alpha-wickentry bash "$ROOT/tools/p42/build-srv.sh" $W/bin/alpha-wickentry build ;;
  run) ssh "${KEY[@]}" "$HOST" "mkdir -p $W/out && systemctl reset-failed tk1125-liquidity 2>/dev/null; start=\$(date +%s); flock /data/p42-engine.lock systemd-run --quiet --unit=tk1125-liquidity --collect --wait --pipe -p MemoryMax=40G \
      $W/bin/alpha-wickentry retune liquidity --fills $FILLS --out $W/out --bars $BARS --threads $THREADS; echo rc=\$? wall=\$((\$(date +%s)-start))s; ls -la $W/out" ;;
  fetch) mkdir -p "$DEST"; for f in lots-turnover.tsv coins.tsv curve.tsv realism.tsv tables.md summary.json; do scp "${KEY[@]}" -q "$HOST:$W/out/$f" "$DEST/$f"; done; ls -la "$DEST" ;;
  *) echo "usage: $0 build|run|fetch"; exit 2 ;;
esac
