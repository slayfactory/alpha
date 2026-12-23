#!/bin/sh
# Glue: TK-1125, grid 0 after the merge of master ae73fe299: fills.tsv of cells 401 / 421 with wx=1 against line-flight/run and of cells
# 1401 / 2401 against run/. The files are KEPT in gate-merged/; computes nothing.
# systemd-run --unit=tk1125-wx-gate2 --collect -p MemoryMax=40G flock /data/p42-engine.lock sh /data/tk1125/next-extreme/gate_merged.sh
set -eu
P=/data/tk1125/next-extreme; L=/data/tk1125/line-flight; BIN=$P/alpha-wickentry; G=$P/gate-merged
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
free() { f=$(df --output=avail -BG / | tail -1 | tr -dc 0-9); [ "$f" -ge 16 ] || { echo "only $f GB free"; exit 1; }; }
rows() { awk -F'\t' -v c="$2" 'NR==1||$1==c' "$1"; }
cd $P; md5sum $BIN
for set in wx1 wx; do
  free; O=$G/$set; mkdir -p $O; s=$(date +%s)
  if [ $set = wx1 ]; then
    CTX=/data/tk1125/retune-v3/ctx/one
    ONLY="--only $(for b in 2026-10 2026-11 2026-12; do tail -n +2 $CTX/$b/windows.tsv | cut -f2; done | sort -u | grep -vx LYNUSDT | paste -sd,)"
    awk -F'\t' 'BEGIN{OFS="\t"} NR==1{print;next} $1==401||$1==421{$3=$3";wx=1"; print}' $L/cells-p0.tsv > $O/cells.in
    cells="401 421"; ref=$L/run/p0
  else
    CTX=/data/tk1125/blow-elsewhere/ctx; ONLY=
    awk -F'\t' 'NR==1||$1==1401||$1==2401' $P/run/p0/cells.in > $O/cells.in
    cells="1401 2401"; ref=$P/run/p0
  fi
  [ "$(wc -l < $O/cells.in)" -eq 3 ]
  $BIN retune run --stage dump-site --cells $O/cells.in --ctx-root $CTX --blocks $BLOCKS $ONLY --phases 0 --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 900 --out $O > $O/stdout.json 2> $O/stderr.log || { tail -5 $O/stderr.log; exit 1; }
  for c in $cells; do
    rows $ref/fills.tsv $c > $O/fills-$c.ref.tsv; rows $O/fills.tsv $c > $O/fills-$c.tsv
    echo "cell $c fills $(cmp -s $O/fills-$c.ref.tsv $O/fills-$c.tsv && echo equal || echo DIFFER) rows $(wc -l < $O/fills-$c.tsv) ref $(wc -l < $O/fills-$c.ref.tsv) md5 $(md5sum < $O/fills-$c.tsv | cut -c1-32)"
  done
  echo "$set wall $(( $(date +%s) - s )) s"
done
du -sh $G; df -h / | tail -1
