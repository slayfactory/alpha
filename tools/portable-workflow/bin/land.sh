#!/usr/bin/env bash
# land.sh - the one way a topic branch lands on the default branch of any git repo (installed to ~/.claude/bin/land.sh; gate: ~/.claude/hooks/land_gate.py).
#   land.sh <branch>          verify the verifier's LAND for the head SHA, merge --no-ff, run the project's check, commit, tag archive/<branch>, clean worktree + branch
#   land.sh --check <branch>  only the preconditions (nothing is changed); prints the test selection
#   land.sh --full <branch>   the whole suite instead of the selected test files (combines with --check)
# TEST SELECTION (optional, TK-1078): a file `.claude/land-test-map` on the trunk (path regex => test files; format in land_select.py) makes the landing run only the test files of
# the touched modules: land_select.py reads the diff trunk...branch and the map FROM THE TRUNK, and hands the files to the check in $LAND_TESTS (empty = the check's own default, the whole
# suite: write `"$LAND_PYTHON" "$LAND_PYTEST" -q ${LAND_TESTS:-tests/}`). A code path with no row refuses; docs / kb / `-` rows only = NONE (the check is skipped, said aloud);
# a changed conftest.py / pytest config / the selector / land_pytest.py / `.claude/land-*` (not the map) / --full = the whole suite; a map edit = its added rows' tests + the map's guard tests. No map on the trunk = the check as before.
# Run from the main checkout with the default branch checked out. Default branch: $LAND_TRUNK, else origin/HEAD, else master / main.
# The project's check: a file `.claude/land-check` on the trunk with ONE command (run in the merged tree, before the commit); none = a refusal (the file may say `no check`).
# The suite: put `"$LAND_PYTHON" "$LAND_PYTEST" -q <tests dir>` in that file to run it in parallel (-n auto, serial when xdist is absent, tests marked `serial` in a second serial pass).
# LAND_PYTHON = the interpreter chosen once (the first of python python3 py that can import pytest, land_lib.sh); every command of this script and of the project check runs under it.
# The check commands come only from the trunk commit (`git show HEAD:.claude/land-check[-docs]`, HEAD = the trunk during the merge); no environment variable replaces or skips them,
# and they run in a CLEAN environment (land_lib.sh: `env -i` + a whitelist; no LAND_ / PYTEST_ / PYTHON* / GIT_ variable of the caller gets in).
# `.claude/land-check` is REQUIRED on the trunk: a repo without it is refused; a project with no check says so in that file: the single line `no check` (printed, nothing run).
# DOCS WEIGHT (land_weight.py, constants in code, no environment variable changes it: every changed path a handoff file (*handoff*.md) in docs/plan/, nothing deleted, <= 40 changed lines): no verifier record is needed,
# a record for an older head stays valid over a docs-weight tail, and `.claude/land-check-docs` (one command, optional) runs instead of the project check.
# LAND_PUSH=1 pushes the trunk and the tag to origin afterwards (default: nothing leaves the machine).
# Refuses (exit 1, one line «land.sh REFUSED: ...») on any missing precondition.
set -u
die() { echo "land.sh REFUSED: $*" >&2; exit 1; }
warn() { echo "land.sh warning: $*" >&2; }

only_check=0; FULLSUITE=0
while [ "${1:-}" = "--check" ] || [ "${1:-}" = "--full" ]; do [ "$1" = "--check" ] && only_check=1 || FULLSUITE=1; shift; done
B=${1:-}
[ -n "$B" ] || die "usage: land.sh [--check] [--full] <branch>"
git rev-parse --show-toplevel >/dev/null 2>&1 || die "not a git repository"
ROOT=$(git rev-parse --show-toplevel)
cd "$ROOT" || die "cannot enter $ROOT"

# the gate module sits next to bin/ (installed: ~/.claude/hooks, in the workflow tree: its hooks/)
HERE=$(cd "$(dirname "$0")" && pwd)
GATE="$HERE/../hooks/land_gate.py"
[ -f "$GATE" ] || die "land_gate.py not found next to $HERE (run the portable-workflow installer)"
[ -f "$HERE/land_lib.sh" ] || die "land_lib.sh not found next to land.sh (run the portable-workflow installer)"
. "$HERE/land_lib.sh"
land_pick_python   # the first of python python3 py with pytest, else one refusal naming the candidates

WEIGHT="$HERE/land_weight.py"
[ -f "$WEIGHT" ] || die "land_weight.py not found next to land.sh (run the portable-workflow installer)"
LAND_PYTEST="$HERE/land_pytest.py"
SELECT="$HERE/land_select.py"
TRUNK=$("$PY" -S "$GATE" trunk "$ROOT") || die "cannot tell the default branch (set LAND_TRUNK, or create master / main)"
[ "$(git branch --show-current)" = "$TRUNK" ] || die "run it from the main checkout on $TRUNK (now: $(git branch --show-current))"
git diff --quiet HEAD -- || die "the trunk checkout has uncommitted changes to tracked files"
[ "$B" != "$TRUNK" ] || die "the branch is the trunk"
git rev-parse -q --verify "refs/heads/$B" >/dev/null || die "no local branch $B"
AHEAD=$(git rev-list --count "$TRUNK..$B")
[ "$AHEAD" -gt 0 ] || die "$B has no commits beyond $TRUNK (nothing to land)"
SHA=$(git rev-parse "$B"); S9=${SHA:0:9}
TAG="archive/$B"
git rev-parse -q --verify "refs/tags/$TAG" >/dev/null && die "tag $TAG already exists"
land_install_check "$ROOT" "$TRUNK" "$B" || die "$INSTALL_WHY"   # TK-1091: the installed copy (~/.claude + the trunk guard) must equal the workflow tree (the repo's own, else the recorded one - land_lib.sh; a diff that touches the own tree is gated by the install probe on the merged tree instead)
trunk_cmd() { git show "$TRUNK:.claude/$1" 2>/dev/null | tr -d '\r' | grep -v '^[[:space:]]*\(#\|$\)' | head -1; }   # first non-comment line of a file committed on the trunk ('' = missing / empty)
CHECK=$(trunk_cmd land-check)
[ -n "$CHECK" ] || die "no .claude/land-check committed on $TRUNK - a repo without a check is refused; write the one check command there, or the single line «no check»"

# the verifier's LAND for exactly this head SHA: a row the verifier-stop HOOK appended to ~/.claude/land-records.jsonl (nobody's shell writes it; the
# PreToolUse gate refuses any command naming it). Fixed path, no override variable (an env-set file would be a forgery).
DOCSW=0
if WHY=$("$PY" -S "$WEIGHT" weight "$TRUNK" "$B" --merge-base); then DOCSW=1; EVID="no verifier needed: $WHY"
elif ! EVID=$("$PY" -S "$GATE" verify "$B" "$ROOT"); then   # no LAND for the head: a LAND for an ancestor with only docs weight after it still counts
  E2=$("$PY" -S "$WEIGHT" record "$B" --gate "$GATE" --root "$ROOT") && EVID=$E2 || die "$EVID"
fi
has_map() { git cat-file -e "$TRUNK:.claude/land-test-map" 2>/dev/null; }
land_selection() { local a=(); [ $FULLSUITE = 1 ] && a+=(--full); [ -n "${1:-}" ] && a+=(--exists-in "$1"); "$PY" -S "$SELECT" "$TRUNK" "$B" ${a[@]+"${a[@]}"}; }
SEL=""
if [ $DOCSW = 0 ] && { has_map || [ $FULLSUITE = 1 ]; }; then
  [ -f "$SELECT" ] || die "land_select.py not found next to land.sh (run the portable-workflow installer)"
  SEL=$(land_selection "$B") || die "test selection refused (see above)"
fi
echo "preconditions ok: $B @ $S9 ($AHEAD commits) - $EVID${SEL:+; tests: $SEL}"
[ $only_check = 0 ] || exit 0

# ---- the land ----
# The merge and the check run in a TEMPORARY worktree of the trunk (land_lib.sh): an interrupted landing leaves the trunk checkout untouched (no MERGE_HEAD, nothing staged);
# the trunk moves only with the final fast-forward to the merge commit made there.
land_wt_open "$TRUNK" "$B"
git -C "$LANDWT" merge --no-ff --no-commit "$B" >/dev/null 2>&1 || die "merge of $B into $TRUNK conflicts - merge $TRUNK into the branch first (a task for its worker)"
LAND_TESTS=""
if [ -n "$SEL" ]; then   # the selection again on the merged tree (the named files must exist there)
  SEL=$( (cd "$LANDWT" && land_selection "") ) || die "test selection refused (see above)"
  case "$SEL" in FULL|NONE) ;; *) LAND_TESTS="$SEL";; esac
fi
[ $DOCSW = 1 ] && CHECK=$(trunk_cmd land-check-docs)   # docs weight runs the docs check instead (optional: none = nothing to run, said aloud)
if [ "$SEL" = NONE ]; then echo "land.sh: no test file is touched by this diff (the map says NONE) - no check run"
elif [ -z "$CHECK" ]; then echo "land.sh: docs weight and no .claude/land-check-docs on $TRUNK - no check run"
elif [ "$CHECK" = "no check" ]; then echo "land.sh: the check file says «no check» - no check run"
else
  # a CLEAN environment: only the whitelist + these values; the ONE test entry point (land_lib.sh): TOUT, SUITE_RC, SUITE_WALL
  run_check() { land_clean_run "$1" LAND_PYTHON="$PY" LAND_PYTEST="$LAND_PYTEST" LAND_TRUNK="$TRUNK" LAND_BRANCH="$B" LAND_TESTS="$LAND_TESTS"; }
  if ! land_suite_step run_check "$CHECK"; then echo "$TOUT" | tail -5 >&2; die "the project check fails on the merged tree: $CHECK"; fi
  land_suite_report   # the count and the wall seconds into the log (TK-1091)
fi
git -C "$LANDWT" commit -q -m "Merge $B: landed by land.sh at $S9" || die "merge commit failed"
MERGE=$(git -C "$LANDWT" rev-parse HEAD)
land_install_probe "$LANDWT" "$ROOT" "$TRUNK" "$B" || die "$INSTALL_WHY - nothing moved, the trunk is where it was (TK-1091: a source the installer cannot render never lands)"
# the landing token (land_lib.sh): written just before the ONE fast-forward, bound to this old -> new pair, removed right after it and by the EXIT trap on any failure; the git
# `reference-transaction` hook of the repo (install.py --repo) refuses every other move of the trunk ref
OLDTRUNK=$(git rev-parse "refs/heads/$TRUNK")
land_arm "$OLDTRUNK" "$MERGE"
git merge --ff-only -q "$MERGE" >/dev/null 2>&1 || die "the merge commit $MERGE is ready but the trunk could not fast-forward to it (the trunk moved, an untracked file is in the way, or the trunk guard refused it): nothing changed - land again"
land_disarm
land_wt_drop
git tag "$TAG" "$SHA"
if [ -n "${LAND_PUSH:-}" ] && git remote get-url origin >/dev/null 2>&1; then
  git push -q origin "$TRUNK" || die "merged locally as $MERGE but the push of $TRUNK failed - fetch, merge, push by hand; then clean"
  git push -q origin "$TAG" || warn "tag $TAG not pushed"
fi
# worktree of the branch: removed only when clean; the branch only after that (the tag keeps the history)
WT=$(git worktree list --porcelain | awk -v b="refs/heads/$B" '/^worktree /{p=substr($0,10)} $0=="branch " b {print p}')
if [ -n "$WT" ]; then
  if [ -z "$(git -C "$WT" status --porcelain 2>/dev/null)" ]; then git worktree remove "$WT" || warn "worktree $WT not removed"
  else warn "worktree $WT is not clean - kept, and branch $B kept with it"; fi
fi
git branch -d "$B" >/dev/null 2>&1 && echo "branch $B deleted (tag $TAG keeps it)" || warn "branch $B kept"
echo "landed $B @ $S9 -> $MERGE"
# TK-1091: the LAST step. A diff that touches the hooks / bin / agents is installed (home + trunk guard) and checked; a failure is loud and non-zero (the trunk has moved: do not land again, run the install)
land_install_after "$ROOT" "$OLDTRUNK" "$MERGE" || { echo "land.sh INSTALL FAILED after landing (the trunk moved, nothing to undo): $INSTALL_WHY" >&2; exit 1; }
