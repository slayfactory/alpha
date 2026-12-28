#!/bin/bash
# Glue: TK-1125 H-619 (`kb/task/TK-1125/forward.md`), the whole reading on one set of assembly lots, on srv. Computes nothing:
# `book walk` and `alpha-look assembly --forward` do. No engine run.
# usage: systemd-run --unit=tk1125-fwd --collect -p MemoryMax=24G bash all.sh <LOTS> <OUT> "<fj live: usd lots fall>" "<oct live: usd lots fall>"
#   LOTS  an assembly pass's work directory with fj/ and oct/, each holding in/p<grid>/fills.tsv (`assembly --gaps`), sn/, store/
#         and, if present, its own walk.tsv (then the new walk must equal it on the cells read)
#   OUT   a new directory; the tables land in OUT/out
#   env   LOOK = the reader (default /data/tk1125/forward/alpha-look, built from t3/tk1125-forward:
#         BIN_NAME=alpha-look bash tools/p42/build-srv.sh /data/tk1125/forward/alpha-look build)
# The old rule's run: all.sh /dev/shm/tk1125-assembly /data/tk1125/forward "2141.191 1119.75 68.059" "954.20 406.25 52.408"
# The repaired rule's (H-621 lots, 4 ms; LOTS = links fj, oct -> /tmp/tk1125-po/{fj,oct}/new4):
#   all.sh /tmp/tk1125-fwd/lots /tmp/tk1125-fwd/run "2151.579 1163.25 69.370" "910.71 453.25 71.01"
set -euo pipefail
export LC_ALL=C
A=$1; P=$2; GATE_FJ=$3; GATE_OCT=$4
LOOK=${LOOK:-/data/tk1125/forward/alpha-look}
NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a; N=/data/tk1125/newdays; TICKS=/data/p42-tk599/tick-store
mkdir -p $P/out
walk_range() {
  local R=$1 s S W; s=$(date +%s); S=$A/$R; W=$P/work/$R; mkdir -p $W
  (cd $S && $NEW book walk --beyond-after --fills in/p0/fills.tsv in/p500/fills.tsv in/p250/fills.tsv in/p750/fills.tsv --store store \
    --stored-only --stop-at 0,1,4,8,16,28,36,108,116,132,508,516 --ticks $TICKS \
    --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" --grid-mo 0:125,250:187,500:0,750:62 --threads 2 \
    --out $P/walk-$R.tsv > $P/walk-$R.summary 2> $P/walk-$R.err) || { tail -20 $P/walk-$R.err; exit 1; }
  ln -sfn $S/sn $W/sn; ln -sfn $S/store $W/store; ln -sfn $P/walk-$R.tsv $W/walk.tsv
  if [ -f $S/walk.tsv ]; then
    cols() { awk -F'\t' 'BEGIN{n=split("cell phase coin sd t_in_ms how p_out s4_t_ms s4_real_bps s108_t_ms s108_real_bps s116_t_ms s116_real_bps",k," ")}
      NR==1{for(i=1;i<=NF;i++) h[$i]=i; next} $h["cell"] ~ /^(3404|3408|7101|7108)$/ {o=""; for(j=1;j<=n;j++) o=o $(h[k[j]]) "|"; print o}' $1 | sort | md5sum | cut -c1-32; }
    [ "$(cols $S/walk.tsv)" = "$(cols $P/walk-$R.tsv)" ] || { echo "STOP: the $R walk differs from the pass's own on the cells read"; exit 1; }
  fi
  echo "wall $R walk $(( $(date +%s) - s )) s"
}
# the two ranges walk beside each other; `wait` by pid, so that a failed walk stops the run
walk_range oct & oct=$!
walk_range fj & fj=$!
wait $oct
wait $fj
# the range order matters: the later range carries the steps the earlier one ended under
s=$(date +%s)
$LOOK assembly --forward --flights 4 --threads 3 --out $P/out \
  --range $N/2026-02-01_2026-07-31 2026-02-01 2026-07-31 $P/work/fj $GATE_FJ \
  --range $N/2026-10-01_2026-12-18-warm 2026-10-01 2026-12-18 $P/work/oct $GATE_OCT
echo "wall read $(( $(date +%s) - s )) s"
echo DONE
