#!/bin/bash
# TK-856: «Сделки» · «База (бот)» — the frozen base of the paper bot (В-254: line f190 = R2 keys L-567 + nc24=190000, graph 0221, 4 ms, Binance)
# over 01.01.2026 … D (D = the last closed archive day of the forward window), engine = the bot's pinned binary, `--keep-orders` (fills for МПП / МПУ).
#   systemd-run --unit=tk856-base --collect -p MemoryMax=40G -p CPUQuota=600% -p Nice=15 bash /data/tk856/code/run.sh [D]
# History 01.01–24.11: the 10 TK-847 windows (T0, universes as tools/p42/tk847/run.sh), computed once → /data/tk856/hist/<w>/f190;
#   gate: short-trades.csv byte-equal to TK-847 `x4_t190_p3` (/data/p42-tk847/batch/<w>/x4_t190_p3).
# Forward 25.11–D: the TK-803 forward window /data/p42-tk803/w-D (tree n2, T0 05.11) → /data/tk856/fwd/w-D/f190;
#   gate: short-trades.csv byte-equal to the daily forward line f190 (/data/p42-tk803/w-D/out/w/f190).
# Then tk856_build.py: rows of owned days, МПП / МПУ per trade, page data /data/pages/ml/data/trades-base (index.json).
# Live days after D: the paper bot's closed trades (same engine, line f190) marked live, replaced by the archive run when D advances.
# Auto-extension: own timer tk856-base.timer (every 10 min, tools/p42/tk856/tk856-base.{service,timer}) — D = the newest forward window of tk803_day.sh
# (the bb automation «R2 день вперёд») with out/report.md and its tree n2; a day already built (base-D.json) exits at once.
# One engine at a time: the engine part runs under the shared lock /data/p42-engine.lock (flock, as tk803_day.sh and the paper bot); a foreign `breakout tick` — wait.
# TK-861 (В-255): the same script for another stop of the base — env STOP (key `s`, % per lot; empty = the graph's 4 %, the TK-856 run), ROOT (state), LINE
# (engine line name), PAGE_SUB (page data dir), PER / PNAME (period id and name), LEV (page leverage; empty = the page's), CODE (code dir, default /data/tk856/code).
# Gates against TK-847 / the daily f190 line only for the TK-856 keys (STOP empty or 4); another stop has no reference run. Live days: only when the paper
# bot's line (/data/tk855/keep/variants.txt) has exactly this run's keys — else the live snapshot is not refreshed (the bot follows another line).
#   systemd-run --unit=tk861-b25 --collect -p MemoryMax=40G -p CPUQuota=600% -p Nice=15 env ROOT=/data/tk861/b25 STOP=2.5 LINE=b25 PAGE_SUB=trades-b25 PER=B25 PNAME='База 2,5 % · плечо 5' LEV=5 bash /data/tk856/code/run.sh [D]
# TK-891 (В-257): the line base + night + overheated (c5n = f190c of the paper bot) — env KEYX (extra variant keys, appended to KEYS), FTAB (non-empty: `--ftab @hot`), BOTLINE (the bot's line name:
# its run dir /data/tk855/bot/run/<BOTLINE> feeds the live days, the line in variants.txt must equal KEYS), BIN (the bot's binary alpha-live.tk885). Defaults = the runs above, unchanged.
#   see tools/p42/tk891/c5n.sh (seeds the history from the TK-886 gate, runs this, builds the equity line, checks the bot parity) and tk891-c5n.{service,timer}.
set -uo pipefail
ROOT=${ROOT:-/data/tk856}; C=${CODE:-/data/tk856/code}
LINE=${LINE:-f190}; PAGE_SUB=${PAGE_SUB:-trades-base}; STOP=${STOP:-}
export TK_LINE=$LINE TK_SUB=$PAGE_SUB TK_PER=${PER:-BASE} TK_PNAME=${PNAME:-База (бот)} TK_LEV=${LEV:-} TK_STOP=$STOP
PAGE=${PAGE:-/data/pages/ml}; PIDX=$PAGE/data/$PAGE_SUB/index.json
BIN=${BIN:-/data/tk855/bin/alpha-live.417ab984}      # the bot's binary (tk855_fwdbot.py BOT_BIN)
GRAPH=/data/p42-review/fx300rk-jw33-0221/graph.json
TICKS=/data/p42-tk599/tick-store
KEYS="tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000${STOP:+ s=$STOP}${KEYX:+ $KEYX}"
BOTLINE=${BOTLINE:-f190}; FT=(); [ -z "${FTAB:-}" ] || FT=(--ftab @hot)
GATE=0; [ -z "$STOP" ] || [ "$STOP" = 4 ] && GATE=1
D=${1:-$(ls -d /data/p42-tk803/w-* | sed 's/.*w-//' | sort | while read d; do [ -s /data/p42-tk803/w-$d/out/report.md ] && [ -d /data/p42-tk803/w-$d/n2 ] && echo $d; done | tail -1)}
LOG=$ROOT/run.log
say() { echo "$(date -u +%FT%TZ) $D $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
LOCK=/data/p42-engine.lock
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }      # the bot's pass is waited on the lock
[ -n "$D" ] || { echo "no forward window with report.md and n2"; exit 0; }
# live days (after D, no archive yet): the bot's closed trades (/data/tk855/bot/run/f190, copied under the engine lock — the bot writes it under the same lock)
BOTRUN=/data/tk855/bot/run/$BOTLINE
bot_ok() { [ "$(sed -n "s/^$BOTLINE //p" /data/tk855/keep/variants.txt)" = "$KEYS" ]; }      # the bot runs this run's line
live_copy() { bot_ok || { echo "$(date -u +%FT%TZ) bot line ≠ $KEYS — live days not refreshed" >> "$ROOT/live.log"; return 0; }
   flock -w 600 "$LOCK" bash -c "rm -rf $ROOT/live.new && mkdir -p $ROOT/live.new && cp -p $BOTRUN/short-trades.csv $BOTRUN/short-orders.csv $BOTRUN/short-setup.csv $BOTRUN/meta.json $ROOT/live.new/" && rm -rf "$ROOT/live" && mv "$ROOT/live.new" "$ROOT/live"; }
# TK-862: tick files of the page's 1с / 10с / тики (Binance aggTrades + bid/ask of each trade's window → data/book/<COIN>-<entry_ms>.json, tools/p42/tk753_book.py) for EVERY trade of this
# run; ready files are skipped, a window that grew (live trade, later exit) or a live-collector file whose day reached the archive is rebuilt. The lock serialises the two timers (base, b25).
books() {
  local W=$ROOT/book-windows.json
  python3 -I "$C/tk753_book.py" plan "$PAGE/data/$PAGE_SUB" ALL "$W" >> "$ROOT/books.log" 2>&1 &&
    flock -w 3000 "$PAGE/data/.book.lock" env TK753_JOBS=3 python3 -I "$C/tk753_book.py" build "$W" "$PAGE/data/book" >> "$ROOT/books.log" 2>&1 || echo "$(date -u +%FT%TZ) books FAILED, see $ROOT/books.log" | tee -a "$LOG"
}
if [ -s "$ROOT/base-$D.json" ] && [ -s "$PIDX" ] && grep -q "\"hi\":\"$D\"" "$PIDX"; then      # day already built — refresh the live days only
  if [ "$BOTRUN/short-trades.csv" -nt "$PIDX" ] && bot_ok; then
    live_copy || { echo "$(date -u +%FT%TZ) live copy failed" >> "$ROOT/live.log"; books; exit 0; }
    flock -w 900 "$ROOT/.build.lock" /data/tk592/venv/bin/python "$C/tk856_build.py" "$ROOT" "$D" "$PAGE" >> "$ROOT/live.log" 2>&1 || fail "build (live refresh)"
  fi
  books
  exit 0
fi
exec 9>>"$LOCK"
flock -w 3600 9 || fail "lock $LOCK busy > 60 min"
mkdir -p "$ROOT/hist" "$ROOT/fwd"
echo "$LINE $KEYS" > "$ROOT/variants.txt"
T=/data/p42-tk621
declare -A T0=([m01]=2025-12-12 [m02]=2026-01-12 [m03]=2026-02-09 [m04]=2026-03-12 [m05]=2026-04-11 [m06]=2026-05-12 [wa]=2026-06-17 [wb]=2026-07-25 [wc]=2026-09-01 [n1]=2026-10-25)
declare -A SY=([m01]=/data/p42-tk700/universe/m01.txt [m02]=/data/p42-tk700/universe/m02.txt [m03]=/data/p42-tk700/universe/m03.txt [m04]=/data/p42-tk700/universe/m04.txt [m05]=/data/p42-tk700/universe/m05.txt [m06]=/data/p42-tk700/universe/m06.txt [wa]=$T/wa/symbols-crypto.txt [wb]=$T/wb/symbols-crypto.txt [wc]=/data/p42-tk790/syms-wc.txt [n1]=/data/p42-tk790/syms-n1.txt)
for w in m01 m02 m03 m04 m05 m06 wa wb wc n1; do
  O=$ROOT/hist/$w
  if [ ! -s "$O/$LINE/short-orders.csv" ] || { [ $GATE = 1 ] && ! cmp -s "$O/$LINE/short-trades.csv" /data/p42-tk847/batch/$w/x4_t190_p3/short-trades.csv; } || [ "$(cat "$O/keys" 2>/dev/null)" != "$KEYS" ]; then
    idle; rm -rf "$O"; s=$(date +%s)
    P42_T0=${T0[$w]} P42_SIDES=short $BIN breakout tick --cache $T/$w/cache --trades $T/$w/aggtrades --variants "$ROOT/variants.txt" --out "$O" --symbols "$(cat ${SY[$w]})" \
      --threads 6 --cap-gb 20 --tick-store $TICKS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $GRAPH --keep-orders ${FT[@]+"${FT[@]}"} > "$ROOT/hist-$w.log" 2>&1 || fail "engine $w"
    [ $GATE = 0 ] || cmp -s "$O/$LINE/short-trades.csv" /data/p42-tk847/batch/$w/x4_t190_p3/short-trades.csv || fail "gate $w: trades differ from TK-847 x4_t190_p3"
    echo "$KEYS" > "$O/keys"
    say "hist $w: $(( $(date +%s) - s )) s, $([ $GATE = 1 ] && echo 'gate byte-equal' || echo "s=$STOP, no reference") ($(( $(wc -l < "$O/$LINE/short-trades.csv") - 1 )) trades)"
  fi
done
W=/data/p42-tk803/w-$D
[ -d "$W/n2" ] || fail "no forward tree $W/n2"
F=$ROOT/fwd/w-$D
if [ ! -s "$F/$LINE/short-orders.csv" ] || { [ $GATE = 1 ] && ! cmp -s "$F/$LINE/short-trades.csv" "$W/out/w/f190/short-trades.csv"; } || [ "$(cat "$F/keys" 2>/dev/null)" != "$KEYS" ]; then
  idle; rm -rf "$F"; s=$(date +%s)
  P42_T0=2026-11-05 P42_SIDES=short $BIN breakout tick --cache $W/n2/cache --trades $W/n2/tree/aggtrades --variants "$ROOT/variants.txt" --out "$F" --symbols "$(cat $W/universe/symbols-crypto.txt)" \
    --threads 6 --cap-gb 20 --tick-store $TICKS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $GRAPH --keep-orders ${FT[@]+"${FT[@]}"} > "$ROOT/fwd-$D.log" 2>&1 || fail "engine forward"
  [ $GATE = 0 ] || cmp -s "$F/$LINE/short-trades.csv" "$W/out/w/f190/short-trades.csv" || fail "gate forward $D: trades differ from the daily f190 line"
  echo "$KEYS" > "$F/keys"
  say "fwd $D: $(( $(date +%s) - s )) s, $([ $GATE = 1 ] && echo "gate byte-equal to $W/out/w/f190" || echo "s=$STOP, no reference")"
fi
exec 9>&-      # engine part over — release the lock
live_copy || say "live copy failed (live days not refreshed)"
flock -w 900 "$ROOT/.build.lock" /data/tk592/venv/bin/python "$C/tk856_build.py" "$ROOT" "$D" "$PAGE" >> "$LOG" 2>&1 || fail "build"
books      # TK-862: the forward tree of D is still there (the previous window's tree is removed after this run) — ticks of the new days are built from it
for old in "$ROOT"/fwd/w-*; do [ "$old" != "$F" ] && rm -rf "$old"; done
say "done: $(tail -1 "$LOG" | cut -c1-200)"
