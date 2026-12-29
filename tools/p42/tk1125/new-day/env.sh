# Glue: TK-1125 new-day chain, the variables of one run; sourced by every step after `F L` (the first and the last new day).
export LC_ALL=C
F=${1:?first new day, YYYY-MM-DD}; L=${2:?last new day, YYYY-MM-DD}
# the days the code may open: up to 29.12.2026 (В-400)
[[ $F == 2026-12-?? && $L == 2026-12-?? && ! $F > $L && ! $F < 2026-12-26 && ! $L > 2026-12-29 ]] || { echo "days: 2026-12-26 <= first <= last <= 2026-12-29, not $F .. $L"; exit 2; }
BUILD=${BUILD:-/dev/shm/tk1125-dec29}; BIN=$BUILD/bin; SRC=${SRC:-$BUILD/src}; GLUE=$SRC/tools/p42/tk1125/new-day
# the run before this one (its store files, lots, walk, feeds: what the older days are gated against) and this one
PREV=${PREV:-/dev/shm/tk1125-dec28}; W=${W:-/dev/shm/tk1125-day${L:8:2}}
R=$W/range; S=$W/pass; STORE=$W/store
TICKS=/data/p42-tk599/tick-store; A=/data/tk1125/all-coins; P=/data/pages/ml
dayno() { echo $(( $(date -u -d "$1" +%s) / 86400 )); }
FD=$(dayno $F); LD=$(dayno $L)
# lots before the cut must be those of the run before: the engine drops a window ending within 1 860 s of the end of its last day
CUT=$(( (FD * 86400 - 1860) * 1000 ))
ram() { while [ "$(free -g | awk '/^Mem/{print $7}')" -lt ${1:-8} ]; do echo "waiting for RAM"; sleep 30; done; }
lock() { . $A/engine-lock.sh; PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1; echo "lock taken $(date -u +%T)"; }
unlock() { p42_lock_release; exec 9>&-; echo "lock released $(date -u +%T)"; }
wall() { echo "wall $1 $(( $(date +%s) - s )) s"; }
mkdir -p $W
