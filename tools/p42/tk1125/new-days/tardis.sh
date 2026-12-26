#!/bin/bash
# Glue: TK-1125, the independent check of the warm books on 1 - 10 November (seen days): the same windows built from the Tardis
# `incremental_book_L2` day files (full book), the same frozen walk and reader over them, then `book warm-diff` of usual, warm and Tardis
# lot by lot. A day file is streamed from the Storage Box into a named pipe: nothing raw lands on a disk. Run on srv after both
# rehearsals: systemd-run -p MemoryMax=20G --unit=tk1125-newdays-tardis bash /data/tk1125/newdays/tardis.sh
set -euo pipefail
P=/data/tk1125/newdays; U=$P/2026-10-01_2026-12-18; V=$U-warm; O=$P/tardis-2026-11
T=/data/tk1125/thin-window; WALK=$T/alpha-wickentry-loud.4716ddab; NEW=$P/alpha-wickentry
BOX=box:tk1125-tardis-2026-11/days
# days since 1970 of 1 and 10 November 2026
A=20758; B=20767
mkdir -p "$O/in" "$O/store"
s=$(date +%s)
# coin and day of every moment the walk or the quotes ask on those days
awk -F'\t' -v a="$A" -v b="$B" 'FNR>1{d=int($2/86400000); if(d>=a && d<=b) print $1" "d}' "$U/moments.tsv" "$U/exits.tsv" | sort -u > "$O/coindays.txt"
echo "coin-days $(wc -l < "$O/coindays.txt")"
one() { # <coin> <day>
  local f=$O/in/incremental_book_L2-$1-$2.csv.gz
  rm -f "$f"; mkfifo "$f"
  rclone cat --config /etc/rclone/box.conf "$BOX/incremental_book_L2-$1-$2.csv.gz" > "$f" &
  "$NEW" book warm --tardis "$f" --list "$U/moments.tsv" "$U/exits.tsv" --store "$O/store" --threads 1 > "$O/in/$1-$2.tsv"
  wait $!
  rm -f "$f"
}
export -f one; export O BOX NEW U
xargs -P 4 -n 2 bash -c 'set -euo pipefail; one "$@"' _ < "$O/coindays.txt"
echo "wall tardis-books $(( $(date +%s) - s )) s"
"$WALK" book walk --fills "$U"/run/p0/fills.tsv "$U"/run/p500/fills.tsv "$U"/run/p250/fills.tsv "$U"/run/p750/fills.tsv --store "$O/store" --stored-only --threads 3 --out "$O/walk.tsv" > "$O/walk.summary" 2> "$O/walk.err"
"$NEW" book quotes --list "$U/moments.tsv" --store "$O/store" --stored-only --out "$O/books.tsv" > "$O/quotes.log" 2>&1
"$NEW" book new-days --run "$U"/run/p0 "$U"/run/p500 "$U"/run/p250 "$U"/run/p750 --walk "$O/walk.tsv" --days "$U/list/days.tsv" --ticks "$U"/ctx-db/*/ticks.tsv --books "$O/books.tsv" \
  --from 2026-11-01 --to 2026-11-10 --cell 1504 --stage read --rows --out "$O/read" --dump-lots "$O/lots.tsv" > "$O/read.log"
"$NEW" book warm-diff --a "$U/read/lots.tsv" --b "$V/read/lots.tsv" --refer "$O/lots.tsv" --out "$O/diff.tsv"
echo DONE
