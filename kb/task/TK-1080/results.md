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
