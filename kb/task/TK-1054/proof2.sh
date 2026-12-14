#!/bin/bash
# TK-1054 part 2 proof on srv (tag p2b = the build of tools/p42/tk1054/build-pgo.sh on the current master source, `--jobs` of part 1 inside).
# The TK-1052 campaign (batch a 9 cells + batch b 22 cells x 12 windows y01-y12: m01-m06 / wa / wb / wc are off srv since TK-1035, P42_XE of TK-1052) is run the old way (run52.sh x2, one engine call per batch x window) and with driver.sh (GROUP=batch / win); wall and cpu of each; diff -rq of every output file.
#   systemd-run --unit=tk1054-proof --collect -p MemoryMax=40G -p Nice=10 bash /data/tk1054/src-p2b/kb/task/TK-1054/proof2.sh chain      (srv; every run takes the engine lock itself, one at a time)
#   proof2.sh run <name> old|drv <plain|lto|pgo> <sigc dir> [GROUP JOBS THREADS]     one run;   proof2.sh cmp <ref name> <name>     byte comparison
# A sig-cache dir is shared by the runs of ONE binary (the cache key holds the binary hash): the first run on a dir is cold, the next ones warm.
set -uo pipefail
export PRIORITY=speed
T=p2b; B=/data/tk1054/$T/bin; P=${P:-/data/tk1054/proof3}; D=/data/tk1054/src-$T/tools/p42/tk1054
export P42_XE=/data/tk1052/r1/xe52.csv; export WINS="${WINS:-y01 y02 y03 y04 y05 y06 y07 y08 y09 y10 y11 y12}"; export OFFS="${OFFS-}" EMPTY=g0_empty
CA=/data/tk1052/r1/cells_a.txt; CB=/data/tk1052/r1/cells_b.txt
say() { echo "$(date -u +%FT%TZ) $*" | tee -a $P/proof.log; }
mkdir -p $P; printf 'a %s\nb %s\n' $CA $CB > $P/campaign.txt
run() {  # <name> <kind> <variant> <sigc> [GROUP JOBS THREADS]
  local n=$1 k=$2 v=$3 sc=$4 g=${5:-} j=${6:-} th=${7:-} tf=$P/$1.time
  rm -rf $P/$n; mkdir -p $P/$n; local L; L=$(cut -d' ' -f1 /proc/loadavg)
  if [ $k = old ]; then
    ( TIMEFORMAT='%R %U %S'; time ( for x in a b; do c=$([ $x = a ] && echo $CA || echo $CB); SIGC=$sc THREADS=8 bash /data/tk1052/code/run52.sh $B/alpha-$T-$v $c $P/$n/$x $P42_XE > /dev/null 2>&1 || echo "FAIL old $x" >&2; done ) ) 2> $tf
  else
    ( TIMEFORMAT='%R %U %S'; time ( SIGC=$sc GROUP=$g JOBS=$j THREADS=$th bash $D/driver.sh $B/alpha-$T-$v $P/campaign.txt $P/$n > $P/$n.out 2>&1 || echo "FAIL drv" >&2 ) ) 2> $tf
  fi
  read -r w u s < <(tail -1 $tf)
  say "RUN $n $k $v sigc=$(basename $sc) ${g:+GROUP=$g JOBS=$j THREADS=$th}: wall $w s, cpu $(awk -v u=$u -v s=$s 'BEGIN{printf "%.0f", u+s}') s ($(awk -v u=$u -v s=$s -v w=$w 'BEGIN{printf "%.0f", 100*(u+s)/(8*w)}') % of 8 cores), load1 before $L$(grep -q FAIL $tf && echo ' FAIL')"
}
cmpr() {  # <ref> <name>: every output file of batch a and b, logs excluded
  local x r=0
  for x in a b; do
    A=$P/$1/$x/run; C=$P/$2/$x/run
    diff -rq -x '*.log' $A $C > $P/diff-$1-$2-$x.txt && say "CMP $1 vs $2 batch $x: byte-equal ($(find $C -type f ! -name '*.log' | wc -l) files)" || { say "CMP $1 vs $2 batch $x: DIFF $(wc -l < $P/diff-$1-$2-$x.txt) lines"; r=1; }
  done; return $r
}
case ${1:-chain} in
  run) shift; run "$@" ;;
  cmp) shift; cmpr "$@" ;;
  chain)
    SP=$P/sc-plain; SG=$P/sc-pgo; SP2=$P/sc-plain2; rm -rf $SP $SG $SP2
    say "=== cold (first run on a fresh sig-cache dir)"
    run cold-old  old plain $SP
    run cold-winp drv plain $SP2 win 2 4
    run cold-winG drv pgo   $SG  win 2 4
    cmpr cold-old cold-winp; cmpr cold-old cold-winG
    for r in 1 2 3; do
      say "=== warm rep $r"
      run old$r   old plain $SP
      run bat$r   drv plain $SP batch 2 4
      run winp$r  drv plain $SP win 2 4
      run winG$r  drv pgo   $SG win 2 4
      run winG4$r drv pgo   $SG win 4 2
      for n in bat winp winG winG4; do cmpr cold-old $n$r; done; cmpr cold-old old$r
      [ $r != 1 ] && for n in old bat winp winG winG4; do rm -rf $P/$n$r; done
    done
    say "=== G-off gate: pgo + win vs the stored TK-1024 cell x_e25_cn byte for byte (windows with a reference)"
    OFFS=x_e25_cn WINS="y08 y09 y10 y11 y12" run gate-pgo drv pgo $SG win 2 4 ;;
esac
