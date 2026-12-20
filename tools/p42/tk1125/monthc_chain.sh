#!/usr/bin/env bash
# TK-1125 month C: the whole chain after the events + bursts stage, one command: rank table (`alpha-wickwin watch`) -> flat inputs (`wickwin_inputs.py rs2inputs`) -> armed windows (`alpha-wickwin build`) -> context (`alpha-wickwin ctx`).
# Glue only: the computation is the Rust binary. Walls go to $W/<TAG>-wall.txt. New paths only (nothing of an earlier run is overwritten).
# usage (srv): flock /data/p42-engine.lock systemd-run --unit=tk1125-monthc-<TAG> --collect --wait -p MemoryMax=40G -p Nice=19 -E BIN=<alpha-wickwin> -E EVDIR=<alpha-wickfit events out dir> -E TAG=c18 -E DAY1=2026-12-18 -E MS1=<ms of the day after DAY1> bash monthc_chain.sh
#   MS1 = (epoch day of DAY1 + 1) * 86400000: 13.12 -> 1797206400000, 18.12 -> 1797638400000, 19.12 -> 1797724800000; the month starts at MS0 = 1794614400000 (14.11.2026)
set -u
BIN=${BIN:?BIN: the alpha-wickwin binary}; EVDIR=${EVDIR:?EVDIR: the events + bursts directory}; TAG=${TAG:?TAG: c18 ...}; DAY1=${DAY1:?DAY1: 2026-12-18}; MS1=${MS1:?MS1}
W=${W:-/data/tk1125/win}; MS0=${MS0:-1794614400000}; THREADS=${THREADS:-8}
PY=${PY:-/data/tk592/venv/bin/python}; CODE=${CODE:-/data/tk1125/code-win}
t() { date +%s.%N; }
w() { echo "WALL $1 $(awk -v a=$2 -v b=$(t) 'BEGIN{printf "%.1f", b-a}') s" | tee -a "$W/$TAG-wall.txt"; }
: > "$W/$TAG-wall.txt"
s=$(t); "$BIN" watch --out "$W/watch-$TAG" --day1 "$DAY1" --threads "$THREADS" || exit 1; w "watch $DAY1" $s
s=$(t); "$PY" "$CODE/wickwin_inputs.py" rs2inputs "$EVDIR" "$W/in-$TAG" || exit 1; w "rs2inputs" $s
s=$(t); mkdir -p "$W/out-$TAG"; "$BIN" build --inputs "$W/in-$TAG" --rank "$W/watch-$TAG" --day1 "$DAY1" --out "$W/out-$TAG" --threads "$THREADS" --bf | tee "$W/out-$TAG/build.out" || exit 1; w "build $DAY1" $s
s=$(t); "$BIN" ctx --inputs "$W/in-$TAG" --rank "$W/watch-$TAG" --wins "$W/out-$TAG" --out "$W/ctx-$TAG" --day1 "$DAY1" --ms0 "$MS0" --ms1 "$MS1" --threads "$THREADS" || exit 1; w "ctx $DAY1" $s
