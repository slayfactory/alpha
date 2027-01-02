#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/queue-exact.md`, srv: the exact (11,8) lots of the months that are done beside the stored (4,4),
# (8,8) and (11,8)-low lots of the same days, every set dealt the same way by `alpha-rows` (one deposit over the months asked; no
# lot filled after 29.12, where the stored 8 ms tables end). usage: queue-exact-compare.sh <name> <YYYY-MM>...
set -euo pipefail
export LC_ALL=C
W=/root/tk1129-xq2; cd $W; name=$1; shift
T=/tmp/tk1125-rl/tables; DD=/tmp/tk1125-dset; O=$W/cmp/$name
rm -rf $O; mkdir -p $O/exact $O/s4 $O/s8
spans=; for m in "$@"; do a=$(date -u -d $m-01 +%s)000; b=$(date -u -d "$m-01 +1 month" +%s)000; spans="$spans $a:$b"; done
end=$(date -u -d ${END:-2026-12-30} +%s)000
cut_to() { # <table in> <table out>: the header lines, then the lots filled inside the months asked
  zstdcat $1 | awk -F'\t' -v spans="$spans" -v end=$end 'BEGIN{n=split(spans,s," ")} NR<=3{print; next} $7+0<end{for(i=1;i<=n;i++){split(s[i],x,":"); if($7+0>=x[1] && $7+0<x[2]){print; next}}}' > $2.tmp
  if [ $(wc -l < $2.tmp) -gt 3 ]; then zstd -q -f $2.tmp -o $2; fi
  rm -f $2.tmp
}
for f in $W/*/t/e11x8/lots-*.tsv.zst; do cut_to $f $O/exact/${f##*/}; done
for f in $T/lots-*-4ms.tsv.zst; do cut_to $f $O/s4/${f##*/}; done
for f in $T/lots-*-8ms.tsv.zst; do cut_to $f $O/s8/${f##*/}; done
B="--blows $DD/fj/v --blows $DD/oct/v --blows /tmp/tk1125-rl/dd/as/v --blows /dev/shm/tk1125-day31/rows/dd/dec/v"
deal() { # <set> <row name> <row spec>
  printf 'V %s: %s\n' "$2" "$3" > $O/$2.rows
  /dev/shm/tk1125-dec31/bin/alpha-rows --threads 4 --extra --one-deposit $B --rows $O/$2.rows $O/$1/lots-*.tsv.zst > $O/$2.tsv 2> $O/$2.err || { tail -5 $O/$2.err; return 1; }
}
deal s4 4x4 "v4 road=4"
deal s8 8x8 "v4 road=8"
deal s8 11x8low "v4 road=8 first=3"
deal exact 11x8exact "v4 road=8"
echo "months $*"
for r in 4x4 11x8low 11x8exact 8x8; do grep -E '^(row|month)' $O/$r.tsv | cut -f1,3,4,5,7,9,10,12; done
