#!/bin/bash
# Glue: TK-1125 H-636, the verifier's RETURN of 29.12, on srv: the silent robot and the far stop alone at 4 and 7 ms
# (`--silent-only`, both ranges side by side), then October's full road of version 4 to show its rows repeat on the walk
# made again. Computes nothing.
# usage: far.sh <alpha-look> <out dir> <dir of the old rule's lots, road.sh's `old/`>
set -euo pipefail
export LC_ALL=C
B=$1; O=$2; OLD=$3
H=/tmp/tk1125-po; W=/tmp/tk1125-dt7; N=/data/tk1125/newdays; TICKS=/data/p42-tk599/tick-store
NF=$N/2026-02-01_2026-07-31; NO=$N/2026-10-01_2026-12-18-warm
[ "$(df --output=avail -BM /tmp | tail -1 | tr -dc 0-9)" -ge 4000 ] || { echo "STOP: under 4000 MB on /tmp"; exit 1; }
[ "$(free -g | awk '/^Mem:/{print $7}')" -ge 8 ] || { echo "STOP: under 8 GB of RAM free"; exit 1; }
road() { # <range> <out> <flags...>
  local R=$1 out=$2; shift 2
  if [ $R = fj ]; then D="$NF 2026-02-01 2026-07-31"; else D="$NO 2026-10-01 2026-12-18"; fi
  mkdir -p $out
  nice -n 10 $B assembly --brake --delay-tail --flights 4 "$@" \
    --range $D $W/$R/four7 0 0 0 --mid-range $D $W/$R/new7 0 0 0 --slow-range $D $H/$R/new8c 0 0 0 --old-range $D $OLD/$R 0 0 0 \
    --tape $TICKS --threads 4 --out $out > $out/run.log 2>&1 || { tail -20 $out/run.log; return 1; }
}
s=$(date +%s)
road fj $O/silent/fj --silent-only & a=$!
road oct $O/silent/oct --silent-only & b=$!
wait $a; wait $b
echo "wall silent $(( $(date +%s) - s )) s"
s=$(date +%s)
road oct $O/four/oct
echo "wall road oct $(( $(date +%s) - s )) s"
