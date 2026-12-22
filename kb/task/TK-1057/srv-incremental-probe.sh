#!/usr/bin/env bash
# TK-1057 (srv build speed): is the srv release build incremental? A measurement, not a change: nothing in Cargo.toml / the profile / the shared target is touched.
#   bash kb/task/TK-1057/srv-incremental-probe.sh        (from the repo root; the runner /opt/rbuild queues it like any build, one slot, prio 1)
# In one slot, on a COPY of the slot target (target-inc-probe-<pid>, deleted at the end), builds `alpha-wickentry` (the lib crate `alpha`, 241 k lines, + one bin):
#   A0  sync of the copy to this tree (may be a no-op when the slot already holds it)
#   A1  one added line in src/lib.rs (a new pub fn), the release profile as it is (non-incremental)
#   B0  the same with CARGO_INCREMENTAL=1: the first, cold incremental build (the fingerprint changes, everything of the crate is built and the cache is written)
#   B1  another one-line change, incremental
#   B2  another one-line change, incremental
# Prints one «PROBE <label> rc wall crates» line per step; the wall time is of cargo alone, the runner queue wait is not in it.
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../../tools/_ssh.sh"
K=("${SSH_ID[@]}" -o ConnectTimeout=15 -o ServerAliveInterval=30)
H=root@5.231.25.224
RB="${RBUILD_DIR:-/opt/rbuild}"
cd "$(dirname "$0")/../../.."
T="${TEMP:-/tmp}"; command -v cygpath >/dev/null && T="$(cygpath -u "$T")"
ARC="$T/tk1057-probe-$$.tgz"; ARCR=$RB/in/tk1057-probe-$$.tgz; CMDF=$RB/in/tk1057-probe-cmd-$$.sh
RSH=tools/srv-build-run.sh; RUNR=$RB/run-srv.$(md5sum < "$RSH" | cut -c1-8).sh
git ls-files -z --cached --others --exclude-standard -- Cargo.toml Cargo.lock rust-toolchain.toml build.rs .cargo src | tar --force-local --null -T - -czf "$ARC"   # the build inputs only (2.7 MB)
ssh "${K[@]}" "$H" "mkdir -p $RB/in && { [ -s $RUNR ] || { cat > $RUNR.$$ && mv $RUNR.$$ $RUNR; }; }" < "$RSH"
scp -q "${K[@]}" "$ARC" "$H:$ARCR"; rm -f "$ARC"
ssh "${K[@]}" "$H" "cat > $CMDF" <<'EOS'
export PATH=/opt/rbuild/cargo/bin:$PATH RUSTUP_HOME=/opt/rbuild/rustup CARGO_HOME=/opt/rbuild/cargo
T=/opt/rbuild/target-inc-probe-$$
trap 'rm -rf $T' EXIT
rm -rf $T; cp -a $SLOT_TGT $T
setline() { sed -i '/tk1057_probe/d' src/lib.rs; echo "#[inline(never)] pub fn tk1057_probe() -> u64 { $1 }" >> src/lib.rs; }
run() {
  local l=$1; shift; local s e rc
  s=$(date +%s.%N); "$@" > /tmp/tk1057-probe-$l.log 2>&1; rc=$?; e=$(date +%s.%N)
  awk -v l=$l -v rc=$rc -v s=$s -v e=$e -v n="$(grep -c Compiling /tmp/tk1057-probe-$l.log)" -v c="$(grep Compiling /tmp/tk1057-probe-$l.log | tr -s ' ' | cut -d' ' -f3 | tr '\n' ' ')" 'BEGIN{printf "PROBE %s rc=%s wall=%.1fs crates=%s [%s]\n", l, rc, e - s, n, c}'
}
B="cargo build --release --bin alpha-wickentry --target-dir $T -j $JOBS"
echo "PROBE jobs=$JOBS target_mb=$(du -sm $T | cut -f1) rustc=$(rustc --version)"
run A0-sync-to-tree $B
setline 1; run A1-one-line-non-incremental $B
export CARGO_INCREMENTAL=1
setline 2; run B0-incremental-cold $B
setline 3; run B1-incremental-one-line $B
setline 4; run B2-incremental-one-line $B
echo "PROBE incremental_dir_mb=$(du -sm $T/release/incremental | cut -f1) binary_bytes=$(stat -c %s $T/release/alpha-wickentry)"
EOS
ssh "${K[@]}" "$H" "RBUILD_ID=$$ RBUILD_PRIO=1 RBUILD_DIR=$RB SRV_CORES=${SRV_CORES:-2} bash $RUNR $ARCR $CMDF"
