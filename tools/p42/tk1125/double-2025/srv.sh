#!/bin/bash
# Glue: TK-1125 `kb/task/TK-1125/double-2025.md`, the server side of the doubling's reading beside PS-1575 (a copy in form of
# `clean-2025/srv.sh`, which stays PS-1575's own and is called unchanged). Computes nothing: the engine, the readers and
# `alpha-rows` do.
# usage: srv.sh <from> <to> <work> <store> inputs|read <card> [owner word]
#   inputs  PS-1575's inputs by its own script unless <work> holds them sealed; the sticks' engine passes (cells 35xx / 37xx beside
#           version 4's stored cell, lot by lot equal), exit news, books, walk, quotes, lot tables, seal, the health counts (no $), STOP
#   read    PS-1575's reading if not made, then the seals again and the doubling's rows and marks, once; needs <work>/double/health.pushed.
#           It starts again only where no $ was said: before read/rows.tsv exists with an empty rows.part, or for the empty-book set alone
# The rows (rows.txt) judge the room and one lot a coin and side at the SEND (`judge=send`), the marks are read on those; the
# rows printed `[fill]` are the same at the fill, a label.
# <card> = the owner's card (В-NNN) that orders the run: without it nothing starts. A first day before 12.12.2025 also needs the
# owner's word and is 2025-06-28 .. 2025-12-11 in one piece. <work> lies under /tmp or /dev/shm; the engine, the reader,
# alpha-rows, tk1125-nopic (the sends without a book), this file and rows.txt are those of pins.md5 beside it.
# DAY29=<dir> with a first day from 19.12.2026: the dry proof, that day run's context, crossed list, stored lots and books in place of
# PS-1575's (nothing of PS-1575 is run).
#   systemd-run --unit=tk1125-double-<x> --collect -p CPUWeight=50 -p MemoryMax=20G -p EnvironmentFile=/root/.chft.env bash .../srv.sh ...
set -euo pipefail
export LC_ALL=C
[ $# -ge 6 ] || { sed -n 5,12p "$0"; exit 2; }
FROM=$1; TO=$2; W=$3; STORE=$4; STAGE=$5; CARD=$6; WORD=${7:-}
[[ $CARD =~ ^В-[0-9]+$ ]] || { echo "REFUSED: the owner's card that orders this run (В-NNN) is not in the call: '$CARD'"; exit 1; }
HERE=$(cd "$(dirname "$0")" && pwd); CLEAN=$HERE/../clean-2025
BIN=${BIN:-/root/tk1125-double-2025/bin}; ENGINE=$BIN/alpha-wickentry; LOOK=$BIN/alpha-look-dump; ROWS=$BIN/alpha-rows; NOPIC=$BIN/tk1125-nopic
CLEANBIN=${CLEANBIN:-/root/tk1125-clean-2025/bin}
A=/data/tk1125/all-coins
W=$(realpath -m "$W"); [[ $W == /tmp/* || $W == /dev/shm/* ]] || { echo "REFUSED: <work> is not under /tmp or /dev/shm: $W"; exit 1; }
D=$W/double; KEEP=/root/tk1125-double-2025; MARK=$KEEP/read.started
GRIDS="0 500 250 750"
CELLS="3503 3504 3506 3508 3703 3704 3706 3708"; JUDGED="3503 3506 3508 3703 3704 3706 3708"; FLIGHTS="3 4 6 8"
VARIANTS="8503:3:2 8504:4:2 8506:6:2 8508:8:2 8703:3:2 8704:4:2 8706:6:2 8708:8:2"
QCELLS=8503,8504,8506,8508; QSTOP=3,4,6,8
CLOCKS="3:8503:8703 4:8504:8704 6:8506:8706 8:8508:8708"
STOPS=0,2,3,4,6,8,16,103,104,106,108,112,116,132
SIGNAL="mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42"
GRIDMO=0:125,250:187,500:0,750:62
# threads of the `inputs` stage (amendment of PS-1576: 8 for 3, the two walks side by side; no figure moves)
T=8
open=(); new=
# the word and the marker go by the day as a number; a day in any other spelling is refused
for d in "$FROM" "$TO"; do [[ $d =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}$ ]] || { echo "REFUSED: a day is written YYYY-MM-DD, not '$d'"; exit 1; }; done
if (( 10#${FROM//-/} < 20251212 )); then
  [ -n "${WORD// /}" ] || { echo "REFUSED: $FROM lies in days nobody has opened; the owner's word is not in the call"; exit 1; }
  [ "$FROM $TO" = "2025-06-28 2025-12-11" ] || { echo "REFUSED: of the unopened days only 2025-06-28 .. 2025-12-11 is read, in one piece"; exit 1; }
  [ ! -e "$MARK" ] || { [ "$STAGE" = read ] && [ "$(cut -f3 "$MARK")" = "$D" ] && [ ! -e "$D/read/done" ] && [ ! -s "$D/read/rows.part" ]; } ||
    { echo "REFUSED: these days were read once ($MARK)"; exit 1; }
  [ -z "${DAY29:-}" ] || { echo "REFUSED: DAY29 is the dry proof of December 2026"; exit 1; }
  open=(--tape-from "$FROM" --owner-word "$WORD"); new=1
fi
[ -z "${DAY29:-}" ] || [[ ! $FROM < 2026-12-19 ]] || { echo "REFUSED: DAY29 is the dry proof from 2026-12-19"; exit 1; }
# the pinned files, checked at both stages
pinned() {
  [ "$(grep -c . "$HERE/pins.md5")" -eq 6 ] || { echo "REFUSED: pins.md5 does not name six files"; exit 1; }
  (cd "$BIN" && grep -E ' (alpha-wickentry|alpha-look-dump|alpha-rows|tk1125-nopic)$' "$HERE/pins.md5" | md5sum -c --quiet) || { echo "REFUSED: not the pinned binaries"; exit 1; }
  (cd "$HERE" && grep -E ' (srv.sh|rows.txt)$' pins.md5 | md5sum -c --quiet) || { echo "REFUSED: not the pinned script or rows"; exit 1; }
  [ ! -e "$D/seal.sha256" ] || cmp -s "$HERE/pins.md5" "$D/pins.md5" || { echo "REFUSED: pins.md5 is not the one sealed in $D"; exit 1; }
}
pinned
mkdir -p "$D"
eng() { "$ENGINE" "${open[@]}" "$@"; }
look() { "$LOOK" "${open[@]}" "$@"; }
wall() { echo -e "wall\t$1\t$(( $(date +%s) - s ))" | tee -a "$D/wall.tsv"; }
room() { [ "$(df --output=avail -BM "$W" | tail -1 | tr -dc 0-9)" -ge "${ROOM_MB:-1500}" ] || { echo "STOP: under ${ROOM_MB:-1500} MB free for $W"; exit 1; }; }
ram() {
  local n=0
  while [ "$(free -g | awk '/^Mem/{print $7}')" -lt "${NEED_GB:-8}" ]; do [ $((n % 10)) != 0 ] || echo "waiting for ${NEED_GB:-8} GB of RAM $(date -u +%T)"; n=$((n + 1)); sleep 30; done
}
# blocks = the calendar months of the range
blocks=; d=$FROM
while [[ ! $d > $TO ]]; do
  end=$(date -u -d "${d:0:7}-01 +1 month -1 day" +%F); [[ $end > $TO ]] && end=$TO
  blocks+="${blocks:+,}${d:0:7}:$d:$end"
  d=$(date -u -d "$end +1 day" +%F)
done
# where the version 4 lots the gate compares with, the crossed list they were made under and the charge's lots stand
base() {
  if [ -n "${DAY29:-}" ]; then
    L=$DAY29/range; LIST=$DAY29/pass/list1.tsv; STORED=$DAY29/pass/$(cat "$DAY29/pass/last"); SC=9101
    CHARGE=$DAY29/pass/new/sn; BOOKSFROM=$DAY29/pass/all/store; SINCE=$(( $(date -u -d "$FROM" +%s) * 1000 ))
  else
    [ -s "$W/seal.sha256" ] || { echo "STOP: PS-1575's inputs are not sealed in $W"; exit 1; }
    L=$W/range; SC=9101; CHARGE=$W/pass/sn; BOOKSFROM=$W/books; SINCE=0
    if [ -d "$W/pass/run3" ]; then LIST=$W/list3.tsv; STORED=$W/pass/run3; else LIST=$W/list1.tsv; STORED=$W/pass/run2; fi
  fi
}
# the list with its header lines: what days and flights it was judged at
headed() { { local f; for f in $FLIGHTS; do printf '#\t%s\t%s\t%s\n' "$FROM" "$TO" "$f"; done; grep -v '^#' "$1" || true; } > "$2"; }
# `engine <k>`: pass k of the sticks' cells under the engine lock, the list L(k-1)
engine() {
  local k=$1 first=() p G s
  [ "$k" != 1 ] || first=(--crossed-first-pass)
  headed "$D/L$((k - 1)).tsv" "$D/L$((k - 1)).h.tsv"
  . "$A/engine-lock.sh"
  PRIORITY=research LOCK_WAIT=28800 P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
  echo "lock taken $(date -u +%T)"
  for p in $GRIDS; do
    ram; room; G=$D/pass$k/p$p; mkdir -p "$G"; s=$(date +%s)
    awk -F'\t' -v ids="$CELLS" 'BEGIN{OFS="\t"}
      function cell(id,   b, f, k, q) { $0=row; k=$3; q=$4; b=substr(id,2,1); f=substr(id,3,2)+0
        if (sub(/;bb=2;/, ";bo=-0.05;bb=2;", k)+sub(/;bb=2;/, ";bo=-0.05;bb=2;", q)!=2) exit 1
        if (b==7 && sub(/;be=5;/, ";be=3;", k)+sub(/;be=5;/, ";be=3;", q)!=2) exit 1
        if (f!=4) { if (sub(/;bf=4;/, ";bf=" f ";", k)+sub(/;ml=4;/, ";ml=" f ";", k)+sub(/;bf=4;/, ";bf=" f ";", q)+sub(/;ml=4;/, ";ml=" f ";", q)!=4) exit 1 }
        if (sub(/;bx=2;/, ";bx=4;", k)+sub(/;bx=2;/, ";bx=4;", q)!=2) exit 1
        $1=id; $3=k; $4=q; $7="dd-" id; print }
      NR==1{print} $1==1504{row=$0; n=split(ids, c, " "); for(i=1;i<=n;i++) cell(c[i])}' "$A/run/p$p/cells.in" > "$G/cells.in"
    [ "$(wc -l < "$G/cells.in")" -eq "$(( $(wc -w <<< "$CELLS") + 1 ))" ]
    eng retune run --root "$STORE" --stage dump-site --cells "$G/cells.in" --ctx-root "$L/ctx-db" --blocks "$blocks" --phases $p --threads "$T" --d0 10000 \
      --marks --dump-fills --no-overlays --crossed-file "$D/L$((k - 1)).h.tsv" "${first[@]}" --timeout-s 1800 --out "$G" > "$G/stdout.json" 2> "$G/stderr.log" ||
      { tail -5 "$G/stderr.log"; p42_lock_release; exit 1; }
    find "$G" -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name macd-shape.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
    wall "engine$k-p$p"
    echo "grid $p lots $(awk -F'\t' 'NR>1{c[$1]++} END{for(k in c)printf "%s:%d ", k, c[k]}' "$G/fills.tsv")"
  done
  p42_lock_release; exec 9>&-
  echo "lock released $(date -u +%T)"
}
# version 4's lots at 4 ms: cell 3504 here = the stored run's cell, by every column but the cell's and the episode's numbers
lots() { # <file> <cell>
  awk -F'\t' -v c="$2" -v since="$SINCE" 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("cell" in h) || !("ep" in h) || !("t_in_ms" in h)) exit 1; next}
    $h["cell"]==c && $h["t_in_ms"]+0>=since{r=""; for(i=1;i<=NF;i++) if(i!=h["cell"] && i!=h["ep"] && i!=h["job"]) r=r $i "\t"; print r $h["coin"] "\t" $h["t_in_ms"]}' "$1" | sort
}
gate() { # <k>
  local p bad=0 gone new
  for p in $GRIDS; do
    lots "$STORED/p$p/fills.tsv" "$SC" > "$D/g.a"; lots "$D/pass$1/p$p/fills.tsv" 3504 > "$D/g.b"
    gone=$(comm -23 "$D/g.a" "$D/g.b" | wc -l); new=$(comm -13 "$D/g.a" "$D/g.b" | wc -l)
    echo "gate pass $1 p$p: stored $(wc -l < "$D/g.a"), here $(wc -l < "$D/g.b"), stored only $gone, here only $new" | tee -a "$D/gate.tsv"
    [ "$gone" = 0 ] && [ "$new" = 0 ] && [ -s "$D/g.a" ] || bad=1
  done
  [ $bad = 0 ] || { echo "STOP: gate DIFFER"; exit 3; }
}
# `judge <k>`: the sends of pass k the best quote crosses at the arrival, the cells but the gate's
judge() {
  local O=$D/c$1 cells= id m a b s; s=$(date +%s); mkdir -p "$O"; room
  for id in $JUDGED; do cells+=" $id:2:-0.05"; done
  seen() { look bounce-grid --stage crossed --dir "$L" --from "$FROM" --to "$TO" --runs "$D/pass$1/p0" "$D/pass$1/p500" "$D/pass$1/p250" "$D/pass$1/p750" --cell $cells --tape "$STORE" --out "$O" "${@:2}"; }
  seen "$1" > "$O/moments.log" 2>&1 || { tail -5 "$O/moments.log"; exit 1; }
  : > "$O/absent.tsv"
  for m in ${blocks//,/ }; do
    IFS=: read -r m a b <<< "$m"
    awk -F'\t' -v a="$(( $(date -u -d "$a" +%s) * 1000 ))" -v b="$(( $(date -u -d "$b +1 day" +%s) * 1000 ))" 'NR==1 || ($2>=a && $2<b)' "$O/moments.tsv" > "$O/moments-$m.tsv"
    ram; eng book warm --list "$O/moments-$m.tsv" --store "$D/books" --warm-min 90 --threads "$T" > "$O/warm-$m.tsv" 2> "$O/warm-$m.err" || { tail -20 "$O/warm-$m.err"; exit 1; }
    awk -v m="$m" '$1=="coin_hours_asked"||$1=="without_a_vendor_file"{print m"\t"$1"\t"$2}' "$O/warm-$m.tsv" >> "$O/absent.tsv"
  done
  seen "$1" --books "$D/books" > "$O/counts.log" 2>&1 || { tail -5 "$O/counts.log"; exit 1; }
  wall "judge$1"
}
passes() {
  local k new n third=
  grep -v '^#' "$LIST" | sort -u > "$D/L0.tsv"
  echo "list 0: $(wc -l < "$D/L0.tsv") refused sends from $LIST"
  [ -d "$D/books" ] || { mkdir -p "$D/books"; cp -as "$BOOKSFROM"/. "$D/books/"; }
  : > "$D/gate.tsv"
  for k in 1 2 3; do
    [ -f "$D/pass$k.done" ] || { engine $k; touch "$D/pass$k.done"; }
    [ $k != 1 ] || gate 1
    judge $k
    comm -23 <(grep -v '^#' "$D/c$k/crossed.tsv" | sort -u) "$D/L$((k - 1)).tsv" > "$D/add$k.tsv"
    sort -u "$D/L$((k - 1)).tsv" "$D/add$k.tsv" > "$D/L$k.tsv"
    new=$(wc -l < "$D/add$k.tsv"); n=$(grep -vc '^#' "$D/c1/crossed.tsv" || true)
    echo "LIST pass $k: judged $(grep -vc '^#' "$D/c$k/crossed.tsv" || true) refused, new $new, first list $n" | tee -a "$D/new-sends.txt"
    [ $k -lt 2 ] || [ $((new * 10)) -le "$n" ] || third=yes
    [ $k -lt 2 ] || [ -n "$third" ] || break
    [ $k != 3 ] || break
  done
  gate $k
  echo $k > "$D/last"
}
# the exit news of each cell's copy, with the charge's lots of the stored run beside
news() {
  local V=$D/v s c f p x y at yat n copies=() K; s=$(date +%s); K=$(cat "$D/last")
  room; rm -rf "${V:?}"; mkdir -p "$V"
  for c in $CELLS; do f=$((10#${c:2:2})); copies+=(--cell "8${c:1}:$c:$f:$f"); done
  eng book stop-news --run "$D/pass$K/p0" "$D/pass$K/p500" "$D/pass$K/p250" "$D/pass$K/p750" "${copies[@]}" --ticks "$STORE" --out "$V/sn" --threads "$T" > "$V/stop-news.tsv"
  column() { head -1 "$1" | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'; }
  for p in $GRIDS; do
    for x in "$V/sn/p$p"/*.tsv; do
      at=$(column "$x"); at=${at:-1}; n=${x##*/}
      awk -F'\t' -v c="$at" 'NR==1 || substr($c,1,1)=="8"' "$x" > "$x.part"; mv "$x.part" "$x"
      y=$CHARGE/p$p/$n
      [ "$(head -1 "$x")" = "$(head -1 "$y")" ] || { echo "STOP: header differs: $x $y"; exit 1; }
      yat=$(column "$y"); yat=${yat:-1}
      awk -F'\t' -v c="$yat" -v since="$SINCE" 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; t=("t_in_ms" in h) ? h["t_in_ms"] : ("t_blow_ms" in h) ? h["t_blow_ms"] : 0; next} $c=="1504" && (!t || $t+0>=since)' "$y" >> "$x"
    done
  done
  wall news
}
walk() {
  local V=$D/v s p; s=$(date +%s); room; cd "$V"
  ln -sfn "$D/books" store
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("coin" in h) || !("t_out_ms" in h)) exit 1; next} {k=$h["coin"] OFS $h["t_out_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/fills.tsv > exits.tsv
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("t_order_ms" in h) || !("gone" in h)) exit 1; next} $h["gone"]=="filled"{k=$h["coin"] OFS $h["t_order_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/blow-orders.tsv > sends.tsv
  eng book warm --list exits.tsv sends.tsv --store "$D/books" --warm-min 90 --threads "$T" > warm.tsv 2> warm.err || { tail -20 warm.err; exit 1; }
  wall books; s=$(date +%s); room
  look assembly --range "$L" "$FROM" "$TO" "$V" 0 0 0 --variants $VARIANTS --gaps --no-crossing-ok --tape "$STORE" --threads "$T" --out "$V/gaps" > gaps.log 2>&1 || { tail -5 gaps.log; exit 1; }
  wall gaps; s=$(date +%s); ram
  # the walk and the quotes' walk read the same files and write their own: side by side
  (
  eng book walk --beyond-after --fills in/p0/fills.tsv in/p500/fills.tsv in/p250/fills.tsv in/p750/fills.tsv --store store --stored-only \
    --stop-at "$STOPS" --tape "$STORE" --ticks "$STORE" --signal "$SIGNAL" --grid-mo "$GRIDMO" --threads "$T" --out walk.tsv > walk.summary 2> walk.err || { tail -20 walk.err; exit 1; }
  wall walk ) &
  local wk=$!
  # the books at the exits of version 4's lots (the larger order is walked on them); their prices are checked against the walk's
  eng book walk --beyond-after --fills in/p0/fills.tsv in/p500/fills.tsv in/p250/fills.tsv in/p750/fills.tsv --cells $QCELLS --store store --stored-only \
    --stop-at $QSTOP --tape "$STORE" --ticks "$STORE" --signal "$SIGNAL" --grid-mo "$GRIDMO" --threads "$T" --out quotes-walk.tsv --quotes quotes.tsv > quotes.summary 2> quotes.err || { tail -20 quotes.err; exit 1; }
  wait $wk || { echo "STOP: the walk failed"; exit 1; }
  pick() { awk -F'\t' -v want="^(${QCELLS//,/|})\$" 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; next} $2~want{print $2,$3,$5,$8,$10,$h["real_px"],$h["own_px"]}' "$1" | sort | md5sum | cut -c1-32; }
  [ "$(pick quotes-walk.tsv)" = "$(pick walk.tsv)" ] || { echo "STOP: the quotes' walk differs from the walk"; exit 1; }
  echo "quotes' walk equal, $(wc -l < quotes.tsv) quotes" | tee "$D/quotes.ok"
  wall quotes
  cd "$D"
}
tables() {
  local V=$D/v s; s=$(date +%s); room; ram; rm -rf "${D:?}/tables"; mkdir -p "$D/tables"
  look assembly --range "$L" "$FROM" "$TO" "$V" 0 0 0 --second-range "$L" "$FROM" "$TO" "$V" 0 0 0 --sticks double-dump --stick-cells $CLOCKS \
    --quotes "$V/quotes.tsv" --tape "$STORE" --threads "$T" --out "$D/tables" > "$D/dump.log" 2>&1 || { tail -20 "$D/dump.log"; exit 1; }
  grep -E '^(dump|faults)' "$D/dump.log"
  wall tables
}
# C's still sticks on under 235 of the still line's 240 minute closes, by month, and those in a contract's first 7 days
# (the contract's first day = its first tick file, names only; a file of 2025-06-28, the day 2025's store begins, gives no age):
# no $. still.tsv = coin, fill ms, closes, young.
still() {
  local coin t n first young
  : > "$D/still.tsv"
  while IFS=$'\t' read -r coin t n; do
    first=$(ls "$STORE/$coin" | sed -n "s/^$coin-\([0-9]\{4\}-[0-9]\{2\}-[0-9]\{2\}\)\.tk$/\1/p" | sort | sed -n 1p)
    young=$(( t / 86400000 < $(date -u -d "$first" +%s) / 86400 + 7 ))
    [ "$first" != 2025-06-28 ] || young=0
    printf '%s\t%s\t%s\t%d\n' "$coin" "$t" "$n" "$young" >> "$D/still.tsv"
  done < <(awk -F'\t' 'BEGIN{OFS="\t"} $1=="still-c"{print $4,$5,$6}' "$D/dump.log" | sort -u)
  echo "== C's still sticks on under 235 closes: month, sticks, of them in the contract's first 7 days"
  awk -F'\t' 'BEGIN{OFS="\t"} !(($1 FS int($2/60000)) in seen){seen[$1 FS int($2/60000)]=1; m=strftime("%Y-%m", int($2/1000)+14400, 1); n[m]++; y[m]+=$4}
    END{for(m in n) print "still",m,n[m],y[m]}' "$D/still.tsv" | sort
}
# every send of a pass the store holds no book for, judged by T1
nopic() { # <crossed dir> <books> <out>
  "$NOPIC" "$1/moments.tsv" "$2" "$1/counts-month.tsv" "$STORE" "$3" 2> "$3.log" || { tail -5 "$3.log"; exit 1; }
}
# `nobook <crossed dir> <books> <the list of nopic> <label>`: by month and cell, the count in T1's form and in the old form beside it
nobook() {
  awk -F'\t' -v B="$2" -v E="$3" -v label="$4" '
    BEGIN{ if((getline x < E)<=0) bad=1; while((getline x < E)>0){split(x,a,"\t"); if(a[9]==1) ex[a[1] FS a[2]]++}; close(E) }
    FNR==1{n++; next}
    n==1{ if(FNR%2==0){ t=int($2/1000); m=strftime("%Y%m", t+14400, 1); f=B "/" $1 "/" strftime("%Y-%m-%d-%H", t, 1) ".missing"
            if(!(f in gone)){gone[f]=((getline x < f)>=0); close(f)}; all[m]++; away[m]+=gone[f] } next }
    { if(bad){print "FAULT sends without a book" label "\t" $1 "\t" $2 "\tno list of the sends without a picture"; next}
      if(!all[$1]){print "FAULT sends without a book" label "\t" $1 "\t" $2 "\tno send of the month among the moments"; next}
      if($3>0 && away[$1]==all[$1]){print "FAULT sends without a book" label "\t" $1 "\t" $2 "\tevery vendor hour of the month is absent: nothing to check"; next}
      sends=$3; absent=sends*away[$1]/all[$1]; e=ex[$1 FS $2]+0; held=sends-absent-e; lost=held>0 ? 100*(sends-$4-absent-e)/held : 0
      old=sends-absent>0 ? 100*(sends-$4-absent)/(sends-absent) : 0
      printf "%s sends without a book%s\t%s\t%s\t%.2f %% of the sends; %.2f %% of those whose hour the vendor holds, its late starts (%d) left out; its hours absent for %.2f %%\n",
        (lost>5?"FAULT":"ok"), label, $1, $2, 100*(sends-$4)/(sends?sends:1), lost, e, 100*away[$1]/all[$1]
      printf "old-form %s sends without a book%s\t%s\t%s\t%.2f %% of those whose hour the vendor holds\n", (old>5?"FAULT":"ok"), label, $1, $2, old }' \
    "$1/moments.tsv" "$1/counts-month.tsv"
}
health() {
  local s; s=$(date +%s)
  # sends with no picture of the book though the vendor holds their hour, on the sticks' pass and on PS-1575's (amendment T1 of
  # PS-1575 and PS-1576): the vendor's gaps (before its first message of the coin, no file of the hour before, the coin's first
  # day in the tick store: tk1125-nopic, a line a send without a picture) leave the count and its base; the old form is beside it
  { echo "== sends and pictures"; cat "$D/c1/counts-month.tsv"; echo "== vendor hours"; cat "$D/c1/absent.tsv"; } > "$D/health-sends.tsv"
  nopic "$D/c1" "$D/books" "$D/nopic-sticks.tsv"
  nobook "$D/c1" "$D/books" "$D/nopic-sticks.tsv" "" >> "$D/health-sends.tsv"
  if [ -z "${DAY29:-}" ]; then
    echo "== PS-1575's pass" >> "$D/health-sends.tsv"
    nopic "$W/crossed1" "$W/books" "$D/nopic-v4.tsv"
    nobook "$W/crossed1" "$W/books" "$D/nopic-v4.tsv" " (PS-1575)" >> "$D/health-sends.tsv"
  fi
  grep '^gaps' "$D/v/gaps.log" > "$D/gaps.tsv"
  awk -F'\t' '{split($4,s," "); split($5,n," "); printf "%s stops without a print\t%s\t%d of %d stopped\n", (n[2]*100>s[2] ? "FAULT" : "ok"), $2, n[2], s[2]; seen=1}
    END{if(!seen) print "FAULT stops without a print\tno line in gaps.tsv"}' "$D/gaps.tsv" >> "$D/health-sends.tsv"
  { echo "== crossed and new sends"; cat "$D/new-sends.txt"; echo "== the gate, version 4 lot by lot"; cat "$D/gate.tsv"
    echo "== quotes"; cat "$D/quotes.ok"; echo "== lots the tables' rules changed"; grep '^faults' "$D/dump.log"; } >> "$D/health-sends.tsv"
  still >> "$D/health-sends.tsv"
  cat "$D/health-sends.tsv"
  wall health
}
seal() {
  cp "$HERE/pins.md5" "$D/pins.md5"; printf '%s\n' "$CARD" > "$D/card"
  (cd "$D" && find pins.md5 card L[0-9].tsv v/sn v/walk.tsv v/quotes.tsv tables -type f -print0 | sort -z | xargs -0 sha256sum) > "$D/seal.sha256.part"
  mv "$D/seal.sha256.part" "$D/seal.sha256"
  echo "sealed $(wc -l < "$D/seal.sha256") files, $(sha256sum "$D/seal.sha256" | cut -c1-16)"
}

if [ "$STAGE" = inputs ]; then
  if [ -z "${DAY29:-}" ] && [ ! -e "$W/seal.sha256" ]; then
    BIN=$CLEANBIN bash "$CLEAN/srv.sh" "$FROM" "$TO" "$W" 4 "$STORE" inputs "$WORD"
  fi
  # sealed inputs are not made again; the health counts may be, after a crash
  if [ -e "$D/seal.sha256" ]; then (cd "$D" && sha256sum --quiet -c seal.sha256); echo "sealed: the health counts again"
  else base; : > "$D/new-sends.txt"; passes; news; walk; tables; seal; fi
  health
  du -sh "$W"
  echo "STOP: push $D/health-sends.tsv, gaps.tsv, new-sends.txt, seal.sha256 (and PS-1575's, its own script's list); then write $D/health.pushed and run read"
elif [ "$STAGE" = read ]; then
  [ -s "$D/health.pushed" ] || { echo "REFUSED: the health counts are not pushed"; exit 1; }
  [ ! -e "$D/read/done" ] || { echo "REFUSED: $D was read once"; exit 1; }
  [ ! -s "$D/read/rows.part" ] || { echo "REFUSED: a read died with figures in rows.part"; exit 1; }
  [ -e "$D/tables/lots-${FROM}_${TO}-4ms.tsv.zst" ] || { echo "REFUSED: the sealed tables are not of $FROM .. $TO"; exit 1; }
  grep -qs ' stops without a print' "$D/health-sends.tsv" || { echo "REFUSED: no health counts in $D"; exit 1; }
  [ -n "${DAY29:-}" ] || grep -qs ' stops without a print' "$W/health-sends.tsv" || { echo "REFUSED: no health counts in $W"; exit 1; }
  # a FAULT line in either `health-sends.tsv` (PS-1575's `health/health.tsv` is read by eye at the push). Its "sends without a
  # book" are read by T1's count of the same pass, in the doubling's file; its own file keeps the old form (amendment T1)
  [ -n "${DAY29:-}" ] || grep -qs ' sends without a book (PS-1575)' "$D/health-sends.tsv" || { echo "REFUSED: no T1 count of PS-1575's pass in $D"; exit 1; }
  bad=$( { grep -hs '^FAULT' "$D/health-sends.tsv" || true; grep -hs '^FAULT' "$W/health-sends.tsv" | grep -v '^FAULT sends without a book' || true; } )
  if [ -n "$bad" ]; then
    printf '%s\n' "$bad"
    echo "REFUSED: a FAULT health count"; exit 1
  fi
  # PS-1575 first, by its own script and its own once-only marker
  [ -n "${DAY29:-}" ] || [ -e "$W/read/marks.tsv" ] || BIN=$CLEANBIN bash "$CLEAN/srv.sh" "$FROM" "$TO" "$W" 4 "$STORE" read "$WORD"
  (cd "$D" && sha256sum --quiet -c seal.sha256)
  s=$(date +%s); mkdir -p "$D/read"
  read_rows() { "$ROWS" --threads 3 --extra --rows "$HERE/rows.txt" "$@"; }
  # the marks by every road held; the hard row
  marks=()
  for road in '' ', 3ms' ', 6ms' ', 8ms' ', life 0.6' ', life 1.5' ', life 3'; do
    marks+=(--mark "C$road [send]|version 4$road [send]|C$road cut [send]|version 4$road cut [send]")
  done
  marks+=(--hard 'C, life 3 [send]|version 4, life 3 [send]|C, life 3 cut [send]|version 4, life 3 cut [send]')
  if [ ! -e "$D/read/rows.tsv" ]; then
    [ ! -e "$D/read.err" ] || echo -e "restart\t$(date -u +%FT%TZ)\tno figure was said" | tee -a "$D/read/restarts.tsv"
    if [ -n "$new" ]; then mkdir -p "$KEEP"; printf '%s\t%s\t%s\n' "$(date -u +%FT%TZ)" "$CARD" "$D" > "$MARK"; sync; fi
    read_rows "${marks[@]}" --print "$D/tables/print" "$D/tables" > "$D/read/rows.part" 2> "$D/read.err" || { tail -5 "$D/read.err"; exit 1; }
    mv "$D/read/rows.part" "$D/read/rows.tsv"
  else
    echo -e "restart\t$(date -u +%FT%TZ)\tthe empty-book set alone" | tee -a "$D/read/restarts.tsv"
  fi
  # the rows of the second set: the lots sold into an empty book at their exit's print
  read_rows "$D/tables/print" > "$D/read/rows-print.part" 2>> "$D/read.err" || { tail -5 "$D/read.err"; exit 1; }
  mv "$D/read/rows-print.part" "$D/read/rows-print.tsv"
  # the worst lots of C that are still sticks on under 235 closes, named
  awk -F'\t' 'FILENAME==ARGV[1]{k[$1 "|" strftime("%Y-%m-%d %H:%M:%S", int($2/1000)+14400, 1)]=$3 " closes" ($4 ? ", in the first 7 days" : ""); next}
    $1=="worst" && $3 ~ /^C[ ,]/ && (($5 "|" $7) in k){print $3 "\t" $4 "\t" $5 "\t" $7 "\t" k[$5 "|" $7]}' "$D/still.tsv" "$D/read/rows.tsv" > "$D/read/worst-still.tsv"
  cp "$D/dump.log" "$D/read/dump.log"
  [ -z "$new" ] || cp "$D/read/rows.tsv" "$KEEP/rows.tsv"
  touch "$D/read/done"
  grep -E $'^(mark|word|hard|hard-word)\t|^row\t[^\t]*\t[^\t]*\tall\t' "$D/read/rows.tsv"
  cat "$D/read/worst-still.tsv"
  wall read
else
  echo "stage: inputs | read"; exit 2
fi
echo DONE
