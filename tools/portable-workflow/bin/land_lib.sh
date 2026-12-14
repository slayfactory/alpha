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
# land_wt_open <trunk> : makes a detached worktree of the trunk under $TMPDIR (sets LANDWT), drops stale ones of an earlier killed landing (> 6 h old), and arranges the
# removal on every exit (a hard kill cannot run it: the leftover directory is harmless to the trunk and is swept by a later landing). The caller merges, checks and commits IN $LANDWT
# (`git -C "$LANDWT" ...`), and touches the trunk only with the final `git merge --ff-only <merge commit>` (it fails, changing nothing, when the trunk moved meanwhile).
land_wt_drop() {
  [ -n "${LANDWT:-}" ] || return 0
  git -C "${ROOT:-.}" worktree remove --force "$LANDWT" >/dev/null 2>&1
  case "$LANDWT" in */land-??????) rm -rf "$LANDWT" 2>/dev/null;; esac
  LANDWT=""
}
land_wt_open() {
  local p
  git worktree prune
  for p in $(git worktree list --porcelain | sed -n 's|^worktree ||p' | grep '/land-[A-Za-z0-9]\{6\}$'); do
    [ -n "$(find "$p" -maxdepth 0 -mmin +360 2>/dev/null)" ] && { git worktree remove --force "$p" >/dev/null 2>&1; rm -rf "$p" 2>/dev/null; }
  done
  LANDWT=$(mktemp -d "${TMPDIR:-/tmp}/land-XXXXXX") || { echo "land.sh REFUSED: cannot make a temporary directory for the merge" >&2; exit 1; }
  trap land_wt_drop EXIT
  trap 'exit 130' INT TERM HUP
  git worktree add -q --detach "$LANDWT" "$1" >/dev/null 2>&1 || { echo "land.sh REFUSED: cannot make the temporary worktree of $1 for the merge" >&2; exit 1; }
}
