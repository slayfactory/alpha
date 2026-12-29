#!/bin/bash
# Glue: TK-1125 `kb/task/TK-1125/clean-2025.md`, the server side of the one reading. Computes nothing: the engine and the readers do.
# usage: srv.sh <from> <to> <work> <flight> <store> inputs|read [owner word]
#   inputs  coverage, blow list and contexts, engine pass 1 (`--crossed-first-pass`), crossed list, pass 2 (a third only over a tenth),
#           stop news, books, walk, the plans' feeds, seal, the health counts (no $), then STOP
#   read    the seal again, then the sets, G and the marks and the launch plans P0 / P1, once; needs <work>/health.pushed (written after the counts are pushed)
# A first day before 12.12.2025 is refused without the owner's word, and only 2025-06-28 .. 2025-12-11 is taken then. <flight> =
# the whole road from the print to our standing order, ms; MAIN carries the marks. At another flight than 4 the 4 ms live cell runs
# beside (the charge is its gaps), and on 2025 the only other flight is 4, after a MAIN reading that dropped mark A.
# <work> lies under /tmp; the engine, the reader, the plan counter and this file are those of pins.md5 beside it. One reading of the 2025 days: the
# marker under KEEP is written before the reader starts and refuses any second start at that flight.
#   systemd-run --unit=tk1125-clean-<x> --collect -p CPUQuota=300% -p MemoryMax=20G -p EnvironmentFile=/root/.chft.env bash .../srv.sh ...
#   BIN = the directory of this branch's alpha-wickentry, alpha-look and sizeplan (default /tmp/tk1125-clean/bin)
set -euo pipefail
export LC_ALL=C
[ $# -ge 6 ] || { sed -n 3,10p "$0"; exit 2; }
FROM=$1; TO=$2; W=$3; F=$4; STORE=$5; STAGE=$6; WORD=${7:-}
HERE=$(cd "$(dirname "$0")" && pwd); ND=$HERE/../new-days
BIN=${BIN:-/tmp/tk1125-clean/bin}; ENGINE=$BIN/alpha-wickentry; LOOK=$BIN/alpha-look; PLAN=$BIN/sizeplan
A=/data/tk1125/all-coins; OCTX=/data/tk1125/retune-v3/ctx/one
W=$(realpath -m "$W"); [[ $W == /tmp/* ]] || { echo "REFUSED: <work> is not under /tmp: $W"; exit 1; }
L=$W/range; S=$W/pass; GRIDS="0 500 250 750"
KEEP=/root/tk1125-clean-2025; MARK=$KEEP/read-${F}ms.started
new=
# H-633 (`small-sticks.md`): the 3 - 5 % sticks of an order that lives 20 ms, beside set 2 (rows SET and H), its cell at the
# flight of the call. 0 = not read: no cell, no row. Not read on these days (the critic's T7: at 7 ms the seen days split)
SET=0
# The delay that carries the marks, ms: the whole road from the print to the standing order (the news and an order 3 ms on its
# way). On 2025 the one other flight is 4, read for mark A alone and only after the main reading dropped it.
MAIN=7

open=()
if [[ $FROM < 2025-12-12 ]]; then
  [ -n "${WORD// /}" ] || { echo "REFUSED: $FROM lies in days nobody has opened; the owner's word is not in the call"; exit 1; }
  open=(--tape-from "$FROM" --owner-word "$WORD")
  [ "$FROM $TO" = "2025-06-28 2025-12-11" ] || { echo "REFUSED: of the unopened days only 2025-06-28 .. 2025-12-11 is read, in one piece"; exit 1; }
  new=1
  [ ! -e "$MARK" ] || { echo "REFUSED: these days were read once at $F ms ($MARK)"; exit 1; }
  if [ "$F" != "$MAIN" ]; then
    [ "$F" = 4 ] || { echo "REFUSED: on these days only $MAIN ms and, after a dropped A, 4 ms are read"; exit 1; }
    [ "$(awk -F'\t' '$1=="A" && $2=="mark"{print $3; exit}' "$KEEP/marks-main.tsv" 2>/dev/null)" = Drop ] ||
      { echo "REFUSED: 4 ms runs only after a $MAIN ms reading that dropped A ($KEEP/marks-main.tsv)"; exit 1; }
  fi
fi
case $F in
  4) NEWS="2504:1504 9101:6101"; COPIES="3404:1504:4:4 7101:6101:4:4"; KEPT="1504 3404 7101"; CROSS="2504:2:0 9101:2:-0.05" ;;
  # at another flight the 4 ms live cell runs beside: the charge is its gaps
  6|7|8) NEWS="2504:1504 280$F:180$F 910$F:610$F"; COPIES="340$F:180$F:$F:$F 710$F:610$F:$F:$F"; KEPT="1504 340$F 710$F"
    CROSS="2504:2:0 280$F:2:0 910$F:2:-0.05" ;;
  *) echo "flight: 4 | 6 | 7 | 8"; exit 2 ;;
esac
# the sticks' cell (`SET`): 930x = version 4's with `be=3` at the flight (730x after the news); of it the judge takes the sends a
# print goes beyond within their 20 ms. STOPS = the walk's sales, with the flight's own three
within=(); beside=()
if [ "$SET" = 1 ]; then
  NEWS+=" 930$F:630$F"; COPIES+=" 730$F:630$F:$F:$F"; KEPT+=" 730$F"; CROSS+=" 930$F:2:-0.05"
  within=(--sends-within "930$F:20"); beside=(--set-cells "$F:730$F")
fi
STOPS=$(printf '%s\n' 0 1 4 8 16 28 36 108 116 132 508 516 "$F" $((2 * F)) $((100 + 2 * F)) | sort -nu | paste -sd,)
# the pinned files, checked at both stages
pinned() {
  [ "$(grep -c . "$HERE/pins.md5")" -eq 4 ] || { echo "REFUSED: pins.md5 does not name four files"; exit 1; }
  (cd "$BIN" && grep -E ' (alpha-wickentry|alpha-look|sizeplan)$' "$HERE/pins.md5" | md5sum -c --quiet) || { echo "REFUSED: not the pinned binaries"; exit 1; }
  (cd "$HERE" && grep ' srv.sh$' pins.md5 | md5sum -c --quiet) || { echo "REFUSED: not the pinned script"; exit 1; }
  # once sealed, the pins beside this file are the sealed ones
  [ ! -e "$W/seal.sha256" ] || cmp -s "$HERE/pins.md5" "$W/pins.md5" || { echo "REFUSED: pins.md5 is not the one sealed in $W"; exit 1; }
}
pinned
mkdir -p "$L/list" "$S" "$W/money"
eng() { "$ENGINE" "${open[@]}" "$@"; }
look() { "$LOOK" "${open[@]}" "$@"; }
wall() { echo -e "wall\t$F\t$1\t$(( $(date +%s) - s ))" | tee -a "$W/wall.tsv"; }
room() { [ "$(df --output=avail -BM "$W" | tail -1 | tr -dc 0-9)" -ge "${ROOM_MB:-1500}" ] || { echo "STOP: under ${ROOM_MB:-1500} MB free for $W"; exit 1; }; }
# blocks = the calendar months of the range; the coin numbers of the seen months are kept
blocks=; ids=(--ids-ctx "$OCTX"); d=$FROM
while [[ ! $d > $TO ]]; do
  end=$(date -u -d "${d:0:7}-01 +1 month -1 day" +%F); [[ $end > $TO ]] && end=$TO
  blocks+="${blocks:+,}${d:0:7}:$d:$end"
  [ -s "$OCTX/${d:0:7}/windows.tsv" ] || ids=()
  d=$(date -u -d "$end +1 day" +%F)
done
range=("$L" "$FROM" "$TO" "$S" 0 0 0)

# `engine <run dir> [crossed list]`: the cells of the post-only rule made from live's stored row, one pass under the engine lock
engine() {
  local out=$1 crossed=${2:-} mode=(--crossed-first-pass) p G
  [ -z "$crossed" ] || mode=(--crossed-file "$crossed")
  . "$A/engine-lock.sh"
  PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
  echo "lock taken $(date -u +%T)"
  for p in $GRIDS; do
    room; G=$out/p$p; mkdir -p "$G"; s=$(date +%s)
    awk -F'\t' -v news="$NEWS" 'BEGIN{OFS="\t"}
      function cell(id, ms, off,   k, q) { $0=row; k=$3; q=$4
        if (off) { if (sub(/;bb=/, ";bo=-0.05;bb=", k)+sub(/;bb=/, ";bo=-0.05;bb=", q)!=2) exit 1 }
        if (ms!=4) { if (sub(/;bf=4;/, ";bf=" ms ";", k)+sub(/;ml=4;/, ";ml=" ms ";", k)+sub(/;bf=4;/, ";bf=" ms ";", q)+sub(/;ml=4;/, ";ml=" ms ";", q)!=4) exit 1 }
        if (sub(/;bx=2;/, ";bx=4;", k)+sub(/;bx=2;/, ";bx=4;", q)!=2) exit 1
        if (id>9300 && id<9400) { if (sub(/;be=5;/, ";be=3;", k)+sub(/;be=5;/, ";be=3;", q)!=2) exit 1 }
        $1=id; $3=k; $4=q; $7="po-" id; print }
      NR==1{print} $1==1504{row=$0; n=split(news,x," ")
        for(i=1;i<=n;i++){split(x[i],c,":"); ms=c[1]%100; cell(c[1], (ms>=6 && ms<=8 ? ms : 4), c[1]>9000)} }' \
      "$A/run/p$p/cells.in" > "$G/cells.in"
    [ "$(wc -l < "$G/cells.in")" -eq "$(( $(wc -w <<< "$NEWS") + 1 ))" ]
    eng retune run --root "$STORE" --stage dump-site --cells "$G/cells.in" --ctx-root "$L/ctx-db" --blocks "$blocks" --phases $p --threads 3 --d0 10000 \
      --marks --dump-fills --no-overlays "${mode[@]}" --timeout-s 1800 --out "$G" > "$G/stdout.json" 2> "$G/stderr.log" ||
      { tail -5 "$G/stderr.log"; p42_lock_release; exit 1; }
    find "$G" -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name macd-shape.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
    wall "engine-$(basename "$out")-p$p"
    echo "grid $p lots $(awk -F'\t' 'NR>1{c[$1]++} END{for(k in c)printf "%s:%d ", k, c[k]}' "$G/fills.tsv")"
  done
  p42_lock_release
}

# `crossed <run dir> <name>`: the run's sends the best quote crosses at the arrival
crossed() {
  local run=$1 O=$W/$2; mkdir -p "$O"; s=$(date +%s)
  judge() { look bounce-grid --stage crossed --dir "$L" --from "$FROM" --to "$TO" --runs "$run/p0" "$run/p500" "$run/p250" "$run/p750" --cell $CROSS --tape "$STORE" --out "$O" "${within[@]}" "$@"; }
  judge > "$O/moments.log"
  # warmed a month at a time: the share of the vendor's hours that have no file, month by month, stands beside the sends with no book
  local m a b
  : > "$O/absent.tsv"
  for m in ${blocks//,/ }; do
    IFS=: read -r m a b <<< "$m"
    awk -F'\t' -v a="$(( $(date -u -d "$a" +%s) * 1000 ))" -v b="$(( $(date -u -d "$b +1 day" +%s) * 1000 ))" 'NR==1 || ($2>=a && $2<b)' "$O/moments.tsv" > "$O/moments-$m.tsv"
    eng book warm --list "$O/moments-$m.tsv" --store "$W/books" --warm-min 90 --threads 3 > "$O/warm-$m.tsv" 2> "$O/warm-$m.err" || { tail -20 "$O/warm-$m.err"; exit 1; }
    awk -v m="$m" '$1=="coin_hours_asked"||$1=="without_a_vendor_file"{print m"\t"$1"\t"$2}' "$O/warm-$m.tsv" >> "$O/absent.tsv"
  done
  judge --books "$W/books" > "$O/counts.log"
  wall "$2"
}

# the inputs and their seal, once a <work>
inputs() {
  : > "$W/wall.tsv"; room
  s=$(date +%s); STORE=$STORE bash "$ND/coverage.sh" "$FROM" "$TO" "$W/coverage"; wall coverage
  s=$(date +%s)
  cp "$W/coverage/symbols-list.txt" "$L/list/symbols.txt"
  # (symbols.txt is one line with commas)
  n=$(grep -c . "$W/coverage/names.txt")
  [ -z "$new" ] || [ "$n" -eq 557 ] || { echo "STOP: $n contracts, the page says 557"; exit 1; }
  . "$A/engine-lock.sh"
  PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
  # a window is read 1 860 s past its end (`--timeout-s 1800` and a minute): no window whose tail leaves the range
  eng blow-list --tail-s 1860 --root "$STORE" --symbols "$L/list/symbols.txt" --blocks "$blocks" "${ids[@]}" --contracts "$W/coverage/contracts.csv" --out "$L/list" --threads 3 > "$L/list.log"
  p42_lock_release
  python3 -I "$ND/ctx_db.py" "$L/list/ctx" "$L/ctx-db" | tee "$W/ctx-db.log"; wall list
  python3 -I "$ND/read_share.py" "$W/coverage/archive.tsv" "$L/list/days.tsv" "$W/coverage/engine-missing.tsv" | tee -a "$W/coverage/coverage.tsv"
  grep -q '^engine_read_verdict.pass$' "$W/coverage/coverage.tsv" || { echo "STOP: under 99 % of the archive's contract-days read, named in $W/coverage/engine-missing.tsv"; exit 1; }

  engine "$S/run1"
  crossed "$S/run1" crossed1; cp "$W/crossed1/crossed.tsv" "$W/list1.tsv"
  engine "$S/run2" "$W/list1.tsv"; last=$S/run2
  crossed "$S/run2" crossed2; cp "$W/crossed2/crossed.tsv" "$W/list2.tsv"
  n=$(grep -vc '^#' "$W/list1.tsv" || true); new=$(comm -13 <(sort "$W/list1.tsv") <(sort "$W/list2.tsv") | wc -l)
  echo "NEW-SENDS: list $n, second pass new $new" | tee "$W/new-sends.txt"
  local sends
  sends=$(awk -F'\t' 'FNR>1{s+=$3} END{print s+0}' "$W/crossed1/counts-month.tsv")
  echo "CROSSED: $n of $sends sends, $(awk -v a="$n" -v b="$sends" 'BEGIN{printf "%.2f", (b ? 100*a/b : 0)}') % (seen 0.5 - 0.7 %)" | tee -a "$W/new-sends.txt"
  if [ $((new * 10)) -gt "$n" ]; then
    sort -u "$W/list1.tsv" "$W/list2.tsv" > "$W/list3.tsv"
    engine "$S/run3" "$W/list3.tsv"; last=$S/run3
    crossed "$S/run3" crossed3
    echo "NEW-SENDS: third pass new $(comm -13 <(sort "$W/list3.tsv") <(sort "$W/crossed3/crossed.tsv") | wc -l)" | tee -a "$W/new-sends.txt"
  fi

  # the post-only cells under the stored ids, then the lots as the engine would leave them with the news of the fill
  s=$(date +%s)
  for p in $GRIDS; do
    mkdir -p "$S/new/run/p$p"
    for f in "$last/p$p"/*.tsv; do
      at=$(head -1 "$f" | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'); at=${at:-1}
      awk -F'\t' -v c="$at" -v k="$NEWS" 'BEGIN{OFS="\t"; n=split(k,x," "); for(i=1;i<=n;i++){split(x[i],y,":"); as[y[1]]=y[2]}}
        NR==1{print; next} ($c in as){$c=as[$c]; print}' "$f" > "$S/new/run/p$p/${f##*/}"
    done
  done
  cells=(); for c in $COPIES; do cells+=(--cell "$c"); done
  eng book stop-news --run "$S"/new/run/p0 "$S"/new/run/p500 "$S"/new/run/p250 "$S"/new/run/p750 "${cells[@]}" --ticks "$STORE" --out "$S/sn" --threads 3 > "$W/money/stop-news.tsv"
  for p in $GRIDS; do
    for f in "$S/sn/p$p"/*.tsv; do
      at=$(head -1 "$f" | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'); at=${at:-1}
      awk -F'\t' -v c="$at" -v k="$KEPT" 'BEGIN{n=split(k,x," "); for(i=1;i<=n;i++) keep[x[i]]=1} NR==1 || ($c in keep)' "$f" > "$f.part"; mv "$f.part" "$f"
    done
  done
  wall stop-news
  s=$(date +%s)
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("coin" in h) || !("t_out_ms" in h)) exit 1; next} {k=$h["coin"] OFS $h["t_out_ms"]; if(!(k in seen)){seen[k]=1; print k}}' "$S"/sn/p*/fills.tsv > "$S/exits.tsv"
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("t_order_ms" in h) || !("gone" in h)) exit 1; next} $h["gone"]=="filled"{k=$h["coin"] OFS $h["t_order_ms"]; if(!(k in seen)){seen[k]=1; print k}}' "$S"/sn/p*/blow-orders.tsv > "$S/sends.tsv"
  eng book warm --list "$S/exits.tsv" "$S/sends.tsv" --store "$W/books" --warm-min 90 --threads 3 > "$S/warm.tsv" 2> "$S/warm.err" || { tail -20 "$S/warm.err"; exit 1; }
  cat "$S/warm.tsv"; wall books
  s=$(date +%s)
  rm -rf "$S/store"; ln -s "$W/books" "$S/store"
  look assembly --range "${range[@]}" --gaps --no-crossing-ok --flights "$F" "${beside[@]}" --tape "$STORE" --out "$S/gaps" > "$S/gaps.log" 2>&1 || { tail -5 "$S/gaps.log"; exit 1; }
  grep '^gaps' "$S/gaps.log" | tee "$W/gaps.tsv"
  eng book walk --beyond-after --fills "$S"/in/p0/fills.tsv "$S"/in/p500/fills.tsv "$S"/in/p250/fills.tsv "$S"/in/p750/fills.tsv --store "$S/store" --stored-only \
    --stop-at "$STOPS" --tape "$STORE" --ticks "$STORE" --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" \
    --grid-mo 0:125,250:187,500:0,750:62 --threads 3 --out "$S/walk.tsv" --quotes "$S/quotes.tsv" > "$W/money/walk.summary" 2> "$S/walk.err" || { tail -20 "$S/walk.err"; exit 1; }
  wall walk
  # what the launch plans' counter reads: set 2's orders (the site's book 4) with what was known of each stick; no $ is counted
  s=$(date +%s)
  look assembly --range "${range[@]}" --size --site 4 --size-flight "$F" --quotes "$S/quotes.tsv" --tape "$STORE" --threads 3 --out "$W/feeds" > "$S/feeds.log" 2> "$S/feeds.err" || { tail -5 "$S/feeds.err"; exit 1; }
  grep '^size:' "$S/feeds.log"
  wall feeds
  # hashes before any read
  cp "$HERE/pins.md5" "$W/pins.md5"
  (cd "$W" && find pins.md5 list*.tsv range/list/days.tsv range/ctx-db pass/sn pass/walk.tsv pass/quotes.tsv feeds -type f ! -name '*.log' -print0 | sort -z | xargs -0 sha256sum) > "$W/seal.sha256.part"
  mv "$W/seal.sha256.part" "$W/seal.sha256"
  echo "sealed $(wc -l < "$W/seal.sha256") files, $(sha256sum "$W/seal.sha256" | cut -c1-16)"
}

if [ "$STAGE" = inputs ]; then
  # sealed inputs are not made again; the health counts may be, after a crash
  if [ -e "$W/seal.sha256" ]; then (cd "$W" && sha256sum --quiet -c seal.sha256); echo "sealed: the health counts again"; else inputs; fi
  s=$(date +%s)
  look assembly --range "${range[@]}" --clean --health --flights "$F" "${beside[@]}" --tape "$STORE" --threads 3 --out "$W/health" > "$W/health.log" 2> "$W/health.err" || { tail -5 "$W/health.err"; exit 1; }
  grep '^cell' "$W/health.log"; cat "$W/health/health.tsv"
  # The sends with no picture of the book though the vendor holds their hour: a fault over 5 in 100 of those sends, month by month.
  # An hour the vendor has no file of is its gap, not ours: the store's `.missing` marker names it, so the check does not move with
  # the share of absent hours. A send is counted once (moments.tsv holds its arrival and 20 ms after), the month by GMT+4.
  { echo "== sends and pictures"; cat "$W/crossed1/counts-month.tsv"; echo "== vendor hours"; cat "$W/crossed1/absent.tsv"; } > "$W/health-sends.tsv"
  awk -F'\t' -v B="$W/books" 'FNR==1{n++; next}
    n==1{ if(FNR%2==0){ t=int($2/1000); m=strftime("%Y%m", t+14400, 1); f=B "/" $1 "/" strftime("%Y-%m-%d-%H", t, 1) ".missing"
            if(!(f in gone)){gone[f]=((getline x < f)>=0); close(f)}; all[m]++; away[m]+=gone[f] } next }
    { if(!all[$1]){print "FAULT sends without a book\t" $1 "\t" $2 "\tno send of the month among the moments"; next}
      if($3>0 && away[$1]==all[$1]){print "FAULT sends without a book\t" $1 "\t" $2 "\tevery vendor hour of the month is absent: nothing to check"; next}
      sends=$3; absent=sends*away[$1]/all[$1]; held=sends-absent; lost=held>0 ? 100*(sends-$4-absent)/held : 0
      printf "%s sends without a book\t%s\t%s\t%.2f %% of the sends; %.2f %% of those whose hour the vendor holds; its hours absent for %.2f %%\n",
        (lost>5?"FAULT":"ok"), $1, $2, 100*(sends-$4)/(sends?sends:1), lost, 100*away[$1]/all[$1] }' \
    "$W/crossed1/moments.tsv" "$W/crossed1/counts-month.tsv" >> "$W/health-sends.tsv"
  # stops with no print at or past their stop (they keep the stored exit): a fault over 1 in 100 of a grid's stops
  awk -F'\t' '{split($4,s," "); split($5,n," "); printf "%s stops without a print\t%s\t%d of %d stopped\n", (n[2]*100>s[2] ? "FAULT" : "ok"), $2, n[2], s[2]; seen=1}
    END{if(!seen) print "FAULT stops without a print\tno line in gaps.tsv"}' "$W/gaps.tsv" >> "$W/health-sends.tsv"
  { echo "== crossed and new sends"; cat "$W/new-sends.txt"; } >> "$W/health-sends.tsv"
  { echo "== crossed by cell, the first pass"; cat "$W/crossed1/counts.tsv"; } >> "$W/health-sends.tsv"
  cat "$W/health-sends.tsv"
  wall health
  du -sh "$W"
  echo "STOP: push $W/health/health.tsv, health-sends.tsv, gaps.tsv, new-sends.txt, coverage.tsv, ctx-db.log, seal.sha256; then write $W/health.pushed and run read"
elif [ "$STAGE" = read ]; then
  [ -s "$W/health.pushed" ] || { echo "REFUSED: the health counts are not pushed"; exit 1; }
  [ ! -e "$W/read/marks.tsv" ] || { echo "REFUSED: $W was read once"; exit 1; }
  (cd "$W" && sha256sum --quiet -c seal.sha256)
  if [ -n "$new" ]; then mkdir -p "$KEEP"; date -u +%FT%TZ > "$MARK"; sync; fi
  s=$(date +%s)
  look assembly --range "${range[@]}" --clean --flights "$F" --main-flight "$MAIN" "${beside[@]}" --tape "$STORE" --threads 3 --out "$W/read" > "$W/read.log" 2> "$W/read.err" || { tail -5 "$W/read.err"; exit 1; }
  [ -z "$new" ] || [ "$F" != "$MAIN" ] || cp "$W/read/marks.tsv" "$KEEP/marks-main.tsv"
  cat "$W/read/marks.tsv"
  # the plans are of the main delay alone: at another flight nothing but mark A is read
  if [ "$F" = "$MAIN" ]; then
    # the launch plans on the sealed feeds; study days (GMT+4) from the first to the day past the last
    "$PLAN" one "$W/feeds/4" "$W/read" "$F" $(( $(date -u -d "$FROM" +%s) / 86400 )) $(( $(date -u -d "$TO" +%s) / 86400 + 2 )) > "$W/plan.log" 2> "$W/plan.err" || { tail -5 "$W/plan.err"; exit 1; }
    # P0 and P1 trade, or the table is not a reading (`sizeplan` of another build takes the same words another way)
    awk -F'\t' '($1=="P0" || $1=="P1") && $9=="all" && $15+0 != 0 {n++} END{exit n!=2}' "$W/read/plans-P.tsv" || { echo "STOP: a launch plan with no \$ in read/plans-P.tsv"; exit 1; }
    cat "$W/read/plans-P.tsv"
  fi
  wall read
else
  echo "stage: inputs | read"; exit 2
fi
echo DONE
