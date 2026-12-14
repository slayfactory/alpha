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
