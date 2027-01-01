#!/bin/sh
# TK-1129, second pass, on srv in a unit with AllowedCPUs=5-7: the road's stages (binaries bin2/NAME-p, marks on) in
# alternation: "whole" and "ours" (read -> write asked), and the stages of a lone print by the silence before it.
# usage: road-stages.sh <rounds>   (m = master cc683640d with the same marks put in, h3 = before the dry print, h4 = head)
D=/root/tk1129-road
block() { # label name env..
    label=$1 name=$2
    shift 2
    out=$(env ROAD_SPIN=1 ROAD_CPU=5 "$@" timeout 150 taskset -c 5-7 $D/bin2/$name-p --nocapture 2>&1)
    echo "$label | $name | waited $(echo "$out" | sed -n 's/^waited for the core, us: //p')"
    echo "$out" | grep -E "^stage|panicked" | sed "s/^/$label | $name | /" | sed 's/  */ /g'
}
for i in $(seq "$1"); do
    if [ $((i % 2)) = 0 ]; then swap=1; else swap=0; fi
    for g in "250 200 600" "2000 30 300" "10000 6 250"; do
        set -- $g
        gap=$1 every=$2 n=$3
        if [ $swap = 1 ]; then names="h4 h3 m"; else names="m h3 h4"; fi
        for v in $names; do block "r$i lone gap $gap" $v ROAD_GAP_US=$gap ROAD_EVERY=$every ROAD_N=$n; done
    done
    for at in 1 100 0; do
        if [ $swap = 1 ]; then names="h4 m"; else names="m h4"; fi
        for v in $names; do block "r$i burst conns 2 at $at" $v ROAD_CONNS=2 ROAD_BURST=500 ROAD_AT=$at ROAD_N=100; done
    done
    set -- "$i"
done
echo END
