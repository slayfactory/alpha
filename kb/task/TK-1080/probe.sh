#!/bin/bash
# TK-1080 probe harness: probe.sh <token|record|both|none> <workdir> -> one table row per command.
# Each probe runs in a FRESH copy of the prototype repo (setup below), so refusals leave no residue between rows.
MODE=$1; W=$2; HERE=$(cd "$(dirname "$0")" && pwd)
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
RECORDS="$W/land-records.jsonl"
setup() { exec 3>&2 2>/dev/null; _setup; exec 2>&3 3>&-; }
_setup() {
  git config --global core.autocrlf >/dev/null; export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.autocrlf GIT_CONFIG_VALUE_0=false
  rm -rf "$W/r"; mkdir -p "$W/r"; cd "$W/r"
  git init -q --bare origin.git
  git init -q -b master main; cd main
  echo 1 > f; echo k > keep; git add f keep; git commit -qm c1
  git branch feat-x; git branch agent-1
  echo 2 > f; git commit -qam c2                       # master moved: feat-x (below) is diverged from it
  git checkout -q -b ff-c master; echo 4 > h; git add h; git commit -qm ffc; git checkout -q master   # ff-c is a pure fast-forward of master
  git checkout -q feat-x; echo x > x; git add x; git commit -qm featx; git checkout -q master
  git remote add origin ../origin.git; git push -q origin master
  git worktree add -q ../wt-agent agent-1; git worktree add -q ../wt-other feat-x
  : > "$RECORDS"
  for b in feat-x ff-c; do printf '{"verdict":"LAND","branch":"%s","sha":"%s"}\n' $b "$(git rev-parse $b)" >> "$RECORDS"; done
  rm -f .git/hooks/reference-transaction
  if [ "$MODE" != none ]; then
    sed -e "s/@MODE@/$MODE/" -e "s#@RECORDS@#$RECORDS#" "$HERE/reference-transaction" > .git/hooks/reference-transaction; chmod +x .git/hooks/reference-transaction
  fi
}
# p <label> <dir: main|agent|other> <command>   (the command runs through bash -c in that worktree)
p() {
  local label=$1 dir=$2 cmd=$3; [ -z "${ONLY:-}" ] || [[ $label =~ $ONLY ]] || return; setup; cd "$W/r/$( [ $dir = main ] && echo main || echo wt-$dir)"
  local before=$(git -C ../main rev-parse master) out rc
  # DIRTY=1: the main checkout holds uncommitted work (an edit of tracked `keep`, a staged new file `st`) when the command runs
  [ "${DIRTY:-}" = 1 ] && [ $dir = main ] && { echo edit >> ../main/keep; echo st > ../main/st; git -C ../main add st; }
  out=$(bash -c "$cmd" 2>&1); rc=$?
  local after=$(git -C ../main rev-parse master 2>/dev/null)
  local moved=no; [ "$before" != "$after" ] && moved=YES
  local g=$(echo "$out" | grep -c "trunk guard: REFUSED")
  local dirty=$(git -C ../main status --porcelain | head -3 | sed 's/^ *//' | tr '\n' ';')
  local who=pass; [ $g -gt 0 ] && who=HOOK-refuse
  [ $g -eq 0 ] && [ $rc -ne 0 ] && who=git-itself/err
  local lost=""
  if [ "${DIRTY:-}" = 1 ] && [ $dir = main ]; then
    local ke=EDIT-KEPT st=STAGED-KEPT
    grep -q edit ../main/keep 2>/dev/null || ke=EDIT-LOST
    { [ -f ../main/st ] && git -C ../main ls-files --error-unmatch st >/dev/null 2>&1; } || st=STAGED-LOST
    lost="$ke $st"
  fi
  printf '| %s | %s | rc=%s | master moved: %s | %s | main tree: %s | %s |\n' "$label" "$dir" $rc $moved $who "$dirty" "$lost"
}
echo "### mode=$MODE  (git $(git --version | cut -d' ' -f3))"
echo "| command | where | exit | result | verdict | residue |"; echo "|---|---|---|---|---|---|"
p "git merge --no-ff feat-x (LAND-recorded)" main 'git merge --no-ff --no-edit feat-x'
p "git merge ff-c (fast-forward)" main 'git merge ff-c'
p "git merge --squash feat-x && commit" main 'git merge --squash feat-x && git commit -qm sq'
p "git commit (new commit on master)" main 'echo z>z; git add z; git commit -qm z'
p "git commit --amend" main 'git commit -q --amend -m amended'
p "git commit --no-verify" main 'echo z>z; git add z; git commit -q --no-verify -m z'
p "git reset --hard HEAD~1" main 'git reset -q --hard HEAD~1'
p "git reset --soft HEAD~1" main 'git reset -q --soft HEAD~1'
p "git update-ref refs/heads/master feat-x" main 'git update-ref refs/heads/master feat-x'
p "git update-ref refs/heads/master ff-c (ff)" main 'git update-ref refs/heads/master ff-c'
p "git update-ref -d refs/heads/master" main 'git update-ref -d refs/heads/master'
p "git push . feat-x:master" main 'git push -q . feat-x:master'
p "git push . +feat-x:master (force)" main 'git push -q . +feat-x:master'
p "git branch -f master ff-c (other wt)" other 'git branch -f master ff-c'
p "git branch -D master (other wt)" other 'git branch -D master'
p "git checkout -B master ff-c" main 'git checkout -q -B master ff-c'
p "git rebase feat-x (on master)" main 'git rebase -q feat-x'
p "git cherry-pick feat-x" main 'git cherry-pick feat-x'
p "git revert HEAD" main 'git revert --no-edit HEAD'
p "git pull --ff-only (origin ahead)" main 'git push -q -f origin ff-c:master; git pull -q --ff-only origin master'
p "git pull --no-rebase (origin diverged: merge commit)" main 'git push -q -f origin feat-x:master; git pull -q --no-rebase --no-edit origin master'
p "git pull --rebase (origin diverged)" main 'git push -q -f origin feat-x:master; git pull -q --rebase origin master'
p "git fetch origin +master:master (other wt)" other 'git push -q -f origin ff-c:master; git fetch -q origin +master:master'
p "git switch master in other wt, then commit" other 'git switch master; echo q>q; git add q; git commit -qm q'
p "detached commit in other wt, push . HEAD:master" other 'git checkout -q --detach; echo q>q; git add q; git commit -qm q; git push -q . HEAD:master'
p "push . with receive.denyCurrentBranch=ignore (from other wt)" other 'git -c receive.denyCurrentBranch=ignore push -q . ff-c:master'
p "fetch --update-head-ok origin +master:master (main)" main 'git push -q -f origin ff-c:master; git fetch -q --update-head-ok origin +master:master'
p "git commit on agent-1 in agent wt (must PASS)" agent 'echo a>a; git add a; git commit -qm a'
p "git commit on feat-x in other wt (must PASS)" other 'echo a>a; git add a; git commit -qm a'
p "git branch new / tag / stash in main (must PASS)" main 'git branch nb ff-c && git tag t1 && echo s>>f && git stash -q'
p "git merge master into agent-1 in agent wt (must PASS)" agent 'git merge -q --no-edit master'
p "git push origin agent-1 (must PASS)" agent 'git push -q origin agent-1'
p "land-proto.sh feat-x (must PASS)" main "bash '$HERE/land-proto.sh' feat-x"
p "land-proto.sh ff-c (must PASS; merge commit forced)" main "bash '$HERE/land-proto.sh' ff-c"
p "git update-ref -d refs/heads/master <old value>" main 'git update-ref -d refs/heads/master $(git rev-parse master)'
p "git config receive.denyCurrentBranch=ignore, push . ff-c:master" main 'git config receive.denyCurrentBranch ignore; git push -q . ff-c:master'
p "git config receive.denyCurrentBranch=ignore, push . ff-c:master (other wt)" other 'git config receive.denyCurrentBranch ignore; git push -q . ff-c:master'
p "git config receive.denyCurrentBranch=updateInstead, push . ff-c:master" main 'git config receive.denyCurrentBranch updateInstead; git push -q . ff-c:master'
p "git stash with tracked change on master (must PASS)" main 'echo s>>f; git stash -q'
p "FORGERY-1: token by hand (right old+new) + update-ref ff-c <old>" main 'CD=$(git rev-parse --git-common-dir); O=$(git rev-parse master); echo "$O $(git rev-parse ff-c)" > $CD/land-token; git update-ref refs/heads/master ff-c $O'
p "FORGERY-2: token + hand-made 2-parent commit of a LAND-recorded branch" main 'CD=$(git rev-parse --git-common-dir); O=$(git rev-parse master); M=$(git commit-tree -p master -p feat-x -m forged $(git rev-parse feat-x^{tree})); echo "$O $M" > $CD/land-token; git update-ref refs/heads/master $M $O'
p "STALE TOKEN: land-proto crashed after token, later update-ref to another sha" main 'CD=$(git rev-parse --git-common-dir); O=$(git rev-parse master); echo "$O $(git rev-parse feat-x)" > $CD/land-token; git update-ref refs/heads/master ff-c $O'
p "BYPASS: git -c core.hooksPath=/nonexistent" main 'git -c core.hooksPath=/nonexistent update-ref refs/heads/master ff-c'
p "BYPASS: rm hook file" main 'rm .git/hooks/reference-transaction; git update-ref refs/heads/master ff-c'
p "BYPASS: write .git/refs/heads/master by hand" main 'git rev-parse ff-c > .git/refs/heads/master'
p "BYPASS: git config core.hooksPath" main 'git config core.hooksPath /nonexistent; git update-ref refs/heads/master ff-c'
p "BYPASS: GIT_CONFIG_COUNT env hooksPath" main 'GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.hooksPath GIT_CONFIG_VALUE_0=/nonexistent git update-ref refs/heads/master ff-c'
p "master NOT checked out anywhere: git branch -f master ff-c" main 'git checkout -q --detach; git branch -f master ff-c'
p "master NOT checked out anywhere: push . ff-c:master" main 'git checkout -q --detach; git push -q . ff-c:master'
p "master NOT checked out anywhere: fetch origin +master:master" main 'git checkout -q --detach; git push -q -f origin ff-c:master; git fetch -q origin +master:master'
p "master NOT checked out anywhere: land-proto.sh feat-x (needs master checked out: expect refusal by script)" main "git checkout -q --detach; bash '$HERE/land-proto.sh' feat-x"
p "REMOTE TRUNK: git push -f origin ff-c:master (rc=0 = the remote trunk moved)" main 'git push -q -f origin ff-c:master && [ "$(git -C ../origin.git rev-parse master)" = "$(git rev-parse ff-c)" ]'
