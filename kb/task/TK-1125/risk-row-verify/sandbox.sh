# TK-1125 verifier: the launcher's ONLY=risk on a pretended NEW range, 29 - 31 October (seen days), in a repository and a remote folder of its own.
# usage: sandbox.sh <repo> <head sha> <sandbox dir> <remote folder>
# Changed against the launcher, all of it: (1) the seen days begin on 1 November and the pair of stretch (a) is 2026-10-29 2026-10-31 (lock.sh, srv.sh);
# (2) the remote folders and the unit's name; (3) 2 threads, 2 GB, 200 % of a processor (the look runs beside); (4) origin is an empty repository beside.
set -euo pipefail
R=$1; H=$2; D=$3; P=$4
[ ! -e "$D" ] && [ ! -e "$D-origin.git" ] || { echo "the sandbox is there: $D"; exit 1; }
mkdir -p "$D"; git init -q --bare "$D-origin.git"
git -C "$R" archive "$H" tools kb/task/TK-1125/new-days-freeze.md | tar xf - -C "$D"
cd "$D"; N=tools/p42/tk1125/new-days
sed -i 's/"2026-02-01 2026-07-31"/"2026-10-29 2026-10-31"/; s/^SEEN_FROM=.*/SEEN_FROM=2026-11-01/' $N/lock.sh
sed -i "s#P=/data/tk1125/newdays\$#P=$P;#; s#unit=tk1125-newdays-#unit=rrv-newdays-#; s#MemoryMax=20G#MemoryMax=2G -p CPUQuota=200%#; s#/data/tk1125/risk-row/#$P/risk-row/#" $N/run.sh
sed -i "s#^P=/data/tk1125/newdays;#P=$P;#; s#^SEEN_FROM=2026-10-01#SEEN_FROM=2026-11-01#; s#/data/tk1125/risk-row/#$P/risk-row/#g; s#--threads \(12\|8\|6\|3\)#--threads 2#g; s#/dev/shm/tk1125-newdays#$P/shm#" $N/srv.sh
printf 'Sandbox page of the verifier.\nOPEN 2026-10-29 2026-10-31\n' > kb/task/TK-1125/new-days-open.md
git init -q -b master .; git config user.name verifier; git config user.email verifier@localhost; git config core.autocrlf false
git remote add origin "$D-origin.git"; git add -A; git commit -qm sandbox; git push -q origin master; git checkout -q -b t; git push -q -u origin t
