#!/bin/bash
# TK-1054 part 2: the two-waiter (here: four-waiter) priority test of engine-lock.sh, no engine needed. Own lock file and queue directory (P42_LOCK / P42_Q), never the real /data/p42-engine.lock.
#   bash lock-test.sh          exit 0 = PASS (order of acquisition = speed waiters first, FIFO inside a class, a killed waiter drops out, nothing preempts the holder)
set -uo pipefail
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
T=$(mktemp -d); export P42_LOCK=$T/lock P42_Q=$T/queue; O=$T/order; : > $O
t0=$(date +%s.%N); at() { awk -v a="$(date +%s.%N)" -v b="$t0" 'BEGIN{printf "%5.1f", a-b}'; }
( flock $P42_LOCK sleep 10; echo "$(at)s holder (plain flock, as the old scripts) released" >> $O.log ) &     # the old-style holder: holds the lock directly
sleep 1
waiter() {  # <name> <priority> <hold s>
  ( . $HERE/engine-lock.sh; PRIORITY=$2 p42_lock_acquire || exit 1; echo "$1" >> $O; echo "$(at)s $1 ($2) got the lock" >> $O.log; sleep $3 ) &
}
waiter R1 research 1; sleep 0.6
waiter R2 research 1; sleep 0.6
waiter S1 speed 1; sleep 0.6
waiter S2 speed 1; sleep 0.6
( . $HERE/engine-lock.sh; PRIORITY=speed p42_lock_acquire; echo X >> $O ) & X=$!; sleep 0.6     # a speed waiter that dies while waiting
kill -9 $X 2>/dev/null; sleep 0.3
echo "$(at)s queue while the holder runs: $(ls $P42_Q | sed 's/-[0-9]*-/-./' | tr '\n' ' ')" >> $O.log
wait
cat $O.log
exp="S1 S2 R1 R2"; got=$(tr '\n' ' ' < $O | sed 's/ $//')
left=$(ls $P42_Q | wc -l)
if [ "$got" = "$exp" ] && [ $left = 0 ]; then echo "PASS order: $got (expected $exp), queue empty after"; rm -rf $T; exit 0
else echo "FAIL order: $got (expected $exp), tickets left $left"; exit 1; fi
