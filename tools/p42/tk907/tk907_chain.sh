#!/usr/bin/env bash
# TK-907: Binance SPOT download (aggTrades → .tk in the separate spot store, klines 1m zips kept) — a copy of TK-901 `tk898_chain.sh`.
#   no Storage Box upload, no raw copies; no `.b42` caches (TK-899 builds one merged cache); klines 1m zips kept as its input.
# Two streams over 7-day batches (plan: tk901_plan.py):
#   dl     tk907_dl.py (sha256 vs .CHECKSUM, size vs listing, disk guard pause < 10 GiB / resume > 15 GiB (owner 06.12 «30 лимит меняй на 10»)) — at most AHEAD batches ahead of build
#   build  store-fill → tk901_batch.py (check: zip size + sha256 + `.tk` header = zip size/mtime → manifest → sparse stub → move to final dirs)
# Final layout: $ROOT/tick-store (separate 2025 store, same format), $ROOT/aggtrades (stubs), $ROOT/klines (zips), $ROOT/manifest.
# Then tk901_final.py (coin-days per month vs listing) and tk907_gate.sh (20 random .tk vs a fresh re-download, header mtime masked).
# Run (one unit in tk695.slice, ≤ 400 % CPU):
#   systemd-run --unit=tk907-chain --slice=tk695.slice -p CPUQuota=400% -p MemoryMax=12G -p Nice=19 -p IOSchedulingClass=idle bash /data/spot/code/tk907_chain.sh
# Markers $ROOT/plan/<id>/done.{dl,sf,final}; a restart skips what is done. Log $ROOT/chain.log; failure → $ROOT/FAIL.
set -uo pipefail
ROOT=/data/spot
CODE=$ROOT/code
PLAN=$ROOT/plan
BIN=/data/spot/bin/alpha-tk907   # store-fill with the spot parser (µs time, True/False), commit 55a91ba00
STORE=$ROOT/tick-store
T0=2024-12-12
DL_THREADS=${DL_THREADS:-32}
SF_THREADS=${SF_THREADS:-3}
AHEAD=${AHEAD:-2}
mkdir -p $ROOT/log $STORE
rm -f $ROOT/FAIL

log() { echo "$(date -u +%FT%T) $*" >> $ROOT/chain.log; }
free_gib() { df -k --output=avail $ROOT | tail -1 | awk '{printf "%.1f", $1/1048576}'; }
fail() { log "FAIL $*"; touch $ROOT/FAIL; }
mapfile -t B < <(python3 -c "import json;[print(b['id']) for b in json.load(open('$PLAN/batches.json'))]")
log "start batches ${#B[@]} free $(free_gib) GiB"

stream_dl() {
  local i id W
  for i in "${!B[@]}"; do
    id=${B[$i]}; W=$ROOT/b/$id
    [ -e $PLAN/$id/done.dl ] && continue
    if [ $i -ge $AHEAD ]; then
      until [ -e $PLAN/${B[$((i - AHEAD))]}/done.final ]; do [ -e $ROOT/FAIL ] && return 1; sleep 10; done
    fi
    log "$id dl start free $(free_gib)"
    rm -f $W/log/done; python3 $CODE/tk907_dl.py $PLAN/$id $W $DL_THREADS >> $ROOT/log/$id.dl.log 2>&1
    if [ -s $W/log/miss.tsv ]; then
      mv $W/log/miss.tsv $W/log/miss.$(date +%s).tsv
      rm -f $W/log/done; python3 $CODE/tk907_dl.py $PLAN/$id $W $DL_THREADS >> $ROOT/log/$id.dl.log 2>&1
    fi
    if [ -s $W/log/miss.tsv ]; then fail "$id dl misses $(wc -l < $W/log/miss.tsv)"; return 1; fi
    # the run must have finished (log/done written at the end) and covered every listed row
    if ! python3 -c "import json,sys;c=json.load(open('$W/log/done'));sys.exit(0 if c['done']+c['skipped']==c['total']==$(wc -l < $PLAN/$id/missing.tsv) and c['miss']==0 else 1)"; then
      fail "$id dl incomplete"; return 1
    fi
    cp $W/log/progress.json $ROOT/log/$id.dl.json
    touch $PLAN/$id/done.dl
    log "$id dl ok $(cat $W/log/progress.json)"
  done
}

stream_build() {
  local id W
  for id in "${B[@]}"; do
    W=$ROOT/b/$id
    [ -e $PLAN/$id/done.final ] && continue
    until [ -e $PLAN/$id/done.dl ]; do [ -e $ROOT/FAIL ] && return 1; sleep 10; done
    if [ ! -e $PLAN/$id/done.sf ]; then
      log "$id sf start"
      env P42_T0=$T0 $BIN breakout store-fill --trades $W/aggtrades --store $STORE --threads $SF_THREADS --min-free-gb 5 --report $W/sf >> $ROOT/log/$id.sf.log 2>&1
      local rc=$?
      if [ $rc -ne 0 ]; then fail "$id store-fill rc=$rc"; return 1; fi
      cp $W/sf/report.txt $ROOT/log/$id.sf.report.txt 2>/dev/null
      touch $PLAN/$id/done.sf
    fi
    if ! python3 $CODE/tk901_batch.py $PLAN/$id $W --store $STORE --final $ROOT >> $ROOT/log/$id.batch.log 2>&1; then
      fail "$id check/stub"; return 1
    fi
    touch $PLAN/$id/done.final
    rm -rf $W
    log "$id final ok free $(free_gib) $(tail -1 $ROOT/log/$id.batch.log | cut -c1-200)"
  done
}

stream_dl & P1=$!
stream_build & P2=$!
RC=0
for p in $P1 $P2; do wait $p || RC=1; done
if [ $RC -ne 0 ]; then log "chain stopped"; exit 1; fi
log "ALLBATCHES free $(free_gib)"
python3 $CODE/tk901_final.py $PLAN $ROOT > $ROOT/final.json 2> $ROOT/log/final.err || { fail "final check"; exit 1; }
bash $CODE/tk907_gate.sh > $ROOT/log/gate.log 2>&1 || { fail "gate"; exit 1; }
log "ALLDONE free $(free_gib)"
