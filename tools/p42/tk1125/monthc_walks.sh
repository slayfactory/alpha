#!/usr/bin/env bash
# TK-1125 month C (14.11 - 18.12.2026): the one-position chain of A / B on the month-C context. Glue only: every computation is a Rust command
# (`alpha-wickentry run`, `alpha-wick capital / cache / walk / equity`). Same recipe as month B (`run_wick_r7b.sh`: entries1 -> capital -> entries -> cache -> walk), same cells as the A / B one-position
# walks (`run_onepos.sh`: `ctrl-live` and its `onepos` twin, no parameter changed), equity as `A-onepos` / `B-onepos`.
# Owner: «а че ноябрь есть декабря нет» · «декабрь по вчера» · «прогоняй на скорость надо быстро чтобы».
# usage (srv): flock /data/p42-engine.lock systemd-run --unit=tk1125-monthc-walks --collect --wait -p MemoryMax=40G -p Nice=19 \
#   -E BE=<alpha-wickentry> -E BW=<alpha-wick> [-E CTX=/data/tk1125/win/ctx-c18-v2] [-E R=/data/tk1125/month-c] bash monthc_walks.sh all
#   stages: cells | entries1 | capital | entries | cache | walk | equity | all (the walls go to $R/logs/wall.txt)
set -u
BE=${BE:?BE: the alpha-wickentry binary}; BW=${BW:?BW: the alpha-wick binary}
CTX=${CTX:-/data/tk1125/win/ctx-c18-v2}; R=${R:-/data/tk1125/month-c}; TH=${THREADS:-8}
MONTH=${MONTH:-2026-11-14:2026-12-18}
CELLS_SRC=${CELLS_SRC:-/data/tk1125/one-position/cells2.tsv}
mkdir -p "$R/logs" "$R/run" "$R/cache" "$R/walk"
wall() { echo "WALL $1 threads=$TH rc=$2 $(awk -v a="$3" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s" | tee -a "$R/logs/wall.txt"; }
# the 8 parts: label, base name, phase ms, fills tag (as month B)
parts() { for ph in 0 250 500 750; do printf 'r0-ph%s\tR0 gate cell\t%s\tr3-ph%s\n' $ph $ph $ph; printf 'W10s10-ph%s\tW10s10\t%s\tr2-ph%s\n' $ph $ph $ph; done; }
case "${1:-}" in
cells)
  cp "$CELLS_SRC" "$R/cells2.tsv"; md5sum "$R/cells2.tsv" | tee -a "$R/logs/wall.txt"
  [ "$(grep -vc '^#' "$R/cells2.tsv")" = 2 ] || { echo "cells2: not 2 rows"; exit 1; } ;;
entries1)                                                                            # pass 1: no capitals; fills with an entry at or after the end of the month are dropped
  mkdir -p "$R/run/entries1"
  s=$(date +%s.%N); "$BE" run --ctx "$CTX" --out "$R/run/entries1" --threads $TH --month $MONTH --cut-end > "$R/logs/entries1.json" 2> "$R/logs/entries1.err"; rc=$?; wall entries1 $rc $s; exit $rc ;;
capital)                                                                             # one capital per coin from the month's own ctrl-live exits, before any dd or money is read
  : > "$R/run/runs-capital.tsv"
  while IFS=$'\t' read -r label base ph tag; do printf '%s\t%s\t%s\t%s\t-\n' $label "$base" $ph "$R/run/entries1/fills-$tag.tsv" >> "$R/run/runs-capital.tsv"; done < <(parts)
  s=$(date +%s.%N); "$BW" capital --runs "$R/run/runs-capital.tsv" --out "$R/run/capital" --windows "$CTX/windows.tsv" > "$R/logs/capital.json" 2> "$R/logs/capital.err"; rc=$?; wall capital $rc $s
  md5sum "$R/run/capital/capitals.csv" | tee -a "$R/logs/wall.txt"; wc -l < "$R/run/capital/capitals.csv"; exit $rc ;;
entries)                                                                             # pass 2: the real capitals in the `cap` column; everything else equals pass 1
  mkdir -p "$R/run/entries"
  s=$(date +%s.%N); "$BE" run --ctx "$CTX" --out "$R/run/entries" --threads $TH --month $MONTH --cut-end --caps "$R/run/capital/capitals.csv" > "$R/logs/entries.json" 2> "$R/logs/entries.err"; rc=$?; wall entries $rc $s
  for f in "$R"/run/entries/fills-*.tsv; do n=$(basename "$f"); cmp -s <(awk -F'\t' 'NR>2{$17="";print}' OFS='\t' "$f") <(awk -F'\t' 'NR>2{$17="";print}' OFS='\t' "$R/run/entries1/$n") || echo "PASS DIFF $n"; done; echo passcheck-done; exit $rc ;;
cache)                                                                               # the tape cache of the armed windows, one per part
  while IFS=$'\t' read -r label base ph tag; do
    s=$(date +%s.%N); "$BW" cache --fills "$R/run/entries/fills-$tag.tsv" --out "$R/cache/$tag.bin" --threads $TH > "$R/logs/cache-$tag.json" 2> "$R/logs/cache-$tag.err"; rc=$?; wall cache-$tag $rc $s; [ $rc = 0 ] || exit 1
  done < <(parts) ;;
walk)                                                                                # both cells per part
  : > "$R/run/runs.tsv"
  while IFS=$'\t' read -r label base ph tag; do
    F="$R/run/entries/fills-$tag.tsv"
    s=$(date +%s.%N); "$BW" walk --fills "$F" --cache "$R/cache/$tag.bin" --cells "$R/cells2.tsv" --out "$R/walk/C-$tag" --threads $TH > "$R/logs/walk-$tag.json" 2> "$R/logs/walk-$tag.err"; rc=$?; wall walk-$tag $rc $s; [ $rc = 0 ] || exit 1
    printf '%s\t%s\t%s\t%s\t%s\n' $label "$base" $ph "$F" "$R/walk/C-$tag" >> "$R/run/runs.tsv"
  done < <(parts) ;;
equity)                                                                              # positions of the engine as trades, reconciliation (stops with an error when the sums differ)
  s=$(date +%s.%N); "$BW" equity --runs "$R/run/runs.tsv" --cells ctrl-live-onepos,ctrl-live --out "$R/equity/C-onepos" --cells-file "$R/cells2.tsv" --fills-part r0-ph0 > "$R/logs/equity.json" 2> "$R/logs/equity.err"; rc=$?; wall equity $rc $s; exit $rc ;;
all) for st in cells entries1 capital entries cache walk equity; do bash "$0" $st || { echo "STOP at $st"; exit 1; }; done ;;
*) echo "usage: $0 cells|entries1|capital|entries|cache|walk|equity|all"; exit 2 ;;
esac
