#!/usr/bin/env bash
# TK-1125 per-lot fill cap (the turbo-critic's P / S1), glue only: the engine pass (the four MACD books x five rows), the tables, the byte-equal gate. The computing is `alpha-wickentry retune run | fill-cap-tables`.
# The rows (the place k in the cell id = k * 100000 + book cell): 0 none, 1 `fs=1` (the side rules alone, no cap), 2 `fc=100` (cap 100 % of the traded $), 3 `fc=25`, 4 `fc=100;cb=1` (the cap and the coin ban P, a label).
#   bash tools/p42/tk1125/fill_cap.sh build     # the binary of this tree on srv -> $W/bin/alpha-wickentry (the srv build queue)
#   bash tools/p42/tk1125/fill_cap.sh cells     # the cells of the site dump's four books x the five rows -> $W/cells-cap.tsv
#   bash tools/p42/tk1125/fill_cap.sh run       # ONE engine pass over those cells under flock /data/p42-engine.lock (waits, never kills) -> $W/dump
#   bash tools/p42/tk1125/fill_cap.sh tables    # `retune fill-cap-tables` -> $W/tables
#   bash tools/p42/tk1125/fill_cap.sh equal     # the no-key cells (k = 0) of the dump against the stored site dump (lots, byte for byte)
#   bash tools/p42/tk1125/fill_cap.sh fetch     # the small result files -> kb/task/TK-1125/fill-cap/
# Env: BIN (default $W/bin/alpha-wickentry), THREADS (8). Unit tk1125-fillcap-run; nothing is killed by name.
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../_ssh.sh"
cd "$(dirname "$0")"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
HOST=root@5.231.25.224
ROOT=$(cd ../../.. && pwd)
W=/data/tk1125/fill-cap
SITE=/data/tk1125/retune-site-macd
BAN=/data/tk1125/coin-ban-rust/table/ban.tsv
BIN=${BIN:-$W/bin/alpha-wickentry}
THREADS=${THREADS:-8}
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
DEST=$ROOT/kb/task/TK-1125/fill-cap
step=${1:-run}
r() { ssh "${KEY[@]}" "$HOST" "$@"; }
case $step in
  build) BIN_NAME=alpha-wickentry bash "$ROOT/tools/p42/build-srv.sh" "$W/bin/alpha-wickentry" build ;;
  cells) r "mkdir -p $W && awk -F'\t' 'BEGIN{OFS=\"\t\"; split(\";|;fs=1|;fc=100|;fc=25|;fc=100;cb=1\", S, \"|\")} NR==1{print \"cell\",\"group\",\"base\"; next} {for(k=0;k<=4;k++){sfx=(k? S[k+1] : \"\"); print k*100000+\$1, \"fillcap:\" k, \$3 sfx}}' $SITE/cells-macd.tsv > $W/cells-cap.tsv; wc -l < $W/cells-cap.tsv; cut -f1,3 $W/cells-cap.tsv | awk -F'\t' '{print \$1, substr(\$2, length(\$2)-30)}' | head -24" ;;
  run) r "mkdir -p $W/dump && systemctl reset-failed tk1125-fillcap-run 2>/dev/null; start=\$(date +%s); flock /data/p42-engine.lock systemd-run --quiet --unit=tk1125-fillcap-run --collect --wait --pipe -p MemoryMax=40G \
      $BIN retune run --stage dump-site --cells $W/cells-cap.tsv --ctx-root /data/tk1125/retune-v3/ctx/one --blocks $BLOCKS --phases 0 --threads $THREADS --d0 10000 --marks --dump-fills --no-overlays --timeout-s 600 --coin-ban-file $BAN --out $W/dump > $W/dump.stdout.json 2> $W/dump.stderr.log; echo rc=\$? wall=\$((\$(date +%s)-start))s; tail -6 $W/dump.stderr.log; wc -l $W/dump/fills.tsv $W/dump/fills-cap.tsv" ;;
  tables) r "mkdir -p $W/tables && $BIN retune fill-cap-tables --dir $W/dump --out $W/tables 2>&1 | tail -3; ls $W/tables" ;;
  equal) r "cd $W/dump && for f in fills.tsv book.tsv marks.tsv positions-all.tsv; do for c in 0 1001 26 52; do a=\$(grep -v '^#' \$f | awk -F'\t' -v c=\$c 'NR>1 && \$1==c' | md5sum | cut -c1-12); b=\$(grep -v '^#' $SITE/dump/\$f | awk -F'\t' -v c=\$c 'NR>1 && \$1==c' | md5sum | cut -c1-12); n=\$(grep -v '^#' \$f | awk -F'\t' -v c=\$c 'NR>1 && \$1==c' | wc -l); echo \$f cell \$c rows=\$n new=\$a stored=\$b \$([ \$a = \$b ] && echo EQUAL || echo DIFFERENT); done; done" ;;
  fetch) mkdir -p "$DEST"
         for f in tables/books.tsv tables/coins.tsv tables/cut.tsv tables/tables.md; do scp "${KEY[@]}" -q "$HOST:$W/$f" "$DEST/$(basename "$f")" || echo "missing $f"; done
         ls -la "$DEST" ;;   # the dump (fills.tsv, fills-cap.tsv) stays on srv: $W/dump
  *) echo "usage: $0 build|cells|run|tables|equal|fetch"; exit 2 ;;
esac
