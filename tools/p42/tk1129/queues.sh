#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/queues.md`, srv. Computes nothing: `alpha-look queues` and `alpha-rows` do.
# Run: systemd-run --unit=tk1129-queues -p MemoryMax=20G -p Nice=5 bash /root/tk1129-queues/src/tools/p42/tk1129/queues.sh <step>...
# Steps: build, fetch, tapes, sends, raw, lots, rows. Inputs: the three lines of 29 December in $S/tokyo (copied from the
# record, `data/tk1125/tokyo-aws-1229/{b,c,d}`), the vendor's November trade days and raw minutes on the Storage Box, live's
# sends, the year's lot tables. Outputs: $W/out.
set -euo pipefail
export LC_ALL=C HOME=/root PATH=/root/.cargo/bin:$PATH
W=/root/tk1129-queues; S=/dev/shm/tk1129-queues; O=$W/out; export CARGO_TARGET_DIR=$W/target
mkdir -p "$S/days" "$S/raw" "$S/tables" "$O"
BOX=box:tk1125-tardis-2026-11; CONF=/etc/rclone/box.conf
LOOK=$CARGO_TARGET_DIR/release/alpha-look; ROWS=$CARGO_TARGET_DIR/release/alpha-rows

build() {
  cd "$W/src"
  cargo build -j 6 --release -p alpha-looks -p alpha-rows 2>&1 | grep -E '^(error|warning)|-->|Finished' | head -30
  cargo test -j 6 --release -p alpha-rows 2>&1 | grep -E '^(error|warning)|test result|FAILED|panicked|-->' | head -30
  cargo test -j 6 --release -p alpha-looks queues 2>&1 | grep -E '^(error|warning)|test |test result|FAILED|panicked|-->' | head -40
}

fetch() {
  rclone copy --config $CONF --transfers 8 --include 'trades-*.csv.gz' "$BOX/days" "$S/days"
  cp /data/tk1125/tip-quotes-nine/live.tsv "$S/live.tsv"
  # the year's tables by road (room-left's set): copied, /tmp does not outlive a reboot
  cp /tmp/tk1125-rl/tables/lots-*.tsv.zst /tmp/tk1125-rl/tables/sends-*.tsv.zst "$S/tables/"
  echo "days $(ls "$S/days" | wc -l) $(du -sh "$S/days" | cut -f1), tables $(ls "$S/tables" | wc -l)"
}

tapes() {
  "$LOOK" queues tapes --line "$S/tokyo/b" --line "$S/tokyo/c" --line "$S/tokyo/d" > "$O/tapes.txt"
}

sends() {
  "$LOOK" queues sends --sends "$S/live.tsv" --days "$S/days" --raw "$S/raw" --out "$O/sends.tsv" > "$O/sends.txt"
}

# the raw minutes of the sends 5 ms late and more (they carry the exchange's event time), then the sends again
raw() {
  awk -F'\t' 'NR>1 && $3>=5 {printf "%s-%d.gz\n", $1, int($2/60000)}' "$O/sends.tsv" | sort -u > "$S/raw.list"
  rclone copy --config $CONF --transfers 8 --files-from "$S/raw.list" "$BOX" "$S/raw"
  echo "raw minutes asked $(wc -l < "$S/raw.list") got $(ls "$S/raw" | wc -l)"
  sends
}

lots() {
  "$LOOK" queues lots --days "$S/days" "$S"/tables/lots-*-4ms.tsv.zst > "$O/lots.txt"
}

rows() {
  local t=$S/tables files
  files=$(ls $t/lots-*.tsv.zst $t/sends-*-4ms.tsv.zst)
  "$ROWS" --threads 4 --one-deposit --rows "$W/src/tools/p42/tk1129/queues.rows" $files > "$O/rows.tsv" 2> "$O/rows.err" || { tail -20 "$O/rows.err"; exit 1; }
}

for step in "$@"; do s=$(date +%s); $step; echo "wall $step $(( $(date +%s) - s )) s"; done
