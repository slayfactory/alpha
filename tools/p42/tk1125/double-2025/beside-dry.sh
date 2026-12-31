#!/bin/bash
# Glue: the dry run of beside.sh on the seen February - July days, srv: the stored lot tables and order lists laid out as C's
# work directory, with a planted word, a planted `book` column and planted print tables. No day of 2025.
# usage: beside-dry.sh <dir under /tmp> <new bin dir> <lot tables dir> <order lists' v> <range dir> <tick store>
set -euo pipefail
export LC_ALL=C
X=$1; BIN=$2; TABLES=$3; V=$4; RANGE=$5; STORE=$6
FROM=2026-02-01; TO=2026-07-31; D=$X/w/double; HERE=$(cd "$(dirname "$0")" && pwd)
rm -rf "${X:?}/w" "${X:?}/keep"; mkdir -p "$D/tables/print" "$D/read" "$X/keep"
# planted: the stored tables predate the `book` column, so the charged copy marks every lot pictured and the print copy every
# 50th lot not (the drop of `blind=drop` then has something to take)
plant() {
  zstd -dcq "$1" | awk -v every="$3" 'BEGIN{OFS="\t"} NR<3{print; next} NR==3{print $0, "book"; next} {print $0, (every && ++n%every==0) ? 0 : 1}' |
    zstd -q -3 > "$2"
}
for f in "$TABLES"/lots-${FROM}_${TO}-*.tsv.zst; do
  plant "$f" "$D/tables/${f##*/}" 0
  plant "$f" "$D/tables/print/${f##*/}" 50
done
for p in 0 250 500 750; do mkdir -p "$D/v/sn/p$p"; cp "$V/sn/p$p/blow-orders.tsv" "$D/v/sn/p$p/"; done
(cd "$D" && find v/sn tables -type f -print0 | sort -z | xargs -0 sha256sum) > "$D/seal.sha256"
# the pins of this dry run: the programs given, this tree's script and rows
dry() { DRY=1 KEEP=$X/keep BIN=$BIN CBIN=/root/tk1125-double-2025/bin RANGE=$RANGE bash "$HERE/beside.sh" $FROM $TO "$X/w" "$STORE" В-402; }
refused() { if dry > "$X/refused.log" 2>&1; then echo "FAULT: not refused: $1"; exit 1; fi; echo "refused ($1): $(cat "$X/refused.log")"; }
refused "C is not read"
touch "$D/read/done"; printf 'word\t%s_%s\tC [send]\tno\tplanted\n' $FROM $TO > "$D/read/rows.tsv"
refused "planted word no"
printf 'word\t%s_%s\tC [send]\tkeep\tplanted\n' $FROM $TO > "$D/read/rows.tsv"
refused "word not pushed"
echo planted > "$D/word.pushed"
dry
refused "read once"
