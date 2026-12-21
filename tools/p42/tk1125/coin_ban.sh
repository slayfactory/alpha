#!/usr/bin/env bash
# TK-1125 liquidity ban (В-352), glue only: the ban table, the engine pass (the four MACD books x no ban + every rule), the tables, the cross-check. The computing is `alpha-wickentry retune coin-ban | run | coin-ban-tables`.
# The rules (the place = the cell key `cb`): 1 P = d:7d:2000, 2 S1 = d:7d:1000, 3 S2 = d:7d:2000:2000 (the critic's three), then the titration of the owner's «как лучше почасовой блок или на основе суточного»:
# cadence {d, h} x lookback {1h, 6h, 24h, 7d} x bar {1000, 2000} without the two that are P and S1 = 14 more; 17 rules = 17 rows tried (RULES below).
#   bash tools/p42/tk1125/coin_ban.sh build     # the binary of this tree on srv -> $W/bin/alpha-wickentry (the srv build queue)
#   bash tools/p42/tk1125/coin_ban.sh table     # `retune coin-ban` for the coins of the engine's contexts -> $W/table/ban.tsv (reads only the minute store; Nice 19)
#   bash tools/p42/tk1125/coin_ban.sh cells     # the cells of the site dump's four books x (no ban + every rule of the table) (cell id = k * 100000 + book cell, `;cb=k`) -> $W/cells-ban.tsv
#   bash tools/p42/tk1125/coin_ban.sh run       # ONE engine pass over those cells under flock /data/p42-engine.lock (waits, never kills) -> $W/dump
#   bash tools/p42/tk1125/coin_ban.sh tables    # `retune coin-ban-tables` -> $W/tables
#   bash tools/p42/tk1125/coin_ban.sh cross     # coin_ban_cross.py: the table against an independent numpy count, coin-day by coin-day -> $W/cross
#   bash tools/p42/tk1125/coin_ban.sh equal     # the no-ban cells of the dump against the stored site dump (lots, byte for byte)
#   bash tools/p42/tk1125/coin_ban.sh fetch     # the small result files -> kb/task/TK-1125/liquidity-ban/
# Env: BIN (default $W/bin/alpha-wickentry), THREADS (8). Units tk1125-coinban-*; nothing is killed by name.
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../_ssh.sh"
cd "$(dirname "$0")"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
HOST=root@5.231.25.224
ROOT=$(cd ../../.. && pwd)
W=/data/tk1125/coin-ban-rust
SITE=/data/tk1125/retune-site-macd
BIN=${BIN:-$W/bin/alpha-wickentry}
THREADS=${THREADS:-8}
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
CTX=/data/tk1125/retune-v3/ctx/one
RULES="P=d:7d:2000,S1=d:7d:1000,S2=d:7d:2000:2000"
for cad in d h; do for lb in 1h 6h 24h 7d; do for bar in 1000 2000; do
  [ "$cad$lb" = d7d ] && continue
  RULES="$RULES,$cad$lb@$bar=$cad:$lb:$bar"
done; done; done
DEST=$ROOT/kb/task/TK-1125/liquidity-ban
step=${1:-run}
r() { ssh "${KEY[@]}" "$HOST" "$@"; }
case $step in
  build) BIN_NAME=alpha-wickentry bash "$ROOT/tools/p42/build-srv.sh" "$W/bin/alpha-wickentry" build ;;
  table) r "mkdir -p $W/table && cat $CTX/2026-1[012]/rank.tsv | cut -f1 | sort -u > $W/coins.txt && wc -l < $W/coins.txt && systemctl reset-failed tk1125-coinban-table 2>/dev/null; start=\$(date +%s); systemd-run --quiet --unit=tk1125-coinban-table --collect --wait --pipe --property=Nice=19 -p MemoryMax=12G \
      $BIN retune coin-ban --m42 /data/bars/m42 --from 2026-09-24 --to 2026-12-19 --rules '$RULES' --coins-from $W/coins.txt --out $W/table --threads $THREADS; echo rc=\$? wall=\$((\$(date +%s)-start))s; wc -l $W/table/ban.tsv; ls -la $W/table/ban.tsv" ;;
  cells) r "R=\$(head -1 $W/table/ban.tsv | awk -F'\t' '{print NF-1}'); mkdir -p $W && awk -F'\t' -v R=\$R 'BEGIN{OFS=\"\t\"} NR==1{print \"cell\",\"group\",\"base\"; next} {for(k=0;k<=R;k++){print k*100000+\$1, \"coinban:\" k, \$3 (k? \";cb=\" k : \"\")}}' $SITE/cells-macd.tsv > $W/cells-ban.tsv; echo rules=\$R; wc -l < $W/cells-ban.tsv; cut -f1,3 $W/cells-ban.tsv | awk -F'\t' '{print \$1, substr(\$2, length(\$2)-30)}' | head -8" ;;
  run) r "mkdir -p $W/dump && systemctl reset-failed tk1125-coinban-run 2>/dev/null; start=\$(date +%s); flock /data/p42-engine.lock systemd-run --quiet --unit=tk1125-coinban-run --collect --wait --pipe -p MemoryMax=40G \
      $BIN retune run --stage dump-site --cells $W/cells-ban.tsv --ctx-root /data/tk1125/retune-v3/ctx/one --blocks $BLOCKS --phases 0 --threads $THREADS --d0 10000 --marks --dump-fills --no-overlays --timeout-s 600 --coin-ban-file $W/table/ban.tsv --out $W/dump > $W/dump.stdout.json 2> $W/dump.stderr.log; echo rc=\$? wall=\$((\$(date +%s)-start))s; tail -6 $W/dump.stderr.log; wc -l $W/dump/fills.tsv" ;;
  tables) r "mkdir -p $W/tables && $BIN retune coin-ban-tables --dir $W/dump --ban $W/table/ban.tsv --out $W/tables 2>&1 | tail -3; ls $W/tables" ;;
  cross) scp -q "${KEY[@]}" coin_ban_cross.py "$HOST:$W/coin_ban_cross.py"
         r "mkdir -p $W/cross && /data/tk592/venv/bin/python -I $W/coin_ban_cross.py /data/bars/m42 $W/table/ban.tsv $W/cross | tail -30" ;;
  equal) r "cd $W/dump && for c in 0 1001 26 52; do a=\$(awk -F'\t' -v c=\$c 'NR>1 && \$1==c' fills.tsv | md5sum | cut -c1-12); b=\$(awk -F'\t' -v c=\$c 'NR>1 && \$1==c' $SITE/dump/fills.tsv | md5sum | cut -c1-12); n=\$(awk -F'\t' -v c=\$c 'NR>1 && \$1==c' fills.tsv | wc -l); echo cell \$c lots=\$n new=\$a stored=\$b; done" ;;
  fetch) mkdir -p "$DEST"
         for f in tables/books.tsv tables/coins.tsv tables/removed.tsv tables/removed-lists.txt tables/gate.tsv tables/gate-diff.tsv tables/tables.md cross/summary.txt cross/mismatch.tsv; do scp "${KEY[@]}" -q "$HOST:$W/$f" "$DEST/$(basename "$f")" || echo "missing $f"; done
         scp "${KEY[@]}" -q "$HOST:$W/table/ban.tsv" "$DEST/ban.tsv"; ls -la "$DEST" ;;
  *) echo "usage: $0 build|table|cells|run|tables|cross|equal|fetch"; exit 2 ;;
esac
