#!/bin/bash
# TK-822 control builds (PS-1117 «Контрольные сборки»): invariants of one unsigned engine build, no reference output or binary.
#   control_build.sh <tag> <binary>      -> /data/p42-tk822/ctl/<tag>/ , log /data/p42-tk822/ctl/<tag>.log , marker <tag>.DONE
# Steps: (1) R2 run of the build, 10 windows, order log kept; (2) repeat on m03 wb wc - determinism; (3) 1 thread on m03 wb wc;
# (4) T1 future truncation on m03 / wb / wc (cache rebuilt by the build itself); (5) control_check.py - every leg, entry, order,
# sensor, setup time, funding and portfolio rule against raw data. Run it detached (nohup): engine runs are systemd units and
# wait for other engine units (TK822_WAIT=1).
set -u
TAG=$1; BIN=$2
C=/data/p42-tk822/code; R=/data/p42-tk822/ctl/$TAG; V=/data/p42-tk822/var-r2.txt
mkdir -p "$R"
export TK822_WAIT=1
{
  echo "== $TAG $(date -u +%FT%TZ) $(sha256sum "$BIN" | cut -c1-16)"
  TK822_KEEP=1 bash $C/run_r2.sh "c$TAG-a" "$BIN" "$R/run1" "$V" | tr '\n' ' '; echo
  TK822_KEEP=1 bash $C/run_r2.sh "c$TAG-b" "$BIN" "$R/run2" "$V" m03 wb wc | tr '\n' ' '; echo
  TK822_KEEP=1 TK822_THREADS=1 bash $C/run_r2.sh "c$TAG-t" "$BIN" "$R/run-t1" "$V" m03 wb wc | tr '\n' ' '; echo
  for x in run2 run-t1; do
    bad=0
    for w in m03 wb wc; do for f in short-trades.csv short-orders.csv short-setup.csv short-entryrej.csv; do
      cmp -s "$R/run1/$w/r2/$f" "$R/$x/$w/r2/$f" || { bad=$((bad+1)); echo "  differs: $x $w $f ($(wc -l < "$R/run1/$w/r2/$f") vs $(wc -l < "$R/$x/$w/r2/$f") lines)"; }
    done; done
    [ $x = run2 ] && n=REPEAT || n=THREADS
    echo "$n   files differing: $bad of 12"
  done
  bash $C/trunc_run.sh "c$TAG" "$BIN" "$V" "$R/run1" 2>&1 | tail -8
  python3 $C/control_check.py "$R/run1" 2>&1 | cut -c1-1200
  echo "== end $(date -u +%FT%TZ)"
} > "/data/p42-tk822/ctl/$TAG.log" 2>&1
touch "/data/p42-tk822/ctl/$TAG.DONE"
