#!/bin/bash
# Glue: TK-1125 week 19 - 25.12, the ticks day by day: download (`../ext_dl.sh`), pack into the tick store under the engine lock
# (`fwd_pack.py` = `breakout store-fill`), delete the day's zips; keeps 3 GB free on /. Computes nothing. Run in /data/tk1125/week1225.
# systemd-run --unit=tk1125-week-ticks --collect -p MemoryMax=20G bash ticks.sh
set -eu
W=/data/tk1125/week1225; D=/data/p42-tk616/fwd/dl/aggtrades; cd $W
for day in 2026-12-19 2026-12-20 2026-12-21 2026-12-22 2026-12-23 2026-12-24 2026-12-25; do
  free=$(df --output=avail -BM / | tail -1 | tr -dc 0-9); [ "$free" -ge 3900 ] || { echo "STOP $day: $free MB free"; exit 1; }
  s=$(date +%s)
  awk -F'\t' -v d=$day '$2==d{print $1" "$2}' cov/archive.tsv > pairs-$day.txt
  EXT_LOG=$W/dl-$day.log bash ext_dl.sh dl pairs-$day.txt $D 32
  n=$(wc -l < pairs-$day.txt); ok=$(grep -c '^OK' dl-$day.log || true)
  echo "$day asked $n ok $ok dl $(( $(date +%s) - s )) s"
  [ "$ok" = "$n" ] || { grep -v '^OK' dl-$day.log | head; echo "STOP $day: not every file"; exit 1; }
  flock /data/p42-engine.lock python3 -I fwd_pack.py --go --from $day --min-free-gb 3 --bin /data/tk855/bin/alpha-live.tk885 --work $W/pack --log $W/stub.log > pack-$day.log 2>&1 || { tail -5 pack-$day.log; exit 1; }
  w=0; while read -r s2 d2; do [ -s /data/p42-tk599/tick-store/$s2/$s2-$d2.tk ] && w=$((w+1)); done < pairs-$day.txt
  echo "$day store files $w of $n, total $(( $(date +%s) - s )) s"
  [ "$w" = "$n" ] || { tail -8 pack-$day.log; echo "STOP $day: store short"; exit 1; }
  while read -r s2 d2; do rm -f "$D/$s2/$s2-aggTrades-$d2.zip" "$D/$s2/$s2-aggTrades-$d2.zip.sha256"; done < pairs-$day.txt
done
df -h / | tail -1
echo DONE
