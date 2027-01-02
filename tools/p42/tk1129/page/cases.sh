#!/bin/bash
# Glue (TK-1129), on srv: the made JSON files of the page's click test, each by the reader itself from a made folder.
# usage: cases.sh <reader> <the made exchange's `leave` folder> <out>
set -euo pipefail
B=$1
MADE=$2
OUT=$3
rm -rf "${OUT:?}"
mkdir -p "$OUT"
HEAD='grid\tcoin\tside\tkind\tms\tprice\tcoins\tattempt\tsend_ms\tstep\tlot\tusd\tflags'
NOW=$(date +%s%3N)
DATE=$(date -u +%F)

row() { # coin side kind ms price coins send usd flags
  printf '0\t%s\t%s\t%s\t%s\t%s\t%s\t1\t%s\t0.00001000\t1.00000000\t%s\t%s\n' "$@"
}
minute() { printf 'minute_utc\tprints\n%s\t1\n' "$(date -u -d '-1 min' +%H:%M)"; }

# one round of the reader over a made run: case <name> <folder as live/> [more flags]
case_() {
  local name=$1 dir=$2
  shift 2
  rm -rf "${OUT:?}/w"
  mkdir -p "$OUT/w/run" "$OUT/w/cmp" "$OUT/w/none"
  [ -d "$dir" ] && cp -r "$dir" "$OUT/w/run/live"
  "$B" --srv "$OUT/w/none" --run "$OUT/w/run" --cmp "$OUT/w/cmp" --out "$OUT/w/out" --once "$@"
  cp "$OUT/w/out/live.json" "$OUT/$name.json"
  rm -rf "${OUT:?}/w"
}

# the made exchange's folder as a run with money
M=$OUT/made
mkdir -p "$M"
cp "$MADE"/rows-*.tsv "$MADE"/events-*.log "$MADE"/state.txt "$M"/
minute >"$M/minutes-$DATE.tsv"
case_ made "$M"

# open positions with stops, a half written last line
O=$OUT/open
mkdir -p "$O"
s=$((NOW - 40000))
{
  printf "$HEAD\n"
  row MAGMAUSDT 1 send $s 2.70135000 141.00000000 $s 0.00000000 ''
  row MAGMAUSDT 1 fill $((s + 5)) 2.70135000 141.00000000 $s 0.00000000 ''
  row MAGMAUSDT 1 exit $((s + 90)) 2.76000000 47.00000000 $s 2.72000000 take
  row SOLUSDT -1 send $((s + 100)) 201.50000000 1.80000000 $((s + 100)) 0.00000000 ''
  row SOLUSDT -1 fill $((s + 105)) 201.50000000 1.80000000 $((s + 100)) 0.00000000 ''
  printf '0\tSOLUSDT\t-1\texit\t%s\t199.0' $((s + 900))
} >"$O/rows-$DATE.tsv"
printf '%s000000\tnote\tBounce { coin: Coin(1), side: Long, sig_ms: %s, reference: 288000000, extreme: 264000000, sent: Ok(OrderId(1)) }\n' "$s" "$s" >"$O/events-$DATE.log"
minute >"$O/minutes-$DATE.tsv"
case_ open "$O"

# an empty day: the bot runs and has sent nothing
E=$OUT/empty
mkdir -p "$E"
printf "$HEAD\n" >"$E/rows-$DATE.tsv"
minute >"$E/minutes-$DATE.tsv"
case_ empty "$E"

# 130 closed trades, for the pages; alarms
P=$OUT/many
mkdir -p "$P"
{
  printf "$HEAD\n"
  for i in $(seq 1 130); do
    s=$((NOW - 3600000 + i * 20000))
    row "C${i}USDT" 1 send $s 1.00000000 20.00000000 $s 0.00000000 ''
    row "C${i}USDT" 1 fill $((s + 5)) 1.00000000 20.00000000 $s 0.00000000 ''
    if ((i % 3)); then usd=0.39500000 px=1.02000000; else usd=-0.41200000 px=0.98000000; fi
    row "C${i}USDT" 1 exit $((s + 90)) $px 20.00000000 $s $usd 'market colour'
  done
} >"$P/rows-$DATE.tsv"
printf '%s000000\talarm\tNotOurs\n%s000000\tunit stopped\tsuccess\n' "$((NOW - 50000))" "$((NOW - 40000))" >"$P/events-$DATE.log"
minute >"$P/minutes-$DATE.tsv"
case_ many "$P"

# the bot's count of its coins (`events`): warm-up, part open, all open, none, and a dead program that counted all open
census() { # open, warm-up seconds left
  printf '%s000000\tcoins\tCensus { coins: 486, not_traded: 5, no_print: 0, hole: 0, hole_left_s: 0, warm_up: %s, warm_up_left_s: %s, minutes: 0, minutes_left: 0, open: %s, silences: 0 }\n' "$(date +%s%3N)" $((486 - $1)) $2 $1
}
state_() { # <case> <open> <warm-up seconds left>; open `-` = no count at all
  local d=$OUT/$1
  mkdir -p "$d"
  printf "$HEAD\n" >"$d/rows-$DATE.tsv"
  [ $2 = - ] || census $2 $3 >"$d/events-$DATE.log"
  minute >"$d/minutes-$DATE.tsv"
  case_ $1 "$d"
}
state_ warm 0 1040
state_ part 428 36
state_ allopen 486 0
state_ nocensus - 0
mkdir -p "$OUT/dead"
printf "$HEAD\n" >"$OUT/dead/rows-$DATE.tsv"
census 486 0 >"$OUT/dead/events-$DATE.log"
printf 'minute_utc\tprints\n%s\t1\n' "$(date -u -d '-9 min' +%H:%M)" >"$OUT/dead/minutes-$DATE.tsv"
case_ dead "$OUT/dead"

# a pull that fails: no such machine
case_ deadpull "$O" --pull nobody@127.0.0.1:/nothing --key /dev/null
# no live/ folder yet
case_ nolive "$OUT/absent"
rm -rf "${OUT:?}/made" "${OUT:?}/open" "${OUT:?}/empty" "${OUT:?}/many" "${OUT:?}/warm" "${OUT:?}/part" "${OUT:?}/allopen" "${OUT:?}/nocensus" "${OUT:?}/dead"
ls "$OUT"
