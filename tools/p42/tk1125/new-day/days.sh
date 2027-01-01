# Glue: TK-1125 new-day chain, the days of a run; sourced by `env.sh`, checked by `days_test.sh`. TODAY (YYYY-MM-DD) is the
# made clock of a dry call; the programs behind keep their own yesterday (`wickwalk/tape.rs`).
# the days the code may open: from 26.12.2026 (the chain's first new day) to yesterday UTC (В-400, «по вчера»), so never a day
# of 12.12.2025 .. 31.01.2026 and none before 2026
days_ok() { # <first> <last>
  local today=${TODAY:-$(date -u +%F)} y d
  y=$(date -u -d "$today -1 day" +%F)
  for d in "$1" "$2"; do
    [[ $d == 20??-??-?? && $(date -u -d "$d" +%F 2>/dev/null) == "$d" ]] || { echo "days: not a day: $d"; return 1; }
  done
  [[ ! $1 > $2 && ! $1 < 2026-12-26 && ! $2 > $y ]] || { echo "days: 2026-12-26 <= first <= last <= $y (yesterday UTC), not $1 .. $2"; return 1; }
}
# the run directory's mark of a last day: DD in December 2026, YYYYMMDD after it (January's 01 is not December's)
day_tag() { if [[ $1 == 2026-12-* ]]; then echo "${1:8:2}"; else echo "${1//-/}"; fi; }
# the engine's blocks of [from, to], one a month: `2026-12:2026-12-19:2026-12-31,2027-01:2027-01-01:2027-01-02`
month_blocks() { # <from> <to>
  local a=$1 end out=
  while [[ ! $a > $2 ]]; do
    end=$(date -u -d "${a:0:7}-01 +1 month -1 day" +%F); [[ ! $end > $2 ]] || end=$2
    out=$out${out:+,}${a:0:7}:$a:$end
    a=$(date -u -d "$end +1 day" +%F)
  done
  echo "$out"
}
