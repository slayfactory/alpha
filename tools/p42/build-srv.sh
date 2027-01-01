#!/usr/bin/env bash
# Сборка бинаря alpha на srv через раннер /opt/rbuild (очередь с приоритетом, тёплый target-srv, nice 19, 6 jobs; a build that starts beside another gets 3, the first keeps its 6 (6 + 3)) → $BIN_OUT.
# TK-1057, В-374: a `build` goes to Sofia first (on_sofia below), the srv queue is the fallback; BUILD_ON=srv = srv only (the default for alpha-look; BUILD_ON=auto sends it to Sofia). cancel.sh does not reach a build on Sofia.
# Использование: [RBUILD_PRIO=0|1|2] [BIN_NAME=alpha-feat] bash tools/p42/build-srv.sh <BIN_OUT на srv> [test <фильтр>]   (BIN_NAME — бинарь из src/bin или alpha-look из looks/, по умолчанию alpha)
# TK-614: бинарь ставится по содержимому — $BIN_OUT.<md5, 8 символов> + атомарная ссылка $BIN_OUT (tools/rbuild-install.sh; старый запрос
# из очереди не затирает ссылку, поставленную новым); приоритет по умолчанию: build — 0, test — 1, all — 2; отмена — `bash /opt/rbuild/cancel.sh <id>`
# на srv (id — первая строка вывода раннера); раннер выкладывается версией /opt/rbuild/run-srv.<md5>.sh.
set -euo pipefail
BIN_OUT="${1:?BIN_OUT на srv}"; MODE="${2:-build}"; FILTER="${3:-}"; BIN_NAME="${BIN_NAME:-alpha}"
. "$(dirname "${BASH_SOURCE[0]}")/../_ssh.sh"
K=("${SSH_ID[@]}" -o ConnectTimeout=15 -o ServerAliveInterval=30)
H=root@5.231.25.224
RB="${RBUILD_DIR:-/opt/rbuild}"
cd "$(dirname "$0")/../.."
T="${TEMP:-/tmp}"; command -v cygpath >/dev/null && T="$(cygpath -u "$T")"
ARC="$T/p42-build-$$.tgz"; ARCR=$RB/in/p42-$$.tgz; CMDF=$RB/in/p42cmd-$$.sh
RSH=tools/srv-build-run.sh; RUNR=$RB/run-srv.$(md5sum < "$RSH" | cut -c1-8).sh
HELPER=
# TK-1057 (measured 21.12): the whole tree is 250 MB, 12.5 k files, 27 s to pack + the upload; a `build` needs only the build inputs (2.7 MB, 0.7 s) — the same list as the cache key
# (tools/rbuild-cache.sh RB_CACHE_INPUTS; tools/tests/test_rbuild_cache_inputs.py guards that nothing outside src/, looks/ and bot/ is included). test / all / full keep the whole tree.
if [ "$MODE" = build ]; then ARCLIST=(Cargo.toml Cargo.lock rust-toolchain.toml rust-toolchain build.rs .cargo src looks bot); else ARCLIST=(.); fi
git ls-files -z --cached --others --exclude-standard -- "${ARCLIST[@]}" | tar --force-local --null -T - -czf "$ARC"
ssh "${K[@]}" "$H" "mkdir -p $RB/in && { [ -s $RUNR ] || { cat > $RUNR.$$ && mv $RUNR.$$ $RUNR; }; }" < "$RSH"
scp -q "${K[@]}" "$ARC" "$H:$ARCR"; [ "$MODE" = build ] || rm -f "$ARC"   # a build keeps it for Sofia (below)
case "$MODE" in
  # TK-1057: a cache by the content of the build inputs (tools/rbuild-cache.sh). A hit installs the cached binary without a queue and a slot
  # (the runner runs the command file once as a probe, RBUILD_CACHE_PROBE=1); a miss builds, stores the binary, installs it. The key tags equal those
  # of tools/vps-check.sh binrel on srv (release, bin, ALPHA_COMMIT or unknown): one cache for both entries.
  build) PRIO=0; HELPER="$(cat tools/rbuild-install.sh tools/rbuild-cache.sh)"
         BUILD="cargo build --release --bin $BIN_NAME --target-dir \$SLOT_TGT -j \$JOBS"; OUTBIN="\$SLOT_TGT/release/$BIN_NAME"; LOOKLOCK=
         # TK-1057: the study readers build from one fixed source directory with a target of its own (tools/rbuild-look.sh); the lock is held until the binary is installed
         if [ "$BIN_NAME" = alpha-look ]; then
           HELPER="$HELPER
$(cat tools/rbuild-look.sh)"
           LOOKLOCK="L=\${SLOT_TGT%/*}; exec 5> \$L/look.lock && flock -w 3600 5 || exit 75"
           BUILD="rb_look_build \$L/look-src \$L/look-target \$JOBS"; OUTBIN="\$L/look-target/release/alpha-look"
         fi
         CMD="# rbuild-cache-probe
CK=\$(rb_cache_key release $BIN_NAME \${ALPHA_COMMIT:-unknown}) || CK=
if [ -n \"\$CK\" ] && P=\$(rb_cache_path \$CK); then rb_install \$P $BIN_OUT; exit \$?; fi
[ -n \"\${RBUILD_CACHE_PROBE:-}\" ] && exit 99
if [ -s \"\${RBUILD_PREBUILT:-}\" ]; then [ -n \"\$CK\" ] && rb_cache_put \$CK \$RBUILD_PREBUILT; rb_install \$RBUILD_PREBUILT $BIN_OUT; exit \$?; fi
$LOOKLOCK
$BUILD > /tmp/p42b-$$.log 2>&1; RC=\$?; grep -A14 -E '^(error|warning)' /tmp/p42b-$$.log | head -80; tail -2 /tmp/p42b-$$.log
[ \$RC -eq 0 ] || exit \$RC
[ -n \"\$CK\" ] && rb_cache_put \$CK $OUTBIN
rb_install $OUTBIN $BIN_OUT" ;;
  test)  PRIO=1; CMD="cargo test --release --target-dir \$SLOT_TGT -j \$JOBS $FILTER 2>&1 | grep -E '^test |test result|FAILED|panicked|^error|^warning' | tail -60" ;;
  all)   PRIO=2; CMD="cargo fmt --check 2>&1 | tail -10 && cargo clippy --release --target-dir \$SLOT_TGT -j \$JOBS --all-targets -- -D warnings 2>&1 | tail -15 && cargo test --release --target-dir \$SLOT_TGT -j \$JOBS $FILTER 2>&1 | grep -E 'test result|FAILED|panicked|^error' | tail -20" ;;
  full)  PRIO=2; HELPER="$(cat tools/rbuild-install.sh)"
         CMD="cargo fmt --check 2>&1 | tail -10; cargo build --release --bin alpha --target-dir \$SLOT_TGT -j \$JOBS > /tmp/p42b-$$.log 2>&1; RC=\$?; grep -A14 -E '^(error|warning)' /tmp/p42b-$$.log | head -60; tail -2 /tmp/p42b-$$.log; [ \$RC -eq 0 ] && rb_install \$SLOT_TGT/release/alpha $BIN_OUT; cargo test --release --target-dir \$SLOT_TGT -j \$JOBS $FILTER 2>&1 | grep -E 'test result|FAILED|panicked|^error' | tail -20; cargo clippy --release --target-dir \$SLOT_TGT -j \$JOBS --all-targets -- -D warnings 2>&1 | tail -15; exit \$RC" ;;
  *) echo "mode: build|test|all|full"; exit 2 ;;
esac
ssh "${K[@]}" "$H" "cat > $CMDF" <<EOS
export PATH=$RB/cargo/bin:\$PATH RUSTUP_HOME=$RB/rustup CARGO_HOME=$RB/cargo
set -o pipefail
$HELPER
$CMD
EOS
# TK-1057, В-374 (owner 23.12, on the slow builds: «собирать можно в софии»): a `build` goes to Sofia first, so that srv keeps its cores for the runs. BUILD_ON=auto (default; alpha-look: srv) | srv.
# Order: the srv cache (a hit = no build anywhere) -> Sofia, when her build lock is free and sweep.sh lets the build in -> the binary comes back through the PC (md5 on both ends) and
# enters the srv cache and $BIN_OUT by the same command file (RBUILD_PREBUILT). A compile error there is final (rc 101); anything else falls back to the srv queue, loudly.
on_sofia() {
  local S=root@13.140.29.171 D=/opt/alpha-compute PRE=$RB/in/pre-$$ PRB=$RB/in/p42bin-$$ RC M1 M2 T1
  local SRC=$D/wave2-src-b$$ OUT=$D/bin-out/$BIN_NAME-$$ TGT=$D/shared-target
  # TK-1057: the build and where it leaves the binary; alpha-look: the fixed source directory and its own target under the same build lock (sweep.sh keeps only shared-target after a run)
  local BUILD="cargo build --release --bin $BIN_NAME --target-dir $TGT -j 3" BIN=$TGT/release/$BIN_NAME DEF=
  if [ "$BIN_NAME" = alpha-look ]; then
    DEF="$(cat tools/rbuild-look.sh)"; BUILD="rb_look_build $D/look-src $D/look-target 3"; BIN=$D/look-target/release/alpha-look
  fi
  T0=$(ssh "${K[@]}" "$H" "find $RB/in -maxdepth 1 \( -name 'pre-*' -o -name 'p42bin-*' \) -mmin +240 -exec rm -rf {} +; rm -rf $PRE && mkdir -p $PRE && tar -xzf $ARCR -C $PRE && date +%s.%N" < /dev/null) || return 1
  ssh "${K[@]}" "$H" "cd $PRE && RBUILD_T0=$T0 RBUILD_CACHE_PROBE=1 bash $CMDF; RC=\$?; [ \$RC -eq 99 ] || rm -rf $PRE; exit \$RC" < /dev/null; RC=$?
  [ $RC -eq 0 ] && { echo "build-srv: srv cache hit, no build"; return 0; }
  [ $RC -eq 99 ] || return 1
  T1=$(date +%s)
  ssh "${K[@]}" "$S" "mkdir -p $D/bin-out && find $D/bin-out -type f -mmin +120 -delete; rm -rf $SRC && mkdir -p $SRC && tar -xzf - -C $SRC" < "$ARC" || { ssh "${K[@]}" "$H" "rm -rf $PRE" < /dev/null; return 1; }
  ssh "${K[@]}" "$S" "cd $SRC && find src looks bot build.rs Cargo.toml -type f -exec touch {} + 2>/dev/null; export PATH=\$HOME/.cargo/bin:\$PATH
    flock -n -E 98 $D/.build.lock nice -n 5 $D/sweep.sh run $TGT bash -c '$DEF
$BUILD > $SRC.log 2>&1; RC=\$?; grep -A14 -E \"^(error|warning)\" $SRC.log | head -80; tail -2 $SRC.log; [ \$RC -eq 0 ] || exit \$RC; cp $BIN $OUT'
    RC=\$?; rm -rf $SRC $SRC.log; exit \$RC" < /dev/null; RC=$?
  if [ $RC -eq 0 ]; then
    M1=$(ssh "${K[@]}" "$S" "md5sum < $OUT" < /dev/null)
    ssh "${K[@]}" "$S" "cat $OUT; rm -f $OUT" < /dev/null | ssh "${K[@]}" "$H" "cat > $PRB" || RC=1
    M2=$(ssh "${K[@]}" "$H" "md5sum < $PRB" < /dev/null)
    if [ $RC -eq 0 ] && [ -n "$M1" ] && [ "$M1" = "$M2" ]; then
      ssh "${K[@]}" "$H" "cd $PRE && RBUILD_T0=$T0 RBUILD_PREBUILT=$PRB bash $CMDF; RC=\$?; rm -rf $PRE $PRB; exit \$RC" < /dev/null && { echo "build-srv: built on Sofia ($(( $(date +%s) - T1 )) s with both transfers)"; return 0; }
    fi
    RC=1
  fi
  ssh "${K[@]}" "$H" "rm -rf $PRE $PRB" < /dev/null
  [ $RC -eq 98 ] && echo "build-srv: Sofia is building something else"
  [ $RC -eq 101 ] && { echo "build-srv: the build failed on Sofia (BUILD_ON=srv builds on srv)"; return 101; }
  return 1
}
# TK-1057 (measured 25.12): `alpha-look` goes to srv first. Its warm target there: 23 s when `src/` is the last build's, 459 s when `src/` differs (the library compiles again); one build on Sofia: 561 s with both transfers.
# srv busy with a run: BUILD_ON=auto sends it to Sofia as before.
[ "$BIN_NAME" = alpha-look ] && : "${BUILD_ON:=srv}"
T0=   # set by on_sofia: the time of this request; the srv queue installs under it, so a late fallback never replaces a newer binary
if [ "$MODE" = build ] && [ "${BUILD_ON:-auto}" != srv ]; then
  RCS=0; on_sofia || RCS=$?
  [ $RCS -eq 1 ] && echo "build-srv: Sofia did not build it, the build goes to the srv queue"
  if [ $RCS -ne 1 ]; then rm -f "$ARC"; ssh "${K[@]}" "$H" "rm -f $ARCR $CMDF" < /dev/null; exit $RCS; fi
fi
rm -f "$ARC"
ssh "${K[@]}" "$H" "RBUILD_T0=$T0 RBUILD_ID=$$ RBUILD_PRIO=${RBUILD_PRIO:-$PRIO} RBUILD_DIR=$RB ${SRV_CORES:+SRV_CORES=$SRV_CORES }bash $RUNR $ARCR $CMDF"
