#!/bin/bash
# TK-916: 2024 klines (/data/tk916/klines, 12.12.2023–11.12.2024) → the merged minute store /data/bars/m42 (TK-899 `bars-add` path, 80-day grids),
# built on a copy and swapped file by file only after the gates:
#   V  second `bars-add` pass on the copy: added 0, already equal = every 2024 zip day;
#   M  tk916_m42cmp.py: every old day chunk and funding block byte-equal in the copy, added days = 2024 zip days (all coins);
#   W  3 windows (2025 T0 2024-12-12, 2025 T0 2025-06-11, 2026 m06 T0 2026-05-12): `bars-ref` + `b42-expand` old store = new store, every file `cmp`;
#   S  2024 smoke: `bars-ref` + `b42-expand` of the copy for T0 2023-12-12 and 2024-11-21 (the 2024 → 2025 seam) run without error.
# Swap: the live files must still have the size + mtime of the snapshot taken at copy time; changed / new files `mv` (one rename each).
# After the swap the 2024 klines zips are deleted (В-258), log /data/tk916/rm.log. Log /data/tk916/bars.log.
#   systemd-run --unit=tk916-bars --slice=tk695.slice -p CPUQuota=400% -p MemoryMax=12G -p Nice=19 bash /data/tk916/code/tk916_bars.sh
set -uo pipefail
R=/data/tk916; B=/data/tk913/alpha-tk913; LIVE=/data/bars/m42; NEW=$R/m42.new; KL=$R/klines; LOG=$R/bars.log
say() { echo "$(date -u +%FT%TZ) $*" >> $LOG; }
fail() { say "FAIL $*"; exit 1; }
GRIDS=$(python3 -c "import datetime as D;a=D.date(2023,12,12);print(' '.join((a+D.timedelta(80*i)).isoformat() for i in range(5)))")
NZ=$(find $KL -name '*.zip' | wc -l)
say "start grids $GRIDS klines zips $NZ"
rm -rf $NEW; cp -a $LIVE $NEW || fail "copy"
(cd $LIVE && stat -c '%n %s %Y.%y' *.m42) > $R/m42.snap
for t in $GRIDS; do say "add $t: $(P42_T0=$t $B breakout bars-add --src $KL --store $NEW --threads 4 2>>$R/bars.err | tail -1)"; done
eq=0; add=0
for t in $GRIDS; do
  r=$(P42_T0=$t $B breakout bars-add --src $KL --store $NEW --threads 4 2>>$R/bars.err | tail -1); say "verify $t: $r"
  eq=$((eq + $(echo "$r" | grep -o "already equal [0-9]*" | grep -o "[0-9]*$"))); add=$((add + $(echo "$r" | grep -o "days added [0-9]*" | grep -o "[0-9]*$")))
done
say "gate V: equal $eq of $NZ zips, added $add"
[ "$add" = 0 ] || fail "gate V added $add"
python3 $R/code/tk916_m42cmp.py $LIVE $NEW $KL > $R/gate-m.json || { say "$(cat $R/gate-m.json)"; fail "gate M"; }
say "gate M: $(cat $R/gate-m.json | cut -c1-400)"
G=$R/gatew; rm -rf $G; mkdir -p $G
for w in 2024-12-12 2025-06-11 2026-05-12; do
  e=$(python3 -c "import datetime as D;print(D.date.fromisoformat('$w')+D.timedelta(80))")
  for s in old new; do
    st=$LIVE; [ $s = new ] && st=$NEW
    P42_T0=$w $B breakout bars-ref --store $st --out $G/$w-$s-ref --end $e >> $G/log 2>&1 || fail "bars-ref $w $s"
    P42_T0=$w $B breakout b42-expand --cache $G/$w-$s-ref --out $G/$w-$s >> $G/log 2>&1 || fail "expand $w $s"
  done
  n=$(ls $G/$w-old | wc -l); n2=$(ls $G/$w-new | wc -l); d=0
  for f in $G/$w-old/*; do cmp -s "$f" "$G/$w-new/$(basename "$f")" || d=$((d+1)); done
  say "gate W $w: files old $n new $n2 differ $d"
  [ "$n" = "$n2" ] && [ "$d" = 0 ] && [ "$n" -gt 0 ] || fail "gate W $w"
  rm -rf $G/$w-*
done
for w in 2023-12-12 2024-11-21; do
  e=$(python3 -c "import datetime as D;print(D.date.fromisoformat('$w')+D.timedelta(80))")
  P42_T0=$w $B breakout bars-ref --store $NEW --out $G/$w-ref --end $e >> $G/log 2>&1 || fail "smoke ref $w"
  P42_T0=$w $B breakout b42-expand --cache $G/$w-ref --out $G/$w >> $G/log 2>&1 || fail "smoke expand $w"
  say "smoke $w: $(ls $G/$w | wc -l) coins, $(du -sb $G/$w | cut -f1) B full .b42"
  rm -rf $G/$w $G/$w-ref
done
# swap
(cd $LIVE && stat -c '%n %s %Y.%y' *.m42) > $R/m42.snap2
cmp -s $R/m42.snap $R/m42.snap2 || fail "live store changed since the copy"
nm=0; nn=0
for f in $NEW/*.m42; do
  b=$(basename "$f")
  if [ -e "$LIVE/$b" ]; then cmp -s "$f" "$LIVE/$b" && continue; nm=$((nm+1)); else nn=$((nn+1)); fi
  mv "$f" "$LIVE/$b" || fail "mv $b"
done
say "swap: replaced $nm, new $nn, store $(du -sb $LIVE | cut -f1) B files $(ls $LIVE | wc -l)"
rm -rf $NEW
b=$(du -sb $KL | cut -f1)
rm -rf $KL && echo "$(date -u +%FT%TZ) TK-916 2024 klines rm -rf $KL files $NZ bytes $b (gates V/M/W passed, swapped into $LIVE)" >> $R/rm.log
say "ALLDONE free $(df -BG --output=avail /data | tail -1)"
