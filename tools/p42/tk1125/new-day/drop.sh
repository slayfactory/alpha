#!/bin/bash
# Glue: TK-1125 new-day chain, removal of old chain directories: refused while a link outside them points into one (31.12: two
# removals left 11 502 dead links in the next day's store); an archive first, its entries counted, then the removal.
# usage (srv): drop.sh <box folder> <dir>...     dir = /dev/shm/tk1125-*
set -euo pipefail
box=${1:?usage: drop.sh <box folder> <dir>...}; shift
[ $# -gt 0 ] || { echo "usage: drop.sh <box folder> <dir>..."; exit 2; }
dirs=()
for d; do
  d=${d%/}
  [[ $d =~ ^/dev/shm/tk1125-[A-Za-z0-9_-]+$ && -d $d && ! -L $d ]] || { echo "STOP: not a chain directory: $d"; exit 2; }
  dirs+=("$d")
done
# every hop of a chain of links is itself a link in one of these roots, so the first target is enough
held=$(find /dev/shm /tmp /data/tk1125 /data/pages/ml -type l \( -lname '/*' -printf '%p\t%l\n' -o -printf '%p\t%h/%l\n' \) | awk -F'\t' -v dirs="${dirs[*]}" '
  BEGIN{n=split(dirs,D," ")}
  { while(sub(/\/\.\//,"/",$2)); while(sub(/\/[^\/]+\/\.\.\//,"/",$2)); own=0; hit=0; for(i=1;i<=n;i++){p=D[i] "/"; if(index($1,p)==1) own=1; if(index($2 "/",p)==1) hit=1}
    if(hit && !own){c++; if(c<=3) print "  " $1 " -> " $2} }
  END{if(c) print c " links point into them"}')
[ -z "$held" ] || { echo "STOP: not removed, a live store links into ${dirs[*]}"; echo "$held"; exit 1; }
rc=(rclone); [ ! -f /etc/rclone/box.conf ] || rc+=(--config /etc/rclone/box.conf)
for d in "${dirs[@]}"; do
  n=${d##*/}; a=$box/$n.tar.zst
  want=$(find "$d" ! -type d | wc -l)
  tar -C /dev/shm -cf - "$n" | zstd -q -T1 | "${rc[@]}" rcat "$a"
  got=$("${rc[@]}" cat "$a" | zstd -dq | tar -tvf - | awk '!/^d/{n++} END{print n+0}') || got="a broken archive,"
  [ "$want" = "$got" ] || { echo "STOP: $a holds $got of $want entries, $d stays"; exit 1; }
  rm -rf "${d:?}"
  echo "removed $d, $got entries in $a"
done
