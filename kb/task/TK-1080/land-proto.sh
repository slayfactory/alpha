#!/bin/bash
# TK-1080 prototype of the landing tail: merge in a temporary worktree, then ONE token write, then the fast-forward of the trunk (same shape as ~/.claude/bin/land.sh).
# usage: land-proto.sh <branch>   (run in the main checkout on master)
set -u
B=$1; T=master
CD=$(git rev-parse --git-common-dir)
WT=$(mktemp -d); rmdir "$WT"
git worktree add -q --detach "$WT" "$T" || exit 1
trap 'rm -f "$CD/land-token"; git worktree remove --force "$WT" 2>/dev/null' EXIT
git -C "$WT" merge --no-ff --no-commit "$B" >/dev/null 2>&1 || { echo "conflict"; exit 1; }
git -C "$WT" commit -q -m "Merge $B: landed by land.sh" || exit 1
M=$(git -C "$WT" rev-parse HEAD); OLD=$(git rev-parse "$T")
echo "$OLD $M" > "$CD/land-token"                       # bound to exactly this transition
git merge --ff-only -q "$M" >/dev/null || { echo "land-proto: trunk update refused"; exit 1; }
echo "landed $B -> $M"
