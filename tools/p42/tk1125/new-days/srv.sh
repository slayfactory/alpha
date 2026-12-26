#!/bin/bash
# Glue: TK-1125, the server side of run.sh (`kb/task/TK-1125/new-days-ready.md`). Computes nothing: every number comes from
# alpha-wickentry (the frozen engine and walk of new-days-freeze.md § 2, this branch's build for the readers).
# usage (under systemd-run, MemoryMax=20G, EnvironmentFile=/root/.chft.env): srv.sh <from> <to> build|read
#   build  coverage by file names, lists and contexts, the engine pass, the walk, the books before the blows, the counts of § 5 (no $)
#   read   the three words, the full set, the rows of § 4; the one-clock row (stop-news, its own walk)
set -euo pipefail
FROM=$1; TO=$2; STAGE=$3
P=/data/tk1125/newdays; O=$P/${FROM}_$TO; A=/data/tk1125/all-coins; T=/data/tk1125/thin-window; U=/data/p42-tk621/universe
OCTX=/data/tk1125/retune-v3/ctx/one; TICKS=/data/p42-tk599/tick-store
ENGINE=$T/alpha-wickentry.1ac79503; WALK=$T/alpha-wickentry-loud.4716ddab; NEW=$P/alpha-wickentry
S=${SCRATCH:-/dev/shm/tk1125-newdays}/${FROM}_$TO; STORE=$S/store
GRIDS="0 500 250 750"
wall() { echo "wall $1 $(( $(date +%s) - s )) s" | tee -a "$O/wall.tsv"; }
free_on() { df --output=avail -BG "$1" | tail -1 | tr -dc 0-9; }
need() { [ "$(free_on "$1")" -ge "$2" ] || { echo "under $2 GB free on $1"; exit 1; }; }
echo "$(sha256sum "$ENGINE" | cut -c1-64) $(sha256sum "$WALK" | cut -c1-64)" |
  grep -qx 'ae7a1d0a047cc9955ebde5f325d5d675c99d656d62da9170e40ea3f9960c6b3c 08d24794e81d5167febfdf38ede5ffbf32da94a51b21c3cb74fbc48203485b83' ||
  { echo "the frozen engine or walk is not the file of new-days-freeze.md § 2"; exit 1; }
mkdir -p "$O" "$S"
# the book store as links; hours fetched by the walk and the quotes stay in $S
overlay() { [ -d "$STORE" ] || cp -as /data/tk1125/book-store "$STORE"; }
runs() { for p in $GRIDS; do printf '%s ' "$1/p$p"; done; }
keep() { find "$1" -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name macd-shape.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete; }
# the seen days only: the stored reading (1 000.70 $) charged an exit without a book over the list's cell 504 too, so its walked lots are
# pooled there; any other days are charged from the live cell's own walked lots (1 000.45 $ on the seen days)
charge=()
if [ "$FROM $TO" = "2026-10-01 2026-12-18" ]; then
  L=/data/tk1125/line-wait
  charge=(--charge-run "$L/run/p0" "$L/run/p500" "$L/run/p250" "$L/run/p750" --charge-walk "$L/walk.tsv" --charge-cell 504)
fi
newdays() { # <runs dir> <walk> <cell> <stage> <out> [more]
  local dir=$1 walk=$2 cell=$3 stage=$4 out=$5; shift 5
  "$NEW" book new-days --run $(runs "$dir") --walk "$walk" --days "$O/list/days.tsv" --ticks "$O"/ctx-db/*/ticks.tsv --books "$O/books.tsv" \
    --from "$FROM" --to "$TO" --cell "$cell" --stage "$stage" --out "$out" "${charge[@]}" "$@"
}

if [ "$STAGE" = build ]; then
  : > "$O/wall.tsv"; need / 3; need "$S" "$([ -d "$STORE" ] && echo 1 || echo 3)"
  s=$(date +%s); bash "$P/coverage.sh" "$FROM" "$TO" "$O/coverage"; wall coverage
  grep -q '^verdict.pass$' "$O/coverage/coverage.tsv" || { echo "STOP § 5 (2): under 99 % of the archive's contract-days, named in $O/coverage/missing.tsv"; exit 0; }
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
  s=$(date +%s); mkdir -p "$O/list"
  "$ENGINE" blow-list --root "$TICKS" --symbols "$U/symbols-crypto.txt" --blocks "$blocks" $ids --contracts "$U/contracts.csv" --out "$O/list" --threads 8 > "$O/list.log"
  python3 -I "$P/ctx_db.py" "$O/list/ctx" "$O/ctx-db" > "$O/ctx-db.log"; wall list
  for p in $GRIDS; do
    need / 3; G=$O/run/p$p; mkdir -p "$G"; s=$(date +%s)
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
  overlay
  s=$(date +%s); need /dev/shm 2
  "$WALK" book walk --fills "$O"/run/p0/fills.tsv "$O"/run/p500/fills.tsv "$O"/run/p250/fills.tsv "$O"/run/p750/fills.tsv --store "$STORE" --threads 3 --out "$O/walk.tsv" > "$O/walk.summary" 2> "$O/walk.err" ||
    { tail -20 "$O/walk.err"; exit 1; }
  wall walk
  s=$(date +%s)
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; next} $h["gone"]=="filled" && $h["coin"]!="LYNUSDT"{k=$h["coin"] OFS ($h["t_blow_ms"]-1000); if(!(k in seen)){seen[k]=1; print k}}' "$O"/run/p*/blow-orders.tsv > "$O/moments.tsv"
  "$NEW" book quotes --list "$O/moments.tsv" --out "$O/books.tsv" --store "$STORE" --threads 3 > "$O/quotes.log" 2>&1 || { tail -5 "$O/quotes.log"; exit 1; }
  wall books
  s=$(date +%s)
  newdays "$O/run" "$O/walk.tsv" 1504 counts "$O/counts" ${OUTSIDE_SEEN:+--outside-seen "$OUTSIDE_SEEN"}
  wall counts
  du -sh "$O" "$S"
elif [ "$STAGE" = read ]; then
  ! grep -q 'STOP' "$O/counts/counts.tsv" || { echo "a count of § 5 stops the look: the days stay unread"; exit 1; }
  overlay
  s=$(date +%s); newdays "$O/run" "$O/walk.tsv" 1504 read "$O/read"; wall read
  # the rows of § 4 added on 24.12 take exits at the mended book price: the same lots of the four cells walked again
  s=$(date +%s)
  "$NEW" book walk --beyond-after --fills "$O"/run/p0/fills.tsv "$O"/run/p500/fills.tsv "$O"/run/p250/fills.tsv "$O"/run/p750/fills.tsv --store "$STORE" --threads 3 --out "$O/walk-mended.tsv" > "$O/walk-mended.summary" 2> "$O/walk-mended.err" ||
    { tail -20 "$O/walk-mended.err"; exit 1; }
  newdays "$O/run" "$O/walk-mended.tsv" 1504 read "$O/mended"
  wall mended
  # the one-clock row (§ 4): the runs again with no stop before the news of the fill, then live and the copy walked at the mended price
  s=$(date +%s)
  for p in $GRIDS; do
    mkdir -p "$S/in/p$p"
    for f in fills.tsv blow-orders.tsv rr-lots.tsv cells.tsv fills-parts.tsv macd-shape.tsv; do
      [ ! -f "$O/run/p$p/$f" ] || awk -F'\t' 'NR==1||$1==1504' "$O/run/p$p/$f" > "$S/in/p$p/$f"
    done
  done
  "$NEW" book stop-news --run $(runs "$S/in") --cell 3404:1504:4:4 --ticks "$TICKS" --out "$S/sn" --threads 8 > "$O/stop-news.tsv"
  "$NEW" book walk --beyond-after --fills "$S"/sn/p0/fills.tsv "$S"/sn/p500/fills.tsv "$S"/sn/p250/fills.tsv "$S"/sn/p750/fills.tsv --store "$STORE" --threads 3 --out "$O/walk-news.tsv" > "$O/walk-news.summary" 2> "$O/walk-news.err" ||
    { tail -20 "$O/walk-news.err"; exit 1; }
  newdays "$S/sn" "$O/walk-news.tsv" 1504 read "$O/one-clock-live"
  newdays "$S/sn" "$O/walk-news.tsv" 3404 read "$O/one-clock"
  wall one-clock
else
  echo "stage: build | read"; exit 2
fi
echo DONE
