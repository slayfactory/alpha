#!/bin/bash
# Glue: TK-1125 new-day chain, the rehearsal of a day before its archive is out: the whole chain with the files of the last day of
# the run `PREV` under the name of the next day, in a scratch directory. Two programs of a copy of the tree are replaced: the
# listing (`coverage.sh`: the day before's, renamed) and the download (`ext_dl.sh`: the same zips with their times moved). The
# stage is made on a copy of links of the page, so nothing reaches the store, the tables or the site.
# usage (srv, a unit): PREV=/dev/shm/tk1125-day31 rehearse.sh <scratch dir> <day> <the day before it>
set -euo pipefail
export LC_ALL=C
REH=${1:?scratch}; AS=${2:?day}; DAY=${3:?source day}
: "${PREV:?the run before}" "${BUILD:?the built programs}"
[[ $REH == /dev/shm/tk1125-reh* ]] || { echo "rehearse: scratch is /dev/shm/tk1125-reh*"; exit 2; }
SRC0=${SRC:-$BUILD/src}
rm -rf "${REH:?}"; mkdir -p $REH/src $REH/run/done
cp -a $SRC0/tools $REH/src/tools
T=$REH/src/tools/p42/tk1125; G=$T/new-day
cp $T/ext_dl.sh $G/ext_dl.real.sh
cat > $G/coverage.sh <<COV
#!/bin/bash
# the rehearsal's listing: the run before's, its last day renamed
set -euo pipefail
mkdir -p \$3; cp $PREV/cov/* \$3/
awk -F'\t' -v OFS='\t' -v a=$DAY -v b=$AS '\$2==a{\$2=b; print}' $PREV/cov/archive.tsv > \$3/archive.tsv
echo "coverage (rehearsal): \$(wc -l < \$3/archive.tsv) contract-days of $DAY as $AS"
COV
cat > $T/ext_dl.sh <<DL
#!/bin/bash
# the rehearsal's download: the day before's zips, their times moved on
set -euo pipefail
[ "\$1" = dl ]
awk -v d=$DAY '{print \$1" "d}' \$2 > $REH/pairs-src.txt
EXT_LOG=$REH/dl-src.log bash $G/ext_dl.real.sh dl $REH/pairs-src.txt $REH/dl-src \$4
[ \$(grep -c '^OK' $REH/dl-src.log) = \$(wc -l < $REH/pairs-src.txt) ]
python3 -I $G/rehearse_shift.py $REH/dl-src \$3 $DAY $AS \$2 \$EXT_LOG
rm -rf $REH/dl-src
DL
# the stage is not the day's: it is made below on a scratch page; the quote vendor's hours of a made day may be missing
touch $REH/run/done/stage $REH/run/quotes-ok
# no bot record for a made day (TK-1129): `day.sh` would take the real record of a day the bot ran, and the made day must
# reach neither the counts toward 100 nor the page
export SRC=$REH/src W=$REH/run LIVE_REC=$REH/no-record DRY_REC=$REH/no-record
bash $G/day.sh $AS $AS
cp -as ${PAGE:-/data/pages/ml} $REH/page
rm -rf $REH/page/stage-*
P=$REH/page bash $G/stage.sh $AS $AS
echo REHEARSAL-DONE
