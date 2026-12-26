# the engine pass of one grid over the 79 seen days: how much it writes at its largest, before `keep` deletes
set -eu
O=/data/tk1125/newdays/2026-10-01_2026-12-18; A=/data/tk1125/all-coins; E=/data/tk1125/thin-window/alpha-wickentry.1ac79503; W=/dev/shm/vq-pk; mkdir -p $W/p0
. $A/engine-lock.sh
PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
b=$(grep -m1 '^blocks ' /data/tk1125/newdays/2026-10-01_2026-12-18-warm-build.log | cut -d' ' -f2)
s=$(date +%s); $E retune run --stage dump-site --cells $O/run/p0/cells.in --ctx-root $O/ctx-db --blocks "$b" --phases 0 --threads 6 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 300 --out $W/p0 > /dev/null 2>&1 &
m=0; while kill -0 $! 2>/dev/null; do x=$(du -sm $W/p0 | cut -f1); [ "$x" -gt $m ] && m=$x; sleep 1; done
p42_lock_release; echo "wall $(( $(date +%s) - s )) s, largest seen $m MB, at the end $(du -sm $W/p0 | cut -f1) MB, kept by the launcher $(du -sm $O/run/p0 | cut -f1) MB"
