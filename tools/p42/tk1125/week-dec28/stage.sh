#!/bin/bash
# Glue: TK-1125 26 - 28.12, the 4 ms books to 28.12 beside the live page as /stage28/ (`site-6ms/stage.sh` over `week-dec28/export.sh`), symlinks only but the new page file, for the clicks before the
# live page is replaced; `stage.sh remove` takes it away. usage (srv): stage.sh [remove]
set -euo pipefail
P=/data/pages/ml; S=$P/stage28; W=/dev/shm/tk1125-dec28; N=$W/exp/page
rm -rf $S
[ "${1:-}" = remove ] && exit 0
mkdir -p $S/data/runs $S/data/book
cp $N/index.html $S/index.html
ln -s $P/sitecount.wasm $S/sitecount.wasm
for f in $P/*; do n=${f##*/}; case $n in index.html|sitecount.wasm|data|stage*) ;; *) ln -s $f $S/$n ;; esac; done
for f in $P/data/*; do case ${f##*/} in runs|book) ;; *) ln -s $f $S/data/${f##*/} ;; esac; done
for f in $P/data/runs/*; do case ${f##*/} in wk-v[1-4]) ;; *) ln -s $f $S/data/runs/${f##*/} ;; esac; done
for b in 1 2 3 4; do ln -s $N/data/runs/wk-v$b $S/data/runs/wk-v$b; done
# the tick files: the live ones, the new books' over them
(cd $P/data/book && find . -maxdepth 1 -type f -printf '%f\0') | (cd $S/data/book && xargs -0 -I{} ln -s $P/data/book/{} {})
for f in $N/data/book/*; do n=${f##*/}; rm -f $S/data/book/${n%.gz}; ln -sfn $f $S/data/book/$n; done
du -sh $S; df -h /data | tail -1
