#!/bin/bash
# TK-1125 data to 19.12, minute bars + funding (glue; srv; the computation is the Rust `alpha breakout bars-add` / `bars-fund`, src/breakout/bars42.rs).
#   ext_bars_write.sh prep <first-day> <n-days>   (= `add <first-day>` then `fund <first-day> <n-days>`) m42 -> m42.next (no lock, nice), `bars-add` with P42_T0 = the day BEFORE first-day (that day's zips are an equality gate:
#                                                 every coin's bars already in the store must decode to equal columns), `bars-fund`, then monthc_bars_check.py (FUND_EXT=1:
#                                                 old day chunks byte-identical, old funding block a prefix of the new one, only the n days added) -> files-changed.txt
#   ext_bars_write.sh swap                        run under /data/p42-engine.lock: hard-linked backup m42.pre-ext1219, the changed files of m42.next moved into /data/bars/m42
set -euo pipefail
W=/data/tk1125/ext1219
BIN=${BIN:-$W/bin/alpha}
ms() { date +%s%N; }
t0=$(ms)
add_step() {   # m42 -> m42.next, then bars-add (BIN_ADD: the binary of the landed stage 1 may do this part, the code is unchanged)
  first=$1
  gate=$(date -u -d "$first -1 day" +%F)
  rm -rf /data/bars/m42.next
  cp -rp /data/bars/m42 /data/bars/m42.next
  t1=$(ms); echo "copy wall $(( (t1 - t0) / 1000000 )) ms"
  P42_T0=$gate "${BIN_ADD:-$BIN}" breakout bars-add --src "$W/kzips" --store /data/bars/m42.next --threads 6
  echo "bars-add wall $(( ($(ms) - t1) / 1000000 )) ms"
}
fund_step() {  # bars-fund, then the check
  first=$1; n=$2
  t2=$(ms)
  "$BIN" breakout bars-fund --funding "$W/fund-csv" --store /data/bars/m42.next --threads 6
  t3=$(ms); echo "bars-fund wall $(( (t3 - t2) / 1000000 )) ms"
  FUND_EXT=1 python3 -I "$W/monthc_bars_check.py" /data/bars/m42 /data/bars/m42.next "$first" "$n" "$W/files-changed.txt"
  echo "check wall $(( ($(ms) - t3) / 1000000 )) ms"
}
case "${1:-}" in
  add) add_step "$2" ;;
  fund) fund_step "$2" "$3" ;;
  prep) add_step "$2"; fund_step "$2" "$3"; echo "prep total wall $(( ($(ms) - t0) / 1000000 )) ms" ;;
  swap)
    rm -rf /data/bars/m42.pre-ext1219
    cp -al /data/bars/m42 /data/bars/m42.pre-ext1219
    while read -r f; do mv -f "/data/bars/m42.next/$f" "/data/bars/m42/$f"; done < "$W/files-changed.txt"
    echo "swap wall $(( ($(ms) - t0) / 1000000 )) ms, files $(wc -l < "$W/files-changed.txt")" ;;
  *) echo "usage: add <first-day> | fund <first-day> <n-days> | prep <first-day> <n-days> | swap" >&2; exit 2 ;;
esac
