#!/bin/bash
# TK-925 (PS-1198 #5 / #6): ONE engine batch on 2025 (y01–y12). Process A (--ftab @hot): cn / c5n / cne25 / c5ne25 (e 0,25, TK-879 c2).
# Process B (--ftab CSV from mkftab.py): cn_t / c5n_t (table twins of the bases) / cnq1 / c5nq1 (N1 + fu on K0N / K5N).
# Gate: A cn / c5n and B cn_t / c5n_t byte-equal to /data/tk904/run/hist/<w> cn / c5n, else FAIL (batch void).
# ONE engine process under /data/p42-engine.lock, the bot excluded, 6 threads.
#   systemd-run --unit=tk925-eng --collect -p MemoryMax=40G -p CPUQuota=650% -p Nice=15 bash /data/tk925/repo/tools/p42/tk925/run.sh
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
P42=$(cd "$HERE/.." && pwd)
. "$P42/tk903/windows.sh"
BIN=/data/tk903/bin/alpha-tk903.ecd4e417
PY=/data/tk592/venv/bin/python
ROOT=/data/tk925
REF=/data/tk904/run/hist
LOG=$ROOT/run.log
mkdir -p $ROOT/run $ROOT/ftab
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
[ -x "$BIN" ] || fail "no binary $BIN"
exec 9>>/data/p42-engine.lock
flock -w 3600 9 || fail "lock busy > 60 min"
eng() {  # <window> <cells> <ftab> <out>
  local w=$1 s; idle; rm -rf "$4"; s=$(date +%s)
  P42_T0=${P42_WT0[$w]} P42_SIDES=short $BIN breakout tick --cache ${P42_CACHE[$w]} --trades ${P42_TRADES[$w]} --variants "$2" --out "$4" --symbols "$(cat ${P42_SYMS[$w]})" \
    --threads 6 --cap-gb 20 --tick-store $P42_TICKS25 --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH --ftab "$3" > "$4.log" 2>&1 || fail "engine $w $4"
  say "$w $(basename $4): $(( $(date +%s) - s )) s"
}
gate() {  # <out> <cell> <ref cell> <w>
  cmp -s "$1/$2/short-trades.csv" "$REF/$4/$3/short-trades.csv" || fail "gate $4: $2 differs from $REF/$4/$3"
}
for w in $P42_WINS25; do
  A=$ROOT/run/$w/a; B=$ROOT/run/$w/b; mkdir -p $ROOT/run/$w
  [ -s "$A/c5ne25/short-trades.csv" ] || eng $w "$HERE/cells-a.txt" @hot "$A"
  gate "$A" cn cn $w; gate "$A" c5n c5n $w
  $PY -I "$HERE/mkftab.py" /data/tk904/run/ftab_$w.csv $ROOT/ftab/ftab_$w.csv >> "$LOG" || fail "mkftab $w"
  [ -s "$B/c5nq1/short-trades.csv" ] || eng $w "$HERE/cells-b.txt" $ROOT/ftab/ftab_$w.csv "$B"
  gate "$B" cn_t cn $w; gate "$B" c5n_t c5n $w
  say "gate $w: cn / c5n / cn_t / c5n_t byte-equal to TK-904; cnq1 / c5nq1 filter [cands, dropped, no_key, no_value] $(for c in cnq1 c5nq1; do python3 -c 'import json,sys; print(json.load(open(sys.argv[1])).get("filter_[cands,dropped,no_key,no_value]"))' $B/$c/meta.json; done | tr '\n' ' ')"
done
exec 9>&-
say "done"
