#!/bin/bash
# Glue: TK-1125 fast rows, srv, reads only: who uses `alpha-rows` now — running processes of it, the running units of the
# task and the scripts that name it.
B=/dev/shm/tk1125-rows/bin
for p in /proc/[0-9]*; do
  e=$(readlink "$p/exe" 2>/dev/null)
  case "$e" in */alpha-rows*) echo "process ${p#/proc/} $e" ;; esac
done
systemctl list-units "tk1125*" --state=active,activating --no-legend --plain | cut -d" " -f1 | while read -r u; do
  echo "== unit $u"
  systemctl cat "$u" | grep '^ExecStart="' | cut -c1-200
done
grep -l "alpha-rows" /dev/shm/*/*.sh /tmp/*/*.sh 2>/dev/null
ls -l $B
