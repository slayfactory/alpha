#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/queue-exact.md` round 2, srv: every arm of the kept months dealt by `alpha-rows` (one deposit over the
# months asked), and the flying share of each. Computes nothing but the counts' sum. usage: queue-exact-r2-rows.sh <name> <tag>...
# ARMS = the arms' table directories (default: the entries, then the exchange's stop beside `w20` over the same months).
set -euo pipefail
export LC_ALL=C
W=/root/tk1129-xq2/r2; name=$1; shift
DD=/tmp/tk1125-dset; O=$W/rows/$name; rm -rf $O; mkdir -p $O
B="--blows $DD/fj/v --blows $DD/oct/v --blows /tmp/tk1125-rl/dd/as/v --blows /dev/shm/tk1125-day31/rows/dd/dec/v"
printf 'kind\tarm\tside\tmonth\tfall_pct\trisk_reward\tusd\tlots\n' > $O.tsv
if [ -z "${ARMS:-}" ]; then
  ARMS="w20 f20 w15 w10"
fi
for a in $ARMS; do
  files=$(for t in "$@"; do ls $W/keep/$t/t/$a/lots-*.tsv.zst; done)
  printf 'V %s: v4 road=8\n' $a > $O/$a.rows
  /dev/shm/tk1125-dec31/bin/alpha-rows --threads 4 --extra --one-deposit $B --rows $O/$a.rows $files > $O/$a.tsv 2> $O/$a.err || { tail -5 $O/$a.err; exit 1; }
  awk -F'\t' -v a=$a 'BEGIN{OFS="\t"} $1=="row" || $1=="month"{print $1, a, $4, $5, $7, $9, $10, $12}' $O/$a.tsv >> $O.tsv
done
# lots whose stick goes on past 1 %, by arm and side
for t in "$@"; do cat $W/keep/$t/flying.tsv; done | awk -F'\t' 'BEGIN{OFS="\t"} $1=="flying"{n=split($2,p,"/"); a=p[n-1]; lots[a OFS $3]+=$4; fly[a OFS $3]+=$5; lots[a OFS "all"]+=$4; fly[a OFS "all"]+=$5} END{for(k in lots) printf "%s\t%d\t%d\t%.1f\n", k, lots[k], fly[k], 100*fly[k]/lots[k]}' | sort > $O.flying.tsv
awk -F'\t' '$1=="row"' $O.tsv
cat $O.flying.tsv
