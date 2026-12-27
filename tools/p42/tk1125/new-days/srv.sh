#!/bin/bash
# Glue: TK-1125, the server side of run.sh (`kb/task/TK-1125/new-days-ready.md`). Computes nothing: every number comes from
# alpha-wickentry (the frozen engine and walk of new-days-freeze.md § 2, this branch's build for the readers).
# usage (under systemd-run, MemoryMax=20G, EnvironmentFile=/root/.chft.env): srv.sh <from> <to> build|read|risk
#   build  coverage by file names, the coin list from the archive's names, lists and contexts, the engine pass, the one-clock copy of the
#          runs, the books, the walk, the books before the blows, the counts of § 5 (no $)
#   read   the three words, the full set, the rows of § 4 (mended price, one clock)
#   risk   after the words: the row of § 4 «Three risk levers in one book» (live, LS, LST; alpha-look, warm books), no engine turn.
#          Its own directory (RISK_OUT, /data/tk1125/risk-row/<the range's dir>): the life of 1 s on one clock, a copy of the warm
#          books with the windows before the sends added. RISK_BIN = the reader (/data/tk1125/risk-row/pool/alpha-look). Starts alone on
#          a range whose read stage has run.
# BOOK=warm: the books are built from the vendor's changes alone (`book warm`, warm-up WARM_MIN, 90); BOOK=usual: the book store and the
# vendor's hours with their snapshots. Outside the seen days the book is warm and nothing else is taken.
set -euo pipefail
FROM=$1; TO=$2; STAGE=$3
P=/data/tk1125/newdays; A=/data/tk1125/all-coins; T=/data/tk1125/thin-window; U=/data/p42-tk621/universe
OCTX=/data/tk1125/retune-v3/ctx/one; TICKS=/data/p42-tk599/tick-store
ENGINE=$T/alpha-wickentry.1ac79503; WALK=$T/alpha-wickentry-loud.4716ddab; NEW=$P/alpha-wickentry
SEEN_FROM=2026-10-01; SEEN_TO=2026-12-18
if [[ $FROM < $SEEN_FROM || $TO > $SEEN_TO ]]; then SEEN=0; BOOK=warm; else SEEN=1; BOOK=${BOOK:-usual}; fi
case $BOOK in usual) O=$P/${FROM}_$TO ;; warm) O=$P/${FROM}_$TO-warm$([ "${WARM_MIN:-90}" = 90 ] || echo "${WARM_MIN}") ;; *) echo "BOOK: usual | warm"; exit 2 ;; esac
[ "$SEEN" = 1 ] || O=$P/${FROM}_$TO
# the risk row of a new range is read by the verified reader into its own directory, once: the environment changes neither
[ "$SEEN" = 1 ] || unset RISK_OUT RISK_BIN
READER=9b7cc09894001c79eab02527ac2afec8d294ec66ce5056aaf216a340ddcb77ce
# outside the seen days run.sh opens the range after the owner's page passed, the counts are pushed before $ is joined, and the words are
# read once
opened=()
if [ "$SEEN" = 0 ]; then
  [ "$(cat "$P/open.ok" 2>/dev/null)" = "$FROM $TO" ] || { echo "REFUSED: run.sh did not open $FROM .. $TO"; exit 1; }
  opened=(--opened "$P/open.ok")
  if [ "$STAGE" = risk ]; then
    [ -s "$O/read/words.tsv" ] || { echo "REFUSED: the risk row is read after the words"; exit 1; }
    [ ! -s "${RISK_OUT:-/data/tk1125/risk-row/${O##*/}}/row.tsv" ] || { echo "REFUSED: the risk row of $FROM .. $TO was read once"; exit 1; }
  else
    [ ! -s "$O/read/words.tsv" ] || { echo "REFUSED: the words of $FROM .. $TO were read once"; exit 1; }
  fi
  if [ "$STAGE" = read ]; then [ -s "$O/counts.pushed" ] || { echo "REFUSED: the counts are not pushed"; exit 1; }; fi
fi
# a new range takes the frozen warm-up whatever the environment says; a warm book names the blows on a warm-up with a break
[ "$SEEN" = 1 ] || WARM_MIN=90
broke=(); [ "$BOOK" != warm ] || broke=(--broken "$O/broken.tsv")
S=${SCRATCH:-/dev/shm/tk1125-newdays}/${FROM}_$TO
GRIDS="0 500 250 750"
wall() { echo "wall $1 $(( $(date +%s) - s )) s" | tee -a "$O/wall.tsv"; }
free_on() { df --output=avail -BM "$1" | tail -1 | tr -dc 0-9; }
need() { [ "$(free_on "$1")" -ge "$2" ] || { echo "under $2 MB free on $1"; exit 1; }; }
# (no pipe into grep -q or head in these scripts: under pipefail the writer dies of the closed pipe and the step with it)
files="$(sha256sum "$ENGINE" | cut -c1-64) $(sha256sum "$WALK" | cut -c1-64)"
[ "$files" = 'ae7a1d0a047cc9955ebde5f325d5d675c99d656d62da9170e40ea3f9960c6b3c 08d24794e81d5167febfdf38ede5ffbf32da94a51b21c3cb74fbc48203485b83' ] ||
  { echo "the frozen engine or walk is not the file of new-days-freeze.md § 2"; exit 1; }
mkdir -p "$O" "$S"
# usual: the book store as links, hours the walk and the quotes fetch stay in the scratch. warm: its own small files on disk (a book
# in /dev/shm would count into the memory cap), nothing fetched by the walk or the quotes
if [ "$BOOK" = usual ]; then
  STORE=$S/store; only=()
  books() { [ -d "$STORE" ] || cp -as /data/tk1125/book-store "$STORE"; }
else
  STORE=$O/warm-store; only=(--stored-only)
  books() { mkdir -p "$STORE"; }
fi
runs() { for p in $GRIDS; do printf '%s ' "$1/p$p"; done; }
fills() { for p in $GRIDS; do printf '%s ' "$1/p$p/fills.tsv"; done; }
keep() { find "$1" -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name macd-shape.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete; }
# the seen days only: the stored reading (1 000.70 $) charged an exit without a book over the list's cell 504 too, so its walked lots are
# pooled there; any other days are charged from the live cell's own walked lots (1 000.45 $ on the seen days)
charge=()
if [ "$FROM $TO" = "$SEEN_FROM $SEEN_TO" ]; then
  L=/data/tk1125/line-wait
  charge=(--charge-run "$L/run/p0" "$L/run/p500" "$L/run/p250" "$L/run/p750" --charge-walk "$L/walk.tsv" --charge-cell 504)
fi
newdays() { # <runs dir> <walk> <books> <cell> <stage> <out> [more]
  local dir=$1 walk=$2 bk=$3 cell=$4 stage=$5 out=$6; shift 6
  "$NEW" book new-days --run $(runs "$dir") --walk "$walk" --days "$O/list/days.tsv" --ticks "$O"/ctx-db/*/ticks.tsv --books "$bk" \
    --from "$FROM" --to "$TO" --cell "$cell" --stage "$stage" --out "$out" "${charge[@]}" "${opened[@]}" "$@"
}
walk() { # <binary> <out> <summary> <fills ...>: the frozen walk for § 2, this branch's (with --beyond-after) for the mended price
  local bin=$1 out=$2 sum=$3 more=(); shift 3
  [ "$bin" = "$WALK" ] || more=(--beyond-after)
  "$bin" book walk "${more[@]}" --fills "$@" --store "$STORE" "${only[@]}" --threads 3 --out "$out" > "$sum" 2> "$out.err" || { tail -20 "$out.err"; exit 1; }
}

if [ "$STAGE" = build ]; then
  : > "$O/wall.tsv"; need / 3000
  s=$(date +%s); bash "$P/coverage.sh" "$FROM" "$TO" "$O/coverage"; wall coverage
  # the coins: the archive's crypto names with a day in the range, those that died included
  mkdir -p "$O/list"; cp "$O/coverage/symbols-list.txt" "$O/list/symbols.txt"
  # blocks = the calendar months of the range
  blocks=; ids="--ids-ctx $OCTX"; d=$FROM
  while [[ ! $d > $TO ]]; do
    end=$(date -u -d "${d:0:7}-01 +1 month -1 day" +%F); [[ $end > $TO ]] && end=$TO
    blocks+="${blocks:+,}${d:0:7}:$d:$end"
    [ -s "$OCTX/${d:0:7}/windows.tsv" ] || ids=   # the coin numbers of the seen months are kept; new months take their own
    d=$(date -u -d "$end +1 day" +%F)
  done
  echo "blocks $blocks"
  . "$A/engine-lock.sh"
  PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
  echo "lock taken $(date -u +%T)"
  s=$(date +%s)
  "$ENGINE" blow-list --root "$TICKS" --symbols "$O/list/symbols.txt" --blocks "$blocks" $ids --contracts "$O/coverage/contracts.csv" --out "$O/list" --threads 8 > "$O/list.log"
  python3 -I "$P/ctx_db.py" "$O/list/ctx" "$O/ctx-db" > "$O/ctx-db.log"; wall list
  # § 5 (2): the archive's contract-days against the days the engine really read
  python3 -I "$P/read_share.py" "$O/coverage/archive.tsv" "$O/list/days.tsv" "$O/coverage/engine-missing.tsv" >> "$O/coverage/coverage.tsv"
  grep -q '^engine_read_verdict.pass$' "$O/coverage/coverage.tsv" || { p42_lock_release; echo "STOP § 5 (2): under 99 % of the archive's contract-days read, or a listed contract with no day read, named in $O/coverage/engine-missing.tsv"; exit 0; }
  for p in $GRIDS; do
    need / 3000; G=$O/run/p$p; mkdir -p "$G"; s=$(date +%s)
    # 1504 = live; the rows of § 4 that are one key of the engine: 9402 = 2 ms in and out, 9413 = P13 (order life by 12/104/42),
    # 9430 = order life 1 s by the clock
    awk -F'\t' 'BEGIN{OFS="\t"} NR==1{print} $1==1504{print; row=$0
      k=$3; q=$4; a=sub(/;bf=4;/, ";bf=2;", k)+sub(/;ml=4;/, ";ml=2;", k)+sub(/;bf=4;/, ";bf=2;", q)+sub(/;ml=4;/, ";ml=2;", q); if(a!=4) exit 1
      $1=9402; $3=k; $4=q; $7="2ms"; print
      $0=row; $1=9413; $3=$3 ";wf=12;ws=104;wg=42"; $4=$4 ";wf=12;ws=104;wg=42"; $7="p13"; print
      $0=row; k=$3; q=$4; a=sub(/;bl=w;/, ";bl=1000;", k)+sub(/;bl=w;/, ";bl=1000;", q); if(a!=2) exit 1
      $1=9430; $3=k; $4=q; $7="life-1s"; print}' "$A/run/p$p/cells.in" > "$G/cells.in"
    [ "$(wc -l < "$G/cells.in")" -eq 5 ]
    "$ENGINE" retune run --stage dump-site --cells "$G/cells.in" --ctx-root "$O/ctx-db" --blocks "$blocks" --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 1800 --out "$G" > "$G/stdout.json" 2> "$G/stderr.log" ||
      { tail -5 "$G/stderr.log"; exit 1; }
    keep "$G"; wall "engine-p$p"
  done
  p42_lock_release
  # the one-clock row (§ 4): the runs again with no stop before the news of the fill (no book is read here; its $ wait with the walk's)
  s=$(date +%s); mkdir -p "$O/money"
  for p in $GRIDS; do
    mkdir -p "$O/in/p$p"
    for f in fills.tsv blow-orders.tsv rr-lots.tsv cells.tsv fills-parts.tsv macd-shape.tsv; do
      [ ! -f "$O/run/p$p/$f" ] || awk -F'\t' 'NR==1||$1==1504' "$O/run/p$p/$f" > "$O/in/p$p/$f"
    done
  done
  "$NEW" book stop-news --run $(runs "$O/in") --cell 3404:1504:4:4 --ticks "$TICKS" --out "$O/sn" --threads 8 > "$O/money/stop-news.tsv"
  wall stop-news
  # the moments the books are asked at: every exit of every run, and 1 s before every blow that filled
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; next} $h["gone"]=="filled" && $h["coin"]!="LYNUSDT"{k=$h["coin"] OFS ($h["t_blow_ms"]-1000); if(!(k in seen)){seen[k]=1; print k}}' "$O"/run/p*/blow-orders.tsv > "$O/moments.tsv"
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("coin" in h) || !("t_out_ms" in h)) exit 1; next} {k=$h["coin"] OFS $h["t_out_ms"]; if(!(k in seen)){seen[k]=1; print k}}' $(fills "$O/run") $(fills "$O/sn") > "$O/exits.tsv"
  # the usual overlay takes what the walk and the quotes fetch: 3 GB before the first run, little after
  [ "$BOOK" = warm ] || need "$S" "$([ -d "$STORE" ] && echo 500 || echo 3000)"
  books
  if [ "$BOOK" = warm ]; then
    s=$(date +%s)
    "$NEW" book warm --list "$O/moments.tsv" "$O/exits.tsv" --store "$STORE" --warm-min "${WARM_MIN:-90}" --threads 12 --broken "$O/broken.tsv" > "$O/warm.tsv" 2> "$O/warm.err" ||
      { tail -20 "$O/warm.err"; exit 1; }
    cat "$O/warm.tsv"; wall warm-books
  fi
  s=$(date +%s)
  # walk.summary holds $ by cell: it waits in money/ until read
  walk "$WALK" "$O/walk.tsv" "$O/money/walk.summary" $(fills "$O/run")
  wall walk
  s=$(date +%s)
  "$NEW" book quotes --list "$O/moments.tsv" --out "$O/books.tsv" --store "$STORE" "${only[@]}" --threads 3 > "$O/quotes.log" 2>&1 || { tail -5 "$O/quotes.log"; exit 1; }
  wall books
  s=$(date +%s)
  newdays "$O/run" "$O/walk.tsv" "$O/books.tsv" 1504 counts "$O/counts" ${OUTSIDE_SEEN:+--outside-seen "$OUTSIDE_SEEN"} "${broke[@]}"
  wall counts
  du -sh "$O" "$S" "$STORE"
elif [ "$STAGE" = read ]; then
  [ -s "$O/counts/counts.tsv" ] && ! grep -q STOP "$O/counts/counts.tsv" || { echo "a count of § 5 stops the look: the days stay unread"; exit 1; }
  books
  s=$(date +%s)
  newdays "$O/run" "$O/walk.tsv" "$O/books.tsv" 1504 read "$O/read" --dump-lots "$O/read/lots.tsv" "${broke[@]}"
  wall read
  # the rows of § 4 added on 24.12 take exits at the mended book price: the same lots of the four cells walked again
  s=$(date +%s)
  walk "$NEW" "$O/walk-mended.tsv" "$O/money/walk-mended.summary" $(fills "$O/run")
  newdays "$O/run" "$O/walk-mended.tsv" "$O/books.tsv" 1504 read "$O/mended" --rows "${broke[@]}"
  wall mended
  # the one-clock row: live and the copy walked at the mended price
  s=$(date +%s)
  walk "$NEW" "$O/walk-news.tsv" "$O/money/walk-news.summary" $(fills "$O/sn")
  newdays "$O/sn" "$O/walk-news.tsv" "$O/books.tsv" 1504 read "$O/one-clock-live" --rows
  newdays "$O/sn" "$O/walk-news.tsv" "$O/books.tsv" 3404 read "$O/one-clock" --rows
  wall one-clock
elif [ "$STAGE" = risk ]; then
  # § 4, «Three risk levers in one book»: live = cell 3404 (the one-clock runs and walk of the read stage), LS and LST = the order's
  # life of 1 s (cell 9430 of the engine pass) on the same clock (3405), its size and take applied by the reader. The raw prints of
  # the take and of the path are the tick store's, the ones the engine pass read ($TICKS): nothing of them is fetched here.
  [ "$BOOK" = warm ] || { echo "the risk row reads warm books only (BOOK=warm)"; exit 1; }
  R=${RISK_OUT:-/data/tk1125/risk-row/${O##*/}}; LOOK=${RISK_BIN:-/data/tk1125/risk-row/pool/alpha-look}
  [ -x "$LOOK" ] || { echo "no reader binary $LOOK: BIN_NAME=alpha-look bash tools/p42/build-srv.sh /data/tk1125/risk-row/pool/alpha-look"; exit 1; }
  [ "$SEEN" = 1 ] || [ "$(sha256sum "$LOOK" | cut -c1-64)" = "$READER" ] || { echo "STOP: $LOOK is not the verified reader"; exit 1; }
  [ -s "$O/walk-news.tsv" ] && [ -d "$STORE" ] || { echo "the read stage of $FROM .. $TO has not run"; exit 1; }
  need / 500
  s=$(date +%s); mkdir -p "$R/money"
  cell() { awk -F'\t' -v c="$1" 'NR==1{for(i=1;i<=NF;i++) if($i=="cell") at=i; if(!at) at=1; print; next} $at==c' "$2"; }
  for p in $GRIDS; do
    mkdir -p "$R/in/p$p" "$R/x/p$p"
    for f in fills.tsv blow-orders.tsv rr-lots.tsv cells.tsv fills-parts.tsv macd-shape.tsv; do
      [ ! -f "$O/run/p$p/$f" ] || cell 9430 "$O/run/p$p/$f" > "$R/in/p$p/$f"
    done
  done
  "$NEW" book stop-news --run $(runs "$R/in") --cell 3405:9430:4:4 --ticks "$TICKS" --out "$R/sn" --threads 8 > "$R/money/stop-news.tsv"
  for p in $GRIDS; do
    for f in fills.tsv blow-orders.tsv rr-lots.tsv cells.tsv; do cell 3405 "$R/sn/p$p/$f" > "$R/x/p$p/$f"; done
    cp "$R/sn/p$p/fills-parts.tsv" "$R/x/p$p/"
    [ ! -f "$R/in/p$p/macd-shape.tsv" ] || awk -F'\t' 'BEGIN{OFS="\t"} NR==1{print; next} $1==9430{$1=3405; print}' "$R/in/p$p/macd-shape.tsv" > "$R/x/p$p/macd-shape.tsv"
  done
  wall risk-stop-news
  # the size asks the book before each send (the arrival less the flight): windows the words' books lack. Added to a copy of them, so
  # the books behind the words stay as they were; the exits of 3405 with them.
  s=$(date +%s)
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("t_order_ms" in h)) exit 1; next} $h["gone"]=="filled" && ($h["cell"]==3404 || $h["cell"]==3405) && $h["coin"]!="LYNUSDT"{k=$h["coin"] OFS $h["t_order_ms"]; if(!(k in seen)){seen[k]=1; print k}}' "$O"/sn/p*/blow-orders.tsv "$R"/x/p*/blow-orders.tsv > "$R/sends.tsv"
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("coin" in h) || !("t_out_ms" in h)) exit 1; next} {k=$h["coin"] OFS $h["t_out_ms"]; if(!(k in seen)){seen[k]=1; print k}}' $(fills "$R/x") > "$R/exits.tsv"
  rm -rf "$R/warm-store"; cp -a "$STORE" "$R/warm-store"; STORE=$R/warm-store
  "$NEW" book warm --list "$R/sends.tsv" "$R/exits.tsv" --store "$STORE" --warm-min "${WARM_MIN:-90}" --threads 12 > "$R/warm.tsv" 2> "$R/warm.err" ||
    { tail -20 "$R/warm.err"; exit 1; }
  cat "$R/warm.tsv"; wall risk-warm-books
  s=$(date +%s)
  walk "$NEW" "$R/walk-life.tsv" "$R/money/walk-life.summary" $(fills "$R/x")
  wall risk-walk
  # a day the tape lacks would drop its takes and its path without a word: every day of every lot's life, up to $TO, has its tick file
  awk -F'\t' -v to="$(( $(date -u -d "$TO" +%s) / 86400 ))" 'BEGIN{OFS="\t"} FNR==1{split("", h); for(i=1;i<=NF;i++) h[$i]=i; if(!("cell" in h) || !("coin" in h) || !("t_in_ms" in h) || !("t_out_ms" in h)) exit 1; next}
    ($h["cell"]==3404 || $h["cell"]==3405) && $h["coin"]!="LYNUSDT"{a=int(($h["t_in_ms"]-1000)/86400000); b=int(($h["t_out_ms"]+1000)/86400000); if(b>to) b=to; print $h["coin"], a, b}' "$O/walk-news.tsv" "$R/walk-life.tsv" > "$R/lot-days.tsv"
  lots=0; holes=0; declare -A day
  while IFS=$'\t' read -r coin a b; do
    lots=$((lots + 1))
    for ((d = a; d <= b; d++)); do
      [ -n "${day[$d]:-}" ] || day[$d]=$(date -u -d "@$((d * 86400))" +%F)
      [ -f "$TICKS/$coin/$coin-${day[$d]}.tk" ] || { holes=$((holes + 1)); echo "no tick file: $coin ${day[$d]}"; break; }
    done
  done < "$R/lot-days.tsv"
  printf 'walk_rows_checked\t%s\nlots_with_a_day_without_ticks\t%s\n' "$lots" "$holes" | tee "$R/ticks.tsv"
  [ "$lots" -gt 0 ] && [ "$holes" = 0 ] || { echo "STOP: the tape lacks a day of a lot"; exit 1; }
  s=$(date +%s)
  "$LOOK" risk-set --stage row --runs $(runs "$O/sn") --walk "$O/walk-news.tsv" --life-runs $(runs "$R/x") --life-walk "$R/walk-life.tsv" \
    --days "$O/list/days.tsv" --ticks "$O"/list/ctx/*/ticks.tsv --tape "$TICKS" --store "$STORE" --stored-only --from "$FROM" --to "$TO" \
    "${opened[@]}" --threads 6 --out "$R"
  wall risk-row
else
  echo "stage: build | read | risk"; exit 2
fi
echo DONE
