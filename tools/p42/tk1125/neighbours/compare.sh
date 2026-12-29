#!/bin/bash
# Glue: TK-1125 item 1 (`kb/task/TK-1125/neighbours.md`): the rows of February alone against the stored version 4, line by line.
# Equality of stored text only; computes nothing.   usage: compare.sh (on srv, after `chain.sh feb feb` and `stored.sh`)
set -euo pipefail
export LC_ALL=C
T=/dev/shm/tk1125-tops; ST=/tmp/tk1125-po/fj/new4; F=$T/feb/feb/ms4; O=$T/feb/compare; END=1772323200000 HALF=1772321400000
mkdir -p $O
# `pick <file> <cell> <time column> <columns...>`: the named columns of the cell's rows before 1 March
pick() {
  awk -F'\t' -v c=$2 -v tc=$3 -v want="${*:4}" -v end=$END 'BEGIN{OFS="\t"; n=split(want,w," ")}
    FNR==1{for(i=1;i<=NF;i++) h[$i]=i; for(k=1;k<=n;k++) if(!(w[k] in h)){print "no column " w[k] > "/dev/stderr"; exit 1}; next}
    $h["cell"]==c && $h[tc]<end {line=$h[w[1]]; for(k=2;k<=n;k++) line=line OFS $h[w[k]]; print line}' $1
}
two() { # <name> <stored sorted> <february sorted>
  local a=$(wc -l < $2) b=$(wc -l < $3) os of
  os=$(comm -23 $2 $3 | wc -l); of=$(comm -13 $2 $3 | wc -l)
  echo "$1: stored $a, february alone $b, equal $((a - os)), only stored $os, only february $of"
  comm -23 $2 $3 | sed 's/^/stored\t/' > $O/$1.diff; comm -13 $2 $3 | sed 's/^/feb\t/' >> $O/$1.diff
}
for c in 7101 1504; do
  : > $O/a; : > $O/b; : > $O/oa; : > $O/ob
  for p in 0 500 250 750; do
    for side in a:$ST b:$F; do
      pick ${side#*:}/sn/p$p/fills.tsv $c t_in_ms phase coin sd lot rung t_in_ms p_in level centre t_out_ms p_out how net_bps net_usd >> $O/${side%%:*}
      pick ${side#*:}/sn/p$p/blow-orders.tsv $c t_blow_ms phase coin sd rung t_blow_ms t_order_ms t_gone_ms gone price ref_price extreme rejected >> $O/o${side%%:*}
    done
  done
  sort $O/a -o $O/a; sort $O/b -o $O/b; sort $O/oa -o $O/oa; sort $O/ob -o $O/ob
  two fills-$c $O/a $O/b
  two orders-$c $O/oa $O/ob
  for side in a:$ST b:$F; do
    pick ${side#*:}/walk.tsv $c t_in_ms phase coin sd lot t_in_ms p_in t_out_ms p_out how notional_usd status real_px real_net_bps net_bps s4_t_ms s4_real_bps s108_t_ms s108_real_bps | sort > $O/w${side%%:*}
  done
  two walk-$c $O/wa $O/wb
done
# the reader's lots of version 4 (size, take, money); the stored dump is of February - July, cut here at 1 March
for side in a:$T/stored/fj b:$F/read-7101; do
  awk -F'\t' -v end=$END 'NR>1 && $5<end' ${side#*:}/cell-lots.tsv | sort > $O/l${side%%:*}
  # the same without the money
  cut -f1-13 $O/l${side%%:*} > $O/n${side%%:*}
done
two lots-7101-no-money $O/na $O/nb
two lots-7101-all $O/la $O/lb
echo "money differs, by the walk status of the lot:"
awk -F'\t' '$1=="stored"{print $14}' $O/lots-7101-all.diff | sort | uniq -c
for f in $O/la $O/lb; do echo "lots sent in the last half hour of 28 February: $(awk -F'\t' -v h=$HALF '$4>=h' $f | wc -l)"; done
for f in $O/la $O/lb; do echo "lots of 1 February: $(awk -F'\t' '$5<1769990400000' $f | wc -l)"; done
