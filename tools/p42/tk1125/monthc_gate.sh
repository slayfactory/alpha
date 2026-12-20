#!/usr/bin/env bash
# TK-1125 month C: the gate that the two code changes of the month-C chain (the tape's last readable day follows the month; `alpha-wick calmonth`) did not move A or B. The NEW binaries re-make the stored A and B files:
# entries of A (default month) and of B (`--month 2026-09-14:2026-10-13 --cut-end --caps`), the tape cache and the one-position walk of A r3-ph0, each compared byte for byte with the stored file. Glue only.
# usage (srv): flock /data/p42-engine.lock systemd-run --unit=tk1125-monthc-gate --collect --wait -p MemoryMax=40G -p Nice=19 -E BE=<alpha-wickentry> -E BW=<alpha-wick> bash monthc_gate.sh
set -u
BE=${BE:?BE}; BW=${BW:?BW}; G=${G:-/data/tk1125/month-c/gate}; TH=${THREADS:-8}
mkdir -p "$G"; : > "$G/gate.txt"
say() { echo "$*" | tee -a "$G/gate.txt"; }
t() { date +%s.%N; }
# 1. A entries: the base context, the default month; body of each file (the `#meta` line aside, as in R7 `check`) against the stored out7
s=$(t); "$BE" run --ctx /data/tk1125/wick-entries/ctx --out "$G/entriesA" --threads $TH > "$G/entriesA.json" 2> "$G/entriesA.err"; say "WALL entriesA rc=$? $(awk -v a=$s -v b=$(t) 'BEGIN{printf "%.1f", b-a}') s"
for tag in r3-ph0 r3-ph250 r3-ph500 r3-ph750 r2-ph0 r2-ph250 r2-ph500 r2-ph750; do
  for k in fills windows; do
    if cmp -s <(sed 1d "$G/entriesA/$k-$tag.tsv") <(sed 1d "/data/tk1125/wick-entries/out7/$k-$tag.tsv"); then say "EQ A $k-$tag"; else say "DIFF A $k-$tag"; fi
  done
done
# 2. B entries: the real capitals of B, the month and the cut as in R7; the whole file against the stored one
s=$(t); "$BE" run --ctx /data/tk1125/r7-month-b/ctx --out "$G/entriesB" --threads $TH --month 2026-09-14:2026-10-13 --cut-end --caps /data/tk1125/r7-month-b/run/capital/capitals.csv > "$G/entriesB.json" 2> "$G/entriesB.err"; say "WALL entriesB rc=$? $(awk -v a=$s -v b=$(t) 'BEGIN{printf "%.1f", b-a}') s"
for tag in r3-ph0 r3-ph250 r3-ph500 r3-ph750 r2-ph0 r2-ph250 r2-ph500 r2-ph750; do
  for k in fills windows; do
    if cmp -s "$G/entriesB/$k-$tag.tsv" "/data/tk1125/r7-month-b/run/entries/$k-$tag.tsv"; then say "EQ B $k-$tag (whole file)"; else say "DIFF B $k-$tag"; fi
  done
done
# 3. the tape cache of A r3-ph0 and of B r3-ph0 from the stored fills, against the stored cache files
s=$(t); "$BW" cache --fills /data/tk1125/wickwalk/in/fills-r3-ph0.tsv --out "$G/cacheA-r3-ph0.bin" --threads $TH > "$G/cacheA.json" 2> "$G/cacheA.err"; say "WALL cacheA rc=$? $(awk -v a=$s -v b=$(t) 'BEGIN{printf "%.1f", b-a}') s"
if cmp -s "$G/cacheA-r3-ph0.bin" /data/tk1125/wickwalk/cache/r3-ph0.bin; then say "EQ A cache r3-ph0"; else say "DIFF A cache r3-ph0"; fi
"$BW" cache --fills /data/tk1125/r7-month-b/run/entries/fills-r3-ph0.tsv --out "$G/cacheB-r3-ph0.bin" --threads $TH > "$G/cacheB.json" 2> "$G/cacheB.err"
if cmp -s "$G/cacheB-r3-ph0.bin" /data/tk1125/r7-month-b/run/cache/r3-ph0.bin; then say "EQ B cache r3-ph0"; else say "DIFF B cache r3-ph0"; fi
# 4. the one-position walk of A r3-ph0 with the new binary against the stored walk directory
s=$(t); "$BW" walk --fills /data/tk1125/wickwalk/in/fills-r3-ph0.tsv --cache /data/tk1125/wickwalk/cache/r3-ph0.bin --cells /data/tk1125/one-position/cells2.tsv --out "$G/walkA-r3-ph0" --threads $TH --exit-msgs > "$G/walkA.json" 2> "$G/walkA.err"; say "WALL walkA rc=$? $(awk -v a=$s -v b=$(t) 'BEGIN{printf "%.1f", b-a}') s"
n=0; d=0
for f in "$G"/walkA-r3-ph0/*; do b=$(basename "$f"); n=$((n+1)); cmp -s "$f" "/data/tk1125/one-position/walk/A-r3-ph0/$b" || { d=$((d+1)); say "DIFF A walk file $b"; }; done
say "A walk: $n files, $d differ"
say "EQ lines: $(grep -c '^EQ' "$G/gate.txt") DIFF lines: $(grep -c '^DIFF' "$G/gate.txt")"
