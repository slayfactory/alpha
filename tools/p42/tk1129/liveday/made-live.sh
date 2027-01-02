#!/bin/bash
# Glue (TK-1129), on srv: a made live day to try day.sh and the page on before the first real day is loaded. It is the dry record
# of 31 December in the real account's form: no sends- file, every order 20 $. usage: made-live.sh <work>
# (<work>/target-head holds the binaries, <work>/head the tree)
set -eu
W=$1
R=$W/made/run
rm -rf "$W/made"
mkdir -p "$R" "$W/made/cmp/live" "$W/made/page"
cp /root/tk1129-dry/{events,rows,ticks,minutes,missing}-2026-12-31.* /root/tk1129-dry/events-2027-01-01.log "$R/" 2>/dev/null || true
cp /root/tk1129-dry/events-2026-12-31.log "$R/"
sed -i -E 's/(Sized \{ id: OrderId\([0-9]+\), full: )[0-9]+, sent: [0-9]+/\12000000000, sent: 2000000000/' "$R"/events-*.log
REC=$R LOAD=/dev/shm/tk1125-day31 OUT=$W/made/2026-12-31 COUNT=$W/made/count.tsv START_MS=1798750172000 \
  START_BUILD=f3b11dabf2e15e9c712e6a6883ddfd2090667ad8 START_WHY='the made live day' \
  bash "$W/head/bot/replay/day.sh" "$W/target-head/release/alpha-bot-replay" 2026-12-31 >"$W/made/day.log" 2>&1 ||
  { tail -20 "$W/made/day.log"; exit 1; }
ln -s "$W/made/2026-12-31" "$W/made/cmp/live/2026-12-31"
"$W/target-head/release/alpha-bot-replay" troubles --rec /root/bot-page/run/live --log /root/bot-page/run/live.log \
  >"$W/made/troubles.tsv"
cut -c1-220 "$W/made/troubles.tsv" | head -20
sed -n '/== live orders beside/,/^orders /p' "$W/made/2026-12-31/live.txt" | head -30
sed -n '/== live orders beside/,$p' "$W/made/2026-12-31/live.txt" | grep -E '^orders |STEP'
sed -n '/== live vs engine/,/== live orders/p' "$W/made/2026-12-31/live.txt" | head -30
grep -E 'lines of|record of|wall' "$W/made/day.log"
# the page's reader over the made day: its JSON and charts, then what the charts of the day say
P=$W/made/page
mkdir -p "$P/run" "$P/out" "$P/tape"
cp -r "$R" "$P/run/live"
timeout 45 "$W/target-head/release/alpha-botpage" --srv /root/tk1129-dry --run "$P/run" --out "$P/out" --cmp "$W/made/cmp" \
  --tape "$P/tape" --store /dev/shm/tk1125-day31/store --every 1 || true
echo "charts: $(ls "$P/out/charts/live" | wc -l)"
cat "$P"/out/charts/live/*.json | grep -o '"why":"[^"]*"' | sort | uniq -c
cat "$P"/out/charts/live/*.json | grep -o '"bt":{[^}]*}' | grep -o '"[^0-9"{}\[\]:,]*"\]' | sort | uniq -c
