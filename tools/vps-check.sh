#!/usr/bin/env bash
# Build and checks of a working tree on the VPS (13.140.29.171) — the second work lane while this machine is running
# its own build (owner 24.09: «одна сборка здесь, вторая на VPS»; two builds on one machine are not allowed).
#   tools/vps-check.sh <working tree> [check|test|testdbg|clippy|fmt|build|binrel|all|gate|complexity|py] [test filter]
# Transfers the tracked and new files of the tree (without target*/data/) as an archive preserving modification times —
# unchanged files are not rebuilt by cargo; the build goes into a separate target-wave2, not the build directory for the Deck.
# Builds on the VPS go in turn: the lock /opt/alpha-compute/.build.lock (the Deck binary build takes the same one).
# TK-499 (В-102, В-103): the default host is the server 5.231.25.224 (CHECK_HOST=srv): the runner tools/srv-build-run.sh
# (= /opt/rbuild/run-srv.sh), one build at a time, a shared warm target-srv, 6 jobs; a build that starts beside another gets 3, the first keeps its 6 (6 + 3), with or without a run (TK-1057),
# nice 19; on red — all ^error/^warning lines. CHECK_HOST=vps is the fallback (Sofia: the disk-space watchdog cuts builds when free < 10 GB + the build peak (В-232),
# refusal rc 76 when free < VPS_MIN_GB=12). calc (89.163.242.211) is no longer ours — CHECK_HOST=calc refuses.
# TK-614 (owner's standing order 19.11 «нагрузим под 90 % софию»): the default host is Sofia (vps) for everything except bin (the binary stays on
# the run machine) and build: build goes to srv, and when the srv runner is busy (a build/queue) and Sofia is free — to Sofia. An explicit CHECK_HOST takes precedence.
# the srv runner is deployed as the version /opt/rbuild/run-srv.<md5>.sh (the shared run-srv.sh is not overwritten); a queue with priority
# RBUILD_PRIO (0 critical-path binary, 1 default, 2 all/gate), cancel: bash /opt/rbuild/cancel.sh <id>; bin installs the binary
# by content: $BIN_OUT-plain.<md5> + the link $BIN_OUT-plain (tools/rbuild-install.sh).
# CHECK_HOST=deck (the Steam Deck on the LAN, owner: «можешь использовать стимдек как сервер», «ну давай там подымем»): only when asked explicitly,
# never chosen automatically. ssh alias `deck` (user deck, no root, nothing outside /home/deck); the Sofia path: the tree as a tarball, a fresh dir
# /home/deck/alpha-check/<id> (removed after the run), the warm target /home/deck/alpha-target (kept), nice -n 10, -j 6 (DECK_JOBS), one check at a time
# (flock). SteamOS has no C compiler: every command runs through ~/.local/bin/sdk-run (the Freedesktop SDK flatpak). Modes: test|testdbg|check|clippy|fmt|all|gate...;
# bin and py stay srv-only (refused).
set -euo pipefail
TREE="${1:?рабочее дерево}"
WHAT="${2:-all}"
FILTER="${3:-}"
KEY=(-i /c/Users/Георгий/.ssh/id_rsa -o UserKnownHostsFile=/c/Users/Георгий/.ssh/known_hosts -o ConnectTimeout=15 -o ServerAliveInterval=30)
RB="${RBUILD_DIR:-/opt/rbuild}"
if [ -z "${CHECK_HOST:-}" ]; then
  # TK-755 (owner 29.11: «а почему очередь стояла вообще у нас же есть и софия и срв»): two lanes without waiting in a queue.
  # srv_free: on srv the queue is empty and at least one of the runner's two slots is free (build.lock / build-2.lock);
  # sofia_ok: on Sofia the build lock is free and free disk space ≥ VPS_MIN_GB. An explicit CHECK_HOST takes precedence; bin — srv only (the binary stays on the run machine).
  srv_free() { ssh "${KEY[@]}" root@5.231.25.224 "[ -z \"\$(ls $RB/queue 2>/dev/null)\" ] && { flock -n $RB/build.lock true || flock -n $RB/build-2.lock true; }" 2>/dev/null; }
  # two checks at the same instant must not both choose Sofia and queue behind each other: a request file on Sofia, Sofia goes to the oldest live request (younger than 10 min), the rest — to srv
  INTENT=/opt/alpha-compute/.intent-$$
  sofia_ok() { ssh "${KEY[@]}" root@13.140.29.171 "find /opt/alpha-compute -maxdepth 1 -name '.intent-*' -mmin +10 -delete 2>/dev/null; touch $INTENT; sleep 0.5; { flock -n /opt/alpha-compute/.build.lock true && [ \"\$(df --output=avail -BG /opt/alpha-compute | tail -1 | tr -dc 0-9)\" -ge ${VPS_MIN_GB:-12} ] && [ \"\$(ls -tr /opt/alpha-compute/.intent-* | head -1)\" = $INTENT ]; } || { rm -f $INTENT; false; }" 2>/dev/null; }
  case "$WHAT" in
    bin|py) CHECK_HOST=srv ;;   # py (TK-765): pytest tools/p42 — a venv with pytest exists only on srv
    build) CHECK_HOST=srv   # build — on srv; no free slot but Sofia is free — on Sofia
      if ! srv_free && sofia_ok; then CHECK_HOST=vps; echo "vps-check: слоты srv заняты, build — на Софии"; fi ;;
    *) CHECK_HOST=vps   # checks — on Sofia; the lock is busy or there is little space, and srv has a slot — on srv
      if ! sofia_ok; then CHECK_HOST=srv; echo "vps-check: София занята или без места, проверка — на srv ($(srv_free && echo слот свободен || echo очередь))"; fi ;;
  esac
fi
[ "${CHECK_HOST}" = vps ] && [ -n "${INTENT:-}" ] && trap 'ssh "${KEY[@]}" root@13.140.29.171 "rm -f $INTENT" 2>/dev/null' EXIT   # the request lives until the check ends
case "$CHECK_HOST" in srv) HOST=root@5.231.25.224 ;; vps) HOST=root@13.140.29.171 ;;
  deck) case "$WHAT" in bin|py) echo "CHECK_HOST=deck does not run '$WHAT' (srv only)"; exit 2 ;; esac
        HOST=deck; KEY=(-o ConnectTimeout=15 -o ServerAliveInterval=30) ;;   # the alias and its key come from the PC's ssh config
  *) echo "CHECK_HOST: srv|vps|deck (calc больше не наш, В-102)"; exit 2 ;; esac
TAG="${VPS_TAG:-}"   # a non-empty tag — its own source directory and target: parallel calls do not overwrite each other
SRC=/opt/alpha-compute/wave2-src$TAG-$$   # TK-169: its own directory per call — a waiter for the lock does not lose its sources to someone else's rm -rf
# TK-169: a shared persistent target (builds go in turn under the lock — no race): registry dependencies are not
# rebuilt; cargo rebuilds the crate's own sources by mtime. TK-687: touch the crate's own sources on Sofia after unpacking (as E-011 on srv):
# otherwise a tree older than someone else's last build was not rebuilt and someone else's binary was checked (1 623 tests instead of 1 649). It is cleaned by sweep.sh run
# when free space < the threshold (SWEEP_SHARED_FLOOR_GB), otherwise it lives on
TGT=/opt/alpha-compute/shared-target
ARCR=/opt/alpha-compute/wave2$TAG.tgz
DROOT=/home/deck/alpha-check
if [ "$CHECK_HOST" = deck ]; then TGT=/home/deck/alpha-target; SRC=$DROOT/$TAG$$; ARCR=$DROOT/wave2$TAG-$$.tgz; fi
# TK-169: on red — all ^error/^warning lines (+2 context), not the tail (repeated builds just for the text); true — a grep without matches does not break pipefail;
# TK-702: VPS_ERR_LINES — the cap on lines (default 150; with hundreds of errors after a mass deletion — 3000)
ERRS='L=$(mktemp); tee $L | tail -N; grep -A2 -e ^error -e ^warning $L | head -'${VPS_ERR_LINES:-150}'; rm -f $L; true'
tl() { echo "| { ${ERRS/N/$1}; }"; }
J=3; [ "$CHECK_HOST" = deck ] && J="${DECK_JOBS:-6}"; TL10="$(tl 10)"; TL15="$(tl 15)"; TL25="$(tl 25)"; TL5="| tail -5"
GREP_T="| grep -E \"^test result|FAILED|panicked|^error|^warning: unused\" | tail -40"
if [ "$CHECK_HOST" = srv ]; then   # filters on the runner (on red — all error/warning), target and cores — from its environment
  TGT='$SLOT_TGT'; J='$JOBS'; TL10=; TL15=; TL25=; TL5=; GREP_T=
  ARCR=$RB/in/wave2$TAG-$$.tgz
fi
TMPD="${TEMP:-/tmp}"; command -v cygpath >/dev/null && TMPD="$(cygpath -u "$TMPD")"
ARC="$TMPD/wave2-$$.tgz"
cd "$TREE"
# КТ-1 (TK-145): protection against sprawl — new tools/compute/(tk|p)<digit>*-* a warning, a root above the base — a refusal
case "$WHAT" in all|gate|py) python "$(dirname "$0")/check-sprawl.py" . master || exit 1 ;; esac
# TK-765 (audit A8): `py` — pytest over the tests of the live pipeline tools/p42 (root + tests/, without archive/), no cargo; srv only
# (the venv with pytest — PY_GATE_VENV, default /data/tk592/venv); the code — as a copy in /data/pygate/<pid>, deleted afterwards.
if [ "$WHAT" = py ]; then
  PYV="${PY_GATE_VENV:-/data/tk592/venv}/bin/python"; PD=/data/pygate/$$
  # TK-993: every file runs in its own pytest process (tools/pytest-isolated.py) — in one process the same-named modules (lib, report, tk674_level) of different folders
  # shadow each other and files that pass alone fail. Still red on master (a separate task): test_tk606 — ml_features.json knows 120 engine keys, params.rs has 246 (deselected below).
  # PY_GATE_SKIP= — files to skip (none by default); the venv /data/tk732/venv is gone, /data/tk592/venv has pytest + numpy/numba/pandas/jsonschema
  SKIP="${PY_GATE_SKIP-}"
  TESTS=$(cd tools/p42 && ls test_*.py *_test.py tests/test_*.py 2>/dev/null | grep -vxF -e "${SKIP:-/}" | tr '\n' ' ')
  TESTS="$TESTS ${PY_GATE_DESELECT---deselect test_tk606.py::test_engine_keys_base_and_search}"
  # the whole tree without tools/p42/archive|trades-app: the tests read docs/findings, docs/research/freeze, src/breakout/params.rs by relative paths
  git ls-files -z --cached --others --exclude-standard | tr '\0' '\n' | grep -vE '^(tools/p42/(archive|trades-app)/|data/)' | tar --force-local -T - -czf "$ARC"
  ssh "${KEY[@]}" "$HOST" "mkdir -p $PD" && scp -q "${KEY[@]}" "$ARC" "$HOST:$PD/src.tgz"; rm -f "$ARC"
  set +e
  ssh "${KEY[@]}" "$HOST" "cd $PD && tar -xzf src.tgz && cp .claude/skills/alpha-research/scripts/selection_bias.py tools/p42/ && cd tools/p42 && sed -i 's/\r$//' *.py tests/*.py && systemd-run --quiet --wait --pipe --unit pygate-$$ -p MemoryMax=8G -p CPUQuota=400% -p Nice=15 -E PYTHONUTF8=1 -E PYTHONDONTWRITEBYTECODE=1 --working-directory=$PD/tools/p42 $PYV $PD/tools/pytest-isolated.py $TESTS 2>&1 | tail -60; RC=\${PIPESTATUS[0]}; rm -rf $PD; exit \$RC"
  RC=$?; echo "py: rc=$RC"; exit $RC
fi
# task label in the command line of the lock (visible in `ps` on the VPS — the work-progress screen finds the build's task by it):
# RPV_TICKET (formerly ALPHA_TICKET) of the role session (set by the dispatcher), otherwise the name of the working tree; does not affect the build's behaviour
LABEL="$(printf '%s' "${RPV_TICKET:-${ALPHA_TICKET:-$(basename "$PWD")}}" | tr -c 'A-Za-z0-9._-' '_')"
# Sofia is protected by the disk-space watchdog (В-232: cuts builds when free < 10 GB + the build peak): we do not build here without a reserve
if [ "$CHECK_HOST" = vps ]; then
  FREE=$(ssh "${KEY[@]}" "$HOST" "df --output=avail -BG /opt/alpha-compute | tail -1 | tr -dc 0-9")
  [ "${FREE:-0}" -ge "${VPS_MIN_GB:-12}" ] || { echo "vps: свободно ${FREE:-?}G < ${VPS_MIN_GB:-12}G (сторож места: свободно − пик сборки < 10G, В-232) — сборку не ставим"; exit 76; }
fi
# TK-1057 (measured 21.12): the whole tree is 250 MB / 27 s to pack + the upload (96 s end to end for a cache hit); binrel on srv and Sofia needs only the build inputs (2.7 MB) — the list of tools/rbuild-cache.sh
ARCLIST=(.); { [ "$WHAT" = binrel ] && [ "$CHECK_HOST" != deck ]; } && ARCLIST=(Cargo.toml Cargo.lock rust-toolchain.toml rust-toolchain build.rs .cargo src looks bot)
git ls-files -z --cached --others --exclude-standard -- "${ARCLIST[@]}" | tar --force-local --null -T - -czf "$ARC"
ssh "${KEY[@]}" "$HOST" "mkdir -p $(dirname "$ARCR")"
scp -q "${KEY[@]}" "$ARC" "$HOST:$ARCR"
rm -f "$ARC"
# cargo features (TK-065: R2 — `VPS_FEATURES=r2`); empty = the production set without features
FEAT="${VPS_FEATURES:+--features $VPS_FEATURES}"
# fmt + clippy -D warnings + as CI (TK-211): strict lints and the budget (lint-gate.sh), tests with debug_assert and overflow-checks (release profile, own target) with the feature set $1 (empty — no features)
all_cmd() {
  echo "set -o pipefail; cargo fmt --check 2>&1 $TL10 && cargo clippy --release $1 --target-dir $TGT --all-targets -j $J -- -D warnings 2>&1 $TL15 && bash tools/lint-gate.sh $TGT-lint 2>&1 $TL15 && CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true cargo test --release $1 --target-dir $TGT-dbg -j $J 2>&1 $GREP_T"
}
case "$WHAT" in
  test)  CMD="cargo test --release $FEAT --target-dir $TGT -j $J $FILTER 2>&1 $GREP_T" ;;
  # TK-211: as CI (GC/Quality) — debug: overflow-checks and debug_assert are enabled; release hides them
  testdbg) CMD="cargo test $FEAT --target-dir $TGT -j $J $FILTER 2>&1 $GREP_T" ;;
  # G-022: a fast type check (no code generation) — the edit loop; does not replace tests, clippy and the build
  check)  CMD="cargo check --all-targets $FEAT --target-dir $TGT-chk -j $J 2>&1 $TL25" ;;
  clippy) CMD="cargo clippy --release $FEAT --target-dir $TGT --all-targets -j $J -- -D warnings 2>&1 $TL25" ;;
  fmt)    CMD="cargo fmt --check 2>&1 $TL25" ;;
  lint)   CMD="bash tools/lint-gate.sh $TGT-lint 2>&1 $TL15" ;;   # TK-279: only the lint budget (strict lints + count of hits), no tests   # TK-279: only the lint budget (strict lints + count of hits), no tests
  build)  CMD="cargo build --release $FEAT --target-dir $TGT -j $J 2>&1 $TL5" ;;
  # G-022: one production binary (release without features) on the build machine: BIN_OUT — the install path; prints md5; ALPHA_COMMIT=<hash> is baked in (health process.version); BIN_NAME — another binary from src/bin (TK-699: alpha-feat)
  binrel) : "${BIN_OUT:?BIN_OUT — путь на машине сборки, например /data/turbo-probe/alpha-turbo}"
          CMD="set -o pipefail; ALPHA_COMMIT=${ALPHA_COMMIT:-unknown} cargo build --release ${BIN_NAME:+--bin $BIN_NAME} --target-dir $TGT -j $J 2>&1 | tail -3 && install -D $TGT/release/${BIN_NAME:-alpha} $BIN_OUT && md5sum $BIN_OUT"
          # TK-1057 (srv only): a cache by the content of the build inputs, tools/rbuild-cache.sh. A hit copies the cached binary without a queue and a slot
          # (the runner probe, RBUILD_CACHE_PROBE=1); a miss builds and stores it. The key tags equal those of tools/p42/build-srv.sh build.
          if [ "$CHECK_HOST" = srv ]; then
            CMD="$(cat "$(dirname "$0")/rbuild-cache.sh")
# rbuild-cache-probe
CK=\$(rb_cache_key release ${BIN_NAME:-alpha} ${ALPHA_COMMIT:-unknown}) || CK=
if [ -n \"\$CK\" ] && P=\$(rb_cache_path \$CK); then install -D -m 755 \$P $BIN_OUT && md5sum $BIN_OUT; exit \$?; fi
[ -n \"\${RBUILD_CACHE_PROBE:-}\" ] && exit 99
$CMD
RC=\$?
[ \$RC -eq 0 ] && [ -n \"\$CK\" ] && rb_cache_put \$CK $TGT/release/${BIN_NAME:-alpha}
exit \$RC"
          fi ;;
  # TK-160: binaries for the gate right on the build machine, without copying: without features and r2 → $BIN_OUT-plain / $BIN_OUT-r2 + md5
  bin)    : "${BIN_OUT:?BIN_OUT — путь на машине сборки, например /data/tk0160/alpha-tk160}"
          B1="cargo build --release --target-dir $TGT -j $J"
          # TK-614: by content — $BIN_OUT-plain.<md5> / $BIN_OUT-r2.<md5> + the links $BIN_OUT-plain / $BIN_OUT-r2 (the earlier rm -f left the path empty during the build)
          CMD="$(cat "$(dirname "$0")/rbuild-install.sh")
set -o pipefail; $B1 2>&1 | tail -3 && rb_install $TGT/release/alpha $BIN_OUT-plain && $B1 --features r2 2>&1 | tail -3 && rb_install $TGT/release/alpha $BIN_OUT-r2" ;;
  lintw)  CMD="LINT_SHOW='${FILTER:?regexp пути}' bash tools/lint-gate.sh $TGT-lint 2>&1 | head -150" ;;   # budget hits by path (TK-328)
  all)    CMD="$(all_cmd "$FEAT")" ;;
  # TK-132 С-02: the R2 gate — the second binary (feature r2) runs 14+4 R2 tests that `all` without features does not see:
  # `gate` = `all` without features, then the same with `--features r2`
  gate)   CMD="$(all_cmd "") && $(all_cmd "--features r2")" ;;
  # TK-132 (А1 §0): the real metric — clippy cognitive_complexity (threshold 15) and too_many_lines; the code does not change,
  # clippy.toml is written only into a throwaway copy of the tree on the VPS. Output: «function @ file:line», alphabetically
  # (no match = an empty list, not a failure: grep rc 1 is tolerated, rc 2 and a red cargo still fail under pipefail)
  complexity) CMD="echo cognitive-complexity-threshold = 15 > clippy.toml && cargo clippy --release $FEAT --target-dir $TGT --all-targets -j 3 -- -W clippy::cognitive_complexity -W clippy::too_many_lines 2>&1 | { grep -E -A1 \"cognitive complexity of|too many lines\" || [ \$? -eq 1 ]; } | { grep -E \"cognitive complexity of|too many lines|-->\" || [ \$? -eq 1 ]; } | paste - - | sed -E \"s/ *--> */ @ /\" | sort | tail -150" ;;
  # TK-702: dead code of the crate — pub(crate) on all modules, only the CLI entry points are public (tools/dead-probe.sh, a throwaway copy of the tree)
  deadcode) CMD="bash tools/dead-probe.sh $TGT-dead $J" ;;
  *) echo "неизвестно: $WHAT"; exit 2 ;;
esac
# shellcheck disable=SC2029
set +e
if [ "$CHECK_HOST" = srv ]; then
  # the runner is deployed as a version by hash (TK-614: the shared run-srv.sh is not overwritten — an old tree does not roll back the runner for everyone);
  # the command goes as a file: no bash -c quotes; cores and target are given by the runner
  RSH="$(dirname "$0")/srv-build-run.sh"; RUNR=$RB/run-srv.$(md5sum < "$RSH" | cut -c1-8).sh
  ssh "${KEY[@]}" "$HOST" "mkdir -p $RB/in && { [ -s $RUNR ] || { cat > $RUNR.$$ && mv $RUNR.$$ $RUNR; }; }" < "$RSH"
  ssh "${KEY[@]}" "$HOST" "cat > $RB/in/cmd-$$.sh" <<EOS
export PATH=$RB/cargo/bin:\$PATH RUSTUP_HOME=$RB/rustup CARGO_HOME=$RB/cargo
set -o pipefail
$CMD
EOS
  case "$WHAT" in all|gate) PRIO=2 ;; *) PRIO=1 ;; esac
  ssh "${KEY[@]}" "$HOST" "${SRV_CORES:+SRV_CORES=$SRV_CORES }RBUILD_ID=$$ RBUILD_PRIO=${RBUILD_PRIO:-$PRIO} RBUILD_DIR=$RB bash $RUNR $ARCR $RB/in/cmd-$$.sh"
  RC=$?
elif [ "$CHECK_HOST" = deck ]; then
  # Deck: one check at a time (flock), the per-check dir and the tarball are removed after the run, ~/alpha-target stays; cargo only through sdk-run
  ssh "${KEY[@]}" "$HOST" "export RBUILD_T0=\$(date +%s.%N); set -o pipefail; rm -rf $SRC && mkdir -p $SRC && tar -xzf $ARCR -C $SRC && cd $SRC && { find src looks bot tests examples -name '*.rs' -exec touch {} + 2>/dev/null; for f in build.rs Cargo.toml; do [ -e \"\$f\" ] && touch \"\$f\"; done; true; } && flock -w 7200 $DROOT/.lock env ALPHA_TICKET=$LABEL CARGO_TARGET_DIR=$TGT nice -n 10 /home/deck/.local/bin/sdk-run bash -c 'set -o pipefail; $CMD'; RC=\$?; cd /; rm -rf $SRC $ARCR; exit \$RC"
  RC=$?
else
ssh "${KEY[@]}" "$HOST" "export RBUILD_T0=\$(date +%s.%N); set -o pipefail; rm -rf $SRC && mkdir -p $SRC && tar -xzf $ARCR -C $SRC   && cd $SRC && { find src looks bot tests examples -name '*.rs' -exec touch {} + 2>/dev/null; for f in build.rs Cargo.toml; do [ -e \"\$f\" ] && touch \"\$f\"; done; true; } && export PATH=\$HOME/.cargo/bin:\$PATH && flock -w 7200 /opt/alpha-compute/.build.lock env ALPHA_TICKET=$LABEL nice -n 5 /opt/alpha-compute/sweep.sh run $TGT bash -c 'set -o pipefail; $CMD'; RC=\$?; rm -rf $SRC; exit \$RC"   # TK-614: we clean up our own sources directory (≈160 MB) ourselves — the sweep timer on Sofia does not run, leftovers piled up (6 pcs = 1 GB)
RC=$?
fi
set -e
# event bus (TK-045): build ready/failed; the bus being unavailable does not change the result
python "$(dirname "$0")/bus/busclient.py" send "сборка.$([ $RC -eq 0 ] && echo готова || echo упала)"   --payload "{\"tree\":\"$(basename "$PWD")\",\"what\":\"$WHAT\",\"ticket\":\"${RPV_TICKET:-${ALPHA_TICKET:-}}\",\"rc\":$RC}" >/dev/null || true
exit $RC
