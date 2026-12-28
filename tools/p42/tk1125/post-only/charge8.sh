# 8 ms new lots + the 4 ms live cell 1504 of the same (new) rule: the reader charges an exit without a book from cell 1504 (fastturn/load.rs)
set -euo pipefail
export LC_ALL=C
W=/tmp/tk1125-po
for R in fj oct; do
  A=$W/$R/new4; B=$W/$R/new8; C=$W/$R/new8c
  rm -rf $C; mkdir -p $C; cp -a $B/sn $C/sn; ln -s $B/store $C/store
  for p in 0 500 250 750; do
    for f in $C/sn/p$p/*.tsv; do
      n=${f##*/}
      at=$(head -1 $f | awk -F"\t" "{for(i=1;i<=NF;i++) if(\$i==\"cell\"){print i; exit}}"); at=${at:-1}
      [ "$(head -1 $f)" = "$(head -1 $A/sn/p$p/$n)" ] || { echo "header differs $R p$p $n"; exit 1; }
      awk -F"\t" -v c=$at "NR>1 && \$c==1504" $A/sn/p$p/$n >> $f
    done
  done
  [ "$(head -1 $B/walk.tsv)" = "$(head -1 $A/walk.tsv)" ] || { echo "walk header differs $R"; exit 1; }
  cp $B/walk.tsv $C/walk.tsv; awk -F"\t" "NR==1{for(i=1;i<=NF;i++) if(\$i==\"cell\") c=i; next} \$c==1504" $A/walk.tsv >> $C/walk.tsv
  echo "$R lots 1504 $(awk -F"\t" "\$1==1504" $C/sn/p0/fills.tsv | wc -l) walk rows $(wc -l < $B/walk.tsv) -> $(wc -l < $C/walk.tsv)"
done
sed "s#/new\$F 0 0 0#/new\${F}c 0 0 0#g" $W/versions.sh > $W/versions8.sh
