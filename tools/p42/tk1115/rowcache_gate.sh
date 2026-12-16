#!/bin/bash
# TK-1115 part LS — the md5 gate of the row cache and the lean bars. One pass = `prove_list.sh` (the list lane against a stored phase-1 set: md5 of 6 files a window) with the row cache switched on,
# plus the cache's own counters summed over every process of the pass (the batches and the native columns).
#   systemd-run --unit=tk1117-gate --collect -p MemoryMax=40G -p Nice=10 bash rowcache_gate.sh <bin> <lists dir> <reference set dir> <cache dir> <set name> [windows…]
#   cold pass: the cache dir does not exist (or is empty); warm pass: the same dir again, a NEW set name (a set of an old name is not rebuilt). LEAN_BARS=0 turns the lean bars off, P42_ROWCACHE_VERIFY=1 recomputes
#   EVERY hit and compares it (a stale key or a payload that does not round-trip ends the run with an error), WIN_PAR (4), THREADS (8), SETS_ROOT (/data/tk1117/sets), NO_CACHE=1 (the lean bars alone: no row cache).
# prints: `GATE <set> wall <s> s, lean <0|1>, cache <dir|off>, windows equal <n>/<m>` and the counters `GATE counters: ext hit … miss …, row …, cols …, stored …, verified …, differing …`.
set -uo pipefail
BIN=${1:?binary}; LISTS=${2:?lists dir}; REF=${3:?reference set dir}; RC=${4:?cache dir}; NAME=${5:?set name}; shift 5
WINS=${*:-y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc n1 fwd}
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export SETS_ROOT=${SETS_ROOT:-/data/tk1117/sets} LEAN_BARS=${LEAN_BARS:-1} WIN_PAR=${WIN_PAR:-4}
if [ "${NO_CACHE:-0}" = 1 ]; then unset P42_ROWCACHE; RCN=off; else export P42_ROWCACHE=$RC; RCN=$RC; mkdir -p "$RC"; fi
s0=$(date +%s.%N)
bash "$HERE/prove_list.sh" "$BIN" "$LISTS" "$REF" "$NAME" $WINS > "$SETS_ROOT/$NAME.gate.log" 2>&1; rc=$?
wall=$(awk -v a="$s0" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}')
tot=$(echo $WINS | wc -w); eq=$(tail -n +2 "$SETS_ROOT/$NAME/proof/A.tsv" 2>/dev/null | awk -F'\t' '$4=="6/6"{n++} END{print n+0}')
echo "GATE $NAME wall $wall s (rc $rc), lean $LEAN_BARS, cache $RCN, win_par $WIN_PAR, windows with 6/6 files equal $eq/$tot"
grep -hE "^rowcache " "$SETS_ROOT/$NAME"/*/log "$SETS_ROOT/$NAME"/*.xcols 2>/dev/null \
  | sed -E 's/^rowcache [^:]*: //' \
  | awk '{ cur = ""
           for (i = 1; i < NF; i++) { k = $i; v = $(i + 1); gsub(/[,;]/, "", k); gsub(/[,;]/, "", v)
             if (k == "ext" || k == "row" || k == "cols") cur = k
             else if ((k == "hit" || k == "miss") && cur != "") s[cur " " k] += v
             else if (k == "stored" || k == "verified" || k == "differing") s[k] += v } }
         END { printf "GATE counters:"; for (k in s) printf " [%s %d]", k, s[k]; printf "\n" }'
grep -E "A: windows|DIFFERENT|list rows|WARN|FAIL|batches wall|native columns wall" "$SETS_ROOT/$NAME.gate.log" | cut -c1-240 | head -30
[ "$rc" = 0 ] && [ "$eq" = "$tot" ]
