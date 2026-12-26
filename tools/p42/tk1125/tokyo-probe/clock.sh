#!/bin/bash
# TK-1125, В-378: once a minute the clock's offset and the disk guard; at the time written in <dir>/stop-at the units stop for good.
# clock.sh <dir> <recorder unit> <probe unit> <this unit>
DIR="$1"; REC="$2"; WAY="$3"; SELF="$4"
END="$(cat "$DIR/stop-at")" || exit 1
while :; do
  now=$(date +%s)
  if [ "$now" -ge "$END" ]; then
    echo "$now the time is up: recorder and probe stopped" >> "$DIR/stop.log"
    systemctl stop "$REC" "$WAY"
    systemctl disable -q "$REC" "$WAY" "$SELF" 2>/dev/null
    exit 0
  fi
  echo "$now,$(chronyc -c tracking)" >> "$DIR/clock.csv"
  free=$(df --output=avail -B1G "$DIR" | tail -1 | tr -d ' ')
  if [ "$free" -lt 5 ] && systemctl is-active -q "$REC"; then
    systemctl stop "$REC"
    echo "$now ${free} GB free: recorder stopped" >> "$DIR/disk-guard.log"
  fi
  left=$((END - $(date +%s)))
  [ "$left" -gt 60 ] && left=60
  [ "$left" -gt 0 ] && sleep "$left"
done
