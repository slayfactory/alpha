#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/queue-exact.md` round 3, srv: builds `xdoor` from /root/tk1129-xq2/src, reads the year one month a
# piece, deals every arm by `alpha-rows` (one deposit, launch brake) and checks the control against `xstop s1`'s tables. Computes
# nothing itself. usage: queue-exact-door.sh build|run|rows
set -euo pipefail
export LC_ALL=C
W=/root/tk1129-xq2; O=$W/door; K=$W/r2/keep
T=/dev/shm/tk1125-day31/rows/tables; DD=/tmp/tk1125-dset; S1=/root/tk1129-stop/s1
B="--blows $DD/fj/v --blows $DD/oct/v --blows /tmp/tk1125-rl/dd/as/v --blows /dev/shm/tk1125-day31/rows/dd/dec/v"
STORE=/data/p42-tk599/tick-store,/dev/shm/tk1125-day29/store,/dev/shm/tk1125-day31/store
ARMS="own lim1 lim9 leg1 leg2 leg3 mkt1 rules nofire"

build() {
  export RUSTUP_HOME=/opt/rbuild/rustup CARGO_HOME=/opt/rbuild/cargo PATH=/opt/rbuild/cargo/bin:$PATH CARGO_INCREMENTAL=0 HOME=/root
  export CARGO_TARGET_DIR=/dev/shm/tk1125-dec31/tgt
  cd $W/src
  cargo build -j 4 --release -p alpha-looks --bin xdoor 2>&1 | grep -E '^(error|warning)|-->|Finished|\|' | head -60
  cp "$CARGO_TARGET_DIR/release/xdoor" $W/xdoor
}

# piece <month> <first epoch day> <last> [kept exact 11 ms pass]
piece() {
  local m=$1 first=$2 last=$3 tag=${4:-}
  [ -f $O/p$m/done ] && return 0
  rm -rf $O/p$m; mkdir -p $O/p$m
  local exact=()
  if [ -n "$tag" ]; then exact=($K/$tag/t/w20/lots-*.tsv.zst); fi
  local t0=$SECONDS
  $W/xdoor run $O/p$m $first $last 6 /root/tk1129-xq/ent/symbols.txt $STORE /dev/shm/tk1125-day31/site-new/4/root/lots.tsv $T/lots-*-4ms.tsv.zst -- "${exact[@]}"
  touch $O/p$m/done
  echo "piece $m $((SECONDS - t0)) s"
}

run() {
  mkdir -p $O
  piece 02 20485 20512 fj-2026-02
  piece 03 20513 20543 fj-2026-03
  piece 04 20544 20573 fj-2026-04
  piece 10 20727 20757 oct-2026-10
  piece 05 20574 20604 fj-2026-05
  piece 06 20605 20634 fj-2026-06
  piece 07 20635 20665 fj-2026-07
  piece 08 20666 20696
  piece 09 20697 20726
  piece 11 20758 20787 oct-2026-11
  piece 12a 20788 20805 oct-2026-12
  piece 12b 20806 20818
}

# deal <name> <set> <pieces...>
deal() {
  local name=$1 set=$2; shift 2
  local d=$O/rows/$name-$set; mkdir -p $d
  for a in $ARMS; do
    local files=""
    for p in "$@"; do files="$files $(ls $O/p$p/$set-$a/lots-*.tsv.zst)"; done
    printf 'V %s: v4 road=4\n' $a > $d/$a.rows
    /dev/shm/tk1125-dec31/bin/alpha-rows --threads 3 --extra --one-deposit $B --rows $d/$a.rows $files > $d/$a.tsv 2> $d/$a.err &
    while [ $(jobs -rp | wc -l) -ge 3 ]; do wait -n; done
  done
  wait
  for a in $ARMS; do
    [ -s $d/$a.tsv ] || { tail -5 $d/$a.err; exit 1; }
    awk -F'\t' -v n=$name -v s=$set -v a=$a 'BEGIN{OFS="\t"} $1=="row" || $1=="month"{print n, s, $1, a, $4, $5, $7, $9, $10, $12}' $d/$a.tsv >> $O/rows.tsv
  done
}

rows() {
  rm -rf $O/rows; mkdir -p $O/rows
  printf 'span\tset\tkind\tarm\tside\tmonth\tfall_pct\trisk_reward\tusd\tlots\n' > $O/rows.tsv
  for set in h m; do
    deal year $set 02 03 04 05 06 07 08 09 10 11 12a 12b
    deal feb-jul $set 02 03 04 05 06 07
    deal oct-18dec $set 10 11 12a
  done
  for set in h hm; do deal exact $set 02 03 04 05 06 07 10 11 12a; done
  cat $O/p*/count-*.tsv > $O/count.tsv
  for a in lim1 lim9 leg1 leg2 leg3 mkt1 rules; do $W/xdoor top $a $O/p*/usd-*.tsv; done > $O/top.tsv
  # the control: the model's lots at a constant 8 ms against `xstop s1`'s stored tables, line by line
  for a in 4 11; do
    for f in $O/p*/m${a}x8/lots-*.tsv.zst; do
      g=$S1/m-$a-x8/$(basename $f)
      if [ -f $g ]; then
        printf 'm%sx8\t%s\tonly mine %s\tonly s1 %s\n' $a "$(basename $f)" \
          $(comm -23 <(zstd -dc $f | tail -n +4 | sort) <(zstd -dc $g | tail -n +4 | sort) | wc -l) \
          $(comm -13 <(zstd -dc $f | tail -n +4 | sort) <(zstd -dc $g | tail -n +4 | sort) | wc -l)
      fi
    done
  done > $O/control.tsv
}

"$@"
