#!/usr/bin/env bash
# Glue: TK-1125 site, the trades of 1 February - 31 July 2026 (`kb/task/TK-1125/site-feb-jul.md`). Run from the PC, all work on srv. No engine run: the lots come from the
# stored passes of the look (`/data/tk1125/newdays/2026-02-01_2026-07-31/`, the risk row's `/data/tk1125/risk-row/…`), their walks and warm books. Computes nothing:
# `book flight --lots` sizes and prices the lots (an exit without a book charged from cell 1504's lots, as `one-clock-live`), `alpha-look risk-set --stage site --only-f1`
# applies the three levers. Fixed 500 $ at leverage 1 alone: the stored passes hold no run at `rd=1000` and no `fills-cap.tsv`. Binaries: build-srv.sh into $BIN.
#   bash tools/p42/tk1125/macd_site/febjul.sh lots                     # the lots of the three books, the readers' grid-0 rows
#   bash tools/p42/tk1125/macd_site/line4.sh lots|export|check step-fj|risk-fj|riskls-fj
#   bash tools/p42/tk1125/macd_site/febjul.sh install                  # the three books and their tick files into the page; next.html
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../../_ssh.sh"
cd "$(dirname "$0")"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes); HOST=root@5.231.25.224
F=/data/tk1125/site-fj; PAGE=/data/pages/ml; D=/data/tk1125/newdays/2026-02-01_2026-07-31; Q=/data/tk1125/risk-row/2026-02-01_2026-07-31
case ${1:?lots|install} in
lots)
  ssh "${KEY[@]}" "$HOST" "cat > $F/lots.sh" <<'SH'
set -eu
F=/data/tk1125/site-fj; D=/data/tk1125/newdays/2026-02-01_2026-07-31; Q=/data/tk1125/risk-row/2026-02-01_2026-07-31
exec > $F/lots.log 2>&1
B=$F/bin/alpha-wickentry; LOOK=$F/bin/alpha-look; G="0 500 250 750"
ticks=$(ls $D/list/ctx/*/ticks.tsv)
runs() { for p in $G; do printf '%s ' "$1/p$p"; done; }
{ printf 'cell\tname\tlabel\tbase\n'; for c in 1504 3404 3405; do printf '%s\tq-be5-w1000-bb2\tall-be5-4ms-bx2\t0\n' $c; done; } > $F/names.tsv
flight() { # <out> <cell> <buying power> <step under> <runs> <walk> <books> [more]
  out=$1; cell=$2; power=$3; under=$4; dirs=$5; walk=$6; store=$7; shift 7
  mkdir -p $out
  $B book flight --run $dirs --walk $walk "$@" --names $F/names.tsv --store $store --threads 3 --out $out/flight --lots-cell $cell --lots $out --charge-cell 1504 \
    --lots-own --lots-step-under $under --lots-ticks $ticks --buying-power $power > $out/flight.log 2> $out/flight.err || { tail -5 $out/flight.err; exit 1; }
  grep -h 'kept lots' $out/flight.log
}
# «Мелкий шаг»: cell 3404, fine step, one 500 $ deposit
flight $F/step/out/f1 3404 500 0.0001 "$(runs $D/sn)" $D/walk-news.tsv $D/warm-store
# the 1 s life, every lot; the deposit and the fine step are the levers' reader's
flight $F/risk/c3405 3405 1000000000 1 "$(runs $Q/x)" $Q/walk-life.tsv $Q/warm-store --base-run $(runs $D/sn) --base-walk $D/walk-news.tsv
i=0; for p in $G; do mkdir -p $F/risk/c3405/runs/p$i; cp $Q/x/p$p/blow-orders.tsv $F/risk/c3405/runs/p$i/; i=$((i + 1)); done
for take in "" --no-take; do
  o=$F/risk; [ -z "$take" ] || o=$F/risk-ls
  mkdir -p $o/out $o/site
  $LOOK risk-set --stage site --only-f1 $take --life $F/risk/c3405 --ticks $ticks --store $Q/warm-store --from 2026-02-01 --to 2026-07-31 --out $o/out --threads 3
  cp $o/out/take.tsv $o/site/take.tsv
done
# what the chart draws of an order's life: the engine's dump of the cell
mkdir -p $F/step/dump $F/risk/dump
cp $D/sn/p0/fills.tsv $D/sn/p0/blow-orders.tsv $F/step/dump/
awk -F'\t' 'BEGIN{OFS="\t"} NR==1{print; next} $1==1504{$1=3404; print}' $D/run/p0/macd-shape.tsv > $F/step/dump/macd-shape.tsv
cp $Q/x/p0/fills.tsv $Q/x/p0/blow-orders.tsv $Q/x/p0/macd-shape.tsv $F/risk/dump/
for f in step/out/f1 risk/out/f1 risk-ls/out/f1; do echo "== $f"; cut -f2,3,4,6,7,15,17 $F/$f/grid0.tsv; done
# every grid: the step book's mean of four grids against the stored row of the look (one-clock-live, cell 3404, fine step)
head -2 $F/step/out/f1/grids.tsv | cut -f1-10
awk -F'\t' 'NR==1 || ($2=="fine" && $3=="all")' $D/one-clock-live/rows.tsv | cut -c1-200
SH
  ssh "${KEY[@]}" "$HOST" "systemd-run --quiet --unit=tk1125-site-fj-lots --collect --wait --pipe -p MemoryMax=30G -p EnvironmentFile=/root/.chft.env bash $F/lots.sh || { tail -15 $F/lots.log; exit 1; }; cat $F/lots.log";;
install)
  # the books already there stay byte-equal: every file of data/runs and the served index.html, hashed before and after
  ssh "${KEY[@]}" "$HOST" "set -e; cd $PAGE; hash() { (md5sum index.html; find data/runs -type f ! -path 'data/runs/wk-step-fj/*' ! -path 'data/runs/wk-risk-fj/*' ! -path 'data/runs/wk-risk-ls-fj/*' -print0 | sort -z | xargs -0 md5sum); }
    hash > $F/before.md5
    n=0; kept=0; for f in $F/page/data/book/*.json.gz; do t=$PAGE/data/book/\${f##*/}; if [ -e \$t ]; then kept=\$((kept+1)); else mv \$f \$t; n=\$((n+1)); fi; done
    echo \"tick files: \$n new, \$kept already there (left as they are)\"
    for b in wk-step-fj wk-risk-fj wk-risk-ls-fj; do test ! -e data/runs/\$b; cp -r $F/page/data/runs/\$b data/runs/\$b; done
    hash > $F/after.md5
    cmp $F/before.md5 $F/after.md5 && echo \"byte-equal: \$(wc -l < $F/after.md5) files of the books and index.html\"; df -h / | tail -1"
  tr -d '\r' < next.html | ssh "${KEY[@]}" "$HOST" "cat > $F/next.html && { test -e $PAGE/next.html.pre-fj || cp -p $PAGE/next.html $PAGE/next.html.pre-fj; } && cp $F/next.html $PAGE/next.html && md5sum $PAGE/index.html $PAGE/next.html";;
*) exit 2;;
esac
