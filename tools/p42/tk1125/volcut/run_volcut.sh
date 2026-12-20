#!/usr/bin/env bash
# TK-1125 volatility cut-off study (the part registered first: label table + one-axis profiles S-A / S-B / S-K5; the NATR cell grid is NOT in this script).
# Tune months only (Oct 1-31, Nov 1-30, Dec 1-18 2026), 4 phases, book v3, one `retune run` per window class of run G. Glue only: every computation is `alpha-wickentry retune run` / `alpha-wickwin ctx`.
# On srv, under the engine lock as its own unit (one engine at a time; the lock may be held by run I: wait, never kill, no pkill):
#   bash run_volcut.sh cells                                        (no engine: writes the three cell files)
#   flock /data/p42-engine.lock systemd-run --unit=tk1125-vol-cut-ctx24 --collect --wait --pipe -p MemoryMax=40G -p Nice=19 -E BW=<alpha-wickwin> bash run_volcut.sh ctx24
#   flock /data/p42-engine.lock systemd-run --unit=tk1125-vol-cut-label --collect --wait --pipe -p MemoryMax=40G -p Nice=19 -E BE=<alpha-wickentry> bash run_volcut.sh label
#   flock /data/p42-engine.lock systemd-run --unit=tk1125-vol-cut-prof  --collect --wait --pipe -p MemoryMax=40G -p Nice=19 -E BE=<alpha-wickentry> bash run_volcut.sh prof [pilot]
#   bash run_volcut.sh guard | natrcells | natr | scan   (BE=<alpha-wickentry>; LOWRES=0.18,0.35,0.71 only if the guard says so, a label; the engine ones under the same flock / systemd-run)
#   BE=<alpha-wickentry> bash run_volcut.sh tables
#   BE=<alpha-wickentry> bash run_volcut.sh onemoment | fine | step0      (no engine: positions and windows at one moment; the fine NATR bins, PS-1435 / PS-1436; the step-0 counts; read the existing dumps)
set -u
HERE=$(cd "$(dirname "$0")" && pwd)
V=${V:-/data/tk1125/vol-cut}; G=${G:-/data/tk1125/run-g}; W=${W:-/data/tk1125/win}; TH=${THREADS:-8}
IN=$W/in-c18; RANK=$W/watch-c18; OPEN=${OPEN:-/data/tk1125/open-windows/open}
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
MONTHS="2026-10 2026-11 2026-12"
LABEL_CLASSES="i ii iii iii-nk2 iii-nk3 iii-nk4 iii-nk5 iv open"
PROF_CLASSES=${PROF_CLASSES:-"i ii iii iv open"}
mkdir -p "$V"
t() { date +%s.%N; }
wall() { echo "WALL $1 rc=$3 $(awk -v a=$2 -v b=$(t) 'BEGIN{printf "%.1f", b-a}') s" | tee -a "$V/wall.txt"; }
ms() { python3 -c "import datetime,sys; y,m=map(int,sys.argv[1].split('-')); a=datetime.datetime(y,m,1,tzinfo=datetime.timezone.utc); b=datetime.datetime(y+(m==12),m%12+1,1,tzinfo=datetime.timezone.utc); print(int(a.timestamp()*1000), int(b.timestamp()*1000))" "$1"; }

case "${1:?cells|ctx24|label|prof|tables|onemoment|fine|step0}" in
cells)
  python3 -I "$HERE/volcut_cells.py" "$V" hbest=/data/tk1125/retune-h/cells-joint.tsv:2 hr7=/data/tk1125/retune-h/cells-joint.tsv:18 ctrl1=/data/tk1125/retune/ctrl/cells.tsv:1
  sha256sum "$V/cells-label.tsv" "$V/cells-prof.tsv" "$V/levels.tsv" | tee "$V/cells.sha256"
  ;;
ctx24)
  BW=${BW:?BW: the alpha-wickwin binary}
  for ym in $MONTHS; do
    read -r M0 M1 <<< "$(ms $ym)"; out=$V/ctx-n24/$ym; rm -rf "$out"; mkdir -p "$out"; s=$(t)
    # run G's contexts hold no 3-h `natr/` (its links dangle): write the 3-h series (180 candles, the stored `natr/`) and the 24-h series (1 440 candles, `natr24/`) into the same directory
    "$BW" ctx --inputs "$IN" --rank "$RANK" --wins "$OPEN" --day1 2026-12-18 --out "$out" --ms0 "$M0" --ms1 "$M1" --threads "$TH" --natr-look 180 --natr-dir natr > "$out.log" 2>&1; rc=$?
    "$BW" ctx --inputs "$IN" --rank "$RANK" --wins "$OPEN" --day1 2026-12-18 --out "$out" --ms0 "$M0" --ms1 "$M1" --threads "$TH" --natr-look 1440 --natr-dir natr24 >> "$out.log" 2>&1; rc=$((rc+$?))
    wall "ctx natr + natr24 $ym" "$s" $rc
    echo "natr $ym: $(ls "$out/natr" | wc -l) files; natr24: $(ls "$out/natr24" | wc -l) files; windows.tsv equal to run G's open context: $(cmp -s "$out/windows.tsv" "$G/ctx-open/$ym/windows.tsv" && echo yes || echo NO)" | tee -a "$V/wall.txt"
  done
  # class contexts of run G (read only) + our natr24 per month
  for c in $LABEL_CLASSES; do for ym in $MONTHS; do
    d=$V/ctx-cls/$c/$ym; rm -rf "$d"; mkdir -p "$d"
    for f in windows.tsv tk.tsv rank.tsv; do ln -s "$(readlink -f "$G/ctx-cls/$c/$ym/$f")" "$d/$f"; done
    ln -s "$V/ctx-n24/$ym/natr" "$d/natr"; ln -s "$V/ctx-n24/$ym/natr24" "$d/natr24"
  done; done
  echo "class contexts linked: $(ls "$V/ctx-cls" | wc -l) classes" | tee -a "$V/wall.txt"
  ;;
label)
  BE=${BE:?BE: the alpha-wickentry binary}
  for c in $LABEL_CLASSES; do
    o=$V/l-$c; mkdir -p "$o"; s=$(t)
    "$BE" retune run --stage "vc-l-$c" --cells "$V/cells-label.tsv" --ctx-root "$V/ctx-cls/$c" --blocks "$BLOCKS" --phases 0,250,500,750 --threads "$TH" --d0 10000 --out "$o" --dump-pos > "$o/stdout.json" 2> "$o/stderr.log"; rc=$?
    wall "label $c" "$s" $rc
    [ $rc -eq 0 ] || { echo "class $c failed"; tail -3 "$o/stderr.log"; }
  done
  ;;
prof)
  BE=${BE:?BE: the alpha-wickentry binary}
  PF=; [ "${2:-}" = pilot ] && PF=--pilot
  for c in $PROF_CLASSES; do
    o=$V/p-$c${PF:+-pilot}; mkdir -p "$o"; s=$(t)
    "$BE" retune run --stage "vc-p-$c" --cells "$V/cells-prof.tsv" --ctx-root "$V/ctx-cls/$c" --blocks "$BLOCKS" --phases 0,250,500,750 --threads "$TH" --d0 10000 --out "$o" $PF > "$o/stdout.json" 2> "$o/stderr.log"; rc=$?
    wall "profiles $c${PF:+ pilot}" "$s" $rc
    [ $rc -eq 0 ] || { echo "class $c failed"; tail -3 "$o/stderr.log"; }
  done
  ;;
guard)
  # step 0 (iii): the ruler guard on the positions of the three no-cut cells (all cells of the file, phase 0), class open and class i
  BE=${BE:?BE: the alpha-wickentry binary}
  for c in open i; do "$BE" retune natr-guard --day1 2026-12-18 --positions "$V/l-$c/positions.tsv" --cell 0 | tee -a "$V/guard.txt"; done
  ;;
natrcells)
  BE=${BE:?BE: the alpha-wickentry binary}
  "$BE" retune natr-cells --label-cells "$V/cells-label.tsv" --out "$V/cells-natr.tsv" && sha256sum "$V/cells-natr.tsv" | tee -a "$V/cells.sha256"
  ;;
natr)
  BE=${BE:?BE: the alpha-wickentry binary}
  for c in ${NATR_CLASSES:-i ii iii iv open}; do
    o=$V/n-$c; mkdir -p "$o"; s=$(t)
    "$BE" retune run --stage "vc-n-$c" --cells "$V/cells-natr.tsv" --ctx-root "$V/ctx-cls/$c" --blocks "$BLOCKS" --phases 0,250,500,750 --threads "$TH" --d0 10000 --out "$o" > "$o/stdout.json" 2> "$o/stderr.log"; rc=$?
    wall "natr form cells $c" "$s" $rc
    [ $rc -eq 0 ] || { echo "class $c failed"; tail -3 "$o/stderr.log"; }
  done
  ;;
scan)
  # PS-1434 (ix', W): nothing is dropped; LOWRES=0.18,0.35,0.71 only if the guard says s > 0.41 (a label «below ruler resolution»); label words on i and open only, bar 975 of 1 000
  BE=${BE:?BE: the alpha-wickentry binary}
  for c in ${NATR_CLASSES:-i ii iii iv open}; do
    s=$(t); NL=--no-label; case $c in i|open) NL=;; esac
    "$BE" retune natr-scan --label-dir "$V/l-$c" --forms-book "$V/n-$c/book.tsv" --centres 1000=hbest,2000=hr7,3000=ctrl1 --class "$c" --out "$V/scan" --low-res "${LOWRES:-}" --redeals 1000 --seed 1125 --bar 975 $NL
    wall "natr scan $c" "$s" $?
  done
  ;;
tables)
  # В-339: the label tables, the profiles with their read rules and the compact scan summaries are Rust (`retune volcut-labels` / `volcut-profiles` / `volcut-summary`); only the NATR table 1 / 3 formatting below is Python glue
  BE=${BE:?BE: the alpha-wickentry binary}
  "$BE" retune volcut-labels --root "$V" --out "$V/tables-label" --cells 1000=hbest,2000=hr7,3000=ctrl1 --drop "${DROP:-}"
  "$BE" retune volcut-profiles --root "$V" --levels "$V/levels.tsv" --out "$V/tables-prof"
  if [ -d "$V/scan" ]; then
    "$BE" retune volcut-summary --scan "$V/scan" --out "$V/tables-natr" --classes i,open,ii,iii,iv
    python3 -I "$HERE/volcut_natr_tables.py" "$V/scan" "$V/tables-natr" i open ii iii iv
  fi
  ;;
onemoment)
  # step-0 FIX X1 / X3 / X5 (turbo-critic record of 20.12): positions and windows at ONE moment, the repeats; no engine (В-339: Rust, `retune volcut-onemoment`)
  BE=${BE:?BE: the alpha-wickentry binary}
  "$BE" retune volcut-onemoment --root "$V" --out "$V/onemoment" --cells 1000=hbest,2000=hr7,3000=ctrl1
  ;;
fine)
  # the fine NATR bins at step 0.25 % of the price (owner's order; amendment PS-1435, corrected by PS-1436); no engine (В-339: Rust, `retune volcut-finebins`)
  BE=${BE:?BE: the alpha-wickentry binary}
  "$BE" retune volcut-finebins --root "$V" --out "$V/fine" --cells 1000=hbest,2000=hr7,3000=ctrl1 --amend "PS-1435 (corrected by PS-1436)"
  ;;
step0)
  # step 0 (PS-1433 part 1): counts only, never the `usd` column; the table goes to stdout (В-339: Rust, `retune volcut-step0`)
  BE=${BE:?BE: the alpha-wickentry binary}
  "$BE" retune volcut-step0 --root "$V" --cells 1000=hbest,2000=hr7,3000=ctrl1 > "$V/step0-counts.md"
  ;;
esac
