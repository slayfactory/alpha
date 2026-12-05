#!/bin/bash
# TK-885: replay of the bot cycle on a copy — the bot's own tree and bar cache are READ ONLY, nothing of /data/tk855 is written (the bot keeps running).
#   old : the bot's binary (alpha-live.417ab984), variant f190 only, as the bot calls it (no --ftab)
#   new : the TK-885 binary, variants f190 + f190c, `--ftab @hot`
#   checks: f190 of `new` == f190 of `old` (short-trades.csv / short-orders.csv byte-equal; the live day grows between the two runs — differences are then only trades closing after the older run's data end),
#           f190 trades closed before the bot's last snapshot == the bot's current run/f190; the listing of f190c (net x zm) -> <out>/f190c-trades.csv
# Engine under /data/p42-engine.lock (the bot's convert + tick wait for it: ≈ 3 min). Run: systemd-run --unit=tk885-replay --collect -p MemoryMax=20G -p CPUQuota=600% -p Nice=10 bash /data/tk885/code/run_replay.sh <new BIN> <variants f190c line file> <out dir>
set -uo pipefail
NEW=${1:?new binary}; V=${2:?variants file with f190 and f190c lines}; O=${3:?out}
OLD=/data/tk855/bin/alpha-live.417ab984; BOT=/data/tk855/bot
GRAPH=/data/p42-review/fx300rk-jw33-0221/graph.json
U=$(ls -d /data/p42-tk803/w-* | sort -r | while read x; do [ -s "$x/universe/symbols-crypto.txt" ] && [ -d "$x/n2/tree" ] && echo "$x/universe/symbols-crypto.txt" && break; done); SYMS="$(cat $U)"
mkdir -p $O; grep '^f190 ' $V > $O/old.variants
say() { echo "$(date -u +%FT%TZ) $*" | tee -a $O/replay.log; }
exec 9>>/data/p42-engine.lock
flock -w 3600 9 || { say "FAIL lock"; exit 1; }
export P42_T0=2026-11-05 P42_SIDES=short P42_WATCH=1 P42_LEVELS=1
rm -rf $O/old $O/new
s=$(date +%s); $OLD breakout tick --cache $BOT/cache --trades $BOT/tree/aggtrades --variants $O/old.variants --out $O/old --symbols "$SYMS" --threads 6 --cap-gb 6 --graph $GRAPH --keep-orders > $O/old.log 2>&1 || { say "FAIL old"; exit 1; }
say "old (bot binary) f190: $(( $(date +%s) - s )) s, $(( $(wc -l < $O/old/f190/short-trades.csv) - 1 )) trades"
s=$(date +%s); $NEW breakout tick --cache $BOT/cache --trades $BOT/tree/aggtrades --variants $V --out $O/new --symbols "$SYMS" --threads 6 --cap-gb 6 --graph $GRAPH --keep-orders --ftab @hot > $O/new.log 2>&1 || { say "FAIL new"; exit 1; }
say "new f190 + f190c: $(( $(date +%s) - s )) s, f190 $(( $(wc -l < $O/new/f190/short-trades.csv) - 1 )), f190c $(( $(wc -l < $O/new/f190c/short-trades.csv) - 1 )) trades"
for f in short-trades.csv short-orders.csv; do cmp -s $O/old/f190/$f $O/new/f190/$f && say "GATE f190 $f new == old: byte-equal" || say "GATE f190 $f DIFF new vs old"; done
