#!/bin/bash
# cost.sh <scratch> <hook-file>: ms per ref update with no hook / an empty hook / the guard hook (updates of a NON-trunk branch, and of the trunk via land-proto-like allowed path not timed)
SCR=$1; HK=$2; N=${3:-40}
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.autocrlf GIT_CONFIG_VALUE_0=false
rm -rf "$SCR/cost"; mkdir -p "$SCR/cost"; cd "$SCR/cost"
git init -q -b master m; cd m
echo 1 > f; git add f; git commit -qm c1; A=$(git rev-parse HEAD); echo 2 > f; git commit -qam c2; B=$(git rev-parse HEAD)
git branch x; git checkout -q x
t() { # t <label> <what>
  local s=$(date +%s%N) i
  for ((i=0;i<N;i++)); do
    if [ $((i%2)) = 0 ]; then S=$A; else S=$B; fi
    case $2 in
      ref) git update-ref refs/heads/x $S ;;
      commit) echo $i >> f; git commit -qam "c$i" ;;
    esac
  done
  local e=$(date +%s%N); echo "$1 | $2 | $(( (e-s)/1000000/N )) ms per op (N=$N)"
}
for what in ref commit; do
  rm -f .git/hooks/reference-transaction
  t "no hook" $what
  printf '#!/bin/sh\nexit 0\n' > .git/hooks/reference-transaction; chmod +x .git/hooks/reference-transaction
  t "empty sh hook (exit 0)" $what
  sed -e 's/@MODE@/both/' -e "s#@RECORDS@#$SCR/none.jsonl#" "$HK" > .git/hooks/reference-transaction
  t "guard hook (early exit unless prepared)" $what
done
echo "hook fires per ref update:"; rm -f "$SCR/fires"
printf '#!/bin/sh\necho "$1" >> %s\ncat >/dev/null\n' "$SCR/fires" > .git/hooks/reference-transaction
git update-ref refs/heads/x $A; cat "$SCR/fires" | tr '\n' ' '; echo
