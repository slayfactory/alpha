#!/bin/bash
# Glue: TK-1129 H-658: June of S2 again (the broken fill removed), the pieces summed again, then the rows.
set -euo pipefail
export LC_ALL=C
cd /root/tk1129-stop
bash build.sh
day() { echo $(( $(date -u -d "2026-$1" +%s) / 86400 )); }
nice -n 10 ./xstop s2 s2 $(day 06-01) $(day 06-30) 3 /root/tk1129-xq/ent/symbols.txt /data/p42-tk599/tick-store,/dev/shm/tk1125-day29/store
./xstop sum s2/count-s2-*.tsv > s2-count.tsv
bash stop-limit.sh rows s2
