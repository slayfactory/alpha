#!/usr/bin/env bash
# TK-1125 offstop: bring one finished set from srv into the repo (tables, offstop tables, gates, logs, the cells of each pass; never the raw out/ and views/): the layout of kb/task/TK-1125/offstop/nolyn.
#   offstop_fetch.sh <srv set dir> <local dir> [<srv lists dir>]     the lists dir (S-part) adds <pass>/out/lotdrop.tsv, <pass>/drop-stats.tsv and drop-summary.txt
set -eu
HERE=$(cd "$(dirname "$0")" && pwd); . "$HERE/../../_ssh.sh"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
SRV=$1; DST=$2; LISTS=${3:-}
mkdir -p "$DST"
ssh "${KEY[@]}" root@5.231.25.224 "cd $SRV && tar -cf - --exclude='./views' --exclude='./*/views' --exclude='./*/out' --exclude='./*/stdout.json' --exclude='./*/stderr.log' ." | tar -C "$DST" -xf -
if [ -n "$LISTS" ]; then
  for P in H-J-p0 H-J-p250 H-J-p500 H-J-p750 H-H-p0 H-H-p250 H-H-p500 H-H-p750; do
    mkdir -p "$DST/$P/out"
    ssh "${KEY[@]}" root@5.231.25.224 "cat $SRV/$P/out/lotdrop.tsv" > "$DST/$P/out/lotdrop.tsv"
    ssh "${KEY[@]}" root@5.231.25.224 "cat $LISTS/drop/$P.stats.tsv" > "$DST/$P/drop-stats.tsv"
    ssh "${KEY[@]}" root@5.231.25.224 "wc -l < $LISTS/drop/$P.tsv" | tr -d '\r' | sed "s/^/$P keys out (lines in the drop file incl. header): /" >> "$DST/drop-summary.txt"
  done
  ssh "${KEY[@]}" root@5.231.25.224 "cat ${SRV}-accept/spart.log" > "$DST/accept.log"
fi
