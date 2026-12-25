#!/usr/bin/env bash
# TK-1127 / H-578: the one command of the past (2024 - 11.12.2025).
#   settle_past.sh <alpha-look> <workdir> dry              names and HEAD requests only: what would be read, and the wall
#   settle_past.sh <alpha-look> <workdir> read <register>  reads the prices; <register> = the page's number in the Chronicle
# TABLES: the folder with mend.tsv, lost-posts.tsv, bounds.tsv; PAST: the folder with past.jsonl and symbols.txt.
set -euo pipefail
B=$1 W=$2 mode=$3 register=${4:-}
here=$(cd "$(dirname "$0")" && pwd)
tables=${TABLES:-$here/../../../kb/task/TK-1127/settle-pair}
past=${PAST:-/data/tk1127/binance-past}
case $mode in
  dry) ;;
  read)
    [[ $register =~ [0-9] ]] || { echo "read needs the page's register number" >&2; exit 2; } ;;
  *) echo "mode: dry | read" >&2; exit 2 ;;
esac
start=$(date +%s)
args=(--posts "$past/past.jsonl" --symbols "$past/symbols.txt" --mend "$tables/mend.tsv" --lost "$tables/lost-posts.tsv")
"$B" settle --stage past-want "${args[@]}" --out "$W/want"
bash "$here/settle_fetch.sh" exists "$W/want/exists.want" "$W/want/exists.tsv"
if [[ $mode == dry ]]; then
  awk -F'\t' '$2 == 200 {n++; b += $3} END {printf "dry: files there %d of %d, %.0f MB zipped\n", n, NR, b / 1e6}' "$W/want/exists.tsv"
  echo "dry: wall $(($(date +%s) - start)) s"
  exit 0
fi
echo "$register" > "$W/register.txt"
args+=(--exists "$W/want/exists.tsv" --files "$W/files")
# the volume files first: they say which contracts traded to T
bash "$here/settle_fetch.sh" volume "$W/want/volume.want" "$W/files"
"$B" settle --stage past "${args[@]}" --out "$W/count"
bash "$here/settle_fetch.sh" files "$W/count/files.tsv" "$W/files"
bash "$here/settle_fetch.sh" funding "$W/count/funding.tsv" "$W/files"
"$B" settle --stage past-read "${args[@]}" --bounds "$tables/bounds.tsv" --out "$W/tables"
echo "wall $(($(date +%s) - start)) s; tables and word.txt in $W/tables"
