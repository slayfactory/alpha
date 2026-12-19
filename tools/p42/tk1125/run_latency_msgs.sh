#!/bin/bash
# TK-1125 gap row 14 (H2): the order messages of ctrl-live against the Binance USD-M counters (prereg PS-1422, `kb/task/TK-1125/latency-msgs-prereg.md`).
# Glue only: the computation is the Rust command `alpha-wick msgs` (the traced entry engine, `src/wickentry/msgs.rs`).
# usage (srv): THREADS=8 bash run_latency_msgs.sh msgsA|msgsB|gate    — each stage under the engine lock; the walls go to $R/logs/wall.txt
set -u
R=${R:-/data/tk1125/latency-msgs}; BIN=${BIN:-$R/bin}; TH=${THREADS:-8}
LOCK=${LOCK:-/data/p42-engine.lock}
STORED_A=${STORED_A:-/data/tk1125/wick-entries/out7}; STORED_B=${STORED_B:-/data/tk1125/r7-month-b/run/entries}
mkdir -p $R/logs $R/run
wall() { echo "WALL $1 threads=$TH rc=$2 $(awk -v a=$3 -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}') s" | tee -a $R/logs/wall.txt; }
case "${1:-}" in
msgsA)                                                                               # month A: 14.10 - 13.11.2026, both bases, four phases
  mkdir -p $R/run/msgsA
  s=$(date +%s.%N); flock $LOCK $BIN/alpha-wick msgs --ctx /data/tk1125/wick-entries/ctx --out $R/run/msgsA --label A --threads $TH --month 2026-10-14:2026-11-13 > $R/logs/msgsA.json 2> $R/logs/msgsA.err; rc=$?; wall msgsA $rc $s ;;
msgsB)                                                                               # month B: 14.09 - 13.10.2026, the messages and the fills cut at the end of the month
  mkdir -p $R/run/msgsB
  s=$(date +%s.%N); flock $LOCK $BIN/alpha-wick msgs --ctx /data/tk1125/r7-month-b/ctx --out $R/run/msgsB --label B --threads $TH --month 2026-09-14:2026-10-13 --cut-end > $R/logs/msgsB.json 2> $R/logs/msgsB.err; rc=$?; wall msgsB $rc $s ;;
gate)                                                                                # the traced fills equal the stored fills: 16 of 16 (the `cap` column 17 ignored, the two meta lines aside); the unwanted-second count is 0
  : > $R/logs/gate.txt
  for m in A B; do
    if [ $m = A ]; then S=$STORED_A; else S=$STORED_B; fi
    for t in r3 r2; do for ph in 0 250 500 750; do
      n=fills-$t-ph$ph.tsv
      if cmp -s <(awk -F'\t' 'NR>2{$17="";print}' OFS='\t' $R/run/msgs$m/$n) <(awk -F'\t' 'NR>2{$17="";print}' OFS='\t' $S/$n); then echo "EQ $m $n $(wc -l < $R/run/msgs$m/$n) lines" >> $R/logs/gate.txt; else echo "DIFF $m $n" >> $R/logs/gate.txt; fi
    done; done
    awk -F, -v m=$m 'NR>1{u+=$4} END{print "UNWANTED " m " entry_second_unwanted_total=" u}' $R/run/msgs$m/trace.csv >> $R/logs/gate.txt
  done
  echo "EQ: $(grep -c '^EQ' $R/logs/gate.txt) of 16, DIFF: $(grep -c '^DIFF' $R/logs/gate.txt)"; grep '^UNWANTED' $R/logs/gate.txt ;;
*) echo "usage: $0 msgsA|msgsB|gate"; exit 2 ;;
esac
