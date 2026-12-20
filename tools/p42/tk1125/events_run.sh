#!/bin/bash
# TK-1125 month C events: one `alpha-wickfit events` run (bars + tape + bursts) on srv under the engine lock, wall in ms in <logs>/<tag>.wall.
#   events_run.sh <tag> <out dir (new path)> [alpha-wickfit events args: --first D --last D --m42 DIR ...]
# The last day is the parameter `--last` (inclusive; the day after is never read): `--last 2026-11-13` = months A + B (the equality gate),
# `--last 2026-12-13` = month C, `--last 2026-12-19` = the extension («декабрь по вчера»; needs the minute store and the ticks to 19.12 first).
# env BIN = the binary (default <base>/bin/alpha-wickfit); build: CHECK_HOST=srv BIN_OUT=<base>/bin/alpha-wickfit BIN_NAME=alpha-wickfit bash tools/vps-check.sh . binrel
set -u
TAG=$1; OUT=$2; shift 2
B=${EV_BASE:-/data/tk1125/events-rust}
mkdir -p "$B/logs"
rm -rf "$OUT"
S=$(date +%s%N)
flock /data/p42-engine.lock systemd-run --unit=tk1125-ev-$TAG --collect --wait -p MemoryMax=40G -p Nice=19 -p StandardOutput=file:$B/logs/$TAG.out -p StandardError=file:$B/logs/$TAG.err ${BIN:-$B/bin/alpha-wickfit} events --stage all --out "$OUT" --threads 8 "$@"
rc=$?
E=$(date +%s%N)
echo "rc=$rc wall_ms=$(( (E - S) / 1000000 ))" > $B/logs/$TAG.wall
