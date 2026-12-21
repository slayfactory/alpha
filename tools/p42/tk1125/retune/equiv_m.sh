#!/usr/bin/env bash
# TK-1125 run M: the Equiv probe of the run M code (a geometric ladder past 12 rungs, `gen --ln-wide`, wider rung columns of the fills tables) against the binary of its base (run L 2 = speed-2 engine, e020fecd2: master has no `lr` key yet, so cell 373 cannot run on it), on OLD cells only (no new key on, nothing changes by design).
#   1. engine: the base binary and the run M binary over 2 old cells of run L (row 0 = the centre, row 373 = run L's best; 12 coins, 4 phases, tune blocks, ONE thread, --marks): the 8 output files byte for byte
#   2. gen: the run M binary WITHOUT --ln-wide regenerates run L's `cells-lad.tsv` byte for byte
#   3. tables: the run M binary's `ladder-tables` over run L's data (edge stage, scored file, fills of the dump pass) writes the same files as run L's `tables/` (the rung columns stay 12 for a ladder of 11 rungs)
# usage on srv: bash equiv_m.sh   (env OLD, NEW = the binaries; W = the work dir). The engine passes run under the engine lock, systemd-run, never pkill.
set -u
W=${W:-/data/tk1125/retune-m/equiv}; P=/data/tk1125/equiv-probe
OLD=${OLD:-$P/bin/alpha-wickentry-branch}   # md5 246664ae7e55abfcb9143f1574ab53ba, built from e020fecd2
NEW=${NEW:-/data/tk1125/retune-m/bin/alpha-wickentry}
L=/data/tk1125/retune-l; PJ=/data/tk1125/retune-j; PK=/data/tk1125/retune-k; R=/data/tk1125/retune
CTX=/data/tk1125/retune-v3/ctx/one
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
mkdir -p "$W"; cd "$W"
md5sum "$OLD" "$NEW" | tee md5.txt
{ head -1 $L/cells-l.tsv; awk -F'\t' '$1==0||$1==373' $L/cells-l.tsv; } > cells-2.tsv
wc -l < cells-2.tsv | sed 's/^/cells-2.tsv lines (header + 2): /'
for v in old new; do
  b=$OLD; [ $v = new ] && b=$NEW
  rm -rf "out-$v"; mkdir -p "out-$v"
  s=$(date +%s.%N)
  flock /data/p42-engine.lock systemd-run --unit="tk1125-m-equiv-$v" --collect --wait -p MemoryMax=40G \
    bash -c "$b retune run --stage equiv --cells $W/cells-2.tsv --ctx-root $CTX --blocks $BLOCKS --phases 0,250,500,750 --threads 1 --d0 10000 --only $(cat $P/coins12.txt) --marks --out $W/out-$v > $W/out-$v/stdout.json 2> $W/out-$v/stderr.log"
  echo "WALL equiv $v rc=$? $(awk -v a=$s -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}') s"
done
eq=0; n=0
for f in book.tsv cells.tsv coin3.tsv endlots.tsv margin-positions.tsv margin.tsv marks.tsv positions.tsv; do
  n=$((n+1)); if cmp -s "out-old/$f" "out-new/$f"; then eq=$((eq+1)); else echo "DIFF $f"; fi
  printf '%s %s lines\n' "$f" "$(wc -l < out-new/$f)"
done
echo "EQUIV engine: $eq of $n files byte-equal (base binary vs run M binary)"
# 2. gen
cd $R && $NEW retune gen --axes axes.tsv --kind joint --centre $PJ/cells-j.tsv:0 \
  --levels 'E6=0.3,0.35,0.4,0.45,0.5,0.6,0.7;E8=1,2,3;E7=8,10,12;E14=0,6' --group edge:l:0 --first-id 0 --out "$W/cells-lad-new.tsv" > "$W/gen.out" 2>&1
if cmp -s "$W/cells-lad-new.tsv" $L/cells-lad.tsv; then echo "EQUIV gen: cells-lad.tsv of run L byte-equal ($(wc -l < $L/cells-lad.tsv) lines)"; else echo "DIFF gen"; fi
# 3. tables (the final call of run L: with the fills of the dump pass and the speed file)
rm -rf "$W/tables-new"; mkdir -p "$W/tables-new"
$NEW retune ladder-tables --edge $L/edge --scored $L/registered/cells-scored.tsv --ref-scored $L/ref/cells-k-scored.tsv --ref-best 2874 --ref-best2 2901 --run l \
  --ref-edge $PJ/edge --eq 0=0 --ref-edge2 $PK/edge --eq2 "$(cat $L/eq-k.txt)" --dump-first 1 --dump-top 12 --fills $L/dump/fills.tsv --speed-in $L/speed-in.tsv --out "$W/tables-new" > "$W/tables.out" 2>&1
tn=0; te=0
for f in $L/tables/*; do
  b=$(basename $f); tn=$((tn+1))
  if cmp -s "$f" "$W/tables-new/$b"; then te=$((te+1)); else echo "DIFF tables/$b"; fi
done
echo "EQUIV tables: $te of $tn files of run L's tables/ byte-equal"
