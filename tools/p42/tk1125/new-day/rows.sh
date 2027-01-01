#!/bin/bash
# Glue: TK-1125 new-day chain, the printed rows beside the site's versions: version 4, C and C with B and A beside it
# (`room-left.md`), 4 ms, judged at the send, every sent order holding its room. After day.sh: the stick cells' engine pass on
# 19.12 - `last` (`double-days/engine.sh`, `reader.sh`), its tables of lots and sent orders, then `alpha-rows` over February -
# `last` on one deposit and on `last` alone (19.12 - the day before cut). The older ranges' tables are the stored ones. Computes
# nothing: the programs do. usage (srv, a unit with -p EnvironmentFile=/root/.chft.env): rows.sh <first new day> <last new day>
set -euo pipefail
. "$(dirname "$0")/env.sh"
O=$W/rows; T=$O/tables; OLD=/tmp/tk1125-rl; DSET=/tmp/tk1125-dset; DD=$SRC/tools/p42/tk1125/double-days
mkdir -p $O/out $T; s=$(date +%s)
export DAY=$W LAST=$L BUILD W=$O/dd THREADS=4 WALK_THREADS=2 PAR=2
day_W=$DAY
[ -e $O/engine.done ] || { CELLS="3504 3704" JUDGED="3704" FLIGHTS=4 bash $DD/engine.sh dec; touch $O/engine.done; }
echo "wall rows-engine $(( $(date +%s) - s )) s"; s=$(date +%s)
[ -e $O/reader.done ] || { RANGES=dec NEWCELLS="3504 3704" VARIANTS="8504:4:2 8704:4:2" QCELLS=8504 QSTOP=4 CLOCKS="4:8504:8704" TABLES=$T OWN=$BIN/alpha-look bash $DD/reader.sh news walk quotes dump; touch $O/reader.done; }
$BIN/alpha-look assembly --range $day_W/range 2026-12-19 $L $O/dd/dec/v 0 0 0 --sends --stick-cells 4:8504:8704 --tape $day_W/store --bars $day_W/m42 --threads 4 --out $T > $O/sends.log 2>&1 || { tail -20 $O/sends.log; exit 1; }
grep -E '^sends' $O/sends.log
# copies, not links: zstd does not open a link
for r in 2026-02-01_2026-07-31 2026-08-01_2026-09-30 2026-10-01_2026-12-18; do cp --remove-destination $OLD/tables/lots-$r-4ms.tsv.zst $OLD/tables/sends-$r-4ms.tsv.zst $T/; done
echo "wall rows-tables $(( $(date +%s) - s )) s"; s=$(date +%s)
cut=; d=2026-12-19; while [[ $d < $L ]]; do cut=$cut${cut:+,}$d; d=$(date -u -d "$d +1 day" +%F); done
: > $O/rows.txt; : > $O/rows-day.txt
while IFS='|' read -r name spec; do
  echo "$name: $spec road=4 judge=send" >> $O/rows.txt; echo "$name: $spec road=4 judge=send cut=$cut" >> $O/rows-day.txt
done <<'ROWS'
version 4|v4 resting=on
C|d4 life=40 caps=300 room=500 resting=on
B|d4 life=40 caps=300 room=500 resting=on beside=pair
A|d4 life=40 caps=300 room=500 resting=on beside=room
ROWS
BLOWS="--blows $DSET/fj/v --blows $DSET/oct/v --blows $OLD/dd/as/v --blows $O/dd/dec/v"
files() { local f; for f in "$@"; do ls $T/lots-${f}_*-4ms.tsv.zst $T/sends-${f}_*-4ms.tsv.zst; done; }
$BIN/alpha-rows --threads 4 --extra --one-deposit $BLOWS --rows $O/rows.txt $(files 2026-02-01 2026-08-01 2026-10-01 2026-12-19) > $O/out/year.tsv 2> $O/year.err || { tail -20 $O/year.err; exit 1; }
$BIN/alpha-rows --threads 4 --extra --trades $BLOWS --rows $O/rows-day.txt $(files 2026-12-19) > $O/out/day.tsv 2> $O/day.err || { tail -20 $O/day.err; exit 1; }
echo "wall rows $(( $(date +%s) - s )) s"; s=$(date +%s)
# versions 1 - 4 by the page's counter from 1 February, under the launch brake: the size plan's files of all three ranges, then
# `dec28 year` (whole, December to `last`, `last` alone, every month) -> out/v<b>-year.tsv
N=/data/tk1125/newdays; Q=/tmp/tk1125-site/site; FJ=/tmp/tk1125-po/fj/new4; AS=/tmp/tk1125-exam2/B/new
rm -rf $O/size; ram 16
(cd $day_W && $BIN/alpha-look assembly --bars $day_W/m42 --size --size-flight 4 --site 4 3 2 1 --quotes $Q/quotes-fj.tsv $Q/quotes-augsep.tsv $S/all/quotes-oct.tsv \
  --range $N/2026-02-01_2026-07-31 2026-02-01 2026-07-31 $FJ 0 0 0 --range /data/tk1125/augsep 2026-08-01 2026-09-30 $AS 0 0 0 \
  --range $R 2026-10-01 $L $S/all 0 0 0 --tape $STORE --threads 4 --out $O/size) > $O/size.log 2>&1 || { tail -8 $O/size.log; exit 1; }
for b in 1 2 3 4; do half=0.5; [ $b = 4 ] && half=0.3333333333333333; $BIN/dec28 year $FD $LD v$b $O/size/$b $half $O/out; done
echo "wall rows-versions $(( $(date +%s) - s )) s"; echo ROWS-DONE
