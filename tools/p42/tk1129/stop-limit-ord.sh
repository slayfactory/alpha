#!/bin/bash
# Glue (nothing rests on it: it only runs the Rust readers or lays out their rows): the ordinary order with every size x K (K > 1) - what fall and $ it has
set -euo pipefail
export LC_ALL=C
cd /root/tk1129-stop
# r2.sh = stop-limit-r2.sh on srv; run as: xargs -P 4 -n 3 bash ord.sh < list ("door span size_k")
eval "$(sed -n "/^ROWS=/p;/^files()/,/^}/p;/^row()/,/^}/p" r2.sh)"
door=$1; sp=$2; k=$3; n=ord-$door-k$k
d=eq/$n.$sp; ./xsplit scale s1/m-$door-x8 $k $d; row $n $d $sp ge
awk -F"\t" -v h="$door $sp $k" "\$1==\"row\"&&\$4==\"all\"{print h, \$7, \$9, \$10, \$12}" ge/$n.$sp.tsv > eq-steps/$n.$sp.ord
