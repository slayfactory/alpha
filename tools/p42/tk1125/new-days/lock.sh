# The lock on dates of the new-days launcher (TK-1125). Sourced by run.sh; lock_test.sh shows it.
# Owner: «пока не надо делать форвард на другие месяцы. я еще почти не видел сделки мне надо провалидировать вообще то что у нас есть»
# The seen days pass. Outside them only the two whole stretches of new-days-freeze.md § 1, and only when
# kb/task/TK-1125/new-days-open.md on origin/master holds the exact line `OPEN <from> <to>`.
SEEN_FROM=2026-10-01
SEEN_TO=2026-12-18
OPEN_PAGE=kb/task/TK-1125/new-days-open.md

# The text of the page as origin/master has it now; nothing when it is not there.
open_text() {
  git fetch -q origin master && git show "origin/master:$OPEN_PAGE" 2>/dev/null
}

is_date() {
  [[ $1 =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}$ ]] && [ "$(date -u -d "$1" +%F 2>/dev/null)" = "$1" ]
}

# newdays_lock <from> <to>: 0 = the range may be read.
newdays_lock() {
  local from=$1 to=$2 text
  is_date "$from" && is_date "$to" || { echo "REFUSED: not two dates YYYY-MM-DD: '$from' '$to'" >&2; return 1; }
  [[ $from < $to ]] || { echo "REFUSED: $from is not before $to" >&2; return 1; }
  if [[ ! $from < $SEEN_FROM && ! $to > $SEEN_TO ]]; then return 0; fi
  case "$from $to" in
    "2026-02-01 2026-07-31" | "2026-12-26 2027-04-05") ;;
    *) echo "REFUSED: $from .. $to is not a stretch of § 1" >&2; return 1 ;;
  esac
  text=$(open_text || true)
  text=$(tr -d '\r' <<< "$text")
  if grep -qx "OPEN $from $to" <<< "$text"; then return 0; fi
  echo "REFUSED: origin/master:$OPEN_PAGE has no line 'OPEN $from $to'" >&2
  return 1
}
