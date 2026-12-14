#!/bin/bash
# TK-1054 part 2: the same priority test through the REAL driver and the REAL lock /data/p42-engine.lock (srv; nothing else may run an engine meanwhile). A plain-flock holder keeps the lock 14 s;
# a research driver starts first, a speed driver second (1 cell x window y09 each); PASS = the speed driver held the lock before the research driver that started earlier.
#   bash lock-test-driver.sh        exit 0 = PASS
set -uo pipefail
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); B=${BIN:-/data/tk1054/p2b/bin/alpha-p2b-plain}; O=$(mktemp -d /data/tk1054/lockt.XXXXXX)
grep '^x_e25_cn ' /data/tk1052/r1/cells_a.txt > $O/c.txt; echo "t $O/c.txt" > $O/camp.txt
export WINS=y09 OFFS= EMPTY= SIGC= JOBS=1 THREADS=8
( flock /data/p42-engine.lock sleep 14 ) & sleep 2
( PRIORITY=research bash $HERE/driver.sh $B $O/camp.txt $O/research > $O/research.out 2>&1 ) & sleep 3
( PRIORITY=speed bash $HERE/driver.sh $B $O/camp.txt $O/speed > $O/speed.out 2>&1 ) & sleep 6
echo "queue while the holder runs: $(ls /data/p42-engine.queue | sed 's/-[0-9]*-/-./' | tr '\n' ' ')"
wait
r=$(grep 'lock held' $O/research/campaign.log | cut -c1-20); s=$(grep 'lock held' $O/speed/campaign.log | cut -c1-20)
echo "research (started first) got the lock at $r; speed (started second) at $s; tickets left: $(ls /data/p42-engine.queue | wc -l)"
# only the order counts: a ticket left in the queue may be another job's waiting ticket
if [[ "$s" < "$r" ]]; then echo "PASS speed first"; rm -rf $O; exit 0; else echo "FAIL"; exit 1; fi
