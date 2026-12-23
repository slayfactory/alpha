#!/bin/sh
# Glue: TK-1125, the 3 - 4 % set by the past only: the reader's tables again and the thin book on it. Only the moments not answered by
# thin.sh are asked (their hours in an overlay in /dev/shm, removed at the end). Computes nothing.
# systemd-run --unit=tk1125-thinbook-fresh --collect -p MemoryMax=40G -p CPUQuota=600% -p EnvironmentFile=/root/.chft.env flock /data/p42-engine.lock sh /data/tk1125/recheck/fresh.sh
set -eu
P=/data/tk1125/recheck; T=$P/fresh; S=/dev/shm/tk1125-thinbook-fresh; BIN=$P/alpha-fresh
cd $P; mkdir -p $T/tables
trap 'rm -rf $S' EXIT
read_() {
  $BIN book recheck --run run/p0 run/p500 run/p250 run/p750 --walk walk.tsv --days /data/tk1125/blow-elsewhere/days.tsv --ages ages.json \
    --list-walk /data/tk1125/line-wait/walk.tsv --threads 6 "$@"
}
s=$(date +%s)
read_ --out $T/tables
read_ --out $T --thin-moments $T/moments.tsv
# the moments thin.sh has answered: its column T and the last one
awk -F'\t' 'NR==FNR { if (FNR > 1) had[$NF FS $1] = 1; next } FNR == 1 || !(($1 FS $2) in had)' thin/books.tsv $T/moments.tsv > $T/new.tsv
echo "moments $(($(wc -l < $T/moments.tsv) - 1)), new $(($(wc -l < $T/new.tsv) - 1))"
rm -rf $S; cp -as /data/tk1125/book-store $S
$BIN book quotes --list $T/new.tsv --out $T/new-books.tsv --store $S --threads 6 2> $T/quotes.err || { tail -20 $T/quotes.err; exit 1; }
tail -1 $T/quotes.err
{ cat thin/books.tsv; tail -n +2 $T/new-books.tsv; } > $T/books.tsv
read_ --out $T --thin-books $T/books.tsv
echo "wall $(( $(date +%s) - s )) s"
echo DONE
