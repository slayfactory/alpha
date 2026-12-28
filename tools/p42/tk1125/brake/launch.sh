#!/bin/bash
# Glue: TK-1125 H-635, the launch form (`kb/task/TK-1125/brake.md`), on srv. Computes nothing. Stored lots read only; February -
# July and 1 October - 18 December 2026 alone.   usage: launch.sh <bin dir> <out dir> <replay|gate|feeds|plan>...
#   replay: the form's row, 4 and 8 ms (`alpha-look assembly --brake --brake-launch`)
#   gate:   the size plan's counter on the old feeds of H-624 (0.7x without = the page's 4 475 / 4.6 | 1 473 / 6.1)
#   feeds:  version 4's feeds and sticks from this reader (the repaired stop), 4 and 8 ms
#   plan:   the size plan's counter on those feeds, with and without the brake
set -euo pipefail
export LC_ALL=C
B=$1; O=$2; shift 2
S=/tmp/tk1125-ow; Q=/tmp/tk1125-size/q8; W=/tmp/tk1125-site; H=/tmp/tk1125-po; N=/data/tk1125/newdays; TICKS=/data/p42-tk599/tick-store
NF=$N/2026-02-01_2026-07-31; NO=$N/2026-10-01_2026-12-18-warm
[ "$(df --output=avail -BM /tmp | tail -1 | tr -dc 0-9)" -ge 4000 ] || { echo "STOP: under 4000 MB on /tmp"; exit 1; }
mkdir -p $O
for stage in "$@"; do
  s=$(date +%s)
  case $stage in
    replay)
      mkdir -p $O/replay
      $B/alpha-look assembly --brake --brake-launch --flights 4 \
        --range $NF 2026-02-01 2026-07-31 $H/fj/new4 0 0 0 --range $NO 2026-10-01 2026-12-18 $H/oct/new4 0 0 0 \
        --slow-range $NF 2026-02-01 2026-07-31 $H/fj/new8c 0 0 0 --slow-range $NO 2026-10-01 2026-12-18 $H/oct/new8c 0 0 0 \
        --tape $TICKS --threads 6 --out $O/replay > $O/replay.log 2>&1 || { tail -20 $O/replay.log; exit 1; } ;;
    gate)
      mkdir -p $O/gate
      nice -n 10 $B/sizeplan $S/f4/4 $S/f8/4 $O/gate check 4 > $O/gate.log 2>&1 || { tail $O/gate.log; exit 1; } ;;
    feeds)
      nice -n 10 $B/alpha-look assembly --size --site 4 --quotes $W/site/quotes-fj.tsv $W/site/quotes-oct.tsv \
        --range $NF 2026-02-01 2026-07-31 $W/fj 0 0 0 --range /data/tk1125/week1225 2026-10-01 2026-12-18 $W/oct 0 0 0 \
        --tape $TICKS --threads 2 --out $O/f4 > $O/f4.log 2>&1 || { tail -8 $O/f4.log; exit 1; }
      nice -n 10 $B/alpha-look assembly --size --size-flight 8 --site 4 --quotes $Q/quotes-fj.tsv $Q/quotes-oct.tsv \
        --range $NF 2026-02-01 2026-07-31 $H/fj/new8c 0 0 0 --range $NO 2026-10-01 2026-12-18 $H/oct/new8c 0 0 0 \
        --tape $TICKS --threads 2 --out $O/f8 > $O/f8.log 2>&1 || { tail -8 $O/f8.log; exit 1; } ;;
    plan)
      mkdir -p $O/plan
      nice -n 10 $B/sizeplan $O/f4/4 $O/f8/4 $O/plan brake 4 > $O/plan.log 2>&1 || { tail $O/plan.log; exit 1; } ;;
    *) echo "stage: $stage" >&2; exit 2 ;;
  esac
  echo "wall $stage $(( $(date +%s) - s )) s"
done
echo DONE
