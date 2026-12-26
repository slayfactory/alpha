#!/bin/bash
# The lock on dates, shown: refused outside the seen days, passed inside; with a page on origin/master only its own two dates pass.
set -u
cd "$(dirname "$0")"
. ./lock.sh
bad=0
expect() { # <pass|refuse> <from> <to> <what>
  local got=refuse
  newdays_lock "$2" "$3" 2>/dev/null && got=pass
  echo "$got  $2 .. $3  ($4)"
  [ "$got" = "$1" ] || { echo "  WRONG: expected $1"; bad=1; }
}
PAGE_TEXT=
open_text() { printf '%s\n' "$PAGE_TEXT"; }
expect refuse 2026-02-01 2026-07-31 "February - July, no page"
expect refuse 2026-02-01 2026-12-18 "starts before the seen days"
expect refuse 2026-10-01 2026-12-19 "one day past the seen days"
expect refuse 2026-12-26 2027-04-05 "stretch (b), no page"
expect pass 2026-10-01 2026-12-18 "the seen days"
expect pass 2026-11-01 2026-11-30 "inside the seen days"
PAGE_TEXT='«пока не надо делать форвард на другие месяцы» 2026-02-01 2026-07-31'
expect refuse 2026-02-01 2026-07-31 "a draft page with his NO and the dates"
PAGE_TEXT='«да» gate 2026-10-01 .. 2026-12-18
OPEN 2026-02-01 2026-07-31'
expect pass 2026-02-01 2026-07-31 "a true page"
expect refuse 2026-02-01 2026-12-18 "the same page: August and September stay closed"
expect refuse 2026-07-31 2026-12-18 "the same page"
expect refuse 2026-02-01 2026-07-30 "a part of the stretch"
expect refuse 2026-12-26 2027-04-05 "the other stretch"
PAGE_TEXT='OPEN 2026-12-19 2027-04-05'
expect refuse 2026-12-19 2027-04-05 "the old stretch (b), even with its line"
PAGE_TEXT='OPEN 2026-12-26 2027-04-05'
expect pass 2026-12-26 2027-04-05 "stretch (b), its own line"
exit $bad
