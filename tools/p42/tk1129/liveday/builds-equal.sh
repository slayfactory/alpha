#!/bin/bash
# Glue (TK-1129), on srv: the replay binary of each live build over 28 December and 14 April, its rows compared byte by byte with
# 271e21b79's (the joined program); the words `ref:` / `ext:` that later replays add to a send are taken off first. usage: builds-equal.sh <dir with src/<sha>/ trees> <sha>... ; the first sha is the reference.
set -euo pipefail
W=$1
shift
E=/root/tk1129-tape/engine
export PATH=/root/.cargo/bin:$PATH CARGO_TARGET_DIR=$W/target
REF=$1
# Also off: why a market exit sold, which the replay says since a495ee5c9 (`market colour`, `market stop`) - on `exit` rows and these
# two words only; the reference's replay writes a bare `market` there, so the reason itself is not compared.
bare() { sed -E 's/(ref|ext):[0-9.]+ ?//g' "$1" | awk -F'\t' -v OFS='\t' '$4=="exit" { sub(/^market (colour|stop)$/, "market", $13) } 1'; }
for sha in "$@"; do
  cd "$W/src/$sha"
  find . -name '*.rs' -exec touch {} +
  BOT_COMMIT=$sha cargo build --release -j 6 -p alpha-bot-replay 2>&1 | tail -2
  cp "$W/target/release/alpha-bot-replay" "$W/replay-$sha"
  mkdir -p "$W/out/$sha"
  "$W/replay-$sha" run --day 2026-12-28 --grid 0 --store /dev/shm/tk1125-day30/store \
    --books /data/tk1125/print-by-print/p/dec/books /dev/shm/tk1125-day30/rows/dd/dec/books \
    --refused $E/list-dec.tsv --walk whole --threads 6 --out "$W/out/$sha/2026-12-28.tsv" | tail -1
  "$W/replay-$sha" run --day 2026-04-14 --grid 0 --store /data/p42-tk599/tick-store --books /data/tk1125/ramout/tk1125-po/fj/books \
    --refused $E/list-fj.tsv --walk whole --threads 6 --out "$W/out/$sha/2026-04-14.tsv" | tail -1
  for d in 2026-12-28 2026-04-14; do
    sends=$(awk -F'\t' '$4=="send"' "$W/out/$sha/$d.tsv" | wc -l)
    if cmp -s <(bare "$W/out/$REF/$d.tsv") <(bare "$W/out/$sha/$d.tsv"); then same=EQUAL; else same=DIFFERS; fi
    echo "RESULT $sha $d sends=$sends $same"
  done
done
echo ALL-DONE
