#!/bin/bash
# Glue (nothing rests on it: it only runs the Rust readers or lays out their rows): equal-fall bisection of one arm on one span (r2.sh row/got), every step kept in eq-steps/
set -euo pipefail
export LC_ALL=C
cd /root/tk1129-stop
# r2.sh = stop-limit-r2.sh as copied to srv; run as: xargs -P 6 -n 2 bash eq.sh < list ("arm span")
eval "$(sed -n "/^ROWS=/p;/^files()/,/^}/p;/^row()/,/^}/p;/^got()/p" r2.sh)"
arm=$1; sp=$2
p=(${arm//-/ }); door=${p[4]}
target=$(got g/m-$door-x8.$sp.tsv 7)
: > eq-steps/$arm.$sp
lo=0.05; hi=1.6; best=""; gap=1000
for step in 1 2 3 4 5 6 7; do
  k=$(awk -v a=$lo -v b=$hi "BEGIN{printf \"%.4f\", (a+b)/2}")
  d=eq/$arm.$sp.$step
  ./xsplit scale r2/$arm-x8 $k $d
  row $arm $d $sp ge
  fall=$(got ge/$arm.$sp.tsv 7); rr=$(got ge/$arm.$sp.tsv 9); usd=$(got ge/$arm.$sp.tsv 10)
  echo "$k $fall $rr $usd" >> eq-steps/$arm.$sp
  g=$(awk -v f=$fall -v t=$target "BEGIN{printf \"%.4f\", (f>t)?f-t:t-f}")
  if awk -v g=$g -v m=$gap "BEGIN{exit !(g<m)}"; then gap=$g; best="$k $fall $target $rr $usd"; fi
  if awk -v f=$fall -v t=$target "BEGIN{exit !(f>t)}"; then hi=$k; else lo=$k; fi
done
echo "$arm $sp $best $(got g/m-$door-x8.$sp.tsv 10)" > eq-steps/$arm.$sp.best
