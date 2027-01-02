#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/money-by-ms.md`, srv: `xdoor money` one month a piece over the engine's stored lot tables at 3 / 4 /
# 11 ms and the stored tick tapes (no engine pass), every scenario dealt by `alpha-rows` (one deposit, launch brake) for version 4,
# C and the sticks alone. Computes nothing itself.
# usage: money-by-ms.sh run [calm,crowd,prints] | rows [calm,crowd,prints]      (round 3's door: 4,11,294; a re-fit: one command
#        `money-by-ms.sh run 5,13,250 && money-by-ms.sh rows 5,13,250`)
#        A door may end in `:name,name` to count those scenarios only: `run 4,11,294:near10,near20` (the nearer price).
#        engine <door> <ctl door> <arm...>: the arms of <door> by the engine's exits (`xdoor anchor`, ctl-* of <ctl door>),
#        dealt into money/engine-<door>/rows.tsv.
set -euo pipefail
export LC_ALL=C
W=/root/tk1129-xq2; DOOR=${2:-4,11,294}; MONEY=${MONEY:-$W/money}; O=$MONEY/$DOOR; K=$W/r2/keep; X=${X:-$W/xdoor.money}
T=/dev/shm/tk1125-day31/rows/tables; T3=/dev/shm/tk1129-queues/tables
STORE=/data/p42-tk599/tick-store,/dev/shm/tk1125-day29/store,/dev/shm/tk1125-day31/store

# piece <month> <first epoch day> <last> [kept exact 11 ms pass]
piece() {
  local m=$1 first=$2 last=$3 tag=${4:-}
  [ -f $O/p$m/done ] && return 0
  rm -rf $O/p$m; mkdir -p $O/p$m
  local exact=()
  if [ -n "$tag" ]; then exact=($K/$tag/t/w20/lots-*.tsv.zst); fi
  local t0=$SECONDS
  $X money $O/p$m $first $last ${THREADS:-6} /root/tk1129-xq/ent/symbols.txt $STORE /dev/shm/tk1125-day31/site-new/4/root/lots.tsv $DOOR \
    $T3/lots-*-3ms.tsv.zst -- $T/lots-*-4ms.tsv.zst -- "${exact[@]}"
  touch $O/p$m/done
  echo "piece $m $((SECONDS - t0)) s"
}

# PAR months side by side (1)
run() {
  mkdir -p $O
  local m args
  while read -r m args; do
    piece $m $args < /dev/null &
    while [ "$(jobs -rp | wc -l)" -ge ${PAR:-1} ]; do wait -n; done
  done <<'EOF'
02 20485 20512 fj-2026-02
03 20513 20543 fj-2026-03
04 20544 20573 fj-2026-04
05 20574 20604 fj-2026-05
06 20605 20634 fj-2026-06
07 20635 20665 fj-2026-07
08 20666 20696
09 20697 20726
10 20727 20757 oct-2026-10
11 20758 20787 oct-2026-11
12a 20788 20805 oct-2026-12
12b 20806 20818
EOF
  wait
  for m in 02 03 04 05 06 07 08 09 10 11 12a 12b; do [ -f $O/p$m/done ] || { echo "no piece $m"; exit 1; }; done
}

# deal <span> <arm> <pieces...>
deal() {
  local span=$1 a=$2; shift 2
  local d=$O/rows/$span; mkdir -p $d
  local files=""
  for p in "$@"; do files="$files $(ls $O/p$p/$a/lots-*.tsv.zst 2>/dev/null || true)"; done
  local row='v4 road=4'
  case $a in *-c | *-sticks) row='d4 life=40 caps=300 room=500 road=4' ;; esac
  printf 'V %s: %s\n' $a "$row" > $d/$a.rows
  # the 3 ms tables end on 29 December: the row and its base without the two days
  case $a in ms3-lim-* | hm-lim-*) printf 'V %s to-29: %s cut=2026-12-30,2026-12-31\n' $a "$row" >> $d/$a.rows ;; esac
  /dev/shm/tk1125-dec31/bin/alpha-rows --threads 2 --extra --one-deposit --rows $d/$a.rows $files > $d/$a.tsv 2> $d/$a.err
}

rows() {
  rm -rf $O/rows; mkdir -p $O/rows
  local arms; arms=$(ls -d $O/p*/*/ | xargs -n1 basename | sort -u)
  for a in $arms; do
    for span in year feb-jul oct-18dec; do
      case $span in
        year) set -- 02 03 04 05 06 07 08 09 10 11 12a 12b ;;
        feb-jul) set -- 02 03 04 05 06 07 ;;
        oct-18dec) set -- 10 11 12a ;;
      esac
      deal $span $a "$@" &
      while [ "$(jobs -rp | wc -l)" -ge 4 ]; do wait -n; done
    done
  done
  wait
  printf 'span\tarm\tkind\tside\tmonth\tfall_pct\trisk_reward\tusd\tlots\twon_pct\n' > $O/rows.tsv
  for a in $arms; do
    for span in year feb-jul oct-18dec; do
      local f=$O/rows/$span/$a.tsv
      [ -s $f ] || { echo "no row $span $a"; tail -5 $O/rows/$span/$a.err; exit 1; }
      awk -F'\t' -v s=$span -v a=$a 'BEGIN{OFS="\t"} $1=="row" || $1=="month"{n = index($3, " to-29") ? a "+to29" : a; print s, n, $1, $4, $5, $7, $9, $10, $12, $13}' $f >> $O/rows.tsv
    done
  done
  if ls $O/p*/count-*.tsv > /dev/null 2>&1; then $X money-count $O/p*/count-*.tsv > $O/count.tsv; fi
}

engine() {
  local src=$MONEY/$1 ctl=$MONEY/$2; shift 2
  O=$MONEY/engine-${src##*/}
  mkdir -p $O
  $X anchor $ctl $src $O "$@" > $O/anchor.log
  rows
}

cmd=$1; shift
if [ $cmd = engine ]; then engine "$@"; else $cmd "$@"; fi
