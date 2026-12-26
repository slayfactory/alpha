cd "$1/tools/p42/tk1125/new-days"; . ./lock.sh; open_text() { printf '%s' "$T"; }
t() { if newdays_lock "$1" "$2" 2>/dev/null; then echo "PASS    $1 | $2 | $3"; else echo "refused $1 | $2 | $3"; fi; }
T=; t 2026-12-18 2026-10-01 swapped; t 2026-10-01 2026-10-01 "one day"; t 20261001 20261218 "no dashes"; t 2026-2-1 2026-7-31 short; t "2026-02-01 " 2026-07-31 space; t 2026-10-01 "2026-12-18;ls" text; t 2026-09-30 2026-10-05 "partly before"; t 2026-12-10 2026-12-31 "partly after"; t 2026-02-30 2026-07-31 "no such day"; t $'2026-10-01\n2026-02-01' 2026-12-18 newline
SEEN_FROM=2026-01-01 bash -c '. ./lock.sh; open_text() { :; }; newdays_lock 2026-02-01 2026-07-31 2>/dev/null && echo "PASS by env" || echo "refused with SEEN_FROM in the environment"'
T='Draft, not opened. Owner: «пока не надо делать форвард на другие месяцы». A yes would open 2026-02-01 - 2026-07-31.'; t 2026-02-01 2026-07-31 "a draft page with his NO and the dates"
T='Owner: «открывай». 2026-02-01 - 2026-07-31; the gate runs on 2026-10-01 - 2026-12-18'; t 2026-02-01 2026-12-18 "a true page that names the gate days: 1 Aug - 30 Sep open too"; t 2026-07-31 2026-12-18 "the same page"
! grep -q STOP /nonexistent/counts.tsv 2>/dev/null || { echo "stops"; exit; }; echo "srv.sh line 87 with no counts.tsv: goes on to the words"
