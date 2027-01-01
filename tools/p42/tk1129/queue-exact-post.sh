#!/bin/bash
# Glue: TK-1129, srv: news, walk, books at the exits and tables of each month whose passes are done (`year*.log`), beside the
# passes. usage: queue-exact-post.sh <tag> <cells of the walk> <range:month>...
set -euo pipefail
export LC_ALL=C
W=/root/tk1129-xq2; cd $W
tag=$1; cells=$2; shift 2
export CELLS="3504 3511 3711 3516 3716 3811 3904 3911" ENGINE=$W/alpha-wickentry.xf
export STOPS=${STOPS:-0,4,6,8,100,104,106,108} QSTOPS=${QSTOPS:-4,8}
todo="$*"
while [ -n "$todo" ]; do
  left=
  for c in $todo; do
    R=${c%:*}; m=${c#*:}; n="$R ${m:-} "
    if grep -q "^pass $R $m " year.log year2.log 2>/dev/null; then
      s=$(date +%s)
      if POSTNOW=1 POSTCELLS="$cells" M=$m WALK_THREADS=${WALK_THREADS:-4} THREADS=4 bash queue-exact.sh $R news walk quotes dump > $W/post-$tag-$R-${m:-all}.log 2>&1
      then echo "post $tag $R $m $(( $(date +%s) - s )) s $(date -u +%T)"; else echo "FAIL $tag $R $m"; tail -3 $W/post-$tag-$R-${m:-all}.log; fi
    else left="$left $c"; fi
  done
  todo=$left
  [ -z "$todo" ] || sleep 15
done
echo "POST-DONE $tag"
