#!/bin/bash
# TK-1125, В-378: once a minute the clock's offset, and the disk guard. clock.sh <dir> <recorder unit>
DIR="$1"; REC="$2"
while :; do
  echo "$(date +%s),$(chronyc -c tracking)" >> "$DIR/clock.csv"
  free=$(df --output=avail -B1G "$DIR" | tail -1 | tr -d ' ')
  if [ "$free" -lt 5 ] && systemctl is-active -q "$REC"; then
    systemctl stop "$REC"
    echo "$(date +%s) ${free} GB free: recorder stopped" >> "$DIR/disk-guard.log"
  fi
  sleep 60
done
