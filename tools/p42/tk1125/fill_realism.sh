#!/usr/bin/env bash
# TK-1125 fill realism (owner 21.12: «по лин самая большая прибыль и один из самых больших убытков. ни то ни это невозможно достичь на такой марже там просто нет такого объёма» · «ake такая же хуйня какой там объём то вообще»):
# our lot against the market's traded $ at our side and price or better around every fill of the four MACD books (`alpha-wickentry retune fill-real`), glue only.
#   bash tools/p42/tk1125/fill_realism.sh build   # the binary on srv -> /data/tk1125/fill-realism/bin/alpha-wickentry (the srv build queue)
#   bash tools/p42/tk1125/fill_realism.sh run     # one pass over the stored fills.tsv of the MACD site dump (wick_trades_macd.sh) -> /data/tk1125/fill-realism/out (reads only; Nice 19)
#   bash tools/p42/tk1125/fill_realism.sh cross   # the independent recount: raw Binance aggTrades of the chosen lots' days (data.binance.vision) summed in Python -> out/crosscheck.tsv (windows), out/crosscheck-fp.tsv (the class of the fill prints, the fillable shares)
#   bash tools/p42/tk1125/fill_realism.sh fetch   # the result files -> kb/task/TK-1125/fill-realism/ (liquidity-lots.tsv, every lot of every book and coin with the prior day's turnover, gzipped when over 20 MB)
# Env: FILLS (default /data/tk1125/retune-site-macd/dump/fills.tsv), THREADS (8). Unit tk1125-fill-realism (MemoryMax 30G). A measure: nothing in a book is removed.
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../_ssh.sh"
cd "$(dirname "$0")"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
HOST=root@5.231.25.224
ROOT=$(cd ../../.. && pwd)
W=/data/tk1125/fill-realism
FILLS=${FILLS:-/data/tk1125/retune-site-macd/dump/fills.tsv}
THREADS=${THREADS:-8}
DEST=$ROOT/kb/task/TK-1125/fill-realism
step=${1:-run}
case $step in
  build) BIN_NAME=alpha-wickentry bash "$ROOT/tools/p42/build-srv.sh" $W/bin/alpha-wickentry build ;;
  run) ssh "${KEY[@]}" "$HOST" "mkdir -p $W/out && systemctl reset-failed tk1125-fill-realism 2>/dev/null; start=\$(date +%s); systemd-run --quiet --unit=tk1125-fill-realism --collect --wait --pipe -p MemoryMax=30G -p Nice=19 \
      $W/bin/alpha-wickentry retune fill-real --fills $FILLS --out $W/out --threads $THREADS; echo rc=\$? wall=\$((\$(date +%s)-start))s; ls -la $W/out" ;;
  cross) ssh "${KEY[@]}" "$HOST" "mkdir -p $W/raw $W/code" && scp "${KEY[@]}" -q fill_realism_cross.py "$HOST:$W/code/"
    ssh "${KEY[@]}" "$HOST" "systemctl reset-failed tk1125-fill-cross 2>/dev/null; systemd-run --quiet --unit=tk1125-fill-cross --collect --wait --pipe -p Nice=19 -p MemoryMax=8G \
      /data/tk592/venv/bin/python -I $W/code/fill_realism_cross.py --lots $W/out/lots.tsv --fills $FILLS --raw $W/raw --out $W/out/crosscheck.tsv --out2 $W/out/crosscheck-fp.tsv 2>&1 | tail -30" ;;
  fetch) mkdir -p "$DEST"; for f in coins.tsv minutes.tsv fillprint.tsv months.tsv tables.md summary.json crosscheck.tsv crosscheck-fp.tsv; do scp "${KEY[@]}" -q "$HOST:$W/out/$f" "$DEST/$f"; done
    sz=$(ssh "${KEY[@]}" "$HOST" "stat -c %s $W/out/liquidity-lots.tsv")   # the per-lot liquidity table: gzip over 20 MB
    if [ "$sz" -gt 20000000 ]; then ssh "${KEY[@]}" "$HOST" "gzip -9c $W/out/liquidity-lots.tsv" > "$DEST/liquidity-lots.tsv.gz"; rm -f "$DEST/liquidity-lots.tsv"; else scp "${KEY[@]}" -q "$HOST:$W/out/liquidity-lots.tsv" "$DEST/liquidity-lots.tsv"; rm -f "$DEST/liquidity-lots.tsv.gz"; fi
    ssh "${KEY[@]}" "$HOST" "head -1 $W/out/lots.tsv; awk -F'\t' '\$4==\"LYNUSDT\" || \$4==\"AKEUSDT\"' $W/out/lots.tsv" > "$DEST/lots-lyn-ake.tsv"; ls -la "$DEST" ;;
  *) echo "usage: $0 build|run|cross|fetch"; exit 2 ;;
esac
