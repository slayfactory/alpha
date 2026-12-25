#!/bin/sh
# Glue: TK-1125 H-553 (PS-1560), the exit by the MACD colour against a clock. `alpha-look exit-clock make` writes the ways out as run
# directories, `book walk --beyond-after` prices them in a few walks, `book flight --lots` reads each as `one-clock/read.sh` does, and
# `alpha-look exit-clock read` / `look` set them against the live one. No engine run. Computes nothing.
# systemd-run --unit=tk1125-exit-clock --collect -p MemoryMax=24G -p CPUQuota=600% -p EnvironmentFile=/root/.chft.env \
#   sh /data/tk1125/exit-clock/exit_clock.sh run
set -eu
X=/data/tk1125/exit-clock; R=${R:-/dev/shm/tk1125-ec}; LOOK=${LOOK:-$X/bin/look}
B=/data/tk1125/lev2/bin/alpha-wickentry-site; T=/data/tk1125/thin-window; L=/data/tk1125/line-wait; C=/data/tk1125/blow-elsewhere/ctx
S=$R/store

# `book flight --lots` over four run directories and a walk: $1 = runs dir, $2 = out, $3 = walk.tsv, $4 = buying power
flight() {
  mkdir -p $2
  runs="$1/p0 $1/p500 $1/p250 $1/p750"
  $B book flight --run $runs --walk $3 --base-run $L/run/p0 $L/run/p500 $L/run/p250 $L/run/p750 --base-walk $L/walk.tsv --names $X/names.tsv \
    --store $S --threads 2 --out $2/flight --lots-cell 3404 --lots $2 --beyond-after --lots-own --lots-step-under 0.0001 \
    --lots-ticks $C/2026-10/ticks.tsv $C/2026-11/ticks.tsv $C/2026-12/ticks.tsv --buying-power $4 > $2/flight.log 2> $2/flight.err || { tail -5 $2/flight.err; exit 1; }
}
walk() { # $1 = runs dir, $2 = out dir
  mkdir -p $2
  $B book walk --beyond-after --fills $1/p0/fills.tsv $1/p500/fills.tsv $1/p250/fills.tsv $1/p750/fills.tsv --store $S --threads 6 \
    --out $2/walk.tsv > $2/walk.summary 2> $2/walk.err || { tail -20 $2/walk.err; exit 1; }
}
if [ "${1:-}" = one ]; then flight $R/x/v/$2 $R/ways/$2 $R/x/v/$2/walk.tsv 500; exit 0; fi

cd $X
free=$(df --output=avail -BG / | tail -1 | tr -dc 0-9); [ "$free" -ge 5 ] || { echo "only $free GB free"; exit 1; }
rm -rf $R; mkdir -p $R u; cp -as /data/tk1125/book-store $S
[ -d u/x1 ] || tar xzf /data/tk1125/one-clock/runs.tgz -C u
awk -F'\t' 'BEGIN{OFS="\t"} {print} $1==1504{$1=3404; print}' $T/names.tsv > names.tsv
grids="0 500 250 750"; runs=""; alt=""
for p in $grids; do runs="$runs $X/u/x1/p$p"; alt="$alt /data/tk1125/recheck/run/p$p"; done
s=$(date +%s)
# every fine lot: the stored lots with no deposit cap
walk u/x1 $R/stored; flight u/x1 $R/all $R/stored/walk.tsv 1000000000; flight u/x1 $R/stored500 $R/stored/walk.tsv 500
echo "stored $(( $(date +%s) - s )) s"; grep cut_own $R/stored500/grids.tsv | head -1 | cut -f1-3,7
s=$(date +%s)
$LOOK exit-clock make --run $runs --alt $alt --fine $R/all/lots.tsv --ticks /data/p42-tk599/tick-store --out $R/x --threads 4 > make.log 2>&1 || { cat make.log; exit 1; }
cat make.log $R/x/replay.tsv; echo "make $(( $(date +%s) - s )) s"
s=$(date +%s)
for c in $(cut -f3 $R/x/variants.tsv | sort -u); do
  walk $R/x/comb/$c $R/walk/$c
  # one walk.tsv a way out, its rows under the live cell's id
  awk -F'\t' -v OFS='\t' -v d=$R/x/v -v c=$c 'FNR==1 && NR==1 { while ((getline l < ARGV[2]) > 0) { split(l, f, "\t"); if (f[3]==c) name[f[1]]=f[2] }; ARGV[2]=""; head=$0; next }
    { o=d "/" name[$2] "/walk.tsv"; if (!(o in seen)) { print head > o; seen[o]=1 }; $2=3404; print > o }' $R/walk/$c/walk.tsv $R/x/variants.tsv
  rm -rf $R/x/comb/$c $R/walk/$c
  echo "walk $c done $(( $(date +%s) - s )) s"
done
s=$(date +%s)
cut -f2 $R/x/variants.tsv | xargs -P 4 -I{} sh $X/exit_clock.sh one {}
echo "flights $(( $(date +%s) - s )) s"
s=$(date +%s)
rm -rf $X/out; mkdir -p $X/out
$LOOK exit-clock read --live $R/ways/live --ways $R/ways --out $X/out
$LOOK exit-clock look --lots $R/ways/live/lots.tsv --clock $R/ways/clock10/lots.tsv --his $R/ways/x2-39-15/lots.tsv --ticks /data/p42-tk599/tick-store --out $X/out/look.tsv
cp make.log $R/x/replay.tsv $R/x/turns.tsv $R/x/hand.txt $X/out/; cp $R/stored500/grids.tsv $X/out/stored-grids.tsv
echo "read $(( $(date +%s) - s )) s"
rm -rf $R; du -sh $X; df -h / | tail -1
echo DONE
