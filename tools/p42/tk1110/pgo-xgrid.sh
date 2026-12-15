#!/bin/bash
# TK-1110 G5 (protocol A6 / D3): the PGO build of the sweep's binary, trained on the evaluator (`alpha breakout xgrid` + `xselect`), and its byte-for-byte equality with the plain build. On srv.
#   systemd-run --unit=tk1110-pgo-<tag> --collect -p MemoryMax=50G bash <src>/tools/p42/tk1110/pgo-xgrid.sh <tag> <src dir> [builds|train|use|verify|all]
# Builds, profile merge and the profile-use build are `tools/p42/tk1054/build-pgo.sh` (PGO_ROOT=/data/tk1110/pgo). Training and verification calls (one set, the same for both): R0a - R0d on the stored
# TK-1108 tables (K0N + K5N), a slice of R1 (s 2.5 / 6, n_tp 4 / 8, t_low 1 / 2, t_high 5 / 10) and of R6 (the same exit axes, rf 0.1 / 0.3), and one seeded `xselect` over R0a and the R1 slice.
# The result files compared: top.csv of every call, join.txt (sha256 of the sorted boxes of every dump), summary.csv, leads.txt and the panel reports of xselect (dump files are in the threads' order and are not compared as files).
set -uo pipefail
TAG=${1:?tag}; SRC=${2:?source dir}; STEP=${3:-all}
export PGO_ROOT=${PGO_ROOT:-/data/tk1110/pgo}
W=$PGO_ROOT/$TAG; BINS=$W/bin; RAW=$W/pgo-raw
SP=$SRC/kb/task/TK-1110/specs; HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); BP=$HERE/../tk1054/build-pgo.sh
TB=${TB:-/data/tk1108/run5/tables}; GRAPH=${GRAPH:-/data/p42-review/fx300rk-jw33-0221/graph.json}; ENT=${ENT:-/data/tk1108/x_entry.txt}
THREADS=${THREADS:-8}; LOG=$W/pgo-xgrid.log
mkdir -p $W/slice; export PRIORITY=speed
say() { echo "$(date -u +%FT%TZ) $*" | tee -a $LOG; }
fail() { say "FAIL $*"; exit 1; }
sed -E 's/^s = .*/s = 2.5 6/; s/^n_tp = .*/n_tp = 4 8/; s/^t_low = .*/t_low = 1 2/; s/^t_high = .*/t_high = 5 10/' $SP/r1_lad.txt > $W/slice/r1.txt
sed -E 's/^s = .*/s = 2.5 6/; s/^n_tp = .*/n_tp = 4 8/; s/^t_low = .*/t_low = 1 2/; s/^t_high = .*/t_high = 5 10/; s/^rf = .*/rf = 0.1 0.3/' $SP/r6_port.txt > $W/slice/r6.txt
calls() {  # <binary> <out dir>
  local BIN=$1 D=$2; rm -rf $D; mkdir -p $D
  local d0="" d5="" w
  for w in $(ls $TB); do d0="$d0 --table $TB/$w/x_e25_cn"; d5="$d5 --table $TB/$w/k5n_e25"; done
  local e0 e5 id f n
  e0=$(sed -n 1p $ENT); e5=$(sed -n 2p $ENT)
  for id in x_e25_cn k5n_e25; do   # the 154 reference cells split by entry as parity_run.sh does
    : > $D/cells-$id.txt; w=$(ls $TB | head -1)
    for f in $TB/$w/$id/xref-*.csv; do n=$(basename $f .csv); n=${n#xref-}; awk -v n="$n" '$1==n' $SP/r0_ref_cells.txt >> $D/cells-$id.txt; done
  done
  xg() { local nm=$1 ds=$2 en=$3; shift 3
    local s=$(date +%s%3N)
    $BIN breakout xgrid $ds --graph $GRAPH --entry "$en" "$@" --out $D/$nm --threads $THREADS --fc --dump --verify-boxes 2 --topk 500 > $D/$nm.log 2>&1 || fail "call $nm (see $D/$nm.log)"
    echo "$nm $(( $(date +%s%3N) - s )) ms" >> $D/walls.txt; }
  # the engine refuses a cell line `fu=1 reentry=2` (fu needs reentry 0): the OFAT line `o_reentry_2` is left out of the two OFAT files (deviation D13 of the protocol)
  awk '!(/reentry=[1-9]/ && /fu=1/)' $SP/r0_k0n_ofat.txt > $D/r0_k0n_ofat.txt; awk '!(/reentry=[1-9]/ && /fu=1/)' $SP/r0_k5n_ofat.txt > $D/r0_k5n_ofat.txt
  xg r0a "$d0" "$e0" --variants $D/r0_k0n_ofat.txt
  xg r0b "$d5" "$e5" --variants $D/r0_k5n_ofat.txt
  xg r0c "$d0" "$e0" --spec $SP/r0_rule.txt
  xg r0d_k0n "$d0" "$e0" --variants $D/cells-x_e25_cn.txt
  xg r0d_k5n "$d5" "$e5" --variants $D/cells-k5n_e25.txt
  xg r1s "$d0" "$e0" --spec $W/slice/r1.txt
  xg r6s "$d0" "$e0" --spec $W/slice/r6.txt
  { echo "panel T_R0A line=K0N base=$D/r0a:0 runs=$D/r0a"; echo "panel T_R1S line=K0N base=$D/r0a:0 runs=$D/r1s"; } > $D/panels.txt
  $BIN breakout xselect --panels $D/panels.txt --out $D/xsel --draws 200 --seed 1110 --threads $THREADS > $D/xsel.log 2>&1 || fail "xselect (see $D/xsel.log)"
}
do_train() {
  rm -rf $RAW/*.profraw; say "train: instrumented binary on the evaluator calls"
  LLVM_PROFILE_FILE=$RAW/%p-%m.profraw calls $BINS/alpha-$TAG-gen $W/train
  ls $RAW/*.profraw > /dev/null 2>&1 || fail "no profraw"; say "train done: $(ls $RAW/*.profraw | wc -l) profraw"
}
do_verify() {
  say "verify: plain and pgo on the same calls"
  calls $BINS/alpha-$TAG-plain $W/verify/plain; calls $BINS/alpha-$TAG-pgo $W/verify/pgo
  local pairs=() f P=$W/verify/plain G=$W/verify/pgo
  for f in r0a r0b r0c r0d_k0n r0d_k5n r1s r6s; do pairs+=(--pair $P/$f/top.csv $G/$f/top.csv); done
  for f in join.txt summary.csv leads.txt T_R0A.txt T_R1S.txt; do pairs+=(--pair $P/xsel/$f $G/xsel/$f); done
  python3 $SRC/tools/registry/guard.py equiv --new $BINS/alpha-$TAG-pgo --old $BINS/alpha-$TAG-plain --scope xgrid "${pairs[@]}" | tee -a $LOG || fail "guard equiv: the outputs differ"
  say "verify: plain vs pgo equal ($(grep -c . $P/walls.txt) calls, walls plain / pgo in $P/walls.txt $G/walls.txt)"
}
. $HERE/../tk1054/engine-lock.sh; p42_lock_acquire || fail "engine lock"   # one engine at a time, held until this script exits
case $STEP in
  builds) bash $BP $TAG $SRC builds;; train) do_train;; use) bash $BP $TAG $SRC use;; verify) do_verify;;
  all) bash $BP $TAG $SRC builds && do_train && bash $BP $TAG $SRC use && do_verify;;
  *) echo "builds|train|use|verify|all"; exit 2;;
esac
