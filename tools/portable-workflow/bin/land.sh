#!/usr/bin/env bash
# land.sh - the one way a topic branch lands on the default branch of any git repo (installed to ~/.claude/bin/land.sh; gate: ~/.claude/hooks/land_gate.py).
#   land.sh <branch>          verify the verifier's LAND for the head SHA, merge --no-ff, run the project's check, commit, tag archive/<branch>, clean worktree + branch
#   land.sh --check <branch>  only the preconditions (nothing is changed)
# Run from the main checkout with the default branch checked out. Default branch: $LAND_TRUNK, else origin/HEAD, else master / main.
# The project's check: a file `.claude/land-check` on the trunk with ONE command (run in the merged tree, before the commit); none = skipped.
# LAND_PUSH=1 pushes the trunk and the tag to origin afterwards (default: nothing leaves the machine).
# Refuses (exit 1, one line «land.sh REFUSED: ...») on any missing precondition.
set -u
die() { echo "land.sh REFUSED: $*" >&2; exit 1; }
warn() { echo "land.sh warning: $*" >&2; }

only_check=0
if [ "${1:-}" = "--check" ]; then only_check=1; shift; fi
B=${1:-}
[ -n "$B" ] || die "usage: land.sh [--check] <branch>"
git rev-parse --show-toplevel >/dev/null 2>&1 || die "not a git repository"
ROOT=$(git rev-parse --show-toplevel)
cd "$ROOT" || die "cannot enter $ROOT"

# the gate module sits next to bin/ (installed: ~/.claude/hooks, source: tools/portable-workflow/hooks)
HERE=$(cd "$(dirname "$0")" && pwd)
GATE="$HERE/../hooks/land_gate.py"
[ -f "$GATE" ] || die "land_gate.py not found next to $HERE (run the portable-workflow installer)"
PY=""
for c in python3 python py; do
  if command -v "$c" >/dev/null 2>&1 && "$c" -c "import sys" >/dev/null 2>&1; then PY=$c; break; fi
done
[ -n "$PY" ] || die "no working python on PATH"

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

# the verifier's LAND for exactly this head SHA: a row the verifier-stop HOOK appended to ~/.claude/land-records.jsonl (nobody's shell writes it; the
# PreToolUse gate refuses any command naming it). Fixed path, no override variable (an env-set file would be a forgery).
EVID=$("$PY" -S "$GATE" verify "$B" "$ROOT") || die "$EVID"
echo "preconditions ok: $B @ $S9 ($AHEAD commits) - $EVID"
[ $only_check = 0 ] || exit 0

# ---- the land ----
git merge --no-ff --no-commit "$B" >/dev/null 2>&1 || { git merge --abort 2>/dev/null; die "merge of $B into $TRUNK conflicts - merge $TRUNK into the branch first (a task for its worker)"; }
CHECK=$(git show "HEAD:.claude/land-check" 2>/dev/null | grep -v '^[[:space:]]*\(#\|$\)' | head -1)
if [ -n "$CHECK" ]; then
  if ! OUT=$(bash -c "$CHECK" 2>&1); then git merge --abort; echo "$OUT" | tail -5 >&2; die "the project check fails on the merged tree: $CHECK"; fi
fi
git commit -q -m "Merge $B: landed by land.sh at $S9" || { git merge --abort 2>/dev/null; die "merge commit failed"; }
MERGE=$(git rev-parse HEAD)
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
