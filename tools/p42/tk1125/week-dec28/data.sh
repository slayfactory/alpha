#!/bin/bash
# Glue: TK-1125 26 - 28.12 (card В-399), data on srv: the archive's list, the daily aggTrades zips, and their ticks in a link store beside
# `bin/coverage.sh` = `week1225/coverage.sh` with `curl -m 30` (one hung listing held the first run).
# the real one (`/dev/shm/tk1125-dec28/store`; the real store is not written). Computes nothing: `breakout store-fill` packs.
# systemd-run --unit=tk1125-d28-data --collect -p MemoryMax=16G bash data.sh
set -euo pipefail
export LC_ALL=C
W=/dev/shm/tk1125-dec28; W25=/data/tk1125/week1225; A=/data/tk1125/all-coins; TICKS=/data/p42-tk599/tick-store
FILL=/data/tk855/bin/alpha-live.tk885
mkdir -p $W/dl; cd $W
s=$(date +%s)
[ -s cov/archive.tsv ] || bash $W/bin/coverage.sh 2026-12-26 2026-12-28 $W/cov
cut -f2 cov/archive.tsv | sort | uniq -c
comm -23 <(sort $W/cov/names.txt) <(sort $W25/cov/names.txt) > new-since-25.txt
comm -13 <(sort $W/cov/names.txt) <(sort $W25/cov/names.txt) > gone-since-25.txt
echo "new since 25.12: $(tr '\n' ' ' < new-since-25.txt)"; echo "gone since 25.12: $(tr '\n' ' ' < gone-since-25.txt)"
awk -F'\t' '{print $1" "$2}' cov/archive.tsv > pairs.txt
EXT_LOG=$W/dl.log bash $W25/ext_dl.sh dl pairs.txt $W/dl 32
n=$(wc -l < pairs.txt); ok=$(grep -c '^OK' dl.log || true)
echo "asked $n ok $ok, download $(( $(date +%s) - s )) s, $(du -sh dl | cut -f1)"
awk '$1=="OK"{print $2" "$3}' dl.log | sort -u > ok.txt
[ "$(wc -l < ok.txt)" = "$n" ] || { grep -v '^OK' dl.log | head; echo "STOP: not every file"; exit 1; }
[ -d store ] || cp -as $TICKS store
P42_T0=2026-12-26 flock /data/p42-engine.lock $FILL breakout store-fill --trades $W/dl --store $W/store --threads 6 --min-free-gb 3 --report $W/fill-report > fill.log 2>&1 || { tail -5 fill.log; exit 1; }
w=0; while read -r a b; do [ -f store/$a/$a-$b.tk ] && [ ! -L store/$a/$a-$b.tk ] && w=$((w+1)); done < pairs.txt
echo "store files $w of $n"
[ "$w" = "$n" ] || { tail -8 fill.log; echo "STOP: store short"; exit 1; }
rm -rf dl
du -sh store; df -h /dev/shm | tail -1; echo "data $(( $(date +%s) - s )) s"; echo DONE
