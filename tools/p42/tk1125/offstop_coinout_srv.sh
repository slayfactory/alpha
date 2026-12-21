#!/usr/bin/env bash
# TK-1125 OFF + tight stop vs MACD, a set of coins OUT (the generic form of `offstop_nolyn_srv.sh`; S-coin of PS-1452 / PS-1459 = LYNUSDT and AKEUSDT out), runs ON SRV.
# Owner (21.12.2026): «лин не может быть в выборке. это неторгуемо»; «лин убираем не потому что он плохой. а потому что там так мало объёма что видишь движения большие а денег нет. это свойственно пустым монетам».
# The same 8 passes as `offstop_srv.sh` (cells, views and cellmaps copied from the main set), but `--only` = every coin of the three blocks except LYNUSDT
# (`macd_pass.sh` ONLY_COINS, the mechanism of the bar100 coin-out set), each pass under /data/p42-engine.lock; then the check that the fills equal the main fills without
# LYNUSDT (the engine's selection does not depend on the coin; printed, never a stop), the 40 views (`retune combos-tables`) and `retune offstop-tables` (no engine, no lock).
# There is no OFF-c0 = run J gate here: run J's book holds the coins taken out; the same gate runs on the main set.
#   offstop_coinout_srv.sh <root of the main set> <bin> <out dir> <coins out, comma list, e.g. LYNUSDT,AKEUSDT>     <root>/<pass>/{cells.tsv,cellmap.tsv,views/} and <root>/{views.txt,macd_pass.sh} exist
set -u
M=$1; BIN=$2; D=$3; OUTC=$4
PASSES="H-J-p0 H-J-p250 H-J-p500 H-J-p750 H-H-p0 H-H-p250 H-H-p500 H-H-p750"
CTX=/data/tk1125/retune-v3/ctx/one
FREE=$(df --output=avail -BG /data | tail -1 | tr -dc 0-9)
[ "$FREE" -ge 5 ] || { echo "REFUSED: /data has ${FREE} GB free, the 8 passes need up to 2.6 GB plus a reserve"; exit 5; }
mkdir -p "$D"
echo "bin=$(readlink -f "$BIN") md5=$(md5sum < "$BIN" | cut -c1-8) start=$(date -u +%FT%TZ)" > "$D/run.log"
ONLY=$(tail -q -n +2 "$CTX"/2026-10/windows.tsv "$CTX"/2026-11/windows.tsv "$CTX"/2026-12/windows.tsv | cut -f2 | sort -u | grep -v -x -F -f <(echo "$OUTC" | tr ',' '\n') | paste -sd,)
echo "coin-out set: $(echo "$ONLY" | tr ',' '\n' | grep -c .) coins ($OUTC out; all coins: $(tail -q -n +2 "$CTX"/2026-10/windows.tsv "$CTX"/2026-11/windows.tsv "$CTX"/2026-12/windows.tsv | cut -f2 | sort -u | grep -c .))" | tee -a "$D/run.log"
for P in $PASSES; do mkdir -p "$D/$P" && cp "$M/$P/cells.tsv" "$M/$P/cellmap.tsv" "$D/$P/" && cp -r "$M/$P/views" "$D/$P/"; done
cp "$M/views.txt" "$D/"; cp "${MACD_PASS:-$M/macd_pass.sh}" "$D/macd_pass.sh"   # MACD_PASS: the runner of the tree that knows LOT_DROP_DIR (S-part)
export MODEL_FIXED=36 MODEL_ROW=0.91
ONLY_COINS="$ONLY" bash "$D/macd_pass.sh" "$D" "$BIN" $PASSES || { echo "PASSES FAILED rc=$?" | tee -a "$D/run.log"; exit 3; }
# printed, not a stop: the coin-out fills = the main fills without the coins taken out (column 5 = coin), `ep` (column 4, the window episode ordinal) dropped on both sides.
# With LOT_DROP_DIR (S-part, PS-1453 N3): the reference is <M>'s fills without the lots of the pass's drop file (key coin, sd, rung, t_in = columns 5, 8, 9, 12); `ep`, `pos`, `lot` (columns 4, 6, 7)
# are dropped on both sides, a lot that is out leaves its position and the positions are numbered again by the engine.
for P in $PASSES; do
  A="$M/$P/out/fills.tsv"; B="$D/$P/out/fills.tsv"
  if [ -n "${LOT_DROP_DIR:-}" ]; then
    REF() { awk -F'\t' -v o="$OUTC" -v df="$LOT_DROP_DIR/$P.tsv" 'BEGIN{n=split(o,a,",");for(i=1;i<=n;i++)x[a[i]]=1; while((getline l < df)>0){split(l,k,"\t"); d[k[1] "\t" k[2] "\t" k[3] "\t" k[4]]=1}} FNR==1 || (!($5 in x) && !(($5 "\t" $8 "\t" $9 "\t" $12) in d))' "$A" | cut --complement -f4,6,7; }
    if cmp -s <(REF) <(cut --complement -f4,6,7 "$B"); then echo "spart $P: fills equal to the reference without the lots that are out (ep, pos, lot dropped)"
    elif cmp -s <(REF | sort) <(cut --complement -f4,6,7 "$B" | sort); then echo "spart $P: fills equal as sets to the reference without the lots that are out (order differs, ep, pos, lot dropped)"
    else echo "spart $P: fills DIFFER from the reference (a code effect, printed before any reading)"; fi
    continue
  fi
  if cmp -s <(awk -F'\t' -v o="$OUTC" 'BEGIN{n=split(o,a,",");for(i=1;i<=n;i++)x[a[i]]=1} !($5 in x)' "$A" | cut --complement -f4) <(cut --complement -f4 "$B"); then echo "coinout $P: fills equal (ep dropped)"
  elif cmp -s <(awk -F'\t' -v o="$OUTC" 'BEGIN{n=split(o,a,",");for(i=1;i<=n;i++)x[a[i]]=1} !($5 in x)' "$A" | cut --complement -f4 | sort) <(cut --complement -f4 "$B" | sort); then echo "coinout $P: fills equal as sets (order differs, ep dropped)"
  else echo "coinout $P: fills DIFFER (a code effect, printed before any reading)"; fi
done | tee -a "$D/run.log" | tee "$D/gate-fills.txt"
for V in $(cat "$D/views.txt"); do
  for P in $PASSES; do
    mkdir -p "$D/views/$V/$P"
    cp "$D/$P/views/$V.tsv" "$D/views/$V/$P/cellmap.tsv"
    ln -sfn "$D/$P/out" "$D/views/$V/$P/out"
  done
done
mkdir -p "$D/tables"
xargs -P 3 -I{} sh -c "'$BIN' retune combos-tables --dir '$D/views/{}' --hosts H-J,H-H --out '$D/tables/{}' > '$D/tables/{}.log' 2>&1 || echo 'TABLES FAILED {}'" < "$D/views.txt" | tee -a "$D/run.log"
"$BIN" retune offstop-tables --dir "$D" --hosts H-J,H-H --drop-day 2026-10-23 --out "$D/offstop-tables" >> "$D/run.log" 2>&1 || echo "TABLES FAILED offstop-tables" | tee -a "$D/run.log"
"$BIN" retune offstop-tables --dir "$D" --hosts H-J,H-H --drop-day 2026-12-31 --out "$D/offstop-tables-outside" >> "$D/run.log" 2>&1 || echo "TABLES FAILED offstop-tables-outside" | tee -a "$D/run.log"
if grep -q "TABLES FAILED" "$D/run.log"; then echo "done with failed tables $(date -u +%FT%TZ)" | tee -a "$D/run.log"; exit 6; fi
echo "done $(date -u +%FT%TZ)" | tee -a "$D/run.log"
