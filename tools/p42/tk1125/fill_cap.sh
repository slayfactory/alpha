#!/usr/bin/env bash
# TK-1125 per-lot fill cap (the turbo-critic's P / S1), glue only: the engine pass (the four MACD books x five rows), the tables, the byte-equal gate. The computing is `alpha-wickentry retune run` and `alpha-look fill-cap-tables` (looks/).
# The rows (the place k in the cell id = k * 100000 + book cell): 0 none, 1 `fs=1` (the side rules alone, no cap), 2 `fc=100` (cap 100 % of the traded $), 3 `fc=25`, 4 `fc=100;cb=1` (the cap and the coin ban P, a label).
#   bash tools/p42/tk1125/fill_cap.sh build     # the two binaries of this tree on srv -> $W/bin/alpha-wickentry and $W/bin/alpha-look (tools/p42/build-srv.sh)
#   bash tools/p42/tk1125/fill_cap.sh cells     # the cells of the site dump's four books x the five rows -> $W/cells-cap.tsv
#   bash tools/p42/tk1125/fill_cap.sh run       # ONE engine pass over those cells under flock /data/p42-engine.lock (waits, never kills) -> $D
#   bash tools/p42/tk1125/fill_cap.sh tables    # `alpha-look fill-cap-tables` -> $TB
#   bash tools/p42/tk1125/fill_cap.sh equal     # the no-key cells (k = 0) of the dump against the stored site dump (lots, byte for byte)
#   bash tools/p42/tk1125/fill_cap.sh fetch     # the small result files -> kb/task/TK-1125/fill-cap/
#   bash tools/p42/tk1125/fill_cap.sh check     # the dump's fills.tsv / fills-cap.tsv to a temp dir, the cap-100 and no-key cells cut out, `fill_cap_check.py` -> kb/task/TK-1125/fill-cap/check.txt
# Env: BIN (default $W/bin/alpha-wickentry), LOOK (default $W/bin/alpha-look), THREADS (8). Unit tk1125-fillcap-run; nothing is killed by name.
# PASS = nolyn (default) | full: В-356 «лин не может быть в выборке. это неторгуемо» — the primary pass leaves EXCL (default LYNUSDT) out of the coin list (`retune run --only`, the coins of the windows minus EXCL; no engine logic), the
# full-universe pass (all coins, LYNUSDT too) is the reference line and the keys-off equality against the stored site dump. Dump / tables dirs: $W/dump-$PASS, $W/tables-$PASS; `fetch`: nolyn -> kb/task/TK-1125/fill-cap/, full -> .../with-lyn/.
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
LOOK=${LOOK:-$W/bin/alpha-look}
PASS=${PASS:-nolyn}
case $PASS in nolyn) EXCL=${EXCL:-LYNUSDT}; SUB= ;; full) EXCL=; SUB=with-lyn/ ;; *) echo "PASS = nolyn | full"; exit 2 ;; esac
D=$W/dump-$PASS
TB=$W/tables-$PASS
CTX=/data/tk1125/retune-v3/ctx/one
THREADS=${THREADS:-8}
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
DEST=$ROOT/kb/task/TK-1125/fill-cap/$SUB
step=${1:-run}
r() { ssh "${KEY[@]}" "$HOST" "$@"; }
case $step in
  build) BIN_NAME=alpha-wickentry bash "$ROOT/tools/p42/build-srv.sh" "$W/bin/alpha-wickentry" build
         BIN_NAME=alpha-look bash "$ROOT/tools/p42/build-srv.sh" "$W/bin/alpha-look" build ;;
  cells) r "mkdir -p $W && awk -F'\t' 'BEGIN{OFS=\"\t\"; split(\";|;fs=1|;fc=100|;fc=25|;fc=100;cb=1\", S, \"|\")} NR==1{print \"cell\",\"group\",\"base\"; next} {for(k=0;k<=4;k++){sfx=(k? S[k+1] : \"\"); print k*100000+\$1, \"fillcap:\" k, \$3 sfx}}' $SITE/cells-macd.tsv > $W/cells-cap.tsv; wc -l < $W/cells-cap.tsv; cut -f1,3 $W/cells-cap.tsv | awk -F'\t' '{print \$1, substr(\$2, length(\$2)-30)}' | head -24" ;;
  run) ONLY=; [ -n "$EXCL" ] && ONLY="--only \$(for b in 2026-10 2026-11 2026-12; do tail -n +2 $CTX/\$b/windows.tsv | cut -f2; done | sort -u | grep -vx '$EXCL' | paste -sd,)"
       r "mkdir -p $D && systemctl reset-failed tk1125-fillcap-run 2>/dev/null; start=\$(date +%s); flock /data/p42-engine.lock systemd-run --quiet --unit=tk1125-fillcap-run --collect --wait --pipe -p MemoryMax=40G \
      $BIN retune run --stage dump-site --cells $W/cells-cap.tsv --ctx-root $CTX --blocks $BLOCKS --phases 0 --threads $THREADS --d0 10000 --marks --dump-fills --no-overlays --timeout-s 600 --coin-ban-file $BAN $ONLY --out $D > $D.stdout.json 2> $D.stderr.log; echo rc=\$? wall=\$((\$(date +%s)-start))s; tail -6 $D.stderr.log; wc -l $D/fills.tsv $D/fills-cap.tsv" ;;
  tables) r "mkdir -p $TB && $LOOK fill-cap-tables --dir $D --out $TB 2>&1 | tail -3; ls $TB" ;;
  equal) F='NR>1 && $1==c'; [ -n "$EXCL" ] && F="$F && $""5!=\"$EXCL\""   # the primary pass: the stored rows without the excluded coin (coins are independent in the engine)
         r "cd $D && for f in fills.tsv book.tsv marks.tsv positions-all.tsv; do for c in 0 1001 26 52; do a=\$(grep -v '^#' \$f | awk -F'\t' -v c=\$c 'NR>1 && \$1==c' | md5sum | cut -c1-12); b=\$(grep -v '^#' $SITE/dump/\$f | awk -F'\t' -v c=\$c '$F' | md5sum | cut -c1-12); n=\$(grep -v '^#' \$f | awk -F'\t' -v c=\$c 'NR>1 && \$1==c' | wc -l); echo \$f cell \$c rows=\$n new=\$a stored=\$b \$([ \$a = \$b ] && echo EQUAL || echo DIFFERENT); done; done" ;;
  check) T=$(mktemp -d); for f in fills.tsv fills-cap.tsv; do scp "${KEY[@]}" -q "$HOST:$D/$f" "$T/$f"; done
         awk -F'\t' 'NR==1 || $1==200000 || $1==201001 || $1==200026 || $1==200052' "$T/fills.tsv" > "$T/cap100-fills.tsv"
         awk -F'\t' 'NR==1 || $1==200000 || $1==201001 || $1==200026 || $1==200052' "$T/fills-cap.tsv" > "$T/cap100-cap.tsv"
         awk -F'\t' 'NR==1 || $1==0 || $1==1001 || $1==26 || $1==52' "$T/fills.tsv" > "$T/none-fills.tsv"
         mkdir -p "$DEST"; python -I "$ROOT/tools/p42/tk1125/fill_cap_check.py" --fills "$T/cap100-fills.tsv" --cap "$T/cap100-cap.tsv" --none "$T/none-fills.tsv" --lots "$ROOT/kb/task/TK-1125/fill-realism/liquidity-lots.tsv" --out "$DEST/check.txt" | tail -4; rm -rf "$T" ;;
  fetch) mkdir -p "$DEST"
         for f in books.tsv coins.tsv cut.tsv top-lots.tsv tables.md; do scp "${KEY[@]}" -q "$HOST:$TB/$f" "$DEST/$f" || echo "missing $f"; done
         ls -la "$DEST" ;;   # the dump (fills.tsv, fills-cap.tsv) stays on srv: $D
  *) echo "usage: $0 build|cells|run|tables|equal|check|fetch"; exit 2 ;;
esac
