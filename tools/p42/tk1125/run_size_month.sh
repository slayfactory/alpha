#!/bin/bash
# TK-1125 size levers (PS-1421 / L-1017): the 18 cells + 2 hosts on the base month, glue only (the walker and the nulls are Rust, В-339). One stage = one engine-lock hold.
#   systemd-run --unit=tk1125-size-<stage> --collect -p MemoryMax=40G -p Nice=10 bash run_size_month.sh <stage> <alpha-wick> [args]
# stages (R = /data/tk1125/size/run, inputs in $R/in, cells in $R/cells-size.tsv):
#   obs                         walk of the 8 parts (20 cells, --cut-caps, --natr-k per base from natr-k.tsv), tables, the observed counts of every cell (sizenull --draws 0)
#   check <host:cell>...        sizenull --check-full, 8 parts x 200 draws, one cell after the other (the reuse path against a full re-walk, bits)
#   null J TH DRAWS <host:cell>...   sizenull of the cells, J at a time with TH threads each, DRAWS draws; every call prints WALL
# env: R, TH (threads of obs, default 8), PARTS_ORDER fixed below. Output: $R/out/<part>, $R/tables, $R/counts/<cell>[-vs-ctrl], $R/checkfull/<cell>, $R/null/<cell>, $R/logs.
ST=${1:?stage}; B=${2:?alpha-wick}; shift 2
R=${R:-/data/tk1125/size/run}; W=/data/tk1125/wickwalk; TH=${TH:-8}
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/engine-lock.sh"
p42_lock_acquire || { echo "engine lock not taken"; exit 1; }
mkdir -p "$R/out" "$R/logs" "$R/tables" "$R/counts" "$R/checkfull" "$R/null"
PARTS="r3-ph0 r2-ph0 r3-ph250 r2-ph250 r3-ph500 r2-ph500 r3-ph750 r2-ph750"
CELLS=$R/cells-size.tsv; CAPS=$R/in/cut-caps.csv; KF=$R/in/natr-k.tsv
RUNS=$R/runs8.tsv
: > "$RUNS"
for t in $PARTS; do printf '%s\t%s\t%s\n' "$t" "$W/in/fills-$t.tsv" "$W/cache/$t.bin" >> "$RUNS"; done
wall() { local s e rc; s=$(date +%s.%N); "$@"; rc=$?; e=$(date +%s.%N); echo "WALL $ST $(echo "$*" | cut -c1-150) rc=$rc $(awk -v a="$s" -v b="$e" 'BEGIN{printf "%.1f", b-a}') s" | tee -a "$R/logs/wall-$ST.txt"; return $rc; }
echo "cores $(nproc) load $(cut -d' ' -f1-3 /proc/loadavg) stage $ST binary $(md5sum "$B" | cut -c1-12) sha256 caps $(sha256sum "$CAPS" | cut -c1-16) natr-k $(sha256sum "$KF" | cut -c1-16) cells $(sha256sum "$CELLS" | cut -c1-16) $(date -u +%FT%TZ)" | tee -a "$R/logs/wall-$ST.txt"
one() {  # one HOST CELL OUT DRAWS THREADS [more]
  local host=$1 cell=$2 out=$3 draws=$4 th=$5; shift 5
  mkdir -p "$out"
  local s e rc; s=$(date +%s.%N)
  "$B" sizenull --runs "$RUNS" --cells "$CELLS" --out "$out" --host "$host" --cell "$cell" --draws "$draws" --threads "$th" --cut-caps "$CAPS" --natr-k-file "$KF" "$@" > "$out/stdout.jsonl" 2> "$out/stderr.txt"; rc=$?
  e=$(date +%s.%N)
  echo "WALL $ST $host $cell draws=$draws threads=$th $* rc=$rc $(awk -v a="$s" -v b="$e" 'BEGIN{printf "%.1f", b-a}') s" | tee -a "$R/logs/wall-$ST.txt"
  return $rc
}
case "$ST" in
obs)
  for t in $PARTS; do
    base=${t%%-*}; K=$(awk -F'\t' -v b="$base" '$1==b{print $2}' "$KF")
    wall "$B" walk --fills "$W/in/fills-$t.tsv" --cache "$W/cache/$t.bin" --cells "$CELLS" --out "$R/out/$t" --threads "$TH" --cut-caps "$CAPS" --natr-k "$K" > "$R/logs/walk-$t.out" 2> "$R/logs/walk-$t.err" || exit 1
  done
  : > "$R/runs-tables.tsv"
  for t in $PARTS; do ph=${t##*-ph}; printf '%s\t%s\t%s\t%s\t%s\n' "$t" "${t%%-*}" "$ph" "$W/in/fills-$t.tsv" "$R/out/$t" >> "$R/runs-tables.tsv"; done
  wall "$B" tables --runs "$R/runs-tables.tsv" --out "$R/tables" --ctrl ctrl-live > "$R/logs/tables.out" 2> "$R/logs/tables.err" || exit 1
  # the observed counts: every lever cell against its own host; the H1 cells also against ctrl-live (the literal base of the thesis); 4 jobs x 2 threads
  JOBS=""
  for c in $(cut -f1 "$CELLS" | tail -n +2); do
    case "$c" in
      ctrl-live|stk-rgk0.25-offw) ;;
      ctrl-live-*) JOBS="$JOBS ctrl-live:$c:$c" ;;
      stk-rgk0.25-offw-*) JOBS="$JOBS stk-rgk0.25-offw:$c:$c ctrl-live:$c:$c-vs-ctrl" ;;
    esac
  done
  export -f one wall; export B RUNS CELLS CAPS KF R ST
  echo $JOBS | tr ' ' '\n' | xargs -P 4 -I{} bash -c 'IFS=: read h c o <<< "{}"; one "$h" "$c" "$R/counts/$o" 0 2' ;;
check)
  for hc in "$@"; do
    h=${hc%%:*}; c=${hc##*:}
    one "$h" "$c" "$R/checkfull/$c" 200 "$TH" --check-full || exit 1
  done ;;
null)
  J=${1:?J}; THN=${2:?TH}; DRAWS=${3:?draws}; shift 3
  export -f one; export B RUNS CELLS CAPS KF R ST THN DRAWS
  printf '%s\n' "$@" | xargs -P "$J" -I{} bash -c 'IFS=: read h c <<< "{}"; one "$h" "$c" "$R/null/$c" "$DRAWS" "$THN"' ;;
*) echo "stage: obs|check|null"; exit 2 ;;
esac
echo "DONE $ST $(date -u +%FT%TZ)" | tee -a "$R/logs/wall-$ST.txt"
