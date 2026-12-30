#!/bin/bash
# Glue: TK-1125 new-day chain, `week-dec25/coverage.sh` with `curl -m 30` (one hung listing held a run).
# Glue: TK-1125 § 5 (2): the contract-days of Binance's public archive (USDT perpetuals, crypto only: without the names of
# symbols-tradfi.txt, the names exchangeInfo types as anything but COIN, and LYNUSDT; a name neither knows is counted) against the files of the tick store. FILE NAMES ONLY on both sides: no price or count of a day is read.
# usage: coverage.sh <from> <to> <out dir>  -> <out>/coverage.tsv (value), <out>/missing.tsv (sym day), <out>/symbols-list.txt (the
# engine's coin list: the names with a day in the range) and <out>/contracts.csv (the listing table with a row for a name it lacks: its
# listing day = its first file in the archive)
set -euo pipefail
export LC_ALL=C
FROM=$1; TO=$2; OUT=$3
STORE=${STORE:-/data/p42-tk599/tick-store}; U=${U:-/data/p42-tk621/universe}
S3='https://s3-ap-northeast-1.amazonaws.com/data.binance.vision'
PRE=data/futures/um/daily/aggTrades/
mkdir -p "$OUT"
# every symbol of the archive, a page of 1000 at a time
: > "$OUT/symbols.txt"
marker=
while :; do
  page=$(curl -sSf -m 30 --retry 8 --retry-all-errors "$S3?delimiter=/&prefix=$PRE&marker=$marker")
  grep -o "<Prefix>$PRE[^<]*/</Prefix>" <<<"$page" | sed "s|<Prefix>$PRE||; s|/</Prefix>||" >> "$OUT/symbols.txt" || true
  grep -q '<IsTruncated>true</IsTruncated>' <<<"$page" || break
  marker=$(grep -o '<NextMarker>[^<]*' <<<"$page" | sed 's/<NextMarker>//')
done
[ "$(wc -l < "$OUT/symbols.txt")" -ge 300 ] || { echo "coverage: only $(wc -l < "$OUT/symbols.txt") symbols listed" >&2; exit 1; }
# names and their kind only (no price): stocks, funds, metals and indices listed after symbols-tradfi.txt was made
curl -sSf -m 30 --retry 8 --retry-all-errors https://fapi.binance.com/fapi/v1/exchangeInfo |
  python3 -c 'import json,sys; print("\n".join(s["symbol"] for s in json.load(sys.stdin)["symbols"] if s.get("underlyingType") != "COIN"))' > "$OUT/not-coin.txt"
[ "$(wc -l < "$OUT/not-coin.txt")" -ge 50 ] || { echo "coverage: exchangeInfo names no non-crypto contract" >&2; exit 1; }
{ tr ', ' '\n\n' < "$U/symbols-tradfi.txt"; cat "$OUT/not-coin.txt"; } | grep . | sort -u > "$OUT/tradfi.txt"
grep 'USDT$' "$OUT/symbols.txt" | grep -vx LYNUSDT | sort -u | comm -23 - "$OUT/tradfi.txt" > "$OUT/crypto.txt"
months=$(d=${FROM:0:7}-01; while [[ $d < $TO || $d = "$TO" ]]; do echo "${d:0:7}"; d=$(date -u -d "$d +1 month" +%F); done)
one() { # <sym> <month>: "sym day" of every daily zip of the month
  local body
  body=$(curl -sSf -m 30 --retry 8 --retry-all-errors "$S3?prefix=$PRE$1/$1-aggTrades-$2") || { echo "FAILED $1 $2"; return; }
  grep -o "$1-aggTrades-[0-9-]*\.zip<" <<<"$body" | sed "s/^$1-aggTrades-//; s/\.zip<$//; s/^/$1 /" || true
}
export -f one; export S3 PRE
for s in $(cat "$OUT/crypto.txt"); do for m in $months; do echo "$s $m"; done; done | xargs -P 16 -n 2 bash -c 'one "$@"' _ > "$OUT/listed.txt"
! grep -q '^FAILED' "$OUT/listed.txt" || { echo "coverage: a listing failed: $(grep -m3 '^FAILED' "$OUT/listed.txt")" >&2; exit 1; }
awk -v a="$FROM" -v b="$TO" '$2>=a && $2<=b {print $1"\t"$2}' "$OUT/listed.txt" | sort -u > "$OUT/archive.tsv"
for s in $(cut -f1 "$OUT/archive.tsv" | uniq); do
  ls "$STORE/$s" 2>/dev/null | sed -n "s/^$s-\([0-9-]*\)\.tk$/$s\t\1/p" || true
done | sort -u > "$OUT/store.tsv"
comm -23 "$OUT/archive.tsv" "$OUT/store.tsv" > "$OUT/missing.tsv"
all=$(wc -l < "$OUT/archive.tsv"); miss=$(wc -l < "$OUT/missing.tsv")
[ "$all" -gt 0 ] || { echo "coverage: the archive lists no contract-day in $FROM .. $TO" >&2; exit 1; }
awk -v a="$all" -v m="$miss" 'BEGIN{printf "archive_contract_days\t%d\nmissing_in_store\t%d\nstore_share\t%.5f\n", a, m, 1-m/a}' | tee "$OUT/coverage.tsv"
cut -f1 "$OUT/archive.tsv" | uniq > "$OUT/names.txt"
paste -sd, "$OUT/names.txt" > "$OUT/symbols-list.txt"
head -1 "$U/contracts.csv" | tr -d '\r' | tr , '\n' > "$OUT/columns.txt"
day_at=$(grep -nx onboard_date "$OUT/columns.txt" | cut -d: -f1); width=$(wc -l < "$OUT/columns.txt")
[ -n "$day_at" ] && [ "$(head -1 "$OUT/columns.txt")" = symbol ] || { echo "coverage: contracts.csv is not the table expected" >&2; exit 1; }
tr -d '\r' < "$U/contracts.csv" > "$OUT/contracts.csv"
awk -F, 'NR>1{print $1}' "$OUT/contracts.csv" | sort -u | comm -13 - "$OUT/names.txt" > "$OUT/new-names.txt"
for s in $(cat "$OUT/new-names.txt"); do
  body=$(curl -sSf -m 30 --retry 8 --retry-all-errors "$S3?prefix=$PRE$s/$s-aggTrades-")
  first=$(grep -o "$s-aggTrades-[0-9-]*\.zip<" <<<"$body" | head -1 | sed "s/^$s-aggTrades-//; s/\.zip<$//")
  [ -n "$first" ] || { echo "coverage: no first file of $s" >&2; exit 1; }
  awk -v s="$s" -v d="$first" -v at="$day_at" -v n="$width" 'BEGIN{for(i=1;i<=n;i++){v=(i==1?s:(i==at?d:"")); printf "%s%s", v, (i<n?",":"\n")}}' >> "$OUT/contracts.csv"
done
echo "coverage: $(wc -l < "$OUT/names.txt") names in the range, $(wc -l < "$OUT/new-names.txt") of them not in the listing table"
