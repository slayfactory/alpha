#!/bin/sh
# trunk-guard: managed by tools/portable-workflow/install.py --repo (TK-1085; prototype and measurements: kb/task/TK-1080). Do not edit the installed copy: the installer overwrites it, `install.py --check --repo` compares it.
# git's reference-transaction hook: git hands over every ref update as `<old> <new> <ref>` on stdin, so the check sees what actually changes, never how a command was spelled.
# State `prepared` only: the refs are locked on disk and a non-zero exit aborts the transaction (`--no-verify` does not apply to this hook).
# A trunk ref moves only with the landing token. land.sh writes `<old> <new>` into <git-common-dir>/land-token right before its ONE fast-forward and removes it on every exit; the hook
# accepts exactly that pair, once (it deletes the token), and only when <new> is a two-parent merge commit whose first parent is <old>. Refused: any other update of a trunk ref, deleting it,
# creating it or updating it with no expected old value. A move that leaves the ref at the commit it has passes: a no-op update (old = new, as `git stash` does), and `pack-refs` / `gc` / `maintenance`
# (measured with git 2.52, TK-1085 v2: git first writes the commit the loose ref has into packed-refs, an update `0 -> <commit>`, then deletes the loose copy, `<commit> -> 0`, while packed-refs holds it).
# A real delete never looks like that: deleting a packed ref also makes git announce a packed-refs delete `0 -> 0` first, and deleting a loose-only ref finds nothing in packed-refs; both are refused. Other git
# versions were not measured. Every other ref passes.
# The hook is the SECOND layer: it holds the ref, the PreToolUse gate (land_gate.py) stops the commands that damage the work tree before the ref is refused (merge, reset --hard, checkout -B ...).
# What it cannot stop (named, TK-1080 / TK-1085): (1) the token is a plain file: whoever can write under .git can forge it, and hand-made two-parent commit + token + update-ref passes;
# (2) the merge commit's TREE is not tied to its parents: the hook checks the shape, not that the tree is the merge of the two; (3) a push to a remote's trunk is never seen by a local hook;
# (4) git -c core.hooksPath=..., GIT_CONFIG_*, deleting this file, writing refs/heads by hand, and a writer that is not git (libgit2) never run it. A guard against slips, not against a deliberate act.
TRUNKS="@TRUNKS@"
[ "$1" = prepared ] || exit 0

is_zero() { case "$1" in "") return 0;; *[!0]*) return 1;; *) return 0;; esac; }

refuse=""
while read -r old new ref; do
  case " $TRUNKS " in *" $ref "*) ;; *) continue;; esac       # every other ref: nothing to do (no process is started for it)
  if [ "$old" = "$new" ] && ! is_zero "$old"; then continue; fi   # a no-op update (git stash, reset --hard HEAD) changes nothing
  cd_=$(git rev-parse --git-common-dir 2>/dev/null) || { refuse="cannot find the git directory"; break; }
  if is_zero "$new"; then   # a delete. git's own pruning (pack-refs, gc, maintenance) deletes the LOOSE copy of a ref once packed-refs holds the same commit: the ref keeps it
    if ! is_zero "$old" && [ "$(cat "$cd_/$ref" 2>/dev/null)" = "$old" ] && [ "$(awk -v r="$ref" '$2 == r { print $1; exit }' "$cd_/packed-refs" 2>/dev/null)" = "$old" ]; then continue; fi
    refuse="deleting it"; break
  fi
  if is_zero "$old"; then   # no expected old value. pack-refs writes the commit the ref already has into packed-refs this way: moves nothing
    if [ "$(git rev-parse -q --verify "$ref^{commit}" 2>/dev/null)" = "$new" ]; then continue; fi
    refuse="creating it, or updating it with no expected old value"; break
  fi
  tok="$cd_/land-token"
  if [ ! -f "$tok" ] || [ "$(cat "$tok" 2>/dev/null)" != "$old $new" ]; then refuse="no landing token for $old..$new"; break; fi
  set -- $(git rev-list --parents -n1 "$new" 2>/dev/null)       # new, its parents
  if [ $# -ne 3 ] || [ "$2" != "$old" ]; then refuse="the new commit is not a merge of a branch into the current trunk"; break; fi
  rm -f "$tok"                                                  # one-time: consumed by the update it matches
done
[ -z "$refuse" ] || { echo "trunk guard: REFUSED the update of $ref ($refuse) - the default branch moves only via land.sh" >&2; exit 1; }
exit 0
