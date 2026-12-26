#!/bin/bash
# Glue: TK-1125 week 19 - 25.12, «4 мс»: the armed windows with the last day 25.12 (events, hour rank, `alpha-wickwin build` / `ctx`, as
# the stored `retune-v3/ctx/one`), October and November linked from there, then the wait run of the stored 66 cells and its gate.
# systemd-run --unit=tk1125-week-c504 --collect -p MemoryMax=40G bash c504.sh
set -eu
W=/data/tk1125/week1225; L=/data/tk1125/line-wait; OCTX=/data/tk1125/retune-v3/ctx/one; A=/data/tk1125/all-coins
EV=/data/tk1125/events-rust/bin/alpha-wickfit2; WW=/data/tk1125/win/bin/alpha-wickwin5
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-25
cd $W
. $A/engine-lock.sh
PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
echo "lock taken $(date -u +%T)"
s=$(date +%s); rm -rf rs-c25 watch-c25 in-c25 out-c25 ctx-one line-wait
$EV events --stage all --out $W/rs-c25 --first 2025-12-12 --last 2026-12-25 --threads 8 > events.log 2>&1 || { tail -5 events.log; exit 1; }
echo "events $(( $(date +%s) - s )) s"; s=$(date +%s)
$WW watch --out $W/watch-c25 --day1 2026-12-25 --threads 8 > watch.log 2>&1 || { tail -5 watch.log; exit 1; }
PYTHONPATH=/data/tk1125/code-win /data/tk592/venv/bin/python /data/tk1125/code-win/wickwin_inputs.py rs2inputs $W/rs-c25 $W/in-c25 > in.log 2>&1 || { tail -5 in.log; exit 1; }
mkdir -p out-c25 ctx-one/2026-12
$WW build --inputs $W/in-c25 --rank $W/watch-c25 --day1 2026-12-25 --out $W/out-c25 --threads 8 --bf > out-c25/build.out 2> out-c25/build.err || { tail -5 out-c25/build.err; exit 1; }
$WW ctx --inputs $W/in-c25 --rank $W/watch-c25 --wins $W/out-c25 --out $W/ctx-one/2026-12 --day1 2026-12-25 --ms0 1796083200000 --ms1 1798761600000 --threads 8 > ctx.log 2>&1 || { tail -5 ctx.log; exit 1; }
ln -s $OCTX/2026-10 ctx-one/2026-10; ln -s $OCTX/2026-11 ctx-one/2026-11
echo "windows + ctx $(( $(date +%s) - s )) s"
# the windows that start before 19.12 against the stored December context (by symbol: the coin numbers may move)
seen() { awk -F'\t' 'NR>1 && $3<1797638400000 {print $2"\t"$3"\t"$4"\t"$5"\t"$6}' $1/windows.tsv | sort; }
seen $OCTX/2026-12 > g.a; seen ctx-one/2026-12 > g.b
echo "December windows before 19.12: stored $(wc -l < g.a), new $(wc -l < g.b), differing lines $(diff g.a g.b | grep -c '^[<>]' || true)"
ONLY=$(for b in 2026-10 2026-11 2026-12; do tail -n +2 ctx-one/$b/windows.tsv | cut -f2; done | sort -u | grep -vx LYNUSDT | paste -sd,)
grid() {
  p=$1; O=$W/line-wait/run/p$p; mkdir -p $O; s=$(date +%s)
  $L/alpha-wickentry retune run --stage dump-site --cells $L/cells-p$p.tsv --ctx-root $W/ctx-one --blocks $BLOCKS --only $ONLY --phases $p --threads 4 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 1800 --out $O > $O/stdout.json 2> $O/stderr.log || { echo "grid $p failed"; tail -5 $O/stderr.log; return 1; }
  echo "grid $p $(( $(date +%s) - s )) s"
  find $O -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name run.json ! -name cells.tsv ! -name stderr.log -delete
}
for pair in "0 500" "250 750"; do
  set -- $pair; grid $1 & a=$!; grid $2 & b=$!; wait $a; wait $b
done
p42_lock_release
cp $L/names.tsv line-wait/
bash $W/gate.sh line
df -h / | tail -1
echo DONE
