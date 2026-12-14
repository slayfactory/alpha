# land_lib.sh - sourced by both landing scripts (tools/land.sh, bin/land.sh): `land_pick_python` sets PY to the FIRST of `python python3 py` that can
# `import pytest` (the suite runner land_pytest.py runs `sys.executable -m pytest`, so an interpreter without pytest would print «No module named pytest»
# and a landing would read it as a failed test). None found = one loud refusal naming every candidate and why it was skipped; a missing pytest is never a test failure.
land_pick_python() {
  PY=""
  local c tried=""
  for c in python python3 py; do
    if ! command -v "$c" >/dev/null 2>&1; then tried="$tried $c (not on PATH);"
    elif ! "$c" -c "import sys" >/dev/null 2>&1; then tried="$tried $c (does not run);"
    elif ! "$c" -c "import pytest" >/dev/null 2>&1; then tried="$tried $c (no pytest);"
    else PY=$c; return 0; fi
  done
  echo "land.sh REFUSED: no python with pytest on PATH - tried:${tried%;}" >&2
  exit 1
}

# land_clean_run "<command>" [NAME=value ...] - runs the command with bash under a CLEAN environment (`env -i`): only the variables named in this whitelist are
# carried over (exact names, matched case-insensitively because Windows spells them SystemRoot / Temp), plus the NAME=value pairs the caller passes (the script's own
# LAND_PYTHON / LAND_PYTEST / LAND_TRUNK / LAND_BRANCH). Nothing with the prefix LAND_ / PYTEST_ / PYTHON / GIT_ is in it, so PYTEST_ADDOPTS, PYTHONPATH, PYTHONSTARTUP,
# LAND_* overrides and git redirections never reach the suite, the kb check or the card gate. What is carried: the search path, the Windows system / temp / profile
# variables python and git-bash need, the home / user / locale variables.
LAND_ENV_WHITELIST=" PATH PATHEXT SYSTEMROOT SYSTEMDRIVE WINDIR COMSPEC TEMP TMP TMPDIR HOME USERPROFILE HOMEDRIVE HOMEPATH APPDATA LOCALAPPDATA PROGRAMDATA PROGRAMFILES PROGRAMW6432 COMMONPROGRAMFILES USERNAME USER LOGNAME COMPUTERNAME OS NUMBER_OF_PROCESSORS PROCESSOR_ARCHITECTURE PROCESSOR_ARCHITEW6432 MSYSTEM MSYS LANG LANGUAGE LC_ALL LC_CTYPE LC_MESSAGES LC_COLLATE LC_TIME TZ TERM SHELL "
land_clean_run() {
  local cmd=$1 k up
  shift
  local keep=()
  for k in $(compgen -e); do
    up=$(printf '%s' "$k" | tr 'a-z' 'A-Z')
    case "$LAND_ENV_WHITELIST" in *" $up "*) keep+=("$k=${!k}");; esac
  done
  env -i "${keep[@]}" "$@" bash -c "$cmd"
}

# ---- the merge happens in a TEMPORARY worktree, never in the trunk checkout (an interrupted landing must leave the trunk untouched) ----
# land_wt_open <trunk> <branch> : makes a detached worktree of the trunk at a FIXED place inside the repository's own git directory, <git-dir>/land-tmp/<branch> (never under
# $TMPDIR: a folder above the tree must not be able to hold a pytest.ini / conftest.py the suite would pick up), sets LANDWT, and removes what an interrupted run left: that
# branch's own directory, and any other land-tmp directory older than 6 h. The removal on every exit is a trap (a hard kill cannot run it: the leftover is harmless to the trunk and is removed
# at the next start). The caller merges, checks and commits IN $LANDWT (`git -C "$LANDWT" ...`) and touches the trunk only with the final `git merge --ff-only <merge commit>` (it fails,
# changing nothing, when the trunk moved meanwhile).
land_wt_drop() {
  [ -n "${LANDWT:-}" ] || return 0
  git -C "${ROOT:-.}" worktree remove --force "$LANDWT" >/dev/null 2>&1
  case "$LANDWT" in */land-tmp/?*) rm -rf "$LANDWT" 2>/dev/null;; esac
  LANDWT=""
}

# ---- the landing token (TK-1085): the proof the git `reference-transaction` hook (hooks/reference-transaction.sh, installed per repo by install.py --repo) wants for a move of the trunk ref ----
# land_arm <old trunk sha> <new merge sha> : writes `<old> <new>` into <git-common-dir>/land-token, ONE pair, bound to the one fast-forward that follows (the hook accepts exactly that pair, once, and deletes it).
# land_disarm : removes it. Called right after the fast-forward (success or failure) AND from the EXIT trap (land_exit: a die, a kill, a conflict leave no token behind); a hard kill (SIGKILL) cannot run
# a trap: the leftover is harmless (it names a pair the trunk no longer matches after any other move) and the next landing overwrites it. A repo without the hook ignores the file.
land_arm() {
  local gd
  gd=$(cd "$(git rev-parse --git-common-dir)" && pwd) || { echo "land.sh REFUSED: cannot find the git directory" >&2; exit 1; }
  LANDTOK="$gd/land-token"
  printf '%s %s\n' "$1" "$2" > "$LANDTOK" || { echo "land.sh REFUSED: cannot write the landing token $LANDTOK" >&2; LANDTOK=""; exit 1; }
}
land_disarm() {
  [ -n "${LANDTOK:-}" ] || return 0
  rm -f "$LANDTOK"
  LANDTOK=""
}
land_exit() { land_disarm; land_wt_drop; }
land_wt_open() {
  local gd base name p
  gd=$(cd "$(git rev-parse --git-common-dir)" && pwd) || { echo "land.sh REFUSED: cannot find the git directory" >&2; exit 1; }
  base="$gd/land-tmp"
  name=$(printf '%s' "$2" | tr -c 'A-Za-z0-9._-' '_')
  LANDWT="$base/$name"
  git worktree prune
  for p in "$LANDWT" $(find "$base" -mindepth 1 -maxdepth 1 -mmin +360 2>/dev/null); do
    [ -e "$p" ] || continue
    git worktree remove --force "$p" >/dev/null 2>&1
    case "$p" in "$base"/?*) rm -rf "$p" 2>/dev/null;; esac
  done
  git worktree prune
  mkdir -p "$base" || { echo "land.sh REFUSED: cannot make $base" >&2; exit 1; }
  trap land_exit EXIT
  trap 'exit 130' INT TERM HUP
  git worktree add -q --detach "$LANDWT" "$1" >/dev/null 2>&1 || { echo "land.sh REFUSED: cannot make the temporary worktree $LANDWT of $1 for the merge" >&2; LANDWT=""; exit 1; }
}

# ---- the test step: ONE entry point (TK-1091; a later task may move where it runs - only this function changes, the install gate below does not) ----
# land_suite_step <runner> <command> : runs the project's check command in the merged tree $LANDWT through <runner> (a function of the calling script: the clean environment + the LAND_* values);
# TOUT = its combined output, SUITE_RC = its exit code, SUITE_WALL = its wall seconds; returns SUITE_RC.
land_suite_step() {
  local t0=$SECONDS
  TOUT=$( (cd "$LANDWT" && "$1" "$2") 2>&1 ); SUITE_RC=$?
  SUITE_WALL=$((SECONDS - t0))
  return $SUITE_RC
}
# land_suite_report : ONE line for the landing log (turbo-critic v2 item 7: 0 of 15 landed logs carried the test count or the wall time): the verdict line of land_pytest.py (count + its own wall seconds)
# and the wall seconds of the whole check command. A project check of its own prints no count line: said so, never silent.
land_suite_report() {
  local c
  local r
  c=$(printf '%s\n' "$TOUT" | tr -d '\r' | grep -E '^land_pytest: (PASS|REFUSED)' | tail -1)
  r=$(printf '%s\n' "$TOUT" | tr -d '\r' | grep -E '^land_remote: wall ' | tail -1)   # the srv run: its own wall line (preflight, ship, srv)
  echo "land.sh: check wall ${SUITE_WALL:-0} s - ${c:-no land_pytest count line (a check of its own)}${r:+; $r}"
}

# ---- the installed workflow (TK-1091, turbo-critic v2 item 3) ----
# Every mechanism of the workflow (hooks, agents, the trunk guard, these scripts) acts only as an INSTALLED copy: ~/.claude + the git `reference-transaction` hook of the repo. A repo that carries
# the source (tools/portable-workflow/install.py) is landed only while that copy equals the source (install.py --check --repo <root>); a landing whose diff touches what the installer copies runs the
# install as its LAST step and proves it with the same check. A repo without the source has nothing to compare: both functions return 0 and say nothing. No environment variable switches either off.
# The installer is called without --home: it takes the same home (~) a hand-run install used.
LAND_INSTALL_TOUCH='^(tools/portable-workflow/|\.claude/(hooks|agents|bin)/)'   # a constant, never environment
land_install_script() { [ -f "$1/tools/portable-workflow/install.py" ] && echo "$1/tools/portable-workflow/install.py"; }
# land_install_touched <trunk> <branch> : 0 when the diff trunk...branch touches what the installer copies
land_install_touched() { git diff --name-only "$1...$2" | tr -d '\r' | grep -qE "$LAND_INSTALL_TOUCH"; }
# land_install_check <repo root> [<trunk> <branch>] : 0 = in sync (or no source); 1 = differs, INSTALL_WHY = ONE line.
# A landing whose diff touches the source installs the WHOLE merged source itself as its last step, so the trunk's installer is not asked first (a trunk whose own installer is broken could
# otherwise never be repaired by a landing): that diff is gated by land_install_probe on the merged tree instead.
land_install_check() {
  local ip out
  ip=$(land_install_script "$1") || return 0
  if [ -n "${3:-}" ] && land_install_touched "$2" "$3"; then return 0; fi
  if out=$("$PY" -S "$ip" --check --repo "$1" 2>&1); then return 0; fi
  INSTALL_WHY="the installed workflow differs from the source ($(printf '%s\n' "$out" | tr -d '\r' | head -1 | cut -c1-160)) - run: python tools/portable-workflow/install.py --repo .   (then land again)"
  return 1
}
# land_install_probe <merged tree> <repo root> <trunk> <branch> : BEFORE the trunk moves, when the diff touches the source: the MERGED tree's installer runs into a throw-away home and a throw-away clone of the
# repo (the trunk guard of the clone), then checks itself in sync. 1 = it fails (INSTALL_WHY = ONE line): the landing is refused with the trunk where it was, so a source the installer cannot render never lands.
land_install_probe() {
  local ip tmp out
  land_install_touched "$3" "$4" || return 0
  ip=$(land_install_script "$1") || return 0
  tmp=$(mktemp -d 2>/dev/null) || { INSTALL_WHY="cannot make a temporary directory for the install probe"; return 1; }
  if ! git clone -q --no-checkout "$2" "$tmp/repo" >/dev/null 2>&1; then rm -rf "$tmp"; INSTALL_WHY="cannot clone $2 for the install probe"; return 1; fi
  # the branch's installer is untested code: HOME and USERPROFILE point at the throw-away home too (--home alone left `~` and the Windows profile of the owner reachable; TK-1097 item 2)
  if ! out=$(HOME="$tmp/home" USERPROFILE="$tmp/home" "$PY" -S "$ip" --home "$tmp/home" --repo "$tmp/repo" 2>&1); then
    INSTALL_WHY="the merged tree's install.py fails ($(printf '%s\n' "$out" | tr -d '\r' | tail -1 | cut -c1-160))"; rm -rf "$tmp"; return 1
  fi
  if ! out=$(HOME="$tmp/home" USERPROFILE="$tmp/home" "$PY" -S "$ip" --check --home "$tmp/home" --repo "$tmp/repo" 2>&1); then
    INSTALL_WHY="the merged tree's install.py leaves a copy that is not in sync ($(printf '%s\n' "$out" | tr -d '\r' | head -1 | cut -c1-160))"; rm -rf "$tmp"; return 1
  fi
  rm -rf "$tmp"
  return 0
}
# land_install_after <repo root> <old trunk sha> <new trunk sha> : after the trunk moved; installs when the landed diff touches the source or .claude/{hooks,agents,bin}/, then checks the result.
# 0 = nothing to do or in sync; 1 = the install failed or is not in sync afterwards, INSTALL_WHY = ONE line (the trunk has moved: the next landing refuses until it is run by hand)
land_install_after() {
  local ip out
  ip=$(land_install_script "$1") || return 0
  git -C "$1" diff --name-only "$2" "$3" | tr -d '\r' | grep -qE "$LAND_INSTALL_TOUCH" || return 0
  echo "land.sh: the diff touches the installed workflow - running install.py (home + trunk guard)"
  if ! out=$("$PY" -S "$ip" --repo "$1" 2>&1); then
    INSTALL_WHY="install.py failed ($(printf '%s\n' "$out" | tr -d '\r' | tail -1 | cut -c1-160)) - run by hand: python tools/portable-workflow/install.py --repo ."
    return 1
  fi
  if ! out=$("$PY" -S "$ip" --check --repo "$1" 2>&1); then
    INSTALL_WHY="installed, but --check still differs ($(printf '%s\n' "$out" | tr -d '\r' | head -1 | cut -c1-160)) - run by hand: python tools/portable-workflow/install.py --repo ."
    return 1
  fi
  echo "land.sh: installed workflow in sync with the new trunk"
  return 0
}
