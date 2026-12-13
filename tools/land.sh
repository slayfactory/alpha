#!/usr/bin/env bash
# tools/land.sh — the one way a topic branch lands on the trunk (playbooks/landing.md; the gate on a raw `git merge` is .claude/hooks/land_gate.py).
#   tools/land.sh <branch> [TK-NNNN]      checks, merge --no-ff, kb check, commit, push, tag archive/<branch>, clean worktree + branches
#   tools/land.sh --check <branch> [TK-NNNN]   only the preconditions (nothing is changed)
#   tools/land.sh --cleanup [--apply] [--tag]   branches already merged into the trunk that carry an archive/<name> tag; --tag tags the
#                                         untagged merged ones first (dry-run unless --apply)
# Refuses (exit 1, one line «land.sh REFUSED: …») on any missing precondition. Env: LAND_TRUNK (master), LAND_REMOTE (origin), LAND_GH (gh),
# LAND_KB_CMD (python tools/kb.py check), LAND_NO_PUSH=1 (no remote steps).
set -u
TRUNK=${LAND_TRUNK:-master}
REMOTE=${LAND_REMOTE:-origin}
GH=${LAND_GH:-gh}
export ALPHA_LAND=1   # marker: the merge below is the sanctioned one (land_gate.py)

die() { echo "land.sh REFUSED: $*" >&2; exit 1; }
warn() { echo "land.sh warning: $*" >&2; }
has_remote() { [ -z "${LAND_NO_PUSH:-}" ] && git remote get-url "$REMOTE" >/dev/null 2>&1; }

# ---- the cleanup of branches already merged (row #7: 84 merged, undeleted) ----
# Deletable = fully merged into the trunk (its commits stay in the trunk) AND tagged archive/<name>; --tag also tags the untagged merged ones first.
if [ "${1:-}" = "--cleanup" ]; then
  shift; apply=0; tagmissing=0
  for f in "$@"; do case "$f" in --apply) apply=1;; --tag) tagmissing=1;; *) die "--cleanup takes --apply and --tag, got «$f»";; esac; done
  held=$(git worktree list --porcelain | sed -n 's|^branch refs/heads/||p')
  n_local=0; n_remote=0; n_held=0; n_untagged=0
  tags=$(git tag -l 'archive/*')
  for b in $(git branch --merged "$TRUNK" --format='%(refname:short)' | grep -vx "$TRUNK"); do
    if echo "$held" | grep -qx "$b"; then n_held=$((n_held+1)); continue; fi
    if ! echo "$tags" | grep -qxF "archive/$b"; then
      [ $tagmissing = 1 ] || { n_untagged=$((n_untagged+1)); continue; }
      [ $apply = 1 ] && git tag "archive/$b" "$b"
    fi
    n_local=$((n_local+1))
    if [ $apply = 1 ]; then git branch -d "$b" >/dev/null && echo "deleted local $b"; else echo "would delete local $b"; fi
  done
  if has_remote; then
    for r in $(git branch -r --merged "$TRUNK" --format='%(refname:short)' | sed "s|^$REMOTE/||" | grep -vxE "$TRUNK|HEAD|$REMOTE|origin/HEAD.*"); do
      if ! echo "$tags" | grep -qxF "archive/$r"; then
        [ $tagmissing = 1 ] || { n_untagged=$((n_untagged+1)); continue; }
        [ $apply = 1 ] && git tag "archive/$r" "$REMOTE/$r"
      fi
      n_remote=$((n_remote+1))
      if [ $apply = 1 ]; then git push "$REMOTE" --delete "$r" >/dev/null 2>&1 && echo "deleted $REMOTE/$r"; else echo "would delete $REMOTE/$r"; fi
    done
  fi
  mode=dry-run; [ $apply = 1 ] && mode=APPLIED
  echo "cleanup ($mode): local $n_local, $REMOTE $n_remote; held by a worktree (skipped) $n_held; merged but untagged (kept, use --tag) $n_untagged"
  exit 0
fi

only_check=0
if [ "${1:-}" = "--check" ]; then only_check=1; shift; fi
B=${1:-}; TK=${2:-}
[ -n "$B" ] || die "usage: tools/land.sh [--check] <branch> [TK-NNNN] | --cleanup [--apply]"
[ -z "$TK" ] || echo "$TK" | grep -qE '^TK-[0-9]+$' || die "second argument is a card id TK-NNNN, got «$TK»"

# ---- preconditions ----
git rev-parse --show-toplevel >/dev/null 2>&1 || die "not a git repository"
ROOT=$(git rev-parse --show-toplevel)
cd "$ROOT" || die "cannot enter $ROOT"
[ "$(git branch --show-current)" = "$TRUNK" ] || die "run it from the main checkout on $TRUNK (now: $(git branch --show-current))"
git diff --quiet HEAD -- || die "the trunk checkout has uncommitted changes to tracked files"
[ "$B" != "$TRUNK" ] || die "the branch is the trunk"
git rev-parse -q --verify "refs/heads/$B" >/dev/null || die "no local branch «$B»"
AHEAD=$(git rev-list --count "$TRUNK..$B")
[ "$AHEAD" -gt 0 ] || die "$B has no commits beyond $TRUNK (nothing to land)"
SHA=$(git rev-parse "$B"); S9=${SHA:0:9}
TAG="archive/$B"
git rev-parse -q --verify "refs/tags/$TAG" >/dev/null && die "tag $TAG already exists"
CARD=""; [ -z "$TK" ] || CARD="kb/task/$TK.md"
[ -z "$CARD" ] || [ -f "$CARD" ] || die "no card $CARD"

# 1. the verifier's LAND for exactly this head SHA (landing.md 4-5): a line with LAND and the SHA in docs/research/reviews/
REV=docs/research/reviews
LAND_LINES=""
[ -d "$REV" ] && LAND_LINES=$(grep -rhE "$S9" "$REV" 2>/dev/null | grep -E '(^|[^A-Za-z])LAND([^A-Za-z]|$)' | grep -vE 'RETURN|FAIL|BLOCKED' | head -1)
[ -n "$LAND_LINES" ] || die "no verifier LAND for $B @ $S9 — a record in $REV/ with a line «LAND $B $S9» (a new commit voids the verdict)"

# 2. master CI (row #5): a red trunk run means a fix first
CI=$("$GH" run list --branch "$TRUNK" --limit 1 --json conclusion -q '.[0].conclusion' 2>/dev/null || echo "?")
case "$CI" in
  failure) die "$TRUNK CI is red — a fix first (landing.md 5)";;
  "?"|"") warn "$TRUNK CI state unknown (gh unavailable) — check it by hand";;
esac

SUBJ=$(git log --format=%s "$TRUNK..$B")
card_has() { [ -n "$CARD" ] && grep -qE "$1" "$CARD"; }
# 3. a speedup needs the byte-for-byte record for this SHA (row #58)
if echo "$B
$SUBJ" | grep -qiE 'perf|speed|быстр|pgo'; then
  { grep -rhE "Equiv:.*$S9" "$REV" 2>/dev/null; [ -z "$CARD" ] || grep -hE "Equiv:.*$S9" "$CARD" 2>/dev/null; } | grep -q . \
    || die "a speedup (perf/speed/быстр/pgo) needs a line «Equiv: $S9 <guard.py equiv digest>» in $REV/ or the card"
fi
# 4. a fix has a failing test in the diff or a «Repro:» in the card (row #97)
if echo "$SUBJ" | grep -qiE '(^|[^a-z])fix'; then
  if ! git diff --name-only "$TRUNK...$B" | grep -qiE '(^|/)tests?/|(^|/)test_|_test\.|\.test\.|/tests?[_-]'; then
    card_has '^Repro:' || die "a fix with no test file in the diff needs a «Repro:» line in the card (pass TK-NNNN)"
  fi
fi
# 5. a refactor cuts code: «Lines: A → B», B < A, and the diff deletes more than it adds (row #109)
if echo "$B" | grep -qE '(^|/)refactor'; then
  [ -n "$CARD" ] || die "a refactor-* branch needs the card (pass TK-NNNN) with «Lines: A → B»"
  LN=$(grep -E '^Lines:' "$CARD" | head -1 | grep -oE '[0-9]+' | head -2 | tr '\n' ' ')
  A=${LN%% *}; Bn=$(echo "$LN" | awk '{print $2}')
  [ -n "$A" ] && [ -n "$Bn" ] || die "the card $CARD has no «Lines: A → B» line"
  [ "$Bn" -lt "$A" ] || die "refactor must cut code: Lines: $A → $Bn is not smaller"
  ST=$(git diff --shortstat "$TRUNK...$B")
  INS=$(echo "$ST" | grep -oE '[0-9]+ insertion' | grep -oE '[0-9]+'); DEL=$(echo "$ST" | grep -oE '[0-9]+ deletion' | grep -oE '[0-9]+')
  [ "${DEL:-0}" -gt "${INS:-0}" ] || die "refactor diff adds ${INS:-0} and deletes ${DEL:-0} lines: not a cut"
fi

echo "preconditions ok: $B @ $S9 ($AHEAD commits) — $LAND_LINES"
[ $only_check = 0 ] || exit 0

# ---- the land ----
git merge --no-ff --no-commit "$B" >/dev/null 2>&1 || { git merge --abort 2>/dev/null; die "merge of $B into $TRUNK conflicts — merge $TRUNK into the branch first (a task for its worker)"; }
KB=${LAND_KB_CMD:-}
if [ -z "$KB" ]; then [ -f tools/kb.py ] || { git merge --abort; die "tools/kb.py missing (set LAND_KB_CMD)"; }; KB="python tools/kb.py check"; fi
if ! KBOUT=$($KB 2>&1); then git merge --abort; echo "$KBOUT" | tail -5 >&2; die "kb check fails on the merged tree"; fi
git commit -q -m "Merge $B${TK:+ ($TK)}: landed by tools/land.sh at $S9" || { git merge --abort 2>/dev/null; die "merge commit failed"; }
MERGE=$(git rev-parse HEAD)
git tag "$TAG" "$SHA"
if has_remote; then
  git push -q "$REMOTE" "$TRUNK" || die "merged locally as $MERGE but the push of $TRUNK failed — fetch, merge, push by hand; then tag and clean"
  git push -q "$REMOTE" "$TAG" || warn "tag $TAG not pushed"
  git ls-remote --exit-code --heads "$REMOTE" "$B" >/dev/null 2>&1 && { git push -q "$REMOTE" --delete "$B" || warn "remote branch $B not deleted"; }
fi
# worktree of the branch: removed only when clean; the branch only after that (the tag keeps the history)
WT=$(git worktree list --porcelain | awk -v b="refs/heads/$B" '/^worktree /{p=substr($0,10)} $0=="branch " b {print p}')
if [ -n "$WT" ]; then
  if [ -z "$(git -C "$WT" status --porcelain 2>/dev/null)" ]; then git worktree remove "$WT" || warn "worktree $WT not removed"
  else warn "worktree $WT is not clean — kept, and branch $B kept with it"; fi
fi
git branch -d "$B" >/dev/null 2>&1 && echo "branch $B deleted (tag $TAG keeps it)" || warn "branch $B kept"
echo "landed $B @ $S9 -> $MERGE; next: gh run list --branch $TRUNK --limit 2 (red = a fix task before more merges)"
