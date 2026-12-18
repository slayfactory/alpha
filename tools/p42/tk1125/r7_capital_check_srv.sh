#!/bin/bash
# TK-1125 R7 item 2: the Rust capital count (`alpha-wick capital`) on the base month's 8 stored ctrl-live runs (2 bases x 4 phases), printed against r7-capitals.csv (62 coins). Glue only.
# Runs on srv under the shared engine lock (a few seconds); nothing is run on month B.
#   BIN=/data/tk1125/r7-capital/bin/alpha-wick bash r7_capital_check_srv.sh
# Two sources of the exit time, which must agree: A = the walker's own ctrl-live rows (rows.f64 of /data/tk1125/wickwalk/out/cells102-*-t3), B = the entry engine's t_out0 column (/data/tk1125/wick-entries/out7).
BIN=${BIN:-/data/tk1125/r7-capital/bin/alpha-wick}
W=${W:-/data/tk1125/r7-capital}
IN=/data/tk1125/wickwalk/in
OUT7=/data/tk1125/wick-entries/out7
WIN=/data/tk1125/wick-entries/ctx/windows.tsv
STORED=/data/tk1125/g128/capitals.csv          # md5 5b40064cf5201f2ee225d44a79281f29 = kb/task/TK-1125/r7-capitals.csv
mkdir -p "$W/a-walker" "$W/b-t_out0"
: > "$W/runs-a.tsv"; : > "$W/runs-b.tsv"
for t in r3 r2; do
  case $t in r3) base=r3:gate0.33-capnone-reoff ;; r2) base=r2:W10-p15-a0.33@10/60 ;; esac
  for p in 0 250 500 750; do
    printf '%s-ph%s\t%s\t%s\t%s/fills-%s-ph%s.tsv\t/data/tk1125/wickwalk/out/cells102-%s-ph%s-t3\n' "$t" "$p" "$base" "$p" "$IN" "$t" "$p" "$t" "$p" >> "$W/runs-a.tsv"
    printf '%s-ph%s\t%s\t%s\t%s/fills-%s-ph%s.tsv\t-\n' "$t" "$p" "$base" "$p" "$OUT7" "$t" "$p" >> "$W/runs-b.tsv"
  done
done
md5sum "$STORED"
for s in a b; do
  d=$W/$s-walker; [ $s = b ] && d=$W/b-t_out0
  echo "== source $s"
  TIMEFORMAT="WALL real=%R s user=%U s sys=%S s"; time flock /data/p42-engine.lock "$BIN" capital --runs "$W/runs-$s.tsv" --out "$d" --windows "$WIN" --against "$STORED"
done
echo "== A vs B (capitals.csv)"; cmp "$W/a-walker/capitals.csv" "$W/b-t_out0/capitals.csv" && echo "capitals.csv IDENTICAL"
