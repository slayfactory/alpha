#!/bin/sh
# Glue: TK-1125 PS-1510 A, the thin book: list the moments, answer them from the book store (hours it lacks go into an overlay in /dev/shm,
# removed at the end), read S. Computes nothing. Run under the common engine lock:
# systemd-run --unit=tk1125-thinbook --collect -p MemoryMax=40G -p CPUQuota=600% -p EnvironmentFile=/root/.chft.env flock /data/p42-engine.lock sh /data/tk1125/recheck/thin.sh
set -eu
P=/data/tk1125/recheck; T=$P/thin; S=/dev/shm/tk1125-thinbook-store; BIN=$P/alpha-thin
cd $P; mkdir -p $T
trap 'rm -rf $S' EXIT
read_() {
  $BIN book recheck --run run/p0 run/p500 run/p250 run/p750 --walk walk.tsv --days /data/tk1125/blow-elsewhere/days.tsv --ages ages.json \
    --list-walk /data/tk1125/line-wait/walk.tsv --out $T --threads 6 "$@"
}
s=$(date +%s)
read_ --thin-moments $T/moments.tsv
rm -rf $S; cp -as /data/tk1125/book-store $S
$BIN book quotes --list $T/moments.tsv --out $T/books.tsv --store $S --threads 6 2> $T/quotes.err || { tail -20 $T/quotes.err; exit 1; }
tail -1 $T/quotes.err
echo "quotes wall $(( $(date +%s) - s )) s overlay $(du -sh $S | cut -f1)"
read_ --thin-books $T/books.tsv
echo "wall $(( $(date +%s) - s )) s"
echo DONE
