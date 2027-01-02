#!/bin/bash
# Glue: TK-1129 H-666 `kb/task/TK-1129/entry-early.md` (PS-1585), srv: `xdoor money` one month a piece with the cells of the
# entry's way back and distance, months side by side, every cell dealt by `alpha-rows` (one deposit, launch brake). Computes
# nothing itself. usage: entry-early.sh run | rows   (CELLS="e150d20" names other cells, e.g. the joint one, into W=...)
set -euo pipefail
export LC_ALL=C
W=${W:-/root/tk1129-early}; X=${X:-/root/tk1129-early/xdoor}; O=$W/money; K=/root/tk1129-xq2/r2/keep
T=/dev/shm/tk1125-day31/rows/tables; T3=/dev/shm/tk1129-queues/tables
STORE=/data/p42-tk599/tick-store,/dev/shm/tk1125-day29/store,/dev/shm/tk1125-day31/store
CELLS=${CELLS:-"e200d5 e175d5 e150d5 e125d5 e100d5 e200d10 e200d20 e200d30"}
NAMES=stop,stop6
for c in $CELLS; do NAMES=$NAMES,$c,${c}w6; done
DOOR=4,11,294:$NAMES

# piece <month> <first epoch day> <last> [kept exact 11 ms pass]
piece() {
  local m=$1 first=$2 last=$3 tag=${4:-}
  [ -f $O/p$m/done ] && return 0
  rm -rf $O/p$m; mkdir -p $O/p$m
  local exact=()
  if [ -n "$tag" ]; then exact=($K/$tag/t/w20/lots-*.tsv.zst); fi
  local t0=$SECONDS
  $X money $O/p$m $first $last ${THREADS:-3} /root/tk1129-xq/ent/symbols.txt $STORE /dev/shm/tk1125-day31/site-new/4/root/lots.tsv $DOOR \
    $T3/lots-*-3ms.tsv.zst -- $T/lots-*-4ms.tsv.zst -- "${exact[@]}"
  touch $O/p$m/done
  echo "piece $m $((SECONDS - t0)) s"
}

run() {
  mkdir -p $O
  local m args t0=$SECONDS
  while read -r m args; do
    piece $m $args < /dev/null &
    while [ "$(jobs -rp | wc -l)" -ge ${PAR:-2} ]; do wait -n; done
  done <<'MONTHS'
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
MONTHS
  wait
  for m in 02 03 04 05 06 07 08 09 10 11 12a 12b; do [ -f $O/p$m/done ] || { echo "piece $m failed"; exit 1; }; done
  echo "run $((SECONDS - t0)) s"
}

# one set of lots over the months of a span
deal() {
  local span=$1 a=$2 p files=""; shift 2
  local d=$O/rows/$span; mkdir -p $d
  for p in "$@"; do files="$files $(ls $O/p$p/$a/lots-*.tsv.zst 2>/dev/null || true)"; done
  printf 'V %s: v4 road=4\n' $a > $d/$a.rows
  /dev/shm/tk1125-dec31/bin/alpha-rows --threads 2 --extra --one-deposit --rows $d/$a.rows $files > $d/$a.tsv 2> $d/$a.err
}

rows() {
  rm -rf $O/rows; mkdir -p $O/rows
  local arms="stop-lim-v4 stop6-lim-v4" c a span
  for c in $CELLS; do arms="$arms $c-lim-v4 ${c}w6-lim-v4"; done
  for a in $arms; do
    for span in year feb-jul oct-18dec late-dec; do
      case $span in
        year) set -- 02 03 04 05 06 07 08 09 10 11 12a 12b ;;
        feb-jul) set -- 02 03 04 05 06 07 ;;
        oct-18dec) set -- 10 11 12a ;;
        late-dec) set -- 12b ;;
      esac
      deal $span $a "$@" &
      while [ "$(jobs -rp | wc -l)" -ge 3 ]; do wait -n; done
    done
  done
  wait
  printf 'span\tarm\tkind\tside\tmonth\tfall_pct\trisk_reward\tusd\tlots\twon_pct\n' > $O/rows.tsv
  for a in $arms; do
    for span in year feb-jul oct-18dec late-dec; do
      local f=$O/rows/$span/$a.tsv
      [ -s $f ] || { echo "no row $span $a"; tail -5 $O/rows/$span/$a.err; exit 1; }
      awk -F'\t' -v s=$span -v a=$a 'BEGIN{OFS="\t"} $1=="row" || $1=="month"{print s, a, $1, $4, $5, $7, $9, $10, $12, $13}' $f >> $O/rows.tsv
    done
  done
  $X money-count $O/p*/count-*.tsv > $O/count.tsv
}

"$@"
