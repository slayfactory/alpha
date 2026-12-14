#!/bin/bash
# TK-1054 part 2: build of the breakout engine from a source tree, on srv. The default is the PLAIN build (profile release, ~4 min); PGO only on the explicit step `pgo` (measured: no wall gain on the TK-1052 campaign, -7 % wall on one CPU-heavy call, in-sample; card TK-1054 Part 2).
#   bash build-pgo.sh <tag> <src dir> [plain|pgo|builds|lto|gen|train|use|verify|all]       (default plain; pgo = all = builds[plain lto gen at once] train use verify)
#   ship the tree:  git ls-files -z --cached --others --exclude-standard | tar --force-local --null -T - -czf - | ssh srv "mkdir -p /data/tk1054/src-<tag> && tar xzf - -C /data/tk1054/src-<tag>"
#   run as a unit:  systemd-run --unit=tk1054-build-<tag> --collect -p MemoryMax=40G -p Nice=10 bash /data/tk1054/src-<tag>/tools/p42/tk1054/build-pgo.sh <tag> /data/tk1054/src-<tag>
# Binaries (md5 8 in the name) in $W = /data/tk1054/<tag>/bin: alpha-<tag>-plain (profile release, the status quo), -lto (profile p42, no PGO), -pgo (profile p42 + profile-use). Log: $W/../build.log.
# Profile: a FIXED small campaign = pgo-train-cells.txt (22 cells of the TK-1042 stage-2 batches, rm / mk / ladder-free) x windows y08 + y10, run by driver.sh with the instrumented binary (lock held by the driver).
# verify = driver.sh on the plain and the pgo binary over the smoke slice (y09 + y11): every output file byte-equal (diff -rq), else FAIL. No target-cpu flag (portable codegen, float results unchanged).
set -uo pipefail
TAG=${1:?tag}; SRC=${2:?source dir}; STEP=${3:-plain}
W=${PGO_ROOT:-/data/tk1054}/$TAG; BINS=$W/bin; RAW=$W/pgo-raw; PD=$W/merged.profdata
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
export PRIORITY=${PRIORITY:-speed}   # a build / byte-equal proof is speed work (owner 13.12): queued before research jobs in the engine lock
export RUSTUP_HOME=/opt/rbuild/rustup CARGO_HOME=/opt/rbuild/cargo PATH=/opt/rbuild/cargo/bin:$PATH
PROFDATA=$(find $RUSTUP_HOME/toolchains -name llvm-profdata -type f | head -1)
TRAIN_WINS="${TRAIN_WINS:-y08 y10}"; JOBS=${BUILD_JOBS:-8}
mkdir -p $BINS; LOG=$W/build.log
say() { echo "$(date -u +%FT%TZ) $*" | tee -a $LOG; }
fail() { say "FAIL $*"; exit 1; }
build() {  # <profile> <rustflags> <target dir> <out name>
  say "build $4 (profile $1, flags '$2')"; local t=$(date +%s)
  ( cd $SRC && RUSTFLAGS="$2" nice -n 5 cargo build --locked --profile $1 -j $JOBS --bin alpha --target-dir $3 2>&1 | tail -3 ) | tee -a $LOG
  local exe=$3/$([ $1 = release ] && echo release || echo $1)/alpha
  [ -x $exe ] || fail "no binary $exe"
  local m=$(md5sum < $exe | cut -c1-8); cp $exe $BINS/$4.$m; ln -sf $BINS/$4.$m $BINS/$4
  say "built $4.$m in $(( $(date +%s) - t )) s"
}
do_plain() { build release "" $W/tgt-plain alpha-$TAG-plain; }
do_builds() {  # plain + lto + gen at once (one cargo each, own target dir; the fat-LTO link is one thread, so 3 builds fit 8 cores): wall = the slowest build, not the sum
  do_plain & local a=$!; do_lto & local b=$!; do_gen & local c=$!
  local bad=0; wait $a || bad=1; wait $b || bad=1; wait $c || bad=1; [ $bad = 0 ] || fail "a parallel build failed (see $LOG)"
}
do_lto() { build p42 "" $W/tgt-lto alpha-$TAG-lto; }
do_gen() { rm -rf $RAW; mkdir -p $RAW; build p42 "-C profile-generate=$RAW" $W/tgt-gen alpha-$TAG-gen; }
do_train() {
  rm -rf $RAW/*.profraw $W/train; mkdir -p $W/train
  say "train: $(grep -c . $HERE/pgo-train-cells.txt) cells x $TRAIN_WINS, twice: sig-cache cold (writes), then warm (reads) - a production run is mostly warm"
  echo "t $HERE/pgo-train-cells.txt" > $W/train/campaign.txt
  for pass in cold warm; do
    LLVM_PROFILE_FILE=$RAW/%p-%m.profraw WINS="$TRAIN_WINS" OFFS= EMPTY= SIGC=$W/train/sigcache JOBS=1 THREADS=8 \
      bash $HERE/driver.sh $BINS/alpha-$TAG-gen $W/train/campaign.txt $W/train/$pass > $W/train/driver-$pass.out 2>&1 || fail "train run $pass (see $W/train/driver-$pass.out)"
  done
  ls $RAW/*.profraw > /dev/null 2>&1 || fail "no profraw"; say "train done: $(ls $RAW/*.profraw | wc -l) profraw, $(du -sh $RAW | cut -f1)"
}
do_use() {
  $PROFDATA merge -o $PD $RAW/*.profraw || fail "profdata merge"
  build p42 "-C profile-use=$PD -C llvm-args=-pgo-warn-missing-function" $W/tgt-use alpha-$TAG-pgo
  md5sum $PD | tee -a $LOG
}
do_verify() {
  rm -rf $W/verify; mkdir -p $W/verify
  for v in plain pgo; do
    echo "s $HERE/pgo-train-cells.txt" > $W/verify/c-$v.txt
    WINS="${VERIFY_WINS:-y09 y11}" OFFS= EMPTY= JOBS=${JOBS_V:-2} THREADS=4 bash $HERE/driver.sh $BINS/alpha-$TAG-$v $W/verify/c-$v.txt $W/verify/$v > $W/verify/$v.out 2>&1 || fail "verify run $v"
  done
  diff -rq $W/verify/plain/s/run $W/verify/pgo/s/run > $W/verify/diff.txt && say "verify: plain vs pgo byte-equal ($(find $W/verify/pgo/s/run -type f ! -name '*.log' | wc -l) files, 0 differences)" || { cat $W/verify/diff.txt | head; fail "verify: outputs differ"; }
}
case $STEP in
  builds) do_builds;; plain) do_plain;; lto) do_lto;; gen) do_gen;; train) do_train;; use) do_use;; verify) do_verify;;
  pgo|all) do_builds && do_train && do_use && do_verify;;
  *) echo "plain (default)|pgo|builds|lto|gen|train|use|verify|all"; exit 2;;
esac
