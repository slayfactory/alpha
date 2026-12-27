#!/bin/bash
# TK-1125 risk row, February - July: § 5 of the frozen page - «a defect found then is described and its lots are counted without their $».
# The defect: BABYUSDT, the exit of the lot filled at 1780651800842 ms priced 0.9298 against an entry of 0.01369 by the warm book.
# Copies of the two walks with that lot's $ set to 0 (model and walked), the verified reader and the row's books. The first run carries the word.
set -eu
O=/data/tk1125/newdays/2026-02-01_2026-07-31; R=/data/tk1125/risk-row/2026-02-01_2026-07-31; D=/data/tk1125/risk-row/defect
mkdir -p $D/out
zero() { awk -F'\t' 'BEGIN{OFS="\t"} NR==1{for(i=1;i<=NF;i++)h[$i]=i; print; next} $h["coin"]=="BABYUSDT" && $h["t_in_ms"]=="1780651800842" && $h["status"]=="walked"{$h["net_bps"]=0; $h["real_net_bps"]=0; $h["own_px"]=""; $h["after_px"]=""; n++} {print} END{print n+0 " rows zeroed" > "/dev/stderr"}' "$1" > "$2"; }
zero $O/walk-news.tsv $D/walk-news.tsv
zero $R/walk-life.tsv $D/walk-life.tsv
runs() { for p in 0 500 250 750; do printf '%s ' "$1/p$p"; done; }
/data/tk1125/risk-row/alpha-look risk-set --stage row --runs $(runs $O/sn) --walk $D/walk-news.tsv --life-runs $(runs $R/x) --life-walk $D/walk-life.tsv \
  --days $O/list/days.tsv --ticks $O/list/ctx/*/ticks.tsv --tape /data/p42-tk599/tick-store --store $R/warm-store --stored-only \
  --from 2026-02-01 --to 2026-07-31 --opened /data/tk1125/newdays/open.ok --threads 4 --out $D/out
rm $D/walk-news.tsv $D/walk-life.tsv
echo DONE
