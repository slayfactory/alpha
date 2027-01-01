#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/stop-limit.md` «Form A», srv, nothing rests on it: `xstop join` (the forms), `alpha-rows`
# (deals them), `xstop ratio` (the order made larger to the same fall). Writes join-r2.tsv, join-curve.tsv, join-ratio.tsv.
# Needs the arms of `stop-limit.sh rows`, moments.tsv of `xcrowd` and eq-steps/ of stop-limit-eq.sh (the smaller sizes).
set -euo pipefail
export LC_ALL=C
W=/root/tk1129-stop; cd $W
export ROWS=/dev/shm/tk1125-dec31/bin/alpha-rows
MOMENTS=/root/tk1129-xq/moments.tsv
rm -rf j j7 jr; mkdir -p jr
for a in "j 11" "j7 7"; do
  set -- $a
  ./xjoin join $1 $MOMENTS s1/m-4-x8 s1/m-11-x8 r2/r-19-$2-1-4-a-x8 r2/r-19-$2-1-11-a-x8 1
done
# <name> <dir> <span> <month left out, or ->
deal() {
  local files
  case $3 in
    feb-jul) files=$(ls $2/lots-2026-0[2-7]-*.tsv.zst) ;;
    oct-18dec) files=$(ls $2/lots-2026-1[01]-*.tsv.zst $2/lots-2026-12-01_*.tsv.zst) ;;
  esac
  [ $4 = - ] || files=$(echo "$files" | grep -v "lots-2026-$4-")
  echo "$1: v4 road=4" > jr/$1.$3.rows
  nice -n 10 $ROWS --threads 1 --extra --one-deposit --rows jr/$1.$3.rows $files > jr/$1.$3.tsv 2> jr/$1.$3.err
}
export -f deal
{
  for s in feb-jul oct-18dec; do
    for f in ord ord125 ord15 ord2 ord4 s2 A B A15 f11-A; do echo "$f j/$f $s -"; done
    echo "A7 j7/A $s -"
  done
  for m in 02 03 04 05 06 07; do echo "A-no$m j/A feb-jul $m"; echo "ord15-no$m j/ord15 feb-jul $m"; done
} | xargs -P 6 -n 4 bash -c 'deal $0 $1 $2 $3'
# name span side lots usd fall rr
rows() { awk -F"\t" -v a="$1" -v s=$2 '$1=="row"{printf "%s\t%s\t%s\t%d\t%.1f\t%.2f\t%.2f\n",a,s,$4,$12,$10,$7,$9}' $3; }
{
  printf "arm\tspan\tside\tlots\tusd\tfall\trr\n"
  for s in feb-jul oct-18dec; do for f in ord ord125 ord15 ord2 ord4 s2 A B A15 A7; do rows crowd/$f $s jr/$f.$s.tsv; done; rows 11/f11-A $s jr/f11-A.$s.tsv; done
  for m in 02 03 04 05 06 07; do for f in A ord15; do rows crowd/$f-no$m feb-jul jr/$f-no$m.feb-jul.tsv; done; done
  # the send-ahead of the page made smaller (x k of eq-steps: "k fall rr usd") and at its size
  for k in 0.2437 0.4012 0.8250; do awk -v k=$k '$1==k{printf "11/x%s\tfeb-jul\tall\t0\t%s\t%s\t%s\n",k,$4,$2,$3}' eq-steps/r-19-11-1-11-a.feb-jul; done
  awk -F"\t" '$1=="r-19-11-1-11-a"&&$2=="feb-jul"{print}' rows-r2.tsv | sed "s#^r-19-11-1-11-a#11/x1#"
} > join-r2.tsv
{
  cat ord-curve.head ord-curve.tsv | tr " " "\t"
  for s in feb-jul oct-18dec; do for f in "ord 1" "ord125 1.25" "ord15 1.5" "ord2 2" "ord4 4"; do set -- $f; awk -F"\t" -v h="crowd\t$s\t$2" '$1=="row"&&$4=="all"{printf "%s\t%.2f\t%.2f\t%.1f\t%d\n",h,$7,$9,$10,$12}' jr/$1.$s.tsv; done; done
} > join-curve.tsv
./xjoin ratio join-curve.tsv join-r2.tsv join-ratio.tsv
# the page's 216 cells again, and the means the form was chosen by
./xjoin ratio join-curve.tsv rows-r2.tsv equal-fall-rust.tsv
echo DONE
