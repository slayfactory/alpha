#!/bin/bash
# TK-1125 size levers: `alpha-wick sizenull` of ONE cell over the 8 parts of the base month, under the engine lock. Glue only (the computation is Rust, В-339).
#   systemd-run --unit=tk1125-sizenull --collect -p MemoryMax=20G -p Nice=10 -E P42_MODE=shared bash run_size_null.sh <alpha-wick> <host> <cell> <draws> <out> [more sizenull arguments]
# env: TH (threads, default 3), CELLS (the cells file, default /data/tk1125/size/cells-size.tsv), SUBCMD (sizenull, default, or sizekeys: the pre-check of the block key, no --draws). Output: <out>/size-null*.csv (size-keys.csv) and the last line `WALL real=<s> user=<s> sys=<s>`.
# more arguments after <out> go to the subcommand: --full, --check-full, --natr-k-file F, --cut-caps F ...
B=${1:?binary alpha-wick}; HOST=${2:?host cell}; CELL=${3:?lever cell}; DRAWS=${4:?draws}; O=${5:?out dir}; shift 5
W=/data/tk1125/wickwalk
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/engine-lock.sh"
p42_lock_acquire || { echo "engine lock not taken"; exit 1; }
mkdir -p "$O"
RUNS=$O/runs8.tsv
: > "$RUNS"
for tag in r3-ph0 r2-ph0 r3-ph250 r2-ph250 r3-ph500 r2-ph500 r3-ph750 r2-ph750; do
  printf '%s\t%s\t%s\n' "$tag" "$W/in/fills-$tag.tsv" "$W/cache/$tag.bin" >> "$RUNS"
done
echo "cores $(nproc) load $(cut -d' ' -f1-3 /proc/loadavg) threads ${TH:-3} binary $(md5sum "$B" | cut -c1-12) cell $CELL draws $DRAWS"
TIMEFORMAT="WALL real=%R user=%U sys=%S"
if [ "${SUBCMD:-sizenull}" = sizekeys ]; then
  time "$B" sizekeys --runs "$RUNS" --cells "${CELLS:-/data/tk1125/size/cells-size.tsv}" --out "$O" --host "$HOST" --cell "$CELL" --threads "${TH:-3}" "$@"
else
  time "$B" sizenull --runs "$RUNS" --cells "${CELLS:-/data/tk1125/size/cells-size.tsv}" --out "$O" --host "$HOST" --cell "$CELL" --draws "$DRAWS" --threads "${TH:-3}" "$@"
fi
