# Ready text for tools/p42/tk1125/new-days/lock.sh (replaces the body of newdays_lock after the two date checks; the seen days pass as now).
# The page opens a stretch by one exact line of its own: OPEN 2026-02-01 2026-07-31
SEEN_FROM=2026-10-01
SEEN_TO=2026-12-18
newdays_lock() {
  local from=$1 to=$2 text
  is_date "$from" && is_date "$to" || { echo "REFUSED: not two dates YYYY-MM-DD: '$from' '$to'" >&2; return 1; }
  [[ $from < $to ]] || { echo "REFUSED: $from is not before $to" >&2; return 1; }
  if [[ ! $from < $SEEN_FROM && ! $to > $SEEN_TO ]]; then return 0; fi
  case "$from $to" in
    "2026-02-01 2026-07-31" | "2026-12-19 2027-04-05") ;;   # the two stretches of new-days-freeze.md § 1, whole
    *) echo "REFUSED: $from .. $to is not a stretch of § 1" >&2; return 1 ;;
  esac
  text=$(open_text || true)
  if tr -d '\r' <<< "$text" | grep -qx "OPEN $from $to"; then return 0; fi
  echo "REFUSED: origin/master:$OPEN_PAGE has no line 'OPEN $from $to'" >&2
  return 1
}
