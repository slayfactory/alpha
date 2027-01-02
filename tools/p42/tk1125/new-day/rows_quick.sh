#!/bin/bash
# Glue: TK-1125 new-day chain, the tables of sends and lots of the new days alone (with the day before them as the block's
# warm-up), for the comparison with the live bot: `rows.sh`'s first part over 2 days instead of from 19.12, so it is ready while
# the site is still counted. Gated as `rows.sh`: version 4's lots of the new days equal the pass's. Needs `day.sh`'s merge, walk's
# store and bars. Writes W/rows-quick (W/rows is `versions.sh`'s and `rows.sh`'s). usage (srv, a unit with -p EnvironmentFile=/root/.chft.env):
# rows_quick.sh <first new day> <last new day>
set -euo pipefail
. "$(dirname "$0")/env.sh"
O=$W/rows-quick; T=$O/tables; DD=$SRC/tools/p42/tk1125/double-days
mkdir -p $O $T; s=$(date +%s)
export DAY=$W LAST=$L BUILD W=$O/dd THREADS=4 WALK_THREADS=2 PAR=2 DD_FROM=$(date -u -d "$F -1 day" +%F) DD_SINCE=$(( FD * 86400000 ))
D=$DAY
CELLS="3504 3704" JUDGED="3704" FLIGHTS=4 bash $DD/engine.sh dec
echo "wall quick-engine $(( $(date +%s) - s )) s"; s=$(date +%s)
RANGES=dec NEWCELLS="3504 3704" VARIANTS="8504:4:2 8704:4:2" QCELLS=8504 QSTOP=4 CLOCKS="4:8504:8704" TABLES=$T OWN=$BIN/alpha-look bash $DD/reader.sh news walk quotes dump
$BIN/alpha-look assembly --range $D/range $DD_FROM $L $O/dd/dec/v 0 0 0 --sends --stick-cells 4:8504:8704 --tape $D/store --bars $D/m42 --threads 4 --out $T > $O/sends.log 2>&1 || { tail -20 $O/sends.log; exit 1; }
grep -E '^sends' $O/sends.log
echo "wall quick-tables $(( $(date +%s) - s )) s"; echo QUICK-DONE
