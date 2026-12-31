#!/bin/bash
# Glue: TK-1125 new-day chain, the page's feeds of the four books to `last` (`assembly --site`, grid 0, `week-dec28/count.sh`), then
# the two gates: the page's counter against every row of the reader's summary (`site-6ms/rows_check.py`), and the lots before the cut
# against the feeds of the run before (lines gone / new, and the $ of those lots both ways). The same run writes the size plan's
# files of August - `last` for `read.sh` (`--size-out`): each range is read once. usage (srv): count.sh <first> <last>
set -euo pipefail
. "$(dirname "$0")/env.sh"
N=/data/tk1125/newdays; Q=/tmp/tk1125-site/site; FJ=/tmp/tk1125-po/fj/new4; AS=/tmp/tk1125-exam2/B/new
O=${W:?}/site-new; rm -rf "${O:?}"; mkdir -p "$O"; cd "$W"; s=$(date +%s)
rm -rf $W/size
ram 10
MALLOC_ARENA_MAX=2 $BIN/alpha-look assembly --bars $W/m42 --range $N/2026-02-01_2026-07-31 2026-02-01 2026-07-31 $FJ 0 0 0 --range /data/tk1125/augsep 2026-08-01 2026-09-30 $AS 0 0 0 \
  --range $R 2026-10-01 $L $S/all 0 0 0 --site-flight 4 --tape $STORE --threads ${THREADS:-4} --one-by-one --out $O --site 4 3 2 1 --quotes $Q/quotes-fj.tsv $Q/quotes-augsep.tsv $S/all/quotes-oct.tsv \
  --size-out $W/size --size-from 1 --size-flight 4 > $O/count.log 2>&1 ||
  { tail -8 $O/count.log; exit 1; }
grep -P '^still-short\t' $O/count.log | sort -u > $O/still-short.tsv || true
wall count; s=$(date +%s)
printf 'all 0 1 f 0 0 500 100 0.3333333333333333\nshare10 0 1 p 1000 100 500 10 0.3333333333333333\n' > $O/spec4
printf 'all 0 1 f 0 0 500 100 0.5\nshare10 0 1 p 1000 100 500 10 0.5\n' > $O/spec123
for b in 1 2 3 4; do
  gunzip -c "$O/$b/feed.tsv.gz" > "$O/$b/feed.tsv"; sp=$O/spec123; [ $b = 4 ] && sp=$O/spec4
  $BIN/sitecount-cli "$O/$b/feed.tsv" $sp > "$O/$b/rows.tsv"; echo "v$b"; cat "$O/$b/rows.tsv"
  gunzip -c "$PREV/site-new/$b/feed.tsv.gz" > "$O/$b/prev.tsv"
  awk -v cut=$CUT 'NR==1 || $4+0<cut' "$O/$b/prev.tsv" > "$O/$b/old.a"; awk -v cut=$CUT 'NR==1 || $4+0<cut' "$O/$b/feed.tsv" > "$O/$b/old.b"
  gone=$(comm -23 <(sort "$O/$b/old.a") <(sort "$O/$b/old.b") | wc -l); new=$(comm -13 <(sort "$O/$b/old.a") <(sort "$O/$b/old.b") | wc -l)
  echo "older days v$b: $(( $(wc -l < "$O/$b/old.a") - 1 )) lines before, gone $gone, new $new; \$ before | now:"
  paste <($BIN/sitecount-cli "$O/$b/old.a" $sp) <($BIN/sitecount-cli "$O/$b/old.b" $sp) | awk -F'\t' '{n=NF/2; printf "  %s %s | %s, difference %.6f\n", $1, $2, $(n+2), $(n+2)-$2}'
  if cmp -s "$O/$b/prev.tsv" "$O/$b/feed.tsv"; then echo "  whole feed v$b byte-equal to the run before"; fi
  rm -f "${O:?}/${b:?}/old.a" "${O:?}/${b:?}/old.b" "${O:?}/${b:?}/prev.tsv"
done
python3 -I $SRC/tools/p42/tk1125/site-6ms/rows_check.py $BIN/sitecount-cli $O "$O/check" | tee "$O/rows-check.log"
grep -q '^all: .* rows, 0 different$' "$O/rows-check.log" || { echo "STOP: the page's counter differs from the reader"; exit 1; }
rm -rf "${O:?}/check"; wall gates
