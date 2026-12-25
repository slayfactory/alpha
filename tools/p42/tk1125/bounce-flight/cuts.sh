#!/bin/bash
# Glue: TK-1125 H-582 (`kb/task/TK-1125/bounce-flight.md`): `book hold` again over read.sh's walked lots, (a) without the evening 23.10 19:55 -
# 24.10 01:30 UTC, (b) without each row's three best coins (by $ of its granted lots, per set; the 2 % row loses the same coins). Keeps the
# rows of side `all`: cuts.tsv = cut, flight, then a row of `hold-rows.tsv`. Computes nothing but the pick of the coins.
# systemd-run --unit=tk1125-bounce-flight-cuts --collect -p MemoryMax=40G -p EnvironmentFile=/root/.chft.env bash /data/tk1125/bounce-flight/cuts.sh
set -eu
P=/data/tk1125/bounce-flight; W=/dev/shm/tk1125-bounce-flight; C=$W/cuts
BIN=$P/alpha-wickentry
# 23 Oct 2026 19:55 and 24 Oct 01:30 UTC, ms
EVE_A=$((20749 * 86400000 + 71700000)); EVE_B=$((20750 * 86400000 + 5400000))
rm -rf $C; mkdir -p $C/rows
# $1 flight, $2 cut name, $3 awk condition of a walk row to keep (col c[...]), $4 space list of coins to drop
one() {
  d=$1; n=$2; O=$C/$d-$n; mkdir -p $O
  # a best-three cut reads its own row and the 2 % row alone (the reader takes about 6 GB with all five)
  rows="b200:1504 b050:3001 b100:3002 b150:3003 b300:3004"
  if [ $n != eve ]; then k=${n#*-}; rows="b200:1504"; case $k in b050) rows="$rows b050:3001";; b100) rows="$rows b100:3002";; b150) rows="$rows b150:3003";; b300) rows="$rows b300:3004";; esac; fi
  cells=""; ids=""
  for x in $rows; do cells="$cells --cell ${x%:*}:$d:${x#*:}"; ids="$ids ${x#*:}"; done
  awk -F'\t' -v a=$EVE_A -v b=$EVE_B -v how="$3" -v drop="$4" -v ids="$ids" '
    BEGIN{m=split(drop, q, " "); for(i=1;i<=m;i++) no[q[i]]=1; m=split(ids, q, " "); for(i=1;i<=m;i++) keep[q[i]]=1}
    NR==1{for(i=1;i<=NF;i++) c[$i]=i; print; next}
    { t=$(c["t_in_ms"])+0; if(how=="eve" && t>=a && t<=b) next; if($(c["coin"]) in no || !($(c["cell"]) in keep)) next; print }' $W/read/f$d/walk.tsv > $O/walk.tsv
  $BIN book hold --run $W/sn$d/p0 $W/sn$d/p500 $W/sn$d/p250 $W/sn$d/p750 --walk $O/walk.tsv --days /data/tk1125/blow-elsewhere/days.tsv --threads 1 --out $O/tables \
    $cells > $O/hold.log 2> $O/hold.err || { tail -3 $O/hold.err; return 1; }
  rm $O/walk.tsv
}
jobs=""
for d in 2 4 8 12 20; do
  G=$W/read/f$d/tables/hold-granted.tsv
  echo "$d eve eve -" >> $C/list
  for s in fine all; do
    for k in b050 b100 b150 b200 b300; do
      coins=$(awk -F'\t' -v s=$s -v k=$k 'NR==1{for(i=1;i<=NF;i++) c[$i]=i; next} $(c["set"])==s && $(c["kind"])==k{u[$(c["coin"])]+=$(c["usd"])} END{for(x in u) print u[x] "\t" x}' $G | sort -t"$(printf '\t')" -k1,1gr | head -3 | cut -f2 | tr '\n' ',')
      echo "$d $s-$k coins ${coins%,}" >> $C/list
    done
  done
done
export -f one; export P W C BIN EVE_A EVE_B
xargs -P 5 -n 4 bash -c 'set -eu; drop=$(echo "$3" | tr "," " "); [ "$drop" = - ] && drop=""; one "$0" "$1" "$2" "$drop"' < $C/list
while read -r d n how coins; do
  t=$C/$d-$n/tables/hold-rows.tsv
  if [ $n = eve ]; then
    awk -F'\t' -v n=$n -v d=$d 'BEGIN{OFS="\t"} NR>1 && $2=="all"{print n, d, "-", $0}' $t
  else
    s=${n%-*}; k=${n#*-}
    awk -F'\t' -v s=$s -v k=$k -v d=$d -v coins="$coins" 'BEGIN{OFS="\t"} NR>1 && $1==s && $2=="all" && ($3==k || $3=="b200"){print "best3-" k, d, coins, $0}' $t
  fi
done < $C/list > $P/cuts.tsv
wc -l $P/cuts.tsv
echo DONE
