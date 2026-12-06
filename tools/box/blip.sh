#!/bin/bash
# usage (srv, root): bash tools/box/blip.sh  — needs a cold 1 GiB file at $f and its local copy for the sha check
# TK-902 network blip: kill only box-mount (rclone) TCP sockets to the box mid-read, verify read + mount recover.
P=$(systemctl show -p MainPID --value box-mount)
f=/box/tk902-bench/big/f11.bin
( timeout 300 sha256sum $f > /data/tk902/blip.sum; echo "read rc=$? done $(date +%T)" ) &
R=$!
sleep 6
echo "before: $(ss -tnp state established "( dport = :23 )" | grep -c "pid=$P,")" sockets of rclone pid $P
ss -tnp state established "( dport = :23 )" | grep "pid=$P," | awk "{print \$3, \$4}" | while read l r; do
  ss -K state established src "$l" dst "$r" >/dev/null && echo "killed $l -> $r $(date +%T)"; done
echo "after kill: $(ss -tnp state established "( dport = :23 )" | grep -c "pid=$P,")"
wait $R
echo "box sha: $(cut -c1-16 /data/tk902/blip.sum)  src sha: $(sha256sum /data/tk902/src/big/f11.bin | cut -c1-16)"
echo "mainpid after: $(systemctl show -p MainPID --value box-mount) active=$(systemctl is-active box-mount) restarts=$(systemctl show -p NRestarts --value box-mount)"
ls /box/tk902-bench/ls10k | wc -l
echo blip-write-ok > /box/tk902-bench/blip.txt && cat /box/tk902-bench/blip.txt
grep -iE "error|fail|retry|reconnect" /var/log/box-mount.log | tail -8
