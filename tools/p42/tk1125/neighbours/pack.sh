#!/bin/bash
# Glue: TK-1125 H-638 / H-636, on srv: the new cells' final lots, walks, read rows, crossed lists and logs (no books, no raw engine
# dumps) packed to the Storage Box beside the delay-tail pack, read back and compared by md5. Deletes nothing.
# usage: [T=dir] [NAME=pack] pack.sh   (after the chains; `/` is full, so the pack is streamed, never written on the server's disk)
set -euo pipefail
export LC_ALL=C
T=${T:-/dev/shm/tk1125-tops}; R=box:offload-srv-2026-12-28/${NAME:-tk1125-neighbours-lots}.tar.zst; C="rclone --config /etc/rclone/box.conf"
cd $T
ls -d */*/ms* > pack.list
find $(cat pack.list) \( -path '*/sn/*' -o -name walk.tsv -o -path '*/read-*/*' \) -type f > pack.files
find $(ls -d stored feb d23 tops 2>/dev/null) -maxdepth 4 -type f \( -name 'list*.tsv' -o -path '*/log/*' -o -name 'cell-*.tsv' \) >> pack.files
ls *.log *.sh >> pack.files
sort -u pack.files -o pack.files
tar -cf - -T pack.files | zstd -q -T2 -12 -c | tee >(md5sum | cut -c1-32 > pack.md5) | $C rcat $R
sleep 2
back=$($C cat $R | md5sum | cut -c1-32)
echo "files $(wc -l < pack.files), sent md5 $(cat pack.md5), read back $back, $($C size $R | tail -1)"
[ "$back" = "$(cat pack.md5)" ] && echo PACK-OK || { echo "PACK: differs"; exit 1; }
