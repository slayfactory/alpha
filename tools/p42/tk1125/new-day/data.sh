#!/bin/bash
# Glue: TK-1125 new-day chain, data: the archive's list of the new days, their aggTrades zips, their ticks in a link store beside the
# real one (the files the run before wrote for the days under `first` linked in). Computes nothing: `breakout store-fill` packs.
# usage (srv): data.sh <first> <last>
set -euo pipefail
. "$(dirname "$0")/env.sh"
base_links
W25=/data/tk1125/week1225; FILL=/data/tk855/bin/alpha-live.tk885
cd $W; mkdir -p dl; s=$(date +%s)
bash $GLUE/coverage.sh $F $L $W/cov
cut -f2 cov/archive.tsv | sort | uniq -c
prior=$PREV/cov/names.txt
comm -23 <(sort cov/names.txt) <(sort $prior) > new-names.txt
comm -13 <(sort cov/names.txt) <(sort $prior) > gone-names.txt
echo "names new since the run before: $(tr '\n' ' ' < new-names.txt)"; echo "gone: $(tr '\n' ' ' < gone-names.txt)"
awk -F'\t' '{print $1" "$2}' cov/archive.tsv > pairs.txt
rm -f dl.log
EXT_LOG=$W/dl.log bash $SRC/tools/p42/tk1125/ext_dl.sh dl pairs.txt $W/dl 32
n=$(wc -l < pairs.txt); ok=$(grep -c '^OK' dl.log || true)
echo "asked $n ok $ok, download $(( $(date +%s) - s )) s, $(du -sh dl | cut -f1)"
awk '$1=="OK"{print $2" "$3}' dl.log | sort -u > ok.txt
[ "$(wc -l < ok.txt)" = "$n" ] || { grep -v '^OK' dl.log | head; echo "STOP: not every file"; exit 1; }
rm -rf store; cp -as $TICKS store
# the days between the real store and `first`: the files the run before wrote (its links to the real store are not taken again)
(cd $PREV/store && find . \( -type f -o -lname '/dev/shm/*' \) -name '*.tk') | while read -r f; do
  day=${f%.tk}; day=${day: -10}
  [[ $day < $F ]] || continue
  mkdir -p store/$(dirname "$f"); ln -sfn $PREV/store/${f#./} store/${f#./}
done
before=$(date -u -d "$F -1 day" +%F)
k=$(find store -name "*-$before.tk" | wc -l); echo "store files of $before: $k"
[ "$k" -ge 300 ] || { echo "STOP: the day before the first new one is not in the store"; exit 1; }
lock
P42_T0=$F $FILL breakout store-fill --trades $W/dl --store $W/store --threads 6 --min-free-gb 3 --report $W/fill-report > fill.log 2>&1 || { tail -5 fill.log; exit 1; }
unlock
w=0; while read -r a b; do [ -f store/$a/$a-$b.tk ] && [ ! -L store/$a/$a-$b.tk ] && w=$((w+1)); done < pairs.txt
echo "store files $w of $n"
[ "$w" = "$n" ] || { tail -8 fill.log; echo "STOP: store short"; exit 1; }
rm -rf dl
du -sh store; wall data
