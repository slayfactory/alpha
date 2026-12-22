#!/usr/bin/env bash
# TK-1125, the other list for the blow entry (new-list-prereg.md): the lists with their counts and the fills for the walk; the walk of
# every exit of the listed lots with the resting $ at the order's price; the reading. STEP: list (no book) | count (the coin-hours the
# store lacks, nothing fetched) | read (the walk fetches them, answers from memory, throws them away; then the reading).
# again: the reading alone, on the walk.tsv that stands. No `read` before the protocol is registered.
# systemd-run --unit=tk1125-newlist --collect -p MemoryMax=16G bash /data/tk1125/new-list/read-newlist.sh read
set -eu
STEP=${1:?list | count | read | again}
P=${P:-/data/tk1125/new-list}; RUN=${RUN:-/data/tk1125/blow-elsewhere/run}
B=${B:-$P/alpha-wickentry}
NAMES=${NAMES:-/data/tk1125/blow-elsewhere/read/names.tsv}
WICKS=/data/tk1125/win/in-c18/events.tsv
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
for p in 0 250 500 750; do [ -s $RUN/p$p/run.json ] || { echo "grid $p is not there"; exit 1; }; done
free=$(df --output=avail -BG / | tail -1 | tr -dc 0-9); [ "$free" -ge 20 ] || { echo "only $free GB free"; exit 1; }
mkdir -p $P; cd $P
runs="$RUN/p0 $RUN/p250 $RUN/p500 $RUN/p750"
lists() {
  $B book elsewhere --run $runs --names $NAMES --old-ctx /data/tk1125/retune-v3/ctx/one --blocks $BLOCKS --list /data/tk1125/blow-elsewhere --ticks /data/p42-tk599/tick-store --lists $WICKS "$@" > lists.log 2>&1 || { tail -20 lists.log; exit 1; }
  cat lists.log
}
cells=$(awk -F'\t' '$2=="q-be4-w1000"||$2=="a-be4-w1000"||$2=="q-be5-w1000-bb2"{print $1}' $NAMES | paste -sd,)
fills=$(for p in 0 250 500 750; do echo walk-list/p$p/fills.tsv; done)
walk() {
  $B book walk --fills $fills --cells $cells --store /data/tk1125/book-store --spread --entry-cols --threads 6 --streams 8 --out walk.tsv "$@" > walk.summary 2> walk.err || { tail -20 walk.err; exit 1; }
}
[ -s walk-list/p0/fills.tsv ] && [ "$STEP" != list ] || lists --walk-list walk-list --out counts
# the walk reads the orders beside its fills
for p in 0 250 500 750; do ln -sfn $RUN/p$p/blow-orders.tsv walk-list/p$p/blow-orders.tsv; done
case $STEP in
  list) ;;
  count) walk --count-only; cat walk.summary ;;
  read)
    set -a; . /root/.chft.env; set +a
    s=$(date +%s%N)
    walk --discard
    echo "walk wall=$(( ($(date +%s%N)-s)/1000000 )) ms"; head -40 walk.summary
    lists --walk walk.tsv --out read
    md5sum $B walk.tsv read/*.tsv; du -sh $P; df -h / | tail -1 ;;
  again)
    lists --walk walk.tsv --out read
    md5sum $B walk.tsv read/*.tsv ;;
  *) echo "list | count | read | again"; exit 1 ;;
esac
