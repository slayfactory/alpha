#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/late-exits.md`, srv: `xdoor late` one month a piece over round 3's inputs (the engine's stored lot
# tables and the stored tick tapes, no engine pass), every arm dealt by `alpha-rows` (one deposit, launch brake) and the control
# against round 3's own lot tables. Computes nothing itself. usage: late-exits.sh run|rows
set -euo pipefail
export LC_ALL=C
W=/root/tk1129-xq2; O=$W/late; K=$W/r2/keep; X=${X:-/dev/shm/tk1125-dec31/tgt/release/xdoor}
T=/dev/shm/tk1125-day31/rows/tables; DD=/tmp/tk1125-dset
B="--blows $DD/fj/v --blows $DD/oct/v --blows /tmp/tk1125-rl/dd/as/v --blows /dev/shm/tk1125-day31/rows/dd/dec/v"
STORE=/data/p42-tk599/tick-store,/dev/shm/tk1125-day29/store,/dev/shm/tk1125-day31/store

# piece <month> <first epoch day> <last> [kept exact 11 ms pass]
piece() {
  local m=$1 first=$2 last=$3 tag=${4:-}
  [ -f $O/p$m/done ] && return 0
  rm -rf $O/p$m; mkdir -p $O/p$m
  local exact=()
  if [ -n "$tag" ]; then exact=($K/$tag/t/w20/lots-*.tsv.zst); fi
  local t0=$SECONDS
  $X late $O/p$m $first $last 6 /root/tk1129-xq/ent/symbols.txt $STORE /dev/shm/tk1125-day31/site-new/4/root/lots.tsv $T/lots-*-4ms.tsv.zst -- "${exact[@]}"
  touch $O/p$m/done
  echo "piece $m $((SECONDS - t0)) s"
}

run() {
  mkdir -p $O
  piece 02 20485 20512 fj-2026-02
  piece 03 20513 20543 fj-2026-03
  piece 04 20544 20573 fj-2026-04
  piece 05 20574 20604 fj-2026-05
  piece 06 20605 20634 fj-2026-06
  piece 07 20635 20665 fj-2026-07
  piece 08 20666 20696
  piece 09 20697 20726
  piece 10 20727 20757 oct-2026-10
  piece 11 20758 20787 oct-2026-11
  piece 12a 20788 20805 oct-2026-12
  piece 12b 20806 20818
}

# deal <span> <arm> <pieces...>
deal() {
  local span=$1 a=$2; shift 2
  local d=$O/rows/$span; mkdir -p $d
  local files=""
  for p in "$@"; do files="$files $(ls $O/p$p/$a/lots-*.tsv.zst 2>/dev/null || true)"; done
  printf 'V %s: v4 road=4\n' $a > $d/$a.rows
  /dev/shm/tk1125-dec31/bin/alpha-rows --threads 2 --extra --one-deposit $B --rows $d/$a.rows $files > $d/$a.tsv 2> $d/$a.err
}

rows() {
  rm -rf $O/rows; mkdir -p $O/rows
  local arms; arms=$(ls -d $O/p02/*/ | xargs -n1 basename)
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
  printf 'span\tarm\tkind\tside\tmonth\tfall_pct\trisk_reward\tusd\tlots\n' > $O/rows.tsv
  for a in $arms; do
    for span in year feb-jul oct-18dec; do
      local f=$O/rows/$span/$a.tsv
      [ -s $f ] || { echo "no row $span $a"; tail -5 $O/rows/$span/$a.err; exit 1; }
      awk -F'\t' -v s=$span -v a=$a 'BEGIN{OFS="\t"} $1=="row" || $1=="month"{print s, a, $1, $4, $5, $7, $9, $10, $12}' $f >> $O/rows.tsv
    done
  done
  $X late-sum $O/p*/late-*.tsv > $O/sum.tsv
  # the control: `own0` / `ex0` against round 3's `own` / `rules`, line by line
  for pair in own0:h-own ex0:h-rules; do
    for f in $O/p*/${pair%:*}/lots-*.tsv.zst; do
      p=$(basename $(dirname $(dirname $f)))
      g=$W/door/$p/${pair#*:}/$(basename $f)
      printf '%s\t%s\tlines %s\tonly mine %s\tonly round 3 %s\n' ${pair%:*} $p $(zstd -dc $f | tail -n +4 | wc -l) \
        $(comm -23 <(zstd -dc $f | tail -n +4 | sort) <(zstd -dc $g | tail -n +4 | sort) | wc -l) \
        $(comm -13 <(zstd -dc $f | tail -n +4 | sort) <(zstd -dc $g | tail -n +4 | sort) | wc -l)
    done
  done > $O/control.tsv
}

"$@"
