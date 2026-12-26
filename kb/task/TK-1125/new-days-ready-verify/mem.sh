set -eu
O=/data/tk1125/newdays/2026-10-01_2026-12-18; A=/data/tk1125/all-coins; E=/data/tk1125/thin-window/alpha-wickentry.1ac79503; W=/dev/shm/vq-nd
. $A/engine-lock.sh
PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
run() { n=$1; b=$2; t=$3; mkdir -p $W/$n; python3 - "$n" $E retune run --stage dump-site --cells $O/run/p0/cells.in --ctx-root $O/ctx-db --blocks "$b" --phases 0 --threads $t --d0 10000 --marks --dump-fills --no-overlays --timeout-s 300 --out $W/$n <<'P'
import resource, subprocess, sys, time
t = time.time(); r = subprocess.run(sys.argv[2:], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
print(sys.argv[1], "exit", r.returncode, "max RSS %.2f GB" % (resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss / 1048576), "%.0f s" % (time.time() - t), flush=True)
P
}
run dec-4t 2026-12:2026-12-01:2026-12-18 4
run nov-dec-4t 2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18 4
p42_lock_release
