#!/usr/bin/env bash
# TK-1125, H-465: the two-setting MACD run (kb/task/TK-1125/macd-exit/two-set-prereg.md + amendment 1), glue only: cells -> four engine passes (one per phase) -> the paired tables. Computing: `alpha-wickentry retune run | two-set-tables`.
#   bash tools/p42/tk1125/two_set.sh cells | run | tables     # `run` holds /data/p42-engine.lock for the four passes (waits, never kills); LYNUSDT is out (В-356); only Oct 1 - Dec 18 2026 is read (В-358)
set -euo pipefail
. "$(dirname "$0")/../../_ssh.sh"
cd "$(dirname "$0")"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes -o ServerAliveInterval=30)
HOST=root@5.231.25.224
W=${W:-/data/tk1125/two-set}
BIN=${BIN:-/data/tk1125/equiv-probe/bin/alpha-wickentry-twoset}
CTX=/data/tk1125/retune-v3/ctx/one
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
PHASES=${PHASES:-0 250 500 750}
# H-466 (state-exit-prereg.md): GEN=state_exit_cells.py W=/data/tk1125/state-exit BIN=<binary with the state keys> bash two_set.sh cells | run
r() { ssh "${KEY[@]}" "$HOST" "$@"; }
case ${1:-} in
  cells)
    T=$(mktemp -d)
    r "head -2 /data/tk1125/retune-site-macd-p/cells-macd.tsv" > "$T/template.tsv"
    python "${GEN:-two_set_cells.py}" "$(cygpath -m "$T/template.tsv" 2>/dev/null || echo "$T/template.tsv")" "$(cygpath -m "$T" 2>/dev/null || echo "$T")"
    r "mkdir -p $W"; tar -c -C "$T" --exclude=template.tsv . | r "tar -x -C $W"; r "wc -l $W/cells-p*.tsv" ;;
  run)
    r "ONLY=\$(for b in 2026-10 2026-11 2026-12; do tail -n +2 $CTX/\$b/windows.tsv | cut -f2; done | sort -u | grep -vx LYNUSDT | paste -sd,)
       exec 9> /data/p42-engine.lock; flock 9
       for p in $PHASES; do
         s=\$(date +%s); mkdir -p $W/p\$p; systemctl reset-failed tk1125-two-set 2>/dev/null || true
         systemd-run --quiet --unit=tk1125-two-set --collect --wait --pipe -p MemoryMax=40G $BIN retune run --stage two-set --cells $W/cells-p\$p.tsv --ctx-root $CTX --blocks $BLOCKS --only \$ONLY --phases \$p --threads 8 --d0 10000 \
           --marks --dump-fills --no-overlays --timeout-s 600 --out $W/p\$p > $W/p\$p.stdout.json 2> $W/p\$p.stderr.log; rc=\$?
         echo \"p\$p rc=\$rc wall=\$((\$(date +%s)-s))s\"; [ \$rc = 0 ] || { tail -5 $W/p\$p.stderr.log; exit \$rc; }
       done; ls $W/p0; df -h /data | tail -1" ;;
  tables)
    r "$BIN retune two-set-tables --runs p0=$W/p0,p250=$W/p250,p500=$W/p500,p750=$W/p750 --out $W/tables" ;;
  *) echo "usage: $0 cells|run|tables"; exit 2 ;;
esac
