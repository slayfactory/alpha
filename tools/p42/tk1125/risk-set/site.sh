#!/usr/bin/env bash
# Glue: TK-1125 H-601 item 5, the book «Меньше риска» staged beside the served ones (run from the PC, all work on srv). `index.html` is
# not touched. Needs `week.sh` done. Computes nothing: `alpha-look risk-set --stage site` sizes the lots, `../macd_site/line4.sh ...
# risk` exports them into a staging page dir and holds each counting against its reader's row.
# `ls` = the same book without the take (the page's setting «тейк на половину: нет»), its own directories.
#   bash tools/p42/tk1125/risk-set/site.sh lots|export|install [ls]
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../../_ssh.sh"
cd "$(dirname "$0")"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes); HOST=root@5.231.25.224
P=/data/tk1125/risk-set; W=$P/week; R=$P/site; PAGE=/data/pages/ml; L=../macd_site/line4.sh
C=/data/tk1125/week1225/list/ctx
case ${2:-} in
  "") B=$P/alpha-look; O=$W/out; TAKE=; RUN=wk-risk; CASE=risk;;
  ls) Q=/data/tk1125/risk-set-ls; B=/data/tk1125/risk-set-late/alpha-look; O=$Q/out; R=$Q/site; TAKE=--no-take; RUN=wk-risk-ls; CASE=riskls;;
  *) exit 2;;
esac
case ${1:?lots|export|install} in
lots)
  ssh "${KEY[@]}" "$HOST" "set -e; mkdir -p $R
    systemd-run --quiet --unit=tk1125-risk-set-site --collect --wait --pipe -p MemoryMax=40G -p EnvironmentFile=/root/.chft.env \
      $B risk-set --stage site $TAKE --base $W/c3404 --life $W/c3405 --life2 $W/c3405x2 --ticks $C/2026-10/ticks.tsv $C/2026-11/ticks.tsv $C/2026-12/ticks.tsv \
      --from 2026-10-01 --to 2026-12-25 --out $O --threads 6
    cp $O/take.tsv $R/take.tsv"
  bash $L lots $CASE;;
export)
  WICK_END=2026-12-25 FLOOR=3 PROCS=6 bash $L export $CASE
  bash $L check $CASE;;
install)
  # the books already there stay byte-equal: every file of data/runs and the served page, hashed before and after
  ssh "${KEY[@]}" "$HOST" "set -e; hash() { (cd $PAGE; md5sum index.html; find data/runs -type f ! -path 'data/runs/$RUN/*' -print0 | sort -z | xargs -0 md5sum); }
    hash > $R/before.md5
    test ! -e $PAGE/data/runs/$RUN
    n=0; kept=0; for f in $R/page/data/book/*.json; do t=$PAGE/data/book/\${f##*/}; if [ -e \$t ]; then kept=\$((kept+1)); else cp \$f \$t; n=\$((n+1)); fi; done
    echo \"tick files: \$n new, \$kept already there (left as they are)\"
    cp -r $R/page/data/runs/$RUN $PAGE/data/runs/$RUN
    hash > $R/after.md5
    cmp $R/before.md5 $R/after.md5 && echo \"byte-equal: \$(wc -l < $R/after.md5) files of the books and index.html\""
  tr -d '\r' < ../macd_site/next.html | ssh "${KEY[@]}" "$HOST" "cat > $R/next.html && { test ! -e $PAGE/next.html || cp -p $PAGE/next.html $PAGE/next.html.pre-risk2; } && cp $R/next.html $PAGE/next.html && md5sum $PAGE/index.html $PAGE/next.html";;
*) exit 2;;
esac
