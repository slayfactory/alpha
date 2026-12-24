#!/bin/sh
# Glue: TK-1125 H-540 step 2, the walk with the mended exits (`book walk --beyond-after`, as PS-1529's R step) of cell 1701 over the
# coin-hours of the object's lots (out/lots.tsv of the step-1 run). Gate first: without the flag every row's lot-alone $ must equal the
# stored walk's. Computes nothing. The vendor's key comes from the unit's environment file.
# systemd-run --unit=tk1125-behind-walk --collect -p MemoryMax=12G -p CPUQuota=300% -p CPUWeight=10 \
#   -p EnvironmentFile=/root/.chft.env sh /data/tk1125/behind/behind_walk.sh
set -eu
D=/data/tk1125; P=$D/behind; R=$D/recheck; S=/dev/shm/tk1125-behind-store; BIN=$D/lev2/bin/alpha-wickentry-beyond
s=$(date +%s)
mkdir -p $P/fills
fills=
for p in 0 500 250 750; do
  # the fills of the cell in a coin-hour that holds a lot of the object
  awk -F'\t' 'NR==FNR { if (FNR>1) h[$1" "int($4/3600000)]=1; next }
    FNR==1 { print; next } $1==1701 && (($5" "int($12/3600000)) in h || ($5" "int(($12-100)/3600000)) in h)' \
    $P/out/lots.tsv $R/run/p$p/fills.tsv > $P/fills/p$p.tsv
  fills="$fills fills/p$p.tsv"
done
wc -l $P/fills/*.tsv
rm -rf $S
cp -as $D/book-store $S
cd $P
$BIN book walk --fills $fills --cells 1701 --store $S --threads 3 --out walk-off.tsv > walk-off.summary 2> walk-off.err || { tail -5 walk-off.err; rm -rf $S; exit 1; }
# phase coin sd t_in t_out status solo_real_usd
awk -F'\t' 'NR==FNR { if ($2==1701) w[$3" "$5" "$8" "$10" "$12]=$16" "$23; next }
  FNR>1 { n++; k=$3" "$5" "$8" "$10" "$12; if (!(k in w)) miss++; else if (w[k]!=$16" "$23) differ++ }
  END { printf "gate: %d rows, %d not in the stored walk, %d differ\n", n, miss+0, differ+0; exit (miss+differ > 0) }' \
  $R/walk.tsv walk-off.tsv
$BIN book walk --beyond-after --fills $fills --cells 1701 --store $S --threads 3 --out walk-beyond.tsv > walk-beyond.summary 2> walk-beyond.err || { tail -5 walk-beyond.err; rm -rf $S; exit 1; }
rm -rf $S
cat walk-beyond.summary
# cell 1700's mended walk (PS-1529 R step) beside: the loader prices an unknown lot by the base cell's walked lots
[ "$(head -1 walk-beyond.tsv)" = "$(head -1 $D/passport/walk-beyond.tsv)" ] || { echo "the two walks differ in their head"; exit 1; }
{ cat walk-beyond.tsv; tail -n +2 $D/passport/walk-beyond.tsv; } > walk-mended.tsv
echo "wall $(($(date +%s) - s)) s"
echo DONE
