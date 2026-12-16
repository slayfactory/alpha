#!/bin/bash
# TK-1116 part K: the producer pass of one or two windows with and without `--cube`, alternating, wall and CPU (perf task-clock) of the whole process (srv; the load of other jobs moves the wall, the CPU less).
#   bash cube_cmp.sh <alpha binary> <work dir> <reps> [windows…]      the tables are linked from /data/tk1115/sets/u16/<w>/batch/super (TABLES=… to change)
BIN=${1:?binary}; W=${2:?work dir}; REPS=${3:-3}; shift 3
WINS=${*:-y10 y11}; TABLES=${TABLES:-/data/tk1115/sets/u16}; T25=/data/tk1055/r/tk904w/ticks; T26=/data/p42-tk599/tick-store
mkdir -p "$W"
for w in $WINS; do mkdir -p "$W/$w"; for f in xtable.json xtable.bin; do ln -sfn "$TABLES/$w/batch/super/$f" "$W/$w/$f"; done; done
for rep in $(seq 1 "$REPS"); do
  for mode in plain cube plain cube; do
    for w in $WINS; do
      rm -f "$W/$w"/xcols.*; extra=""; [ $mode = cube ] && { rm -rf "$W/cube"; extra="--cube $W/cube"; }
      s=$(date +%s.%N)
      perf stat -x, -e task-clock -o "$W/perf.txt" "$BIN" breakout xcols --table "$W/$w" --ticks $T25 --ticks $T26 --threads 8 $extra > /dev/null 2>&1
      e=$(date +%s.%N)
      cpu=$(awk -F, '/task-clock/{printf "%.1f", $1/1000}' "$W/perf.txt")
      echo "rep $rep $mode $w wall $(awk -v a="$s" -v b="$e" 'BEGIN{printf "%.2f", b-a}') cpu_s $cpu load $(cut -d' ' -f1 /proc/loadavg)"
    done
  done
done
rm -rf "$W/cube"
