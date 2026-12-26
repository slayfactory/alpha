# TK-1125 verifier, third reading: the launcher's NEW-RANGE branch from end to end on 19 - 25 December (opened by В-380), in a repository and a
# folder of its own. usage: sandbox.sh <repo> <head sha> <sandbox dir> <remote folder>
# What is changed against the launcher, all of it: (1) the pair of dates of stretch (a) in lock.sh is 2026-12-19 2026-12-25; (2) the remote folder;
# (3) the gate on the seen days is not run again: its stored tables stand; (4) origin is an empty repository beside, its open page holds the OPEN line.
set -euo pipefail
R=$1; H=$2; D=$3; P=$4
rm -rf "$D" "$D-origin.git"; mkdir -p "$D"; git init -q --bare "$D-origin.git"
git -C "$R" archive "$H" tools kb/task/TK-1125/new-days-run kb/task/TK-1125/new-days-freeze.md | tar xf - -C "$D"
cd "$D"; N=tools/p42/tk1125/new-days
sed -i 's/"2026-02-01 2026-07-31"/"2026-12-19 2026-12-25"/' $N/lock.sh
sed -i "s#P=/data/tk1125/newdays\$#P=$P#; s#^  (unset BOOK WARM_MIN; look .*#  : gate: stored tables#; s#unit=tk1125-newdays-#unit=vq-newdays-#" $N/run.sh
sed -i "s#^P=/data/tk1125/newdays;#P=$P;#" $N/srv.sh
printf 'Sandbox page of the verifier.\nOPEN 2026-12-19 2026-12-25\n' > kb/task/TK-1125/new-days-open.md
git init -q -b master .; git config user.name verifier; git config user.email verifier@localhost; git config core.autocrlf false
git remote add origin "$D-origin.git"; git add -A; git commit -qm sandbox; git push -q origin master; git checkout -q -b t; git push -q -u origin t
