#!/usr/bin/env bash
# TK-1125 open windows: rebuild the windows of the whole run WITHOUT the three filters of ours that act before the retune axes (D7 the top-20 / 24-h window selector, C1 six bursts per coin over the run, D4 six known bursts at the
# window start), count what each removes over the tune months (01.10 - 18.12.2026), and cut the three tune contexts from the open build. Glue only: every computation is `alpha-wickwin` (Rust).
# usage (srv): flock /data/p42-engine.lock systemd-run --unit=tk1125-open-windows --collect --wait -p MemoryMax=40G -p Nice=19 -E BIN=<alpha-wickwin> [-E O=<out dir>] bash open_windows.sh
# Steps: (1) the DEFAULT build of the stored inputs, byte-compared with the stored out-c18-v2 (windows frozen skipped bf); (2) the OPEN build; (3) `alpha-wickwin count` (+ the check that the open table reduced by the three stored
# rules is the default build); (4) the three tune contexts (Oct, Nov, Dec 1 - 18) cut from the open build. One build per variant; the threads are the engine lock's.
set -u
BIN=${BIN:?BIN: the alpha-wickwin binary}
W=${W:-/data/tk1125/win}; IN=${IN:-$W/in-c18}; RANK=${RANK:-$W/watch-c18}; STORED=${STORED:-$W/out-c18-v2}
O=${O:-/data/tk1125/open-windows}; TH=${THREADS:-8}; ROOT=${ROOT:-/data/p42-tk599/tick-store}; DAY1=2026-12-18
mkdir -p "$O"; : > "$O/wall.txt"
t() { date +%s.%N; }
wall() { echo "WALL $1 rc=$3 $(awk -v a=$2 -v b=$(t) 'BEGIN{printf "%.1f", b-a}') s" | tee -a "$O/wall.txt"; }
build() { # $1 name, rest = extra flags
  local name=$1; shift; local s; s=$(t); mkdir -p "$O/$name"
  "$BIN" build --inputs "$IN" --rank "$RANK" --out "$O/$name" --root "$ROOT" --day1 $DAY1 --threads "$TH" --bf "$@" > "$O/$name/build.out" 2> "$O/$name/build.err"; local rc=$?
  wall "build $name $*" "$s" $rc; return $rc
}
echo "== (1) default build, byte-compared with $STORED"
build default || exit 1
for f in windows frozen skipped bf; do
  if cmp -s "$STORED/$f.tsv" "$O/default/$f.tsv"; then echo "$f.tsv byte-identical to the stored ($(wc -l < "$O/default/$f.tsv") lines)" | tee -a "$O/wall.txt"; else echo "$f.tsv DIFFERS from the stored" | tee -a "$O/wall.txt"; fi
done
echo "== (2) open build"
build open --open || exit 1
cat "$O/open/summary.txt" | tee -a "$O/wall.txt"
echo "== (3) counts over the tune months"
mkdir -p "$O/counts"; s=$(t); "$BIN" count --wins "$O/open" --inputs "$IN" --out "$O/counts" --from 2026-10-01 --to 2026-12-18 --base "$O/default" > "$O/counts/stdout.txt" 2>&1; rc=$?; wall "count" "$s" $rc
head -3 "$O/counts/stdout.txt"
echo "== (4) the tune contexts of the open build"
ms() { echo $(( $(date -u -d "$1" +%s) * 1000 )); }
for pair in "2026-10 2026-10-01 2026-11-01" "2026-11 2026-11-01 2026-12-01" "2026-12 2026-12-01 2026-12-19"; do
  read -r name a b <<< "$pair"; out=$O/ctx/$name; rm -rf "$out"; mkdir -p "$out"; s=$(t)
  "$BIN" ctx --inputs "$IN" --rank "$RANK" --wins "$O/open" --out "$out" --day1 $DAY1 --ms0 "$(ms $a)" --ms1 "$(ms $b)" --threads "$TH" > "$out.log" 2>&1; rc=$?
  wall "ctx $name" "$s" $rc
  echo "ctx $name: $(( $(wc -l < "$out/windows.tsv") - 1 )) windows, $(( $(wc -l < "$out/windows-open.tsv") - 1 )) in the sidecar, $(ls "$out/natr" | wc -l) natr files ($(du -sm "$out/natr" | cut -f1) MB, removed: the disk is tight, a re-cut takes seconds)" | tee -a "$O/wall.txt"
  rm -rf "$out/natr"
done
