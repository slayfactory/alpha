#!/bin/bash
# TK-902 /box benchmark on srv. Temporary rclone mount with given flags, fresh cache dir, one test.
# usage: bench.sh TAG TEST [rclone flags...]
#   TEST: read1 FILE | reread FILE (2nd read from VFS cache) | read8 F1..F8 (box-relative paths) | write1 | write8 | ls DIR
# Output: one line "TAG TEST secs MiB/s" appended to /data/tk902/bench.log.
set -u
TAG=$1; TEST=$2; shift 2
MNT=/data/tk902/mnt-$TAG; CACHE=/data/tk902/cache-$TAG; SRC=/data/tk902/src/big
mkdir -p "$MNT" "$CACHE"
FILES=()
while [ $# -gt 0 ] && [ "$1" != "--" ]; do FILES+=("$1"); shift; done
[ $# -gt 0 ] && shift
rclone mount box: "$MNT" --config /etc/rclone/box.conf --cache-dir "$CACHE" --daemon \
  --vfs-cache-mode full --sftp-chunk-size 255k "$@" || exit 1
for i in $(seq 50); do mountpoint -q "$MNT" && break; sleep 0.2; done
t0=$(date +%s.%N); MIB=0
case $TEST in
  read1|read8)
    pids=(); for f in "${FILES[@]}"; do cat "$MNT/$f" >/dev/null & pids+=($!); MIB=$((MIB+$(stat -c %s "$MNT/$f")/1048576)); done
    wait "${pids[@]}" ;;
  write1|write8)
    n=1; [ "$TEST" = write8 ] && n=8
    pids=(); for i in $(seq -w 1 $n); do cp "$SRC/f0$i.bin" "$MNT/tk902-bench/wr-$TAG-$i.bin" & pids+=($!); MIB=$((MIB+1024)); done
    wait "${pids[@]}"; t1=$(date +%s.%N)
    # wait until write-back queue is empty (uploads done)
    until [ "$(rclone rc --url 127.0.0.1:5574 vfs/stats 2>/dev/null | python3 -c 'import json,sys;d=json.load(sys.stdin)["diskCache"];print(d["uploadsInProgress"]+d["uploadsQueued"])')" = 0 ]; do sleep 0.5; done ;;
  reread)
    cat "$MNT/${FILES[0]}" >/dev/null; t0=$(date +%s.%N); cat "$MNT/${FILES[0]}" >/dev/null; MIB=1024 ;;
  ls)
    MIB=0; ls -l "$MNT/${FILES[0]}" | wc -l ;;
esac
t2=$(date +%s.%N)
python3 - "$TAG" "$TEST" "$t0" "${t1:-$t2}" "$t2" "$MIB" <<'PY' | tee -a /data/tk902/bench.log
import sys
tag, test, t0, t1, t2, mib = sys.argv[1], sys.argv[2], *map(float, sys.argv[3:])
d = t2 - t0
s = f"{tag} {test} {d:.2f}s"
if mib:
    s += f" {mib/d:.1f} MiB/s"
    if t1 != t2:
        s += f" (to cache {t1-t0:.1f}s = {mib/(t1-t0):.0f} MiB/s)"
print(s + " load1=" + open("/proc/loadavg").read().split()[0])
PY
fusermount3 -u "$MNT"; sleep 1; rm -rf "$CACHE"
