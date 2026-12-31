#!/bin/bash
# Glue: TK-1125 new-day chain, the four books into a scratch page (`site-sets/srv.sh export` with its last day `last` and the tick
# files of the link store), the live page untouched (`week-dec28/export.sh`). Books go side by side, each on its own copy of the
# scratch page whose tick files are links to the live ones (a covering one is not built again); then the copies are put together in
# the order 4 3 2 1 by the exporter's own rule (a tick file whose window covers the new one stays). usage (srv): export.sh <first> <last>
set -euo pipefail
. "$(dirname "$0")/env.sh"
E=${W:?}/exp; CODE=$SRC/tools/p42/tk1125; AT_ONCE=${BOOKS_AT_ONCE:-1}
rm -rf "${E:?}" "$W"/exp-[1-4]; mkdir -p $E/page/data/runs $E/page/data/book
cp $CODE/macd_site/index.html $E/page/index.html; cp $P/sitecount.wasm $E/page/

one() { # <book>
  local B=$1 X=$W/exp-$1 s n; s=$(date +%s)
  mkdir -p $X/page/data/runs $X/page/data/book $X/src/tools/p42 $X/site
  cp -a $SRC/tools/p42/. $X/src/tools/p42/
  sed -i "s/^N=\/data\/tk1125\/newdays; END=2026-12-25\$/N=\/data\/tk1125\/newdays; END=$L/" $X/src/tools/p42/tk1125/site-sets/srv.sh
  sed -i "s|^ROOT = \"/data/p42-tk599/tick-store\"|ROOT = \"$STORE\"|" $X/src/tools/p42/tk1125/coin_fit.py
  sed -i "s|TS=\"/data/p42-tk599/tick-store\"|TS=\"$STORE\"|" $X/src/tools/p42/tk1125/macd_site/volumes.py
  grep -q "END=$L" $X/src/tools/p42/tk1125/site-sets/srv.sh && grep -q "^ROOT = \"$STORE\"" $X/src/tools/p42/tk1125/coin_fit.py && grep -q "TS=\"$STORE\"" $X/src/tools/p42/tk1125/macd_site/volumes.py || { echo "STOP: a path not set"; return 1; }
  ln -sfn /tmp/tk1125-po/fj/new4 $X/fj; ln -sfn /tmp/tk1125-exam2/B/new $X/augsep; ln -sfn $S/all $X/oct; ln -sfn $W/site-new/$B $X/site/$B
  cp $E/page/index.html $E/page/sitecount.wasm $X/page/
  (cd $P/data/book && find . -maxdepth 1 -type f -name '*.json.gz' -printf '%f\0') | (cd $X/page/data/book && xargs -0 -I{} ln -s $P/data/book/{} {})
  # a trade that left a day before the first new one is built from days that have not changed: the run before's file is taken
  W=$X PAGE=$X/page P42_TICKS26=$STORE EXPORT_PROCS=${THREADS:-4} WICK_CACHE=$W/cache/$B WICK_CACHE_PREV=$PREV/cache/$B WICK_CACHE_BEFORE=$(( (FD - 1) * 86400000 )) VOL_PREV=$PREV/exp/page/data/runs/wk-v$B nice -n 10 bash $X/src/tools/p42/tk1125/site-sets/srv.sh export $B > $W/export-$B.log 2>&1 || { tail -15 $W/export-$B.log; return 1; }
  echo "export $B $(( $(date +%s) - s )) s"
}

pids=(); bad=0; s=$(date +%s)
for B in 4 3 2 1; do
  ram 10; one $B & pids+=($!)
  if [ ${#pids[@]} -ge $AT_ONCE ]; then for pid in "${pids[@]}"; do wait $pid || bad=1; done; pids=(); fi
done
for pid in "${pids[@]}"; do wait $pid || bad=1; done
[ $bad = 0 ] || { echo "STOP: an export failed"; exit 1; }
for B in 4 3 2 1; do
  grep -E "^w[0-9]+:|^book:|FAIL|byte-equal" $W/export-$B.log | cut -c1-200
  mv "$W/exp-$B/page/data/runs/wk-v$B" $E/page/data/runs/
  # the tick files this book built (regular files; the links are the live page's own)
  python3 -I - "$W/exp-$B/page/data/book" "$E/page/data/book" <<'PY'
import gzip, os, re, shutil, sys
src, dst = sys.argv[1:]
def window(p):
    with gzip.open(p, "rb") as fh:
        head = fh.read(400).decode("utf-8", "replace")
    lo, hi = re.search(r'"lo":(\d+)', head), re.search(r'"hi":(\d+)', head)
    return (int(lo.group(1)), int(hi.group(1))) if lo and hi else None
moved = kept = 0
for n in os.listdir(src):
    a, b = os.path.join(src, n), os.path.join(dst, n)
    if os.path.islink(a):
        continue
    if os.path.exists(b):
        have, new = window(b), window(a)
        if have and new and have[0] <= new[0] and have[1] >= new[1]:
            kept += 1
            continue
    shutil.move(a, b)
    moved += 1
print(f"tick files: {moved} taken, {kept} covered by an earlier book's")
PY
  rm -rf "${W:?}/exp-${B:?}"
done
du -sh $E/page; wall export
