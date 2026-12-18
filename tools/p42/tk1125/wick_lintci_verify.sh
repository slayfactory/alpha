#!/bin/bash
# TK-1125 lint-style rewrite of src/wicknull, src/wickwalk (stop modes, selnull, tables): the new binaries against the STORED outputs of the earlier ones, byte for byte (`cmp`). Glue only (the computation is Rust, В-339).
#   systemd-run --unit=tk1125-lintci --collect -p MemoryMax=40G -p Nice=10 -E P42_MODE=shared bash wick_lintci_verify.sh <alpha-wick> <alpha-wicknull> <step> [<step> ...]
# steps:  eq        `walk` of the 102 + 5 P5d cells on r3-ph0: rows.f64 / m.f64 / cells.txt against the old binary's files
#         g56       `walk` of the 47 stop cells on the 8 base-phases + `tables`: rows.f64 / m.f64 against g56/out, tables.csv / tables.md against g56/tables
#         nulls     `alpha-wicknull null` + `metrics` over the NEW walk outputs of `g56` (the six files against g56nulls/rust) and `nulls.csv` / `nulls-k.csv` (against g56nulls/tables)
#         p5b       `alpha-wicknull null` + `metrics` of P5b (the six files against wicknull/p5b/rust)
#         selnull   `alpha-wick selnull` 200 draws x 8 base-phases: mtm-null.csv / mtm-null-draws.csv against g56/mtm-null (3 threads, about 10 min)
#         time      the P5b null stage, the earlier binary ($OLDN) and the new one alternately, 8 threads, $REP repeats each (run it with P42_MODE=exclusive)
# Output: $O (default /data/tk1125/lintci/run); every line `SAME <file>` or `DIFFER <file>`, the last line `RESULT differing=<n>`.
B=${1:?binary alpha-wick}; N=${2:?binary alpha-wicknull}; shift 2
W=/data/tk1125/wickwalk; G=$W/g56; R=/data/tk1125; NG=$R/g56nulls
O=${O:-/data/tk1125/lintci/run}; TH=${TH:-3}
OLDN=${OLDN:-$R/wicknull/bin/alpha-wicknull}; REP=${REP:-3}
PY=/data/tk592/venv/bin/python
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/engine-lock.sh"
p42_lock_acquire || { echo "engine lock not taken"; exit 1; }
mkdir -p "$O"
nd=0
t() { local TIMEFORMAT="STEP-WALL wall=%R s user=%U s sys=%S s"; echo "STEP $(printf '%s ' "$@" | cut -c1-150)"; time "$@"; }
same() { if cmp -s "$1" "$2"; then echo "SAME $2"; else echo "DIFFER $2 (reference $1)"; nd=$((nd+1)); fi; }
echo "cores $(nproc) load $(cut -d' ' -f1-3 /proc/loadavg) threads $TH binaries $(md5sum "$B" | cut -c1-12) $(md5sum "$N" | cut -c1-12)"
REFS='ph0|ref,ph250|ref,ph500|ref,ph750|ref'
for s in "$@"; do
  case $s in
    eq)
      t $B walk --fills $W/in/fills-r3-ph0.tsv --cache $W/cache/r3-ph0.bin --cells $W/in/cells102.tsv --out $O/eq102 --threads $TH > $O/eq102.out 2>&1
      t $B walk --fills $W/in/fills-r3-ph0.tsv --cache $W/cache/r3-ph0.bin --cells $W/in/cells-p5d.tsv --out $O/eqp5d --threads $TH > $O/eqp5d.out 2>&1
      for f in rows.f64 m.f64 cells.txt; do
        same $W/out/cells102-r3-ph0-t3/$f $O/eq102/$f
        same $W/out/cells-p5d-r3-ph0-t3/$f $O/eqp5d/$f
      done ;;
    g56)
      mkdir -p $O/out
      for tag in r3-ph0 r2-ph0 r3-ph250 r2-ph250 r3-ph500 r2-ph500 r3-ph750 r2-ph750; do
        t $B walk --fills $W/in/fills-$tag.tsv --cache $W/cache/$tag.bin --cells $G/cells-g56.tsv --out $O/out/g56-$tag --threads $TH > $O/walk-$tag.out 2> $O/walk-$tag.err
        for f in rows.f64 m.f64 cells.txt; do same $G/out/g56-$tag/$f $O/out/g56-$tag/$f; done
      done
      sed "s#$G/out/#$O/out/#" $G/runs.tsv > $O/runs.tsv
      mkdir -p $O/tables
      t $B tables --runs $O/runs.tsv --out $O/tables > $O/tables.out 2>&1
      for f in tables.csv tables.md; do same $G/tables/$f $O/tables/$f; done ;;
    nulls)
      sed "s#$G/out/#$O/out/#" $NG/walks.tsv > $O/walks.tsv
      IN=(--walks $O/walks.tsv --extra $R/wicknull/p5b/nullin --extra-cells "$REFS")
      mkdir -p $O/nulls-rust $O/nulls-tables
      t $N null "${IN[@]}" --jobs $NG/jobs.tsv --out $O/nulls-rust --threads $TH 2>&1 | tail -2
      t $N metrics "${IN[@]}" --out $O/nulls-rust 2>&1 | tail -2
      for f in null.tsv per-coin.tsv summary.tsv units.txt verdict-k.tsv verdict.tsv; do same $NG/rust/$f $O/nulls-rust/$f; done
      (cd "$HERE" && t $PY wick_g56_nulls.py table $O/nulls-rust $O/nulls-tables 2>&1 | tail -2)
      for f in nulls.csv nulls-k.csv; do same $NG/tables/$f $O/nulls-tables/$f; done ;;
    p5b)
      mkdir -p $O/p5b
      t $N null --in $R/wicknull/p5b/nullin --jobs $R/wicknull/p5b/jobs.tsv --out $O/p5b --threads 8 2>&1 | tail -2
      t $N metrics --in $R/wicknull/p5b/nullin --out $O/p5b 2>&1 | tail -2
      for f in null.tsv per-coin.tsv summary.tsv units.txt verdict-k.tsv verdict.tsv; do same $R/wicknull/p5b/rust/$f $O/p5b/$f; done ;;
    selnull)
      mkdir -p $O/mtm-null
      t $B selnull --runs $G/mtm-null/runs.tsv --cells $G/cells-g56.tsv --out $O/mtm-null --base stk-rgk0.25 --test stk-rgk0.25-offw --seeds 200 --seed 7 --threads $TH > $O/mtm-null/selnull.out 2>&1
      for f in mtm-null.csv mtm-null-draws.csv; do same $G/mtm-null/$f $O/mtm-null/$f; done ;;
    time)
      mkdir -p $O/time
      for i in $(seq 1 $REP); do
        for b in "$OLDN" "$N"; do
          echo "RUN $(basename "$(dirname "$(dirname "$b")")")/$(basename "$b") md5 $(md5sum "$b" | cut -c1-8) rep $i"
          "$b" null --in $R/wicknull/p5b/nullin --jobs $R/wicknull/p5b/jobs.tsv --out $O/time --threads 8 2>&1 | tail -1
        done
      done ;;
    *) echo "unknown step $s"; exit 2 ;;
  esac
done
echo "RESULT differing=$nd"
echo "DONE $(date -u +%FT%TZ)"
