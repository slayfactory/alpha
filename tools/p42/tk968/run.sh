#!/bin/bash
# TK-968 Q3 (PS-1267 / PS-1268 / PS-1271): ONE engine batch — skip (xk), exit (xx), cut lot 2 (x2c), entry whole stake (xe on K1), lot 2 at the fire (x2 x2m=1)
# on K5N, 2025 (y08–y12; y06 / y07 dropped, В-266) and 2026 (m01…n1 + fwd). Rows / variants = cells.py output in $ROOT/x.
# Gate: c5n byte-equal to /data/tk951/y25|y26/<w>/c5n in every window; else FAIL (batch void, references never rebased).
#   systemd-run --unit=tk968-eng --collect -p MemoryMax=40G -p CPUQuota=600% -p Nice=15 bash /data/tk968/code/tk968/run.sh
set -uo pipefail
. /data/tk936/code/windows.sh
BIN=${TK968_BIN:-/data/tk954/bin/alpha-m}
ROOT=${TK968_ROOT:-/data/tk968/eng}
CELLS=$ROOT/x/cells.txt
LOG=$ROOT/run.log
export P42_XE=$ROOT/x/xe.csv
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
[ -x "$BIN" ] || fail "no binary $BIN"
[ "$(md5sum < "$BIN" | cut -c1-8)" = "${TK968_MD5:-ccb1b6a0}" ] || fail "binary md5 is not ${TK968_MD5:-ccb1b6a0}"
[ -s "$P42_XE" ] || fail "no $P42_XE"
exec 9>>/data/p42-engine.lock
flock -w "${TK968_LOCKWAIT:-3600}" 9 || fail "lock busy > ${TK968_LOCKWAIT:-3600} s"
eng() {  # <window> <ticks> <symbols file> <out>
  local w=$1; idle; rm -rf "$4"; local s=$(date +%s)
  P42_T0=${P42_WT0[$w]} P42_SIDES=short $BIN breakout tick --cache ${P42_CACHE[$w]} --trades ${P42_TRADES[$w]} --variants "$CELLS" --out "$4" --symbols "$(cat "$3")" \
    --threads 6 --cap-gb 17 --tick-store "$2" --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH --ftab @hot > "$4.log" 2>&1 || fail "engine $w"
  say "$w: $(( $(date +%s) - s )) s, c5n $(( $(wc -l < "$4/c5n/short-trades.csv") - 1 ))"
  echo "$INMD5" > "$4/.inmd5"
}
gate() { cmp -s "$1/c5n/short-trades.csv" "$2/c5n/short-trades.csv" || fail "gate $1 c5n differs from $2"; }
LAST=${TK968_LAST:-vx2189}
# Fable third pass FIX 20: a window is skipped only when its outputs were made from the SAME rows / variants (md5 of xe.csv + cells.txt + binary)
INMD5=$(cat "$P42_XE" "$CELLS" "$BIN" | md5sum | cut -c1-16)
done_w() { [ -s "$1/$LAST/short-trades.csv" ] && [ "$(cat "$1/.inmd5" 2>/dev/null)" = "$INMD5" ]; }
SET=${TK968_SET:-all}  # 25 | 26 | all: the windows to run
W25=${TK968_W25:-"y08 y09 y10 y11 y12"}  # P-3 smoke: TK968_W25 / TK968_W26 / TK968_FWD=0 narrow the windows (the gate is per window as before)
W26=${TK968_W26:-$P42_WINS}
mkdir -p $ROOT/y25 $ROOT/y26
[ "$SET" = 26 ] || for w in $W25; do
  O=$ROOT/y25/$w; done_w "$O" || eng $w $P42_TICKS25 ${P42_SYMS[$w]} "$O"; gate "$O" /data/tk951/y25/$w
done
[ "$SET" = 25 ] || for w in $W26; do
  O=$ROOT/y26/$w; done_w "$O" || eng $w $P42_TICKS ${P42_SYMS[$w]} "$O"; gate "$O" /data/tk951/y26/$w
done
[ "$SET" = 25 ] || [ "${TK968_FWD:-1}" = 0 ] || { O=$ROOT/y26/fwd; done_w "$O" || eng fwd $P42_TICKS "$(p42_fwd_syms)" "$O"; gate "$O" /data/tk951/y26/fwd; }
exec 9>&-
say "done; gates passed"
