#!/bin/bash
# Glue: TK-1125 new-day chain, the unit cases of `days.sh` (no data, no network). usage: bash days_test.sh
export LC_ALL=C
. "$(dirname "$0")/days.sh"
bad=0
is() { # <got> <want> <case>
  [ "$1" = "$2" ] || { echo "FAIL $3: $1, wanted $2"; bad=1; }
}
ok() { TODAY=$1; if days_ok $2 $3 > /dev/null; then echo yes; else echo no; fi; }
is "$(ok 2026-12-31 2026-12-30 2026-12-30)" yes "30.12 the day after"
is "$(ok 2026-12-30 2026-12-30 2026-12-30)" no "30.12 on itself"
is "$(ok 2027-01-01 2026-12-31 2026-12-31)" yes "31.12"
is "$(ok 2027-01-02 2027-01-01 2027-01-01)" yes "2027-01-01"
is "$(ok 2027-01-01 2027-01-01 2027-01-01)" no "2027-01-01 on itself"
is "$(ok 2027-01-02 2026-12-31 2027-01-01)" yes "over the turn"
is "$(ok 2027-01-02 2026-01-15 2026-01-15)" no "a sealed day"
is "$(ok 2027-01-02 2025-12-30 2026-12-30)" no "before 2026"
is "$(ok 2027-01-02 2026-12-32 2027-01-01)" no "not a day"
is "$(day_tag 2026-12-31)" 31 "tag of December"
is "$(day_tag 2027-01-01)" 20270101 "tag of 2027"
is "$(month_blocks 2026-12-01 2026-12-31)" 2026-12:2026-12-01:2026-12-31 "one month"
is "$(month_blocks 2026-12-19 2027-01-01)" 2026-12:2026-12-19:2026-12-31,2027-01:2027-01-01:2027-01-01 "two months"
is "$(( $(date -u -d 2027-01-01 +%s) / 86400 - $(date -u -d 2026-12-31 +%s) / 86400 ))" 1 "dayno over the turn"
(cd "$(dirname "$0")" && PYTHONDONTWRITEBYTECODE=1 python3 daily_test.py && PYTHONDONTWRITEBYTECODE=1 python3 ctx_db_test.py) || bad=1
t=$(mktemp -d); mkdir -p $t/old/2026-11 $t/old/2026-12; : > $t/old/2026-12.log
ids_root $t/old $t/ids 2026-10:a:b,2026-11:a:b,2026-12:a:b,2027-01:a:b
is "$(ls $t/ids | tr '\n' ' ')" "2026-11 2026-12 2027-01 " "ids: held months and the one after; a hole before them stays"
is "$(cat $t/ids/2027-01/windows.tsv)" "$(printf 'coin\tsym')" "ids: a month of 2027 holds no number"
rm -rf "$t"
b=/data/p42-tk599/tick-store; d31=/dev/shm/tk1125-day31/store; d1=/dev/shm/tk1125-day20270101/store; d2=/dev/shm/tk1125-day20270102/store
is "$(stores_line $b,$d31 $d1)" $b,$d31,$d1 "stores: a second day joins"
is "$(stores_line $b,$d31,$d1 $d2)" $b,$d1,$d2 "stores: the oldest day goes"
is "$(stores_line $b,$d31,$d1 $d1)" $b,$d31,$d1 "stores: a day already there"
[ $bad = 0 ] && echo "days: all cases pass"
exit $bad
