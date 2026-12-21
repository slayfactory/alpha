#!/usr/bin/env bash
# TK-1125 offstop S-part (PS-1452 / PS-1453 N3 / PS-1459 § 3), runs ON SRV: thin lots out, on the LYN-out sample (owner order after PS-1459: «лин не может быть в выборке. это неторгуемо»).
#   1. the lists: `retune fill-real` on each pass's `fills.tsv` of the LYN-out set (every cell of the pass is a book `c<id>`; the entry participation in the window `fill` per lot), then
#      `offstop_spart_list.py`: a key (coin, side, rung, entry time) is out if its entry participation is above 100 % in ANY row of the pass; the file is the same for every cell of the pass;
#   2. the acceptance checks of PS-1452 / PS-1453 R3 on the filter in the engine (per pass; the outputs are deleted after the comparison, only the small files stay):
#        A. an EMPTY filter (header only) on the LYN-out coins: `risk.tsv`, `risk-days.tsv`, `marks.tsv`, `fills.tsv` equal the LYN-out set's, byte for byte;
#        B. the ONE-COIN filter: every LYNUSDT lot of the main set's `fills.tsv` as the filter, on ALL coins: `risk.tsv`, `risk-days.tsv`, `marks.tsv` equal the LYN-out set's byte for byte, and `lotdrop.tsv` has,
#           per (cell, phase), the count of the LYNUSDT lots of the main `fills.tsv` and their net $ within 0.01 $;
#   3. the S-part set: the 8 passes on the LYN-out coins with the lists as the filter, the 40 views, `offstop-tables` (`offstop_coinout_srv.sh` with LOT_DROP_DIR).
# Every engine run is under /data/p42-engine.lock (macd_pass.sh and the fill-real step). A check that fails stops the run before the S-part set: «S-part: не посчитано» then (PS-1459 § 3).
#   offstop_spart_srv.sh <main root> <LYN-out root> <bin> <work dir>       <work dir>-lists and <work dir>-accept are made next to it; the S-part set is <work dir>
set -u
MAIN=$1; NOLYN=$2; BIN=$3; W=$4
HERE=$(cd "$(dirname "$0")" && pwd)
PASSES="H-J-p0 H-J-p250 H-J-p500 H-J-p750 H-H-p0 H-H-p250 H-H-p500 H-H-p750"
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
CTX=/data/tk1125/retune-v3/ctx/one
LISTS=$W-lists; ACC=$W-accept
FREE=$(df --output=avail -BG /data | tail -1 | tr -dc 0-9)
[ "$FREE" -ge 6 ] || { echo "REFUSED: /data has ${FREE} GB free"; exit 5; }
mkdir -p "$LISTS/drop" "$LISTS/fr" "$ACC"
LOG=$ACC/spart.log
echo "bin=$(readlink -f "$BIN") md5=$(md5sum < "$BIN" | cut -c1-8) start=$(date -u +%FT%TZ)" > "$LOG"
ONLY=$(tail -q -n +2 "$CTX"/2026-10/windows.tsv "$CTX"/2026-11/windows.tsv "$CTX"/2026-12/windows.tsv | cut -f2 | sort -u | grep -v -x -e LYNUSDT | paste -sd,)
export MODEL_FIXED=36 MODEL_ROW=0.91
# 1. the lists
for P in $PASSES; do
  [ -s "$LISTS/drop/$P.stats.tsv" ] && { echo "list $P: exists, skipped (resume)" | tee -a "$LOG"; continue; }   # the stats file is written last
  BOOKS=$(tail -n +2 "$NOLYN/$P/cells.tsv" | cut -f1 | awk '{printf "%s%s:c%s", (NR>1?",":""), $1, $1}')
  mkdir -p "$LISTS/fr/$P"
  exec 9>/data/p42-engine.lock; flock 9
  "$BIN" retune fill-real --fills "$NOLYN/$P/out/fills.tsv" --out "$LISTS/fr/$P" --books "$BOOKS" --threads 8 --focus AKEUSDT > "$LISTS/fr/$P.log" 2>&1; RC=$?
  flock -u 9; exec 9>&-
  [ $RC -eq 0 ] || { echo "FILLREAL FAILED $P rc=$RC" | tee -a "$LOG"; exit 4; }
  python3 -I "$HERE/offstop_spart_list.py" "$NOLYN/$P/out" "$LISTS/fr/$P" "$LISTS/drop/$P.tsv" "$LISTS/drop/$P.stats.tsv" > "$LISTS/drop/$P.log" 2>&1 || { echo "LIST FAILED $P: $(tail -1 "$LISTS/drop/$P.log")" | tee -a "$LOG"; exit 4; }
  cat "$LISTS/drop/$P.log" | tee -a "$LOG"
  rm -f "$LISTS/fr/$P/lots.tsv" "$LISTS/fr/$P/liquidity-lots.tsv"
done
# 2. acceptance
ACC_OK=1
for P in $PASSES; do
  # A. the empty filter on the LYN-out coins
  mkdir -p "$ACC/A/$P" "$ACC/B/$P"
  printf 'coin\tsd\trung\tt_in_ms\n' > "$ACC/A/$P.drop.tsv"; mkdir -p "$ACC/A/drop"; cp "$ACC/A/$P.drop.tsv" "$ACC/A/drop/$P.tsv"
  cp "$NOLYN/$P/cells.tsv" "$ACC/A/$P/"
  ONLY_COINS="$ONLY" LOT_DROP_DIR="$ACC/A/drop" NO_STOP_RULE=1 bash "$HERE/macd_pass.sh" "$ACC/A" "$BIN" "$P" >> "$LOG" 2>&1 || { echo "ACCEPT A RUN FAILED $P" | tee -a "$LOG"; exit 3; }
  OKA=1
  for F in risk.tsv risk-days.tsv marks.tsv fills.tsv; do cmp -s "$ACC/A/$P/out/$F" "$NOLYN/$P/out/$F" || OKA=0; done
  echo "accept A $P (empty filter, LYN-out coins): $([ $OKA = 1 ] && echo 'risk, risk-days, marks, fills equal byte for byte' || echo 'DIFFER')" | tee -a "$LOG"
  [ $OKA = 1 ] || ACC_OK=0
  rm -rf "$ACC/A/$P/out/fills.tsv" "$ACC/A/$P/out/macd-shape.tsv" "$ACC/A/$P/out/positions-all.tsv" "$ACC/A/$P/out/positions.tsv" "$ACC/A/$P/out/overlay-"*.tsv
  # B. the one-coin filter: every LYNUSDT lot of the main fills, all coins
  mkdir -p "$ACC/B/drop"
  { printf 'coin\tsd\trung\tt_in_ms\n'; awk -F'\t' '$5 == "LYNUSDT" {print $5 "\t" $8 "\t" $9 "\t" $12}' "$MAIN/$P/out/fills.tsv" | sort -u; } > "$ACC/B/drop/$P.tsv"   # one line per key: the same lot is in many rows
  cp "$NOLYN/$P/cells.tsv" "$ACC/B/$P/"
  LOT_DROP_DIR="$ACC/B/drop" NO_STOP_RULE=1 bash "$HERE/macd_pass.sh" "$ACC/B" "$BIN" "$P" >> "$LOG" 2>&1 || { echo "ACCEPT B RUN FAILED $P" | tee -a "$LOG"; exit 3; }
  OKB=1
  for F in risk.tsv risk-days.tsv marks.tsv; do cmp -s "$ACC/B/$P/out/$F" "$NOLYN/$P/out/$F" || OKB=0; done
  awk -F'\t' 'NR==FNR { if (FNR>1 && $5=="LYNUSDT") {k=$1 "\t" $2; n[k]++; s[k]+=$20} next }
              FNR==1 {next} { k=$1 "\t" $2; if (($3+0) != (n[k]+0) || ($4+0 - s[k]) > 0.01 || (s[k] - $4+0) > 0.01) bad++ ; seen++ }
              END { exit (bad > 0 || seen == 0) }' "$MAIN/$P/out/fills.tsv" "$ACC/B/$P/out/lotdrop.tsv" || OKB=0
  echo "accept B $P (LYNUSDT one-coin filter, all coins): $([ $OKB = 1 ] && echo 'risk, risk-days, marks equal byte for byte; lotdrop.tsv count and net = the LYNUSDT lots of fills.tsv within 0.01 $' || echo 'DIFFER')" | tee -a "$LOG"
  [ $OKB = 1 ] || ACC_OK=0
  rm -rf "$ACC/B/$P/out/fills.tsv" "$ACC/B/$P/out/macd-shape.tsv" "$ACC/B/$P/out/positions-all.tsv" "$ACC/B/$P/out/positions.tsv" "$ACC/B/$P/out/overlay-"*.tsv
done
if [ "$ACC_OK" != 1 ]; then echo "ACCEPTANCE FAILED: S-part не посчитано (PS-1459 § 3), the S-part set is not run" | tee -a "$LOG"; exit 6; fi
echo "acceptance passed on all 8 passes $(date -u +%FT%TZ)" | tee -a "$LOG"
# 3. the S-part set
MACD_PASS="$HERE/macd_pass.sh" LOT_DROP_DIR="$LISTS/drop" bash "$HERE/offstop_coinout_srv.sh" "$NOLYN" "$BIN" "$W" LYNUSDT 2>&1 | tee -a "$LOG"
echo "spart done $(date -u +%FT%TZ)" | tee -a "$LOG"
