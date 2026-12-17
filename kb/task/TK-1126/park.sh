#!/bin/bash
# TK-1126 PARK rows: srv -> Storage Box (rclone, config /etc/rclone/box.conf), size check, then remove on srv.
LOG=/root/tk1126/park.log; : > "$LOG"
RC="rclone --config /etc/rclone/box.conf"
DST=box:alpha/srv-park-2026-12-17
log() { echo "$(date -u +%H:%M:%S) $*" >> "$LOG"; }
log "start avail=$(df -h --output=avail / | tail -1)"
$RC mkdir $DST || { log "FAIL mkdir"; exit 1; }
# P02 / P03: small file counts -> rclone copy + size check
for t in tk926 tk962; do
  SRC=/data/$t/shadow/cache
  [ -d "$SRC" ] || { log "$t MISSING $SRC"; continue; }
  n=$(find $SRC -type f | wc -l); b=$(du -sb $SRC | cut -f1)
  $RC copy $SRC $DST/$t-shadow-cache --transfers 2 >> "$LOG" 2>&1
  if $RC check $SRC $DST/$t-shadow-cache --size-only --one-way >> "$LOG" 2>&1; then
    rs=$($RC size $DST/$t-shadow-cache --json 2>/dev/null | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["count"], d["bytes"])')
    log "$t size-check OK local files=$n bytes=$b box(count bytes)=$rs"
    if [ "$rs" = "$n $b" ]; then rm -rf --one-file-system -- "$SRC"; log "$t REMOVED $SRC ($(awk -v b=$b 'BEGIN{printf "%.2f", b/1073741824}') G) avail=$(df -h --output=avail / | tail -1)"; else log "$t KEPT (count/bytes differ)"; fi
  else log "$t KEPT (check failed)"; fi
done
# P01: spot tick store as ONE tar stream
SRC=/data/spot/tick-store
if [ -d "$SRC" ]; then
  nfiles=$(find $SRC | wc -l)
  log "P01 tar start: $nfiles entries"
  tar cf - -C /data/spot tick-store 2> /root/tk1126/spot-tar.err | tee >(wc -c > /root/tk1126/spot.bytes) | $RC rcat $DST/spot-tick-store.tar >> "$LOG" 2>&1
  rc=${PIPESTATUS[0]}
  sleep 2
  lb=$(cat /root/tk1126/spot.bytes)
  rb=$($RC lsl $DST/spot-tick-store.tar 2>/dev/null | awk '{print $1}')
  log "P01 tar rc=$rc stream_bytes=$lb box_bytes=$rb"
  if [ "$rc" = 0 ] && [ -n "$lb" ] && [ "$lb" = "$rb" ] && [ ! -s /root/tk1126/spot-tar.err ]; then
    echo "$nfiles" > /root/tk1126/spot.entries
    rm -rf --one-file-system -- "$SRC"; log "P01 REMOVED $SRC avail=$(df -h --output=avail / | tail -1)"
  else log "P01 KEPT on srv (rc/size/stderr mismatch)"; fi
fi
log "park done avail=$(df -h --output=avail / | tail -1)"
touch /root/tk1126/park.done
