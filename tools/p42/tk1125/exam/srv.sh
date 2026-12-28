#!/bin/bash
# Glue: TK-1125, the server side of two passes on the repaired post-only rule of `t3/tk1125-post-only` @ b84abe823 (`bx=4`, cells
# 2504 live and 9101 the limit 0.05 % short, 4 ms, four grids): A = December 1 - 25 2026 (19 - 25 open by В-380), beside H-621's
# October - December 18 lots; B = August and September 2026, SEALED (В-389, `kb/task/TK-1125/aug-sep.md`): nothing of B is printed,
# the logs are not read. Computes nothing: the engine and the readers do. Work in /tmp/tk1125-exam (tmpfs).
#   bash srv.sh build                  the reader of the days opened (two date lists patched), the binaries copied, H-621's lots kept
#   bash srv.sh chain <A|B>            engine, crossed list, stop news, (A: gate, merge), walk, (A: table | B: seal)
#   systemd-run --unit=tk1125-exam-b --collect -p MemoryMax=20G -p EnvironmentFile=/root/.chft.env bash .../srv.sh chain B
set -euo pipefail
export LC_ALL=C
STAGE=$1; R=${2:-}
W=${EXAM_W:-/tmp/tk1125-exam}; FIRST=/tmp/tk1125-exam; PO=/tmp/tk1125-po; A=/data/tk1125/all-coins; TICKS=/data/p42-tk599/tick-store
L=/data/tk1125/augsep/logs${EXAM_TAG:-}; SEAL=/data/tk1125/augsep/sealed${EXAM_TAG:-}
ENGINE=$W/bin/alpha-wickentry; LOOK=$W/bin/alpha-look; NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a
WALK=${EXAM_WALK:-$NEW} # `book walk` alone
OCTN=/data/tk1125/newdays/2026-10-01_2026-12-18-warm; WEEK=/data/tk1125/week1225; CUT=1797638400000
GRIDS="0 500 250 750"
mkdir -p $W $L
case $R in
  A) N=$WEEK; FROM=2026-12-01; TO=2026-12-25; CELLS=$OCTN/run
     BLOCKS=2026-12:2026-12-01:2026-12-25 ;;
  B) N=/data/tk1125/augsep; FROM=2026-08-01; TO=2026-09-30; CELLS=$N/run
     BLOCKS=2026-08:2026-08-01:2026-08-31,2026-09:2026-09-01:2026-09-30 ;;
  "") ;;
  *) echo "range: A | B"; exit 2 ;;
esac
S=$W/$R
wall() { echo "wall $R $1 $(( $(date +%s) - s )) s" | tee -a $L/wall.tsv >&3; }
rows() { wc -l < "$1"; }

build() {
  local B=/opt/rbuild
  mkdir -p $W/bin $W/oct4
  [ -d $W/oct4/sn ] || cp -a $PO/oct/new4/sn $PO/oct/new4/walk.tsv $PO/oct/new4/store $W/oct4/
  cp $PO/bin/alpha-wickentry $W/bin/
  [ -d $W/src ] || cp -a $PO/src $W/src
  [ -d $W/tgt ] || cp -a $PO/tgt $W/tgt
  for f in looks/src/bgrid/mod.rs looks/src/fastturn/mod.rs; do
    sed -i 's/\[((2, 1), (7, 31)), ((10, 1), (12, 18))\]/[((2, 1), (7, 31)), ((8, 1), (9, 30)), ((10, 1), (12, 25))]/' $W/src/$f
    [ "$(grep -c '((8, 1), (9, 30))' $W/src/$f)" = 1 ] || { echo "the date list of $f is not patched"; exit 1; }
  done
  export RUSTUP_HOME=$B/rustup CARGO_HOME=$B/cargo PATH=$B/cargo/bin:$PATH
  (cd $W/src && CARGO_INCREMENTAL=0 cargo build --release --bin alpha-look --target-dir $W/tgt -j 5)
  cp $W/tgt/release/alpha-look $W/bin/
  sha256sum $W/bin/* $NEW
}

engine() { # <run dir name> [crossed file]
  local out=$S/$1 crossed=${2:-} p G
  . $A/engine-lock.sh
  echo "queue before: $(ls /data/p42-engine.queue | wc -l)"
  PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
  echo "lock taken $(date -u +%T)"
  for p in $GRIDS; do
    G=$out/p$p; mkdir -p $G; s=$(date +%s)
    awk -F'\t' 'BEGIN{OFS="\t"}
      function cell(id, off,   k, q) { $0=row; k=$3; q=$4
        if (off) { if (sub(/;bb=/, ";bo=-0.05;bb=", k)+sub(/;bb=/, ";bo=-0.05;bb=", q)!=2) exit 1 }
        if (sub(/;bx=2;/, ";bx=4;", k)+sub(/;bx=2;/, ";bx=4;", q)!=2) exit 1
        $1=id; $3=k; $4=q; $7="po-" id; print }
      NR==1{print} $1==1504{row=$0; cell(2504,0); cell(9101,1)}' $CELLS/p$p/cells.in > $G/cells.in
    [ "$(rows $G/cells.in)" -eq 3 ]
    $ENGINE retune run --stage dump-site --cells $G/cells.in --ctx-root $N/ctx-db --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays $([ -n "$crossed" ] && echo "--crossed-file $crossed" || echo --crossed-first-pass) --timeout-s 1800 --out $G > $G/stdout.json 2> $G/stderr.log ||
      { p42_lock_release; echo "engine grid $p failed, see $G/stderr.log"; exit 1; }
    find $G -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name macd-shape.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
    wall $1-p$p
  done
  p42_lock_release
}

# the sends of the new cells that the best quote crosses, from the run's own orders
list() { # [<run dir name> <out dir name>]
  local O=$S/${2:-crossed} D=$S/${1:-run}
  mkdir -p $O $S/store; s=$(date +%s)
  [ $R = B ] || cp -an $W/oct4/store/. $S/store/
  look() { $LOOK bounce-grid --stage crossed --dir $N --from $FROM --to $TO --runs $D/p0 $D/p500 $D/p250 $D/p750 --cell 2504:2:0 9101:2:-0.05 --tape $TICKS --out $O "$@"; }
  look
  $NEW book warm --list $O/moments.tsv --store $S/store --warm-min 90 --threads 6 > $O/warm.tsv 2> $O/warm.err
  look --books $S/store
  wall ${2:-crossed}
}

news() { # <run dir name>: the rows 2504 as 1504 and 9101 as 6101, then `book stop-news` with the one-clock copies
  local p f at
  s=$(date +%s); rm -rf $S/new/run $S/new/sn
  for p in $GRIDS; do
    mkdir -p $S/new/run/p$p
    for f in $S/$1/p$p/*.tsv; do
      at=$(head -1 $f | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'); at=${at:-1}
      awk -F'\t' -v c=$at 'BEGIN{OFS="\t"; as["2504"]=1504; as["9101"]=6101} NR==1{print; next} ($c in as){$c=as[$c]; print}' $f > $S/new/run/p$p/${f##*/}
    done
  done
  cd $S/new
  $NEW book stop-news --run run/p0 run/p500 run/p250 run/p750 --cell 3404:1504:4:4 --cell 7101:6101:4:4 --ticks $TICKS --out sn --threads 6 > stop-news.tsv
  for f in sn/p*/*.tsv; do
    at=$(head -1 $f | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'); at=${at:-1}
    awk -F'\t' -v c=$at 'NR==1 || $c==1504 || $c==3404 || $c==7101' $f > $f.part; mv $f.part $f
  done
  wall stop-news
}

# A: the new December block against H-621's lots of 1 - 18.12 (the seen days alone are compared), then October and November of
# H-621 beside the new December, as `site-sets/week.sh merge` does
gate() {
  local p f t cols gone new bad=0
  cd $S; mkdir -p all
  for p in $GRIDS; do
    for f in fills rr-lots blow-orders; do
      t=t_in_ms; [ $f = blow-orders ] && t=t_blow_ms
      cols=1-; [ $f = fills ] && cols=1-3,5-
      pick() { awk -F'\t' -v cut=$CUT -v t=$t 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!(t in h)) exit 1; next} ($h["cell"]==1504 || $h["cell"]==3404 || $h["cell"]==7101) && $h["job"]=="2026-12" && $h[t]<cut' $1; }
      pick $W/oct4/sn/p$p/$f.tsv | cut -f$cols | sort > g.a; pick new/sn/p$p/$f.tsv | cut -f$cols | sort > g.b
      gone=$(comm -23 g.a g.b | wc -l); new=$(comm -13 g.a g.b | wc -l)
      echo "gate grid $p $f: $(rows g.a) stored, gone $gone, extra $new" | tee -a $L/gate-A.txt >&3
      [ $gone = 0 ] && { [ $new = 0 ] || [ $f = blow-orders ]; } || bad=1
      [ $new = 0 ] || comm -13 g.a g.b | awk -F'\t' '$11=="filled"{n++} END{if(n) {print "an extra order was filled"; exit 1}}' || bad=1
    done
  done
  rm -f g.a g.b
  [ $bad = 0 ] || { echo "gate: DIFFER" >&3; exit 3; }
  for p in $GRIDS; do
    mkdir -p all/sn/p$p; cp $W/oct4/sn/p$p/cells.tsv all/sn/p$p/
    for f in fills fills-parts rr-lots blow-orders; do
      { awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; print; next} $h["job"]!="2026-12"' $W/oct4/sn/p$p/$f.tsv
        awk 'NR>1' new/sn/p$p/$f.tsv; } > all/sn/p$p/$f.tsv
    done
  done
}

# exits and sends warmed, the stopped lots' triggers, the walk (H-621's own call)
walk() {
  local D=$S/new WF=$FROM
  [ $R = A ] && { D=$S/all; WF=2026-10-01; }
  cd $D; s=$(date +%s)
  if [ ! -d store ]; then
    mv $S/store store
    [ $R = B ] || cp -an $WEEK/bstore/. store/
  fi
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("coin" in h) || !("t_out_ms" in h)) exit 1; next} {k=$h["coin"] OFS $h["t_out_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/fills.tsv > exits.tsv
  $NEW book warm --list exits.tsv --store store --warm-min 90 --threads 6 > warm.tsv 2> warm.err
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("t_order_ms" in h) || !("gone" in h)) exit 1; next} $h["gone"]=="filled"{k=$h["coin"] OFS $h["t_order_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/blow-orders.tsv > sends.tsv
  $NEW book warm --list sends.tsv --store store --warm-min 90 --threads 6 > warm-sends.tsv 2> warm-sends.err
  wall warm
  s=$(date +%s)
  $LOOK assembly --range $N $WF $TO $PWD 0 0 0 --gaps --tape $TICKS --out $D/gaps > gaps.log 2>&1
  $WALK book walk --beyond-after --fills in/p0/fills.tsv in/p500/fills.tsv in/p250/fills.tsv in/p750/fills.tsv --store store --stored-only \
    --stop-at 0,4,8,16,108,116,132 --ticks $TICKS --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" \
    --grid-mo 0:125,250:187,500:0,750:62 --threads 4 --out walk.tsv > walk.summary 2> walk.err
  wall walk
}

# A: the versions of October 1 - December 25 (one deposit), and the week 19 - 25 alone on a deposit of its own
table() {
  local p f t
  cd $S
  s=$(date +%s)
  # the walked rows of the lots of 1.10 - 18.12 against H-621's walk
  pick() { awk -F'\t' -v cut=$CUT 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; next} ($2==3404||$2==7101) && $h["t_in_ms"]<cut{print $2, $3, $5, $8, $10, $h["real_px"], $h["own_px"], $h["beyond_after"]}' $1 | sort; }
  pick $W/oct4/walk.tsv > g.a; pick all/walk.tsv > g.b
  echo "walk gate: $(rows g.a) stored rows, gone $(comm -23 g.a g.b | wc -l), extra $(comm -13 g.a g.b | wc -l)" | tee -a $L/gate-A.txt >&3
  rm -f g.a g.b
  for p in $GRIDS; do
    mkdir -p week/sn/p$p; cp all/sn/p$p/cells.tsv week/sn/p$p/
    for f in fills fills-parts rr-lots blow-orders; do
      t=t_in_ms; [ $f = blow-orders ] && t=t_blow_ms
      awk -F'\t' -v cut=$CUT -v t=$t 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!(t in h)) exit 1; print; next} $h[t]>=cut' all/sn/p$p/$f.tsv > week/sn/p$p/$f.tsv
    done
  done
  # the reader takes its lots from walk.tsv: the week's rows alone (a file, never a link onto the whole walk)
  rm -f week/walk.tsv; awk -F'\t' -v cut=$CUT 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("t_in_ms" in h)) exit 1; print; next} $h["t_in_ms"]>=cut' all/walk.tsv > week/walk.tsv
  ln -sfn $S/all/store week/store
  $LOOK assembly --versions --flights 4 --range $N 2026-10-01 $TO $S/all 0 0 0 --tape $TICKS --threads 3 --out $S/v-all > v-all.log 2>&1
  $LOOK assembly --versions --flights 4 --range $N 2026-12-19 $TO $S/week 0 0 0 --tape $TICKS --threads 3 --out $S/v-week > v-week.log 2>&1
  mkdir -p $L/A-table; cp v-all/versions.tsv $L/A-table/versions-oct01-dec25.tsv; cp v-all/months.tsv $L/A-table/months-oct01-dec25.tsv
  cp v-week/versions.tsv $L/A-table/versions-week.tsv
  wall table
}

# B: the lot and walk files to disk, hashed; nothing of them is printed
seal() {
  s=$(date +%s)
  local kb
  cd $S
  local extra
  extra=$(ls -d run2 run3 crossed2 crossed3 2>/dev/null || true)
  kb=$(du -skc run $extra new/sn new/in new/walk.tsv new/exits.tsv new/sends.tsv crossed | tail -1 | cut -f1)
  [ "$(df --output=avail -k /data | tail -1 | tr -dc 0-9)" -ge $(( kb + 51200 )) ] || { echo "STOP: /data lacks room for $kb KB" >&3; exit 4; }
  mkdir -p $SEAL
  cp -a run $extra new/sn new/in new/walk.tsv new/exits.tsv new/sends.tsv crossed $SEAL/
  (cd $SEAL && { echo "# sealed $(date -u +%FT%TZ), TK-1125 August - September 2026, unread"; find . -type f \( -name 'fills*.tsv' -o -name 'rr-lots.tsv' -o -name 'blow-orders.tsv' -o -name 'walk.tsv' -o -name 'macd-shape.tsv' -o -name 'crossed.tsv' \) | sort | xargs sha256sum; } > $W/sealed.sha256)
  cp $W/sealed.sha256 /data/tk1125/augsep/sealed${EXAM_TAG:-}.sha256
  echo "sealed $(grep -vc '^#' $W/sealed.sha256) files, $(du -sh $SEAL | cut -f1); books store $(du -sh $S/new/store | cut -f1) in $S/new/store" >&3
  wall seal
}

chain() {
  step() { # <name> <command...>
    local n=$1; shift
    echo "$R $n start $(date -u +%T)" >&3
    set +e; ( set -e; "$@" ) > $L/$R-$n.log 2>&1; local rc=$?; set -e
    echo "$R $n exit $rc, error lines $(grep -ciE 'error|panic' $L/$R-$n.log)" >&3
    [ $rc = 0 ] || exit $rc
  }
  step engine engine run
  step crossed list
  local last=run
  # a second pass with the list runs when it holds a send
  if [ "$(rows $S/crossed/crossed.tsv)" -gt 1 ]; then step engine2 engine run2 $S/crossed/crossed.tsv; last=run2; fi
  step news news $last
  if [ $R = A ]; then step gate gate; fi
  step walk walk
  if [ $R = A ]; then step table table; else step seal seal; fi
  echo "DONE $R" >&3
}

# until `tk1125-po-final` needs the engine no more: it is over, or its last range's second pass asked for no third
po_first() {
  local log=/data/tk1125/post-only/final4.log
  while systemctl is-active -q tk1125-po-final; do
    awk '/NEW-SENDS 4 ms fj: list/{gsub(",",""); if($(NF)*10<=$6) ok=1} /NEW-SENDS 4 ms fj: third pass/{ok=1} END{exit !ok}' $log && break
    sleep 20
  done
}

# the list made again by the final code (quote or seen, by coin): list 1 from the first pass, a pass with it, its own new sends judged;
# a third pass with both lists only when they are more than a tenth of the first; then as `chain`
final() {
  step() { # <name> <command...>
    local n=$1; shift
    echo "$R $n start $(date -u +%T)" >&3
    set +e; ( set -e; "$@" ) > $L/$R-$n.log 2>&1; local rc=$?; set -e
    echo "$R $n exit $rc, error lines $(grep -ciE 'error|panic' $L/$R-$n.log)" >&3
    [ $rc = 0 ] || exit $rc
  }
  mkdir -p $S/store
  local old=$FIRST/$R/all/store
  [ $R = B ] && old=$FIRST/B/new/store
  cp -an $old/. $S/store/
  [ -d $S/run ] || cp -a $FIRST/$R/run $S/run
  step crossed list run crossed
  cp $S/crossed/crossed.tsv $S/list1.tsv
  po_first
  step engine2 engine run2 $S/list1.tsv
  step crossed2 list run2 crossed2
  local n new last=run2
  n=$(rows $S/list1.tsv); new=$(comm -13 <(sort $S/list1.tsv) <(sort $S/crossed2/crossed.tsv) | wc -l)
  echo "$R sends refused: first seal's list $(rows $FIRST/$R/crossed/crossed.tsv), final list 1 $n, second pass new $new" | tee -a $L/sends.txt >&3
  if [ $((new * 10)) -gt $n ]; then
    sort -u $S/list1.tsv $S/crossed2/crossed.tsv > $S/list3.tsv
    po_first
    step engine3 engine run3 $S/list3.tsv
    step crossed3 list run3 crossed3
    last=run3
    echo "$R third pass new $(comm -13 <(sort $S/list3.tsv) <(sort $S/crossed3/crossed.tsv) | wc -l)" | tee -a $L/sends.txt >&3
  fi
  step news news $last
  if [ $R = A ]; then step gate gate; fi
  step walk walk
  if [ $R = A ]; then step table table; else step seal seal; fi
  echo "DONE $R" >&3
}

exec 3>&1
case $STAGE in
  final) final ;;
  build) build ;;
  chain) chain ;;
  seal) seal ;;
  table) table ;;
  *) echo "stage: build | chain <A|B> | final <A|B> | table A | seal B"; exit 2 ;;
esac
