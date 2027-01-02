#!/bin/bash
# Glue: TK-1125 new-day chain, every state of the bot's step with stubs: each bot compared · STOPS · could not run, first run
# and re-runs, and the rehearsal's page copy. Real: day.sh, bot_day.sh, env.sh, days.sh, rows_quick.sh, versions.sh,
# page_link.sh, rehearse.sh, stage.sh. Stubs: every other step, both engines' programs, bot/replay/day.sh, systemctl.
# usage (a Linux machine with /dev/shm and /data, about 10 s): bash bot_day_test.sh
set -uo pipefail
export LC_ALL=C
HERE=$(cd "$(dirname "$0")" && pwd)
T=$(mktemp -d /tmp/bot-day-test.XXXXXX); REH=/dev/shm/tk1125-reh-test-$$
trap 'rm -rf "${T:?}" "${REH:?}"' EXIT
D=2027-01-01
S=$T/src/tools/p42/tk1125; G=$S/new-day
mkdir -p $G $S/double-days $T/src/bot/replay $T/bin $T/path $T/prev
for f in day bot_day env days rows_quick versions page_link rehearse stage; do cp $HERE/$f.sh $G/; done
for f in data run bars count read export quiet coverage; do echo 'exit 0' > $G/$f.sh; done
echo 'exit 0' > $S/ext_dl.sh
cat > $G/export.sh <<'X'
mkdir -p $W/exp/page/data/book $W/exp/page/data/runs/wk-v{1,2,3,4}; echo new > $W/exp/page/index.html
X
cat > $S/double-days/engine.sh <<'X'
mkdir -p $W/dec
[ ! -e $CASE/quick-fail ] || { echo half > $W/dec/half; exit 1; }
[ ! -e $W/dec/half ] || { echo "half tables of the run before are still here"; exit 1; }
mkdir -p $W/dec/books
X
echo 'exit 0' > $S/double-days/reader.sh
cat > $T/src/bot/replay/day.sh <<'X'
s=${OUT##*/}; s=${s%%-*}; mkdir -p $OUT
[ -d $LOAD/rows/dd/dec/books ] || { echo "no books in LOAD"; exit 1; }
case $(cat $CASE/mode-$s) in
  ok | pagefail) printf 'unexplained: 0\nunexplained: 0\n' > $OUT/live.txt ;;
  stops) printf 'unexplained: 1\nunexplained: 1\nSTEP (a) STOPS: unexplained 1 beside the engine, 1 beside our replay\n' > $OUT/live.txt ;;
  noverdict) : > $OUT/live.txt ;;
  fail) for i in 1 2 3; do printf 'a long line of a program that could not run %.0s' 1 2 3 4 5; echo; done; exit 1 ;;
esac
cat $OUT/live.txt; echo "wall 45 s"
X
printf '#!/bin/sh\nwhile [ $# -gt 0 ]; do [ "$1" != --out ] || mkdir -p "$2"; shift; done\necho "sends stub"\n' > $T/bin/alpha-look
printf '#!/bin/sh\nmkdir -p "$7"; echo "$4" > "$7/$4-year.tsv"\n' > $T/bin/dec28
printf '#!/bin/sh\n' > $T/bin/alpha-bot-replay
printf '#!/bin/sh\nexit 0\n' > $T/path/systemctl
printf '#!/bin/sh\necho "Mem: 64 1 1 1 1 40"\n' > $T/path/free
printf '#!/bin/sh\n' > $T/path/sleep
chmod +x $T/bin/* $T/path/*

STOPS='STEP (a) STOPS: unexplained 1 beside the engine, 1 beside our replay'
OK='no STOPS, unexplained 0+0'
setup() { # <case> <live mode> <dry mode>; `none` = no record of that bot
  local c=$T/case-$1 n mode
  mkdir -p $c/page/cmp $c/site/data/book $c/site/data/runs/wk-v{1,2,3,4} $c/site/data/runs/wk-v2a
  echo old > $c/site/index.html; echo w > $c/site/sitecount.wasm; echo b > $c/site/bot.html; echo t > $c/site/data/book/a.json.gz
  echo "ExecStart=/x/bot-page --store $T/prev/store --port 1" > $c/unit
  for n in live dry; do
    mode=$2; [ $n = live ] || mode=$3
    echo $mode > $c/mode-$n; mkdir -p $c/rec-$n
    [ $mode = none ] || echo x > $c/rec-$n/events-$D.log
    # a file where the directory of the links goes: the page cannot take the day
    [ $mode != pagefail ] || : > $c/page/cmp/$n
  done
}
go() { # <case>: one run of the chain
  local c=$T/case-$1
  CASE=$c SRC=$T/src BUILD=$T W=$c/run PREV=$T/prev P=$c/site OUTS=$c/out BOT_PAGE=$c/page BOT_UNIT=$c/unit \
    LIVE_REC=$c/rec-live DRY_REC=$c/rec-dry PATH=$T/path:$PATH bash $G/day.sh $D $D > $c/day.out 2>&1
  echo $? > $c/rc
}
bot() { grep ' BOT ' $T/case-$1/run/day.log | tail -1 | sed 's/^[^B]*BOT /BOT /'; }
bad() { echo "FAIL $case: $1"; [ ! -f $T/case-$case/run/day.log ] || sed 's/^/    /' $T/case-$case/run/day.log | cut -c1-200; exit 1; }
is() { [ "$1" = "$2" ] || bad "$3: «$1», wanted «$2»"; }
tables() { # the versions' table and what `rows.sh` left stay where they are
  local c=$T/case-$case
  [ -s $c/run/rows/out/v4-year.tsv ] || bad "$1: the versions' table is gone from W/rows"
  [ ! -e $c/run/rows/engine.done ] || [ ! -e $c/run/rows-quick/engine.done ] || bad "$1: rows.sh's files moved"
}
common() { # a run's end, whatever the bots did
  is "$(cat $T/case-$case/rc)" 0 "$1: exit of day.sh"
  grep -q 'STAGED:' $T/case-$case/run/day.log || bad "$1: not staged"
  tables "$1"
}

state() { # <case> <live> <dry> <done|failed> <the BOT line> [quick]: first run, and the re-runs its end calls for
  local case=$1 c=$T/case-$1 want=$5 n
  setup $1 $2 $3; [ -z "${6:-}" ] || : > $c/quick-fail
  go $case; common first
  is "$(bot $case)" "$want" "first: the verdicts"
  mkdir -p $c/run/rows; echo keep > $c/run/rows/engine.done
  if [ $4 = done ]; then
    [ -e $c/run/done/botday ] || bad "first: the step is not done"
    go $case; common second
    grep -q 'botday: done before' $c/run/day.log || bad "second: the step ran again"
  else
    [ ! -e $c/run/done/botday ] || bad "first: a failed step is marked done"
    grep -q 'read, export and stage go on' $c/run/day.log || bad "first: the line of the failure"
    for n in second third; do
      go $case; common $n
      is "$(bot $case)" "$want" "$n: the verdicts"
      grep -q 'keep' $c/run/rows/engine.done || bad "$n: a file of W/rows is gone"
    done
    rm -f $c/quick-fail
    for n in live dry; do [ ! -f $c/page/cmp/$n ] || rm $c/page/cmp/$n; done
    for n in live dry; do [ "$(cat $c/mode-$n)" = none ] || echo ok > $c/mode-$n; done
    go $case; common repaired
    [ -e $c/run/done/botday ] || bad "repaired: the step is not done"
    grep -q 'keep' $c/run/rows/engine.done || bad "repaired: a file of W/rows is gone"
    [[ "$(bot $case)" != *NOT* ]] || bad "repaired: «$(bot $case)»"
  fi
  echo "ok  $case: $(echo "$want" | sed "s|$c|.|g")"
}

norecord() {
  local case=no-records c=$T/case-no-records
  setup $case none none; go $case; common first
  is "$(bot $case)" "" "no record: a BOT line"
  ! grep -q botday $c/run/day.log || bad "no record: the bot step ran"
  echo "ok  $case: no bot step, versions beside the count"
}

page() { find $1 -printf '%P %y %s %l %T@\n' | sort | md5sum; }
rehearsal() {
  local case=rehearsal c=$T/case-rehearsal site=$T/case-rehearsal/site before
  setup $case stops stops
  mkdir -p $site/stage-old
  before=$(page $site)
  CASE=$c SRC=$T/src BUILD=$T PREV=$T/prev PAGE=$site OUTS=$c/out BOT_PAGE=$c/page BOT_UNIT=$c/unit \
    LIVE_REC=$c/rec-live DRY_REC=$c/rec-dry PATH=$T/path:$PATH bash $G/rehearse.sh $REH $D 2026-12-31 > $c/reh.out 2>&1 ||
    { tail -8 $c/reh.out; bad "the rehearsal failed"; }
  grep -q REHEARSAL-DONE $c/reh.out || bad "not to the end"
  ! grep -q botday $REH/run/day.log || bad "the bot step ran on a made day"
  [ -z "$(ls $c/page/cmp)" ] && [ ! -e $c/out ] || bad "a made day reached the bot's page"
  is "$(cat $REH/page/stage-$D/index.html)" new "the scratch stage"
  [ ! -e $REH/page/stage-old ] || bad "an old stage stayed in the scratch page"
  is "$(page $site)" "$before" "the live page"
  echo "ok  $case: staged in the scratch copy of the page, the live page and the bot's page untouched"
}

pids=()
run() { "$@" > $T/result.${#pids[@]} 2>&1 & pids+=($!); }
run state both-compared ok ok done "BOT live: $OK;dry: $OK"
run state live-stops stops ok done "BOT live: $STOPS;dry: $OK"
run state dry-stops ok stops done "BOT live: $OK;dry: $STOPS"
run state both-stop stops stops done "BOT live: $STOPS;dry: $STOPS"
run state dry-only none stops done "BOT dry: $STOPS"
run state live-only stops none done "BOT live: $STOPS"
run state live-cannot-run fail stops failed "BOT live: NOT COMPARED;dry: $STOPS"
run state dry-cannot-run stops fail failed "BOT live: $STOPS;dry: NOT COMPARED"
run state both-cannot-run fail fail failed "BOT live: NOT COMPARED;dry: NOT COMPARED"
run state no-verdict noverdict ok failed "BOT live: NO VERDICT in $T/case-no-verdict/out/live-$D/live.txt;dry: $OK"
run state not-on-the-page stops pagefail failed "BOT live: $STOPS;dry: $OK, NOT ON THE PAGE"
run state quick-tables-fail ok ok failed "BOT live: NOT COMPARED, the quick tables failed;dry: NOT COMPARED, the quick tables failed" quick
run norecord
run rehearsal
failed=0
for i in ${!pids[@]}; do wait ${pids[$i]} || failed=$((failed + 1)); cat $T/result.$i; done
echo "bot_day_test: $(( ${#pids[@]} - failed )) ok, $failed failed"
[ $failed = 0 ]
