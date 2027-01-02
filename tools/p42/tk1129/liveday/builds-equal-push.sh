#!/bin/bash
# Glue (TK-1129), on the PC: the source trees of the builds to srv and the comparison started there as a unit.
set -eu
W=/root/tk1129-liveday
S=(ssh -i "$HOME/.ssh/id_rsa" -o UserKnownHostsFile="$HOME/.ssh/known_hosts" root@5.231.25.224)
for sha in "$@"; do git archive "$sha" | "${S[@]}" "mkdir -p $W/src/$sha && tar xf - -C $W/src/$sha"; done
"${S[@]}" "cat > $W/builds-equal.sh" <"$(dirname "$0")/builds-equal.sh"
"${S[@]}" "ls /dev/shm/tk1125-day30/store | head -2; systemd-run --unit tk1129-liveday-builds --collect -p MemoryMax=22G -p Nice=5 bash -c 'bash $W/builds-equal.sh $W $* > $W/builds.log 2>&1'"
