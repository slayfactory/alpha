#!/bin/sh
# TK-1129, second pass of the road, on srv: the road test's binaries bin2/NAME in alternation, one line a block.
# usage: road-timings.sh <rounds> <part: burst|lone> NAME..   (engine on cpu 2, the made exchange beside it on 3 and 4)
# Waits first for five quiet minutes in a row (load under 3), 100 minutes at most; each line carries the load and the time the
# deciding thread waited for its core: a block where it waited is not the program's.
D=/root/tk1129-road
R=$1 part=$2
shift 2
load() { cut -d' ' -f1 /proc/loadavg; }
quiet=0 tries=0
while [ $quiet -lt 5 ] && [ $tries -lt 100 ]; do
    if awk "BEGIN{exit !($(load) < 3)}"; then quiet=$((quiet + 1)); else quiet=0; fi
    tries=$((tries + 1))
    sleep 60
done
echo "start $(date -u +%H:%M) load $(cut -d' ' -f1-3 /proc/loadavg), quiet minutes in a row $quiet"
block() { # label name env..
    label=$1 name=$2
    shift 2
    l=$(load)
    out=$(env ROAD_SPIN=1 "$@" timeout 150 taskset -c 2,3,4 $D/bin2/$name --nocapture 2>&1)
    echo "$label | $name | load $l | $(echo "$out" | grep -oE 'p50 [0-9].*\(n [0-9]+|panicked.*' | head -1) | waited $(echo "$out" | sed -n 's/^waited for the core, us: //p')"
}
for i in $(seq $R); do
    if [ $((i % 2)) = 0 ]; then order=$(printf '%s\n' "$@" | tac); else order=$(printf '%s\n' "$@"); fi
    if [ $part = burst ]; then
        for c in 2 1; do
            for at in 1 100 0; do
                for n in $order; do block "r$i burst conns $c at $at" $n ROAD_CONNS=$c ROAD_BURST=500 ROAD_AT=$at ROAD_N=100; done
            done
        done
    else
        for g in "250 200 600" "2000 30 300" "10000 6 250"; do
            set -f; g1=${g%% *}; rest=${g#* }; set +f
            for n in $order; do block "r$i lone gap $g1" $n ROAD_GAP_US=$g1 ROAD_EVERY=${rest% *} ROAD_N=${rest#* }; done
        done
    fi
done
echo END
