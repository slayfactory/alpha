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
  local cmd=$1 i k
  shift
  local keep=()
  local names=($(compgen -e))
  local ups=($(printf '%s\n' "${names[@]}" | tr 'a-z' 'A-Z'))   # one `tr` for all the names: two processes per name made one call 47 s on a busy PC (no upper-case expansion: bash 3.2 of a Mac)
  for i in "${!names[@]}"; do
    k=${names[$i]}
    case "$LAND_ENV_WHITELIST" in *" ${ups[$i]} "*) keep+=("$k=${!k}");; esac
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

# ---- retiring the worktree of a merged + tagged branch (owner: «После вливания надо удалять нахуя склад то этот»: 112 worktrees x 0.43 GB filled disk C) ----
# The rule: a worktree with NO tracked modification goes, however many untracked / ignored files (logs, results, data copies) it holds; the tag archive/<branch> + the merge keep every tracked state.
# land_live_ids : the ids of the live children (`agent` / `aname` of ~/.claude/children-*.json), one per line; `*` when a state file is unreadable (protects every worktree). Needs PY.
land_live_ids() {
  "$PY" -S -c 'import glob,json,os
for f in glob.glob(os.path.join(os.path.expanduser("~"),".claude","children-*.json")):
    try:
        for e in json.load(open(f,encoding="utf-8")).get("live",[]):
            for k in ("agent","aname"):
                if e.get(k): print(e[k])
    except Exception:
        print("*")' 2>/dev/null
}
# land_is_live <ids> <string> : 0 when an id of the list is inside the string (a worktree path + branch) or the list holds `*`.
land_is_live() {
  local id
  while IFS= read -r id; do [ -n "$id" ] || continue; [ "$id" = "*" ] && return 0; case "$2" in *"$id"*) return 0;; esac; done <<<"$1"
  return 1
}
# land_wt_untracked <worktree> : the number of untracked + ignored files in it (sets nothing, prints the number).
land_wt_untracked() { echo $(( $(git -C "$1" ls-files --others 2>/dev/null | wc -l) )); }
# land_wt_force_remove <worktree> : `git worktree remove --force` (drops the untracked / ignored files) and one line with the count dropped; 1 when git refuses. The caller has done the guards.
land_wt_force_remove() {
  local n; n=$(land_wt_untracked "$1")
  git worktree remove --force "$1" >/dev/null 2>&1 || return 1
  echo "removed worktree $1 ($n untracked files dropped)"
}
# land_wt_retire <worktree> <branch> : the landing's cleanup. Removes the worktree unless it is the main / this script's own / a locked / a live child's worktree or holds a TRACKED modification;
# 0 = removed (one line printed), 1 = kept, LAND_WT_WHY says why. Needs PY and ROOT (the worktree land.sh runs from).
land_wt_retire() {
  local wt=$1 b=$2 porc main_wt st
  LAND_WT_WHY=""
  porc=$(git worktree list --porcelain); main_wt=$(echo "$porc" | sed -n '1s|^worktree ||p')
  if [ "$wt" = "$main_wt" ]; then LAND_WT_WHY="main worktree"; return 1; fi
  if [ "$wt" = "${ROOT:-}" ]; then LAND_WT_WHY="the worktree land.sh runs from"; return 1; fi
  if echo "$porc" | awk -v p="$wt" '/^worktree /{c=(substr($0,10)==p)} c&&/^locked/{f=1} END{exit !f}'; then LAND_WT_WHY="locked"; return 1; fi
  if land_is_live "$(land_live_ids)" "$wt/$b"; then LAND_WT_WHY="a live child works in it"; return 1; fi
  st=$(git -C "$wt" status --porcelain --untracked-files=no 2>/dev/null) || { LAND_WT_WHY="git status failed"; return 1; }   # a failed status (broken .git link, dubious ownership) is NOT a clean tree
  if [ -n "$st" ]; then LAND_WT_WHY="it has tracked changes"; return 1; fi
  land_wt_force_remove "$wt" || { LAND_WT_WHY="git refused to remove it"; return 1; }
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

# ---- the installed workflow (TK-1091, turbo-critic v2 item 3; TK-1102: no fixed path, no project name) ----
# Every mechanism of the workflow (hooks, agents, the trunk guard, these scripts) acts only as an INSTALLED copy: ~/.claude + the git `reference-transaction` hook of the repo. The source of that copy is
# a workflow TREE: a folder that holds install.py with bin/land_lib.sh next to it (the marker of the tree; no fixed path). Which tree a landing asks, in this order:
#   own      - the tree the repo itself carries (found by the marker among the tracked files): the repo is landed only while the installed copy equals it (install.py --check --repo <root>);
#              a landing whose diff touches the tree (or .claude/{hooks,agents,bin}/) runs the install as its LAST step and proves it with the same check;
#   recorded - the tree named by ~/.claude/workflow-source (one line, written by every install.py run: the folder it was installed from), when it still holds the marker: the same check, of a
#              repo that carries no tree (the diff of such a repo cannot change the tree, so neither the probe nor the install after the landing apply);
#   none     - neither: ONE loud line, the install step is skipped (the landing itself goes on).
# No environment variable switches either off. The installer is called without --home: it takes the same home (~) a hand-run install used.
# land_tree_dir <root> : prints the repo-relative folder of the workflow tree <root> carries ("." = the root itself); 1 = none
land_tree_dir() {
  local f t
  while IFS= read -r f; do
    f=${f%$'\r'}
    case "$f" in bin/land_lib.sh) t=.;; *) t=${f%/bin/land_lib.sh};; esac
    if [ -f "$1/$t/install.py" ]; then echo "$t"; return 0; fi
  done < <(git -c core.quotepath=off -C "$1" ls-files -- 'bin/land_lib.sh' '*/bin/land_lib.sh' 2>/dev/null)
  return 1
}
# land_install_recorded : prints the folder ~/.claude/workflow-source names when it still holds the marker of a tree; 1 = no record, or a stale one
land_install_recorded() {
  local f line=""
  f="${HOME:-${USERPROFILE:-}}/.claude/workflow-source"
  [ -f "$f" ] || return 1
  IFS= read -r line < "$f" || [ -n "$line" ] || return 1
  line=${line%$'\r'}
  [ -n "$line" ] && [ -f "$line/install.py" ] && [ -f "$line/bin/land_lib.sh" ] || return 1
  echo "$line"
}
# land_install_pick <root> : sets INSTALL_FROM (own | recorded | none), INSTALL_SCRIPT, INSTALL_TREE (own: the repo-relative folder) and INSTALL_CURE (the command that cures a difference). Not in a subshell: it sets variables.
land_install_pick() {
  local t r
  INSTALL_FROM=none; INSTALL_SCRIPT=""; INSTALL_TREE=""; INSTALL_CURE=""
  if t=$(land_tree_dir "$1"); then
    INSTALL_FROM=own; INSTALL_TREE=$t; INSTALL_SCRIPT="$1/$t/install.py"; INSTALL_CURE="python $t/install.py --repo . (python3 where python is missing, as on a Mac)"
  elif r=$(land_install_recorded); then
    INSTALL_FROM=recorded; INSTALL_SCRIPT="$r/install.py"; INSTALL_CURE="python \"$r/install.py\" --repo . (python3 where python is missing, as on a Mac)"
  fi
}
# land_touch_re <tree folder> : the regex (ERE) of the paths whose change the installer must see: the tree and .claude/{hooks,agents,bin}/
land_touch_re() {
  local t
  if [ "$1" = . ]; then echo '^'; return; fi
  t=$(printf '%s' "$1" | sed 's/[][\.*^$(){}?+|]/\\&/g')
  echo "^(${t}/|\\.claude/(hooks|agents|bin)/)"
}
# land_install_touched <trunk> <branch> <tree folder> : 0 when the diff trunk...branch touches what the installer copies
land_install_touched() { git diff --name-only "$1...$2" | tr -d '\r' | grep -qE "$(land_touch_re "$3")"; }
# land_install_check <repo root> [<trunk> <branch>] : 0 = in sync (or no source); 1 = differs, INSTALL_WHY = ONE line.
# A landing whose diff touches the own tree installs the WHOLE merged tree itself as its last step, so the trunk's installer is not asked first (a trunk whose own installer is broken could
# otherwise never be repaired by a landing): that diff is gated by land_install_probe on the merged tree instead.
land_install_check() {
  local out
  land_install_pick "$1"
  if [ "$INSTALL_FROM" = none ]; then
    echo "land.sh: no workflow tree to compare the installed copy with (this repo carries none, and ${HOME:-~}/.claude/workflow-source names none that exists) - the install step is skipped; run once, from the workflow tree: python3 install.py --repo <this repo> (python on Windows) - that records the tree and installs the trunk guard"
    return 0
  fi
  if [ "$INSTALL_FROM" = own ] && [ -n "${3:-}" ] && land_install_touched "$2" "$3" "$INSTALL_TREE"; then return 0; fi
  if out=$("$PY" -S "$INSTALL_SCRIPT" --check --repo "$1" 2>&1); then return 0; fi
  INSTALL_WHY="the installed workflow differs from the source ($(printf '%s\n' "$out" | tr -d '\r' | head -1 | cut -c1-160)) - run: $INSTALL_CURE   (then land again)"
  return 1
}
# land_install_probe <merged tree> <repo root> <trunk> <branch> : BEFORE the trunk moves, when the diff touches the tree the merged tree carries: the MERGED tree's installer runs into a throw-away home and a
# throw-away clone of the repo (the trunk guard of the clone), then checks itself in sync. 1 = it fails (INSTALL_WHY = ONE line): the landing is refused with the trunk where it was, so a source the installer cannot render never lands.
land_install_probe() {
  local tmp out
  land_install_pick "$1"
  [ "$INSTALL_FROM" = own ] || return 0
  land_install_touched "$3" "$4" "$INSTALL_TREE" || return 0
  tmp=$(mktemp -d 2>/dev/null) || { INSTALL_WHY="cannot make a temporary directory for the install probe"; return 1; }
  if ! git clone -q --no-checkout "$2" "$tmp/repo" >/dev/null 2>&1; then rm -rf "$tmp"; INSTALL_WHY="cannot clone $2 for the install probe"; return 1; fi
  # the branch's installer is untested code: HOME and USERPROFILE point at the throw-away home too (--home alone left `~` and the Windows profile of the owner reachable; TK-1097 item 2)
  if ! out=$(HOME="$tmp/home" USERPROFILE="$tmp/home" "$PY" -S "$INSTALL_SCRIPT" --home "$tmp/home" --repo "$tmp/repo" 2>&1); then
    INSTALL_WHY="the merged tree's install.py fails ($(printf '%s\n' "$out" | tr -d '\r' | tail -1 | cut -c1-160))"; rm -rf "$tmp"; return 1
  fi
  if ! out=$(HOME="$tmp/home" USERPROFILE="$tmp/home" "$PY" -S "$INSTALL_SCRIPT" --check --home "$tmp/home" --repo "$tmp/repo" 2>&1); then
    INSTALL_WHY="the merged tree's install.py leaves a copy that is not in sync ($(printf '%s\n' "$out" | tr -d '\r' | head -1 | cut -c1-160))"; rm -rf "$tmp"; return 1
  fi
  rm -rf "$tmp"
  return 0
}
# land_install_after <repo root> <old trunk sha> <new trunk sha> : after the trunk moved; installs when the landed diff touches the own tree or .claude/{hooks,agents,bin}/, then checks the result.
# 0 = nothing to do or in sync; 1 = the install failed or is not in sync afterwards, INSTALL_WHY = ONE line (the trunk has moved: the next landing refuses until it is run by hand)
land_install_after() {
  local out
  land_install_pick "$1"
  [ "$INSTALL_FROM" = own ] || return 0
  git -C "$1" diff --name-only "$2" "$3" | tr -d '\r' | grep -qE "$(land_touch_re "$INSTALL_TREE")" || return 0
  echo "land.sh: the diff touches the installed workflow - running install.py (home + trunk guard)"
  if ! out=$("$PY" -S "$INSTALL_SCRIPT" --repo "$1" 2>&1); then
    INSTALL_WHY="install.py failed ($(printf '%s\n' "$out" | tr -d '\r' | tail -1 | cut -c1-160)) - run by hand: $INSTALL_CURE"
    return 1
  fi
  if ! out=$("$PY" -S "$INSTALL_SCRIPT" --check --repo "$1" 2>&1); then
    INSTALL_WHY="installed, but --check still differs ($(printf '%s\n' "$out" | tr -d '\r' | head -1 | cut -c1-160)) - run by hand: $INSTALL_CURE"
    return 1
  fi
  echo "land.sh: installed workflow in sync with the new trunk"
  return 0
}
