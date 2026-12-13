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
# no environment marker: land.sh's git calls are not tool calls, land_gate.py never sees them (a marker would only be a bypass)

die() { echo "land.sh REFUSED: $*" >&2; exit 1; }
warn() { echo "land.sh warning: $*" >&2; }
has_remote() { [ -z "${LAND_NO_PUSH:-}" ] && git remote get-url "$REMOTE" >/dev/null 2>&1; }

# ---- the cleanup of branches already merged (row #7: 84 merged, undeleted) ----
# Deletable = fully merged into the trunk (its commits stay in the trunk) AND tagged archive/<name>; --tag also tags the untagged merged ones first.
# Never touched: a branch checked out in ANY worktree (local or its origin twin: a live task branch), a branch whose tip or reflog is newer than
# LAND_LIVE_DAYS (7), a branch with a commit not in the trunk. --apply runs `git fetch --prune` first so the lists are current.
if [ "${1:-}" = "--cleanup" ]; then
  shift; apply=0; tagmissing=0
  for f in "$@"; do case "$f" in --apply) apply=1;; --tag) tagmissing=1;; *) die "--cleanup takes --apply and --tag, got «$f»";; esac; done
  [ $apply = 1 ] && has_remote && { git fetch -q --prune "$REMOTE" || die "git fetch --prune $REMOTE failed — no cleanup on stale refs"; }
  held=$(git worktree list --porcelain | sed -n 's|^branch refs/heads/||p')
  cutoff=$(( $(date +%s) - ${LAND_LIVE_DAYS:-7} * 86400 ))
  n_local=0; n_remote=0; n_held=0; n_untagged=0; n_live=0
  # live = the tip commit (one table for all refs) or, for a local branch, its own reflog moved within LAND_LIVE_DAYS
  dates=$(git for-each-ref --format='%(refname:short) %(committerdate:unix)' refs/heads "refs/remotes/$REMOTE")
  is_live() { local t r; t=$(echo "$dates" | awk -v n="$1" '$1==n{print $2; exit}'); [ "${t:-0}" -ge "$cutoff" ] && return 0
              r=$(git reflog show --format=%ct "$1" 2>/dev/null | head -1); [ "${r:-0}" -ge "$cutoff" ]; }
  tags=$(git tag -l 'archive/*')
  for b in $(git branch --merged "$TRUNK" --format='%(refname:short)' | grep -vx "$TRUNK"); do
    if echo "$held" | grep -qxF "$b"; then n_held=$((n_held+1)); continue; fi
    if is_live "$b"; then n_live=$((n_live+1)); continue; fi
    if ! echo "$tags" | grep -qxF "archive/$b"; then
      [ $tagmissing = 1 ] || { n_untagged=$((n_untagged+1)); continue; }
      [ $apply = 1 ] && git tag "archive/$b" "$b"
    fi
    n_local=$((n_local+1))
    if [ $apply = 1 ]; then git branch -d "$b" >/dev/null && echo "deleted local $b"; else echo "would delete local $b"; fi
  done
  if has_remote; then
    for r in $(git branch -r --merged "$TRUNK" --format='%(refname:short)' | sed "s|^$REMOTE/||" | grep -vxE "$TRUNK|HEAD|$REMOTE|origin/HEAD.*"); do
      if echo "$held" | grep -qxF "$r"; then n_held=$((n_held+1)); continue; fi
      if is_live "$REMOTE/$r"; then n_live=$((n_live+1)); continue; fi
      if ! echo "$tags" | grep -qxF "archive/$r"; then
        [ $tagmissing = 1 ] || { n_untagged=$((n_untagged+1)); continue; }
        [ $apply = 1 ] && git tag "archive/$r" "$REMOTE/$r"
      fi
      n_remote=$((n_remote+1))
      if [ $apply = 1 ]; then git push "$REMOTE" --delete "$r" >/dev/null 2>&1 && echo "deleted $REMOTE/$r"; else echo "would delete $REMOTE/$r"; fi
    done
  fi
  mode=dry-run; [ $apply = 1 ] && mode=APPLIED
  echo "cleanup ($mode): local $n_local, $REMOTE $n_remote; held by a worktree (skipped) $n_held; live < ${LAND_LIVE_DAYS:-7} d (skipped) $n_live; merged but untagged (kept, use --tag) $n_untagged"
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
CARD=""; CARDTXT=""
if [ -n "$TK" ]; then   # the card as committed on the branch (it is written there), else on the trunk
  CARD="kb/task/$TK.md"
  CARDTXT=$(git show "$B:$CARD" 2>/dev/null || git show "$TRUNK:$CARD" 2>/dev/null) || die "no card $CARD on $B or $TRUNK"
fi

# 1. the verifier's LAND for exactly this head SHA (landing.md 4-5): a line «LAND <branch> <sha>» COMMITTED in docs/research/reviews/ on the branch or the
#    trunk (git grep at the ref, never the working tree — an untracked echo is not a record). The SHA is the head, or an ancestor of it when only
#    review records came after it (the record commit itself).
REV=docs/research/reviews
rec_lines() { { git grep -hE "$1" "$B" -- "$REV" 2>/dev/null; git grep -hE "$1" "$TRUNK" -- "$REV" 2>/dev/null; }; }
LAND_LINES=""
while IFS= read -r line; do
  echo "$line" | grep -qE '(^|[^A-Za-z])LAND([^A-Za-z]|$)' || continue
  echo "$line" | grep -qE 'RETURN|FAIL|BLOCKED' && continue
  echo "$line" | grep -qF "$B" || continue
  for tok in $(echo "$line" | grep -oE '[0-9a-f]{9,40}'); do
    V=$(git rev-parse -q --verify "$tok^{commit}" 2>/dev/null) || continue
    if [ "$V" = "$SHA" ] || { git merge-base --is-ancestor "$V" "$SHA" && ! git diff --name-only "$V" "$SHA" | grep -qv "^$REV/"; }; then LAND_LINES="$line"; VER="$V"; break 2; fi
  done
done <<EOT
$(rec_lines '(^|[^A-Za-z])LAND([^A-Za-z]|$)')
EOT
[ -n "$LAND_LINES" ] || die "no committed verifier LAND for $B @ $S9 — a line «LAND $B <head sha>» committed in $REV/ (on the branch: only record files after that sha; a new code commit voids it)"

# 2. master CI (row #5): a red trunk run means a fix first
CI=$("$GH" run list --branch "$TRUNK" --limit 1 --json conclusion -q '.[0].conclusion' 2>/dev/null || echo "?")
case "$CI" in
  failure) die "$TRUNK CI is red — a fix first (landing.md 5)";;
  "?"|"") warn "$TRUNK CI state unknown (gh unavailable) — check it by hand";;
esac

SUBJ=$(git log --format=%s "$TRUNK..$B")
card_has() { [ -n "$CARDTXT" ] && echo "$CARDTXT" | grep -qE "$1"; }
# 3. a speedup needs the byte-for-byte record for this SHA (row #58)
if echo "$B
$SUBJ" | grep -qiE 'perf|speed|быстр|pgo'; then
  { rec_lines "Equiv:.*${VER:0:9}"; echo "$CARDTXT" | grep -E "Equiv:.*${VER:0:9}"; } | grep -q . \
    || die "a speedup (perf/speed/быстр/pgo) needs a line «Equiv: ${VER:0:9} <guard.py equiv digest>» in $REV/ or the card"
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
  LN=$(echo "$CARDTXT" | grep -E '^Lines:' | head -1 | grep -oE '[0-9]+' | head -2 | tr '\n' ' ')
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
