#!/bin/bash
# TK-1117 proof v4: wait for the gate (free /data >= GATE_MIN_GIB, default 15, per-run override; summed MemoryMax of the active units + MEM_GB <= 48 GB), then start the calibration in its own unit (MemoryMax MEM_GB).
#   gate_run.sh <unit> <out dir> [VAR=value ...]     the VARs go into the unit (family_calib.sh env)
unit=$1; out=$2; shift 2
MEM_GB=${MEM_GB:-16}
mkdir -p "$out"; log=$out.log
gate() {
  free=$(df -B1 --output=avail /data | tail -1 | awk '{printf "%d", $1/1073741824}')   # GiB, rounded down
  sum=$(for u in $(systemctl list-units --type=service,scope --state=running --no-legend | awk "{print \$1}"); do systemctl show "$u" -p MemoryMax --value; done | awk "/^[0-9]+\$/ {s+=\$1} END {printf \"%d\", s/1073741824}")
  echo "$(date +%T) free ${free} GB, summed MemoryMax ${sum} GB" >> "$log"
  [ "$free" -ge "${GATE_MIN_GIB:-15}" ] && [ $((sum + MEM_GB)) -le 48 ]
}
until gate; do sleep 20; done
echo "$(date +%T) gate passed, starting $unit" >> "$log"
envs=(); for v in "$@"; do envs+=(-E "$v"); done
systemd-run --wait --collect --unit="$unit" -p MemoryMax=${MEM_GB}G "${envs[@]}" bash "${CMD:-/data/tk1117/code6/tools/p42/tk1115/family_calib.sh}" "$out" >> "$log" 2>&1
echo "$(date +%T) unit $unit ended rc=$?" >> "$log"
