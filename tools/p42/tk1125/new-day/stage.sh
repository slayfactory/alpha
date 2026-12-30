#!/bin/bash
# Glue: TK-1125 new-day chain, the books to `last` beside the live page as /stage-<last>/ (`week-dec28/stage.sh`), symlinks only but
# the new page file; the live page is not touched. usage (srv): stage.sh <first> <last> [remove]
set -euo pipefail
. "$(dirname "$0")/env.sh"
T=$P/stage-$L; N=$W/exp/page
rm -rf "${T:?}"
[ "${3:-}" = remove ] && exit 0
mkdir -p $T/data/runs $T/data/book
cp $N/index.html $T/index.html
ln -s $P/sitecount.wasm $T/sitecount.wasm
for f in $P/*; do n=${f##*/}; case $n in index.html|sitecount.wasm|data|stage*) ;; *) ln -s $f $T/$n ;; esac; done
for f in $P/data/*; do case ${f##*/} in runs|book) ;; *) ln -s $f $T/data/${f##*/} ;; esac; done
for f in $P/data/runs/*; do case ${f##*/} in wk-v[1-4]) ;; *) ln -s $f $T/data/runs/${f##*/} ;; esac; done
for b in 1 2 3 4; do ln -s $N/data/runs/wk-v$b $T/data/runs/wk-v$b; done
# the tick files: the live ones, the new books' over them
(cd $P/data/book && find . -maxdepth 1 -type f -printf '%f\0') | (cd $T/data/book && xargs -0 -I{} ln -s $P/data/book/{} {})
# (none when the live tick files cover every lot)
shopt -s nullglob
for f in "$N"/data/book/*; do n=${f##*/}; rm -f "${T:?}/data/book/${n%.gz}"; ln -sfn "$f" "$T/data/book/$n"; done
du -sh $T; df -h /data | tail -1
echo "staged: http://5.231.25.224:8090/stage-$L/"
