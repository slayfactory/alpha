#!/usr/bin/env bash
# TK-1125 retune spec v4 (H1): the live control rows ONLY (no candidate cell) on the three strict tune blocks Oct 1-31, Nov 1-30, Dec 1-18 2026.
# Fast path = `alpha-wickentry run` with `np=1` on the strict contexts of ctx_v3.sh (`one/<YYYY-MM>`); the same fills are walked once by the `onepos` walker
# (tape cache -> walk -> cache removed at once: ~1 GB each, the disk is tight) for `equity` + `calmonth` (the table of the stored months) and for `fastcmp`
# (the F1 equality gate, extended to Oct / Nov / Dec on the 8 control parts). Glue only: every computation is a Rust command.
# Run under the engine lock as an own unit:  flock /data/p42-engine.lock systemd-run --unit=tk1125-v4-ctrl --collect --wait -p MemoryMax=40G bash controls_v4.sh
set -u
BE=${BE:-/data/tk1125/retune-v4/bin/alpha-wickentry}          # engine with the axis np AND the tape bound that follows the month (extend_last_day_to_month)
BW=${BW:-/data/tk1125/retune-v4/bin/alpha-wick}               # cache, walk, equity, fastcmp (same tree)
BM=${BM:-/data/tk1125/month-c/bin/alpha-wick.v3}              # calmonth (branch t3/tk1125-month-c-calendar-walks, not landed)
BC=$BW
CTX=${CTX:-/data/tk1125/retune-v3/ctx/one}; O=${O:-/data/tk1125/retune-v4/controls2}; TH=${THREADS:-8}
BASES="r3:0.33:0:1:0;np=1,r2:10:p15:a0.33@1;np=1"
BLOCKS="Oct:2026-10:2026-10-01:2026-10-31 Nov:2026-11:2026-11-01:2026-11-30 Dec:2026-12:2026-12-01:2026-12-18"
mkdir -p $O/logs; : > $O/logs/wall.txt
wall() { echo "WALL $1 threads=$TH rc=$2 $(awk -v a=$3 -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}') s" | tee -a $O/logs/wall.txt; }
parts() { for ph in 0 250 500 750; do printf 'r0-ph%s\tR0 gate cell\t%s\tr3-ph%s\n' $ph $ph $ph; printf 'W10s10-ph%s\tW10s10\t%s\tr2-ph%s\n' $ph $ph $ph; done; }
grep -P '^ctrl-live-onepos\t' /data/tk1125/month-c/cells2.tsv > $O/cell1.tsv
T0=$(date +%s.%N)
for B in $BLOCKS; do
  IFS=: read -r blk ym d0 d1 <<< "$B"; mon="$d0:$d1"; E=$O/$blk/entries; mkdir -p $E
  s=$(date +%s.%N); $BE run --ctx $CTX/$ym --out $E --threads $TH --month $mon --cut-end --bases "$BASES" > $O/logs/entries-$blk.json 2> $O/logs/entries-$blk.err; rc=$?; wall entries-$blk $rc $s; [ $rc = 0 ] || exit 1
  ARGS=""
  while IFS=$'\t' read -r label base ph tag; do
    F=$E/fills-$tag.tsv; C=$O/cache-$tag.bin; W=$O/$blk/walk/$tag; mkdir -p $O/$blk/walk
    s=$(date +%s.%N); $BW cache --fills $F --out $C --threads $TH > $O/logs/cache-$blk-$tag.json 2> $O/logs/cache-$blk-$tag.err; rc=$?; wall cache-$blk-$tag $rc $s; [ $rc = 0 ] || exit 1
    s=$(date +%s.%N); $BW walk --fills $F --cache $C --cells $O/cell1.tsv --out $W --threads $TH > $O/logs/walk-$blk-$tag.json 2> $O/logs/walk-$blk-$tag.err; rc=$?; wall walk-$blk-$tag $rc $s; rm -f $C; [ $rc = 0 ] || exit 1
    printf '%s\t%s\t%s\t%s\t%s\n' $label "$base" $ph $F $W > $O/$blk/runs-$label.tsv
    s=$(date +%s.%N); $BW equity --runs $O/$blk/runs-$label.tsv --cells ctrl-live-onepos --out $O/$blk/eq-$label --cells-file $O/cell1.tsv --fills-part $label > $O/logs/eq-$blk-$label.json 2> $O/logs/eq-$blk-$label.err; rc=$?; wall equity-$blk-$label $rc $s
    ARGS="$ARGS --part $label.$blk=$F:$W"
  done < <(parts)
  mkdir -p $O/$blk/cmp; s=$(date +%s.%N); $BC fastcmp $ARGS --out $O/$blk/cmp > $O/logs/fastcmp-$blk.json 2> $O/logs/fastcmp-$blk.err; rc=$?; wall fastcmp-$blk $rc $s
done
while IFS=$'\t' read -r label base ph tag; do
  $BM calmonth --group Oct=$O/Oct/eq-$label --group Nov=$O/Nov/eq-$label --group Dec=$O/Dec/eq-$label --out $O/cal-$label > $O/logs/cal-$label.json 2> $O/logs/cal-$label.err || echo "calmonth $label rc=$?"
done < <(parts)
echo "WALL total $(awk -v a=$T0 -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}') s" | tee -a $O/logs/wall.txt
