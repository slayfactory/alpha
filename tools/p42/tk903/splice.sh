#!/bin/bash
# TK-903: the spliced cell roots (symlinks, no copies) — В-213: m06 / wa / forward from the fixed-data run, every other window from the run that already exists.
#   bash splice.sh new  → /data/tk903/gate      (fixed data; the cells of cells-a.txt)
#   bash splice.sh old  → /data/tk903/gate-old  (the published pre-fix runs; cells that never existed are left out)
# Sources per cell (hist windows m01…m05, wb, wc, n1): bases c0 cn c5 c5n = TK-886 gate; c0w = TK-879 c9; cnw = TK-886 batch w30; c5nw = TK-893 batch w30;
# c5nl = TK-893 batch2 l2s; c0p = TK-879 d0; cnp = TK-886 batch d0; c5p = TK-878 d5; c5np = TK-893 batch d0; c5w c0l cnl c5l = the TK-903 run (never existed).
set -euo pipefail
MODE=${1:?new|old}
R=/data/tk903/run
declare -A SRC=([c0]=/data/tk886/gate:c0 [cn]=/data/tk886/gate:cn [c5]=/data/tk886/gate:c5 [c5n]=/data/tk886/gate:c5n
  [c0w]=/data/tk879/batch:c9 [cnw]=/data/tk886/batch:w30 [c5nw]=/data/tk893/batch:w30 [c5nl]=/data/tk893/batch2:l2s
  [c0p]=/data/tk879/batch:d0 [cnp]=/data/tk886/batch:d0 [c5p]=/data/tk878/batch:d5 [c5np]=/data/tk893/batch:d0
  [c5w]=$R:c5w [c0l]=$R:c0l [cnl]=$R:cnl [c5l]=$R:c5l)
CELLS="c0 c0w c0l c0p cn cnw cnl cnp c5 c5w c5l c5p c5n c5nw c5nl c5np"
if [ "$MODE" = new ]; then
  G=/data/tk903/gate; NEWW="m06 wa"; FWD=$R/fwd
  [ ! -s $R/changed.txt ] || { echo "bases changed in: $(cat $R/changed.txt) — splice refused (re-run those windows with cells-a)"; exit 1; }
else
  G=/data/tk903/gate-old; NEWW=""; FWD=""
fi
rm -rf "$G"; mkdir -p "$G/hist" "$G/fwd"
for w in m01 m02 m03 m04 m05 m06 wa wb wc n1; do
  mkdir -p "$G/hist/$w"
  for c in $CELLS; do
    if [[ " $NEWW " == *" $w "* ]]; then src=$R/hist/$w/$c
    else
      s=${SRC[$c]}; src=${s%%:*}/hist/$w/${s##*:}
      [ "$MODE" = old ] && [[ $src == $R/* ]] && continue
      [ "$MODE" = old ] && [ "$c" = c5nl ] && [ "$w" = m06 ] && continue  # batch2 m06 ran on the rebuilt tree (3 extra trades): not the old data
    fi
    [ -s "$src/short-trades.csv" ] || { echo "missing $src"; exit 1; }
    ln -s "$src" "$G/hist/$w/$c"
  done
done
for c in $CELLS; do
  if [ -n "$FWD" ]; then src=$FWD/$c; else s=${SRC[$c]}; src=${s%%:*}/fwd/${s##*:}; [[ $src == $R/* ]] && continue; fi
  [ -s "$src/short-trades.csv" ] && ln -s "$src" "$G/fwd/$c"
done
echo "$G: $(find "$G" -maxdepth 3 -type l | wc -l) cell links"
