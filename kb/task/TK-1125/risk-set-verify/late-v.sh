#!/bin/bash
# Glue: the verifier's rows at flights of 5, 6, 8 ms and the page's countings without the take; computes nothing
set -eu
V=/data/tk1125/risk-set-verify; cd $V; S=/dev/shm/tk1125-rsv-late; mkdir -p $S; T0=$(date +%s)
C=/data/tk1125/blow-elsewhere/ctx; WC=/data/tk1125/week1225/list/ctx; ST="/data/tk1125/book-store /data/tk1125/week1225/bstore $S"
/data/tk1125/lev2/bin/alpha-wickentry-site book store --list late-need.tsv --store $S --window-min 2 --threads 1 --streams 3 2>&1 | tail -1
NOTAKE=1 ./rsv site /data/tk1125/risk-set/week $WC 20812 week > site-ls.txt; tail -4 site-ls.txt
./rsv site /data/tk1125/risk-set/week $WC 20812 week > site.txt
for d in 8 6 5; do FLIGHT=$d ./rsv behind l$d $C 20805 w$d $ST; SHAPE=$V/l$d/shape FLIGHT=$d ./rsv rows l$d $C 20805 w$d > rows-$d.txt; echo "flight $d done $(( $(date +%s) - T0 )) s"; done
rm -rf $S; echo DONE
