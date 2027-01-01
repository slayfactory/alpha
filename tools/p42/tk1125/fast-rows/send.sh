#!/bin/bash
# Glue: TK-1125 fast rows, from the PC: the head's build inputs and these scripts to srv, synced by content. The first call
# copies the parent branch's source and warm target into this task's own directory in memory.
set -euo pipefail
cd "$(dirname "$0")/../../../.."
SSH=(ssh -i "$HOME/.ssh/id_rsa" -o UserKnownHostsFile="$HOME/.ssh/known_hosts" -o ConnectTimeout=10 root@5.231.25.224)
git archive HEAD Cargo.toml Cargo.lock src looks bot |
  "${SSH[@]}" 'set -e; B=/dev/shm/tk1125-rows; rm -rf $B/new; mkdir -p $B/new $B/bin
    [ -d $B/src ] || cp -a /tmp/tk1125-dset/src5 $B/src
    [ -d $B/tgt ] || cp -a /dev/shm/tk1125-dset/tgt $B/tgt
    tar -xf - -C $B/new
    cd $B/new && rsync -rc --delete -i src looks bot Cargo.toml Cargo.lock $B/src/ | head -30'
for f in tools/p42/tk1125/fast-rows/*.sh; do
  "${SSH[@]}" "cat > /dev/shm/tk1125-rows/$(basename "$f")" < "$f"
done
