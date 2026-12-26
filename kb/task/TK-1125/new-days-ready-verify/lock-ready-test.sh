# the ready lock against the attempts that passed the old one; the page is a stub, nothing is read
cd "$(dirname "$0")" || exit 1
is_date() { [[ $1 =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}$ ]] && [ "$(date -u -d "$1" +%F 2>/dev/null)" = "$1" ]; }
OPEN_PAGE=kb/task/TK-1125/new-days-open.md; page=; open_text() { printf '%s\n' "$page"; }
. ./lock-ready.sh
t() { if newdays_lock "$2" "$3" 2>/dev/null; then r=PASS; else r=refused; fi; echo "$r (want $1) $2 $3 | $4"; }
page='«пока не надо делать форвард на другие месяцы» 2026-02-01 2026-07-31'; t refused 2026-02-01 2026-07-31 "a draft page with his NO and the dates"
page='«да» gate 2026-10-01 .. 2026-12-18
OPEN 2026-02-01 2026-07-31'
t PASS 2026-02-01 2026-07-31 "a true page"
t refused 2026-02-01 2026-12-18 "the same page"; t refused 2026-07-31 2026-12-18 "the same page"; t refused 2026-02-01 2026-07-30 "a part of the stretch"
t refused 2026-12-19 2027-04-05 "the other stretch, not opened"; t PASS 2026-10-01 2026-12-18 "the seen days"; t PASS 2026-11-03 2026-11-20 "inside the seen days"
