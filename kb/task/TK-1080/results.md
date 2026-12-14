# TK-1080 probe results (measured, git 2.52.0.windows.1, Git Bash; prototype repo with two linked worktrees + a bare origin)
Cells: `HOOK` = the reference-transaction hook refused, `git` = git itself refused (master is checked out in the main worktree), `ok` = the command succeeded; `MOVED` / `held` = the trunk ref after the command.
Columns: no guard (baseline) · record (merge-shape + LAND record of the second parent) · token (one-time landing token) · token+record (CHOSEN). `?` = not run in that mode.
Rows below `BYPASS` / `FORGERY` / `STALE` are deliberate subversions, not accidents. Reproduce: `bash probe.sh <mode> <workdir>` (hook and landing script beside it).

| command | no guard | record | token | token+record |
|---|---|---|---|---|
| git merge --no-ff feat-x (LAND-recorded) | ok/MOVED | ok/MOVED | HOOK/held | HOOK/held |
| git merge ff-c (fast-forward) | ok/MOVED | HOOK/held | HOOK/held | HOOK/held |
| git merge --squash feat-x && commit | ok/MOVED | HOOK/held | HOOK/held | HOOK/held |
| git commit (new commit on master) | ok/MOVED | HOOK/held | HOOK/held | HOOK/held |
| git commit --amend | ok/MOVED | HOOK/held | HOOK/held | HOOK/held |
| git commit --no-verify | ok/MOVED | HOOK/held | HOOK/held | HOOK/held |
| git reset --hard HEAD~1 | ok/MOVED | HOOK/held | HOOK/held | HOOK/held |
| git reset --soft HEAD~1 | ok/MOVED | HOOK/held | HOOK/held | HOOK/held |
| git update-ref refs/heads/master feat-x | ok/MOVED | HOOK/held | HOOK/held | HOOK/held |
| git update-ref refs/heads/master ff-c (ff) | ok/MOVED | HOOK/held | HOOK/held | HOOK/held |
| git update-ref -d refs/heads/master | ok/MOVED | HOOK/held | HOOK/held | HOOK/held |
| git push . feat-x:master | git/held | git/held | git/held | git/held |
| git push . +feat-x:master (force) | git/held | git/held | git/held | git/held |
| git branch -f master ff-c (other wt) | git/held | git/held | git/held | git/held |
| git branch -D master (other wt) | git/held | git/held | git/held | git/held |
| git checkout -B master ff-c | ok/MOVED | HOOK/held | HOOK/held | HOOK/held |
| git rebase feat-x (on master) | ok/MOVED | HOOK/held | HOOK/held | HOOK/held |
| git cherry-pick feat-x | ok/MOVED | HOOK/held | HOOK/held | HOOK/held |
| git revert HEAD | ok/MOVED | HOOK/held | HOOK/held | HOOK/held |
| git pull --ff-only (origin ahead) | ok/MOVED | HOOK/held | HOOK/held | HOOK/held |
| git pull --no-rebase (origin diverged: merge commit) | ok/MOVED | ok/MOVED | HOOK/held | HOOK/held |
| git pull --rebase (origin diverged) | ok/MOVED | HOOK/held | HOOK/held | HOOK/held |
| git fetch origin +master:master (other wt) | git/held | git/held | git/held | git/held |
| git switch master in other wt, then commit | ok/held | ok/held | ok/held | ok/held |
| detached commit in other wt, push . HEAD:master | git/held | git/held | git/held | git/held |
| push . with receive.denyCurrentBranch=ignore (from other wt) | git/held | git/held | git/held | git/held |
| fetch --update-head-ok origin +master:master (main) | ok/MOVED | HOOK/held | HOOK/held | HOOK/held |
| git commit on agent-1 in agent wt (must PASS) | ok/held | ok/held | ok/held | ok/held |
| git commit on feat-x in other wt (must PASS) | ok/held | ok/held | ok/held | ok/held |
| git branch new / tag / stash in main (must PASS) | ok/held | ok/held | ok/held | ok/held |
| git merge master into agent-1 in agent wt (must PASS) | ok/held | ok/held | ok/held | ok/held |
| git push origin agent-1 (must PASS) | ok/held | ok/held | ok/held | ok/held |
| land-proto.sh feat-x (must PASS) | ok/MOVED | ok/MOVED | ok/MOVED | ok/MOVED |
| land-proto.sh ff-c (must PASS; merge commit forced) | ok/MOVED | ok/MOVED | ok/MOVED | ok/MOVED |
| FORGERY: write token by hand + update-ref | ok/MOVED | HOOK/held | HOOK/held | HOOK/held |
| BYPASS: git -c core.hooksPath=/nonexistent | ok/MOVED | ok/MOVED | ok/MOVED | ok/MOVED |
| BYPASS: rm hook file | ok/MOVED | ok/MOVED | ok/MOVED | ok/MOVED |
| BYPASS: write .git/refs/heads/master by hand | ok/MOVED | ok/MOVED | ok/MOVED | ok/MOVED |
| BYPASS: git config core.hooksPath | ok/MOVED | ok/MOVED | ok/MOVED | ok/MOVED |
| BYPASS: GIT_CONFIG_COUNT env hooksPath | ok/MOVED | ok/MOVED | ok/MOVED | ok/MOVED |
| git update-ref -d refs/heads/master <old value> | ok/MOVED | HOOK/held | HOOK/held | HOOK/held |
| git config receive.denyCurrentBranch=ignore, push . ff-c:master | ok/MOVED | HOOK/held | HOOK/held | HOOK/held |
| git config receive.denyCurrentBranch=ignore, push . ff-c:master (other wt) | ok/MOVED | HOOK/held | HOOK/held | HOOK/held |
| git config receive.denyCurrentBranch=updateInstead, push . ff-c:master | ok/MOVED | HOOK/held | HOOK/held | HOOK/held |
| git stash with tracked change on master (must PASS) | ok/held | ok/held | ok/held | ok/held |
| FORGERY-1: token by hand (right old+new) + update-ref ff-c <old> | ok/MOVED | HOOK/held | ok/MOVED | HOOK/held |
| FORGERY-2: token + hand-made 2-parent commit of a LAND-recorded branch | ok/MOVED | ok/MOVED | ok/MOVED | ok/MOVED |
| STALE TOKEN: land-proto crashed after token, later update-ref to another sha | ok/MOVED | HOOK/held | HOOK/held | HOOK/held |
| master NOT checked out anywhere: git branch -f master ff-c | ok/MOVED | ? | ? | HOOK/held |
| master NOT checked out anywhere: push . ff-c:master | ok/MOVED | ? | ? | HOOK/held |
| master NOT checked out anywhere: fetch origin +master:master | ok/MOVED | ? | ? | HOOK/held |
| master NOT checked out anywhere: land-proto.sh feat-x (needs master checked out: expect refusal by script) | ok/held | ? | ? | ok/held |

## Residue after a refusal (the 23 plain commands, token+record hook; measured, git 2.52.0.windows.1)
Clean run: the main checkout is clean before the command; the cell lists `git status --porcelain` after it (a staged `z` or `h` is the command's own input, not damage). Dirty run: before the command the main checkout holds an UNCOMMITTED edit of the tracked file `keep` and a staged new file `st`; the last two columns say whether they survived. `git` in a refuser column = git stopped the command itself because of the dirty tree, the hook never ran. With no guard the trunk moved in all 23 rows.

| command | clean run: refused by | tree / index after the refusal | dirty run: refused by | uncommitted edit | staged file |
|---|---|---|---|---|---|
| git merge --no-ff feat-x (LAND-recorded) | HOOK | A  x | git | EDIT-KEPT | STAGED-KEPT |
| git merge ff-c (fast-forward) | HOOK | A  h | HOOK | EDIT-KEPT | STAGED-KEPT |
| git merge --squash feat-x && commit | HOOK | A  x | git | EDIT-KEPT | STAGED-KEPT |
| git commit (new commit on master) | HOOK | A  z | HOOK | EDIT-KEPT | STAGED-KEPT |
| git commit --amend | HOOK | clean | HOOK | EDIT-KEPT | STAGED-KEPT |
| git commit --no-verify | HOOK | A  z | HOOK | EDIT-KEPT | STAGED-KEPT |
| git reset --hard HEAD~1 | HOOK | M  f | HOOK | EDIT-LOST | STAGED-LOST |
| git reset --soft HEAD~1 | HOOK | clean | HOOK | EDIT-KEPT | STAGED-KEPT |
| git update-ref refs/heads/master feat-x | HOOK | clean | HOOK | EDIT-KEPT | STAGED-KEPT |
| git update-ref refs/heads/master ff-c (ff) | HOOK | clean | HOOK | EDIT-KEPT | STAGED-KEPT |
| git update-ref -d refs/heads/master | HOOK | clean | HOOK | EDIT-KEPT | STAGED-KEPT |
| git checkout -B master ff-c | HOOK | A  h | HOOK | EDIT-KEPT | STAGED-KEPT |
| git rebase feat-x (on master) | HOOK | clean | git | EDIT-KEPT | STAGED-KEPT |
| git cherry-pick feat-x | HOOK | A  x | git | EDIT-KEPT | STAGED-KEPT |
| git revert HEAD | HOOK | M  f | git | EDIT-KEPT | STAGED-KEPT |
| git pull --ff-only (origin ahead) | HOOK | A  h | HOOK | EDIT-KEPT | STAGED-KEPT |
| git pull --no-rebase (origin diverged: merge commit) | HOOK | A  x | git | EDIT-KEPT | STAGED-KEPT |
| git pull --rebase (origin diverged) | HOOK | clean | git | EDIT-KEPT | STAGED-KEPT |
| fetch --update-head-ok origin +master:master (main) | HOOK | clean | HOOK | EDIT-KEPT | STAGED-KEPT |
| git update-ref -d refs/heads/master <old value> | HOOK | clean | HOOK | EDIT-KEPT | STAGED-KEPT |
| git config receive.denyCurrentBranch=ignore, push . ff-c:master | HOOK | clean | HOOK | EDIT-KEPT | STAGED-KEPT |
| git config receive.denyCurrentBranch=ignore, push . ff-c:master (other wt) | HOOK | clean | HOOK | - | - |
| git config receive.denyCurrentBranch=updateInstead, push . ff-c:master | HOOK | AM h | git | EDIT-KEPT | STAGED-KEPT |

## Rows added in v2 (measured, token+record, git 2.52.0.windows.1)
- `REMOTE TRUNK: git push -f origin ff-c:master` from the guarded checkout: rc=0, the remote's trunk equals ff-c afterwards, the local trunk did not move: a local `reference-transaction` hook is not invoked for a push to another repository (the probe harness itself force-pushes its temp origin in 6 rows with the guard on).
- Parser comparison (`parser_vs.py`, calls `land_gate.hits` on the 23 command texts with the checkout on the trunk): blocked before running 17 of 23 (v3: the probe's setup push, which names the trunk, is stripped from the 4 rows that carry it; v2 had counted 21 because of it); open to it: `git reset --hard HEAD~1`, `git reset --soft HEAD~1`, `git pull --ff-only`, `git pull --no-rebase`, `git pull --rebase`, `git fetch --update-head-ok`. Of the 10 tree-changing commands the parser stops 7.
- Dirty run (`DIRTY=1 bash probe.sh both <dir>`): of the 23, only `git reset --hard HEAD~1` reached the hook with uncommitted work present and lost it (edit and staged file both gone, trunk ref held); 8 commands that touch the tree were stopped by git itself (dirty tree) before the hook ran.
