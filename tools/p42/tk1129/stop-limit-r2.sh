#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/stop-limit.md` «Round 2», srv: `alpha-rows` over the parts `xstop split` wrote (sp/) and over
# an arm's tables at the size that gives the ordinary order's fall (eq/, `xstop scale`). Computes no lot itself.
# usage: stop-limit-r2.sh parts [GLOB] | equal ARM...   (after `stop-limit.sh rows r2` of those arms on both spans)
set -euo pipefail
export LC_ALL=C
W=/root/tk1129-stop; cd $W
ROWS=/dev/shm/tk1125-dec31/bin/alpha-rows
files() { # <dir> <span>
  case $2 in
    feb-jul) ls $1/lots-2026-0[2-7]-*.tsv.zst ;;
    oct-18dec) ls $1/lots-2026-1[01]-*.tsv.zst $1/lots-2026-12-01_*.tsv.zst ;;
  esac
}
row() { # <name> <dir> <span> <out dir>
  echo "$1: v4 road=4" > $4/$1.$3.rows
  # a part with no lot has no row
  nice -n 10 $ROWS --threads 1 --extra --one-deposit --rows $4/$1.$3.rows $(files $2 $3) > $4/$1.$3.tsv 2> $4/$1.$3.err || true
}
# fall % and $ of a row file
got() { awk -F"\t" '$1=="row"&&$4=="all"{print $'"$2"'}' $1; }
case $1 in
  parts)
    mkdir -p gp
    export -f row files
    export ROWS
    for d in sp/${2:-*}/; do d=${d%/}; for sp in feb-jul oct-18dec; do echo "$(basename $d) $d $sp gp"; done; done \
      | xargs -P 2 -n 4 bash -c 'row $0 $1 $2 $3'
    ;;
  equal)
    shift
    mkdir -p eq ge
    for arm in "$@"; do
      p=(${arm//-/ }); door=${p[4]}
      for sp in feb-jul oct-18dec; do
        target=$(got g/m-$door-x8.$sp.tsv 7)
        # bisection: the fall is not linear in the size (smaller orders fit the deposit that were dropped, the brake moves)
        lo=0.05; hi=1.6; best=""; gap=1000
        for step in 1 2 3 4 5 6 7; do
          k=$(awk -v a=$lo -v b=$hi 'BEGIN{printf "%.4f", (a+b)/2}')
          d=eq/$arm.$sp.$step
          ./xsplit scale r2/$arm-x8 $k $d
          row $arm $d $sp ge
          fall=$(got ge/$arm.$sp.tsv 7)
          g=$(awk -v f=$fall -v t=$target 'BEGIN{printf "%.4f", (f>t)?f-t:t-f}')
          if awk -v g=$g -v m=$gap 'BEGIN{exit !(g<m)}'; then
            gap=$g; best="k $k\tfall $fall (target $target)\trr $(got ge/$arm.$sp.tsv 9)\tusd $(got ge/$arm.$sp.tsv 10)"
          fi
          if awk -v f=$fall -v t=$target 'BEGIN{exit !(f>t)}'; then hi=$k; else lo=$k; fi
        done
        printf "%s\t%s\t$best\tordinary %s\n" $arm $sp $(got g/m-$door-x8.$sp.tsv 10)
      done
    done
    ;;
esac
