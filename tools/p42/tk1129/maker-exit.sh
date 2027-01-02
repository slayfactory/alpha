#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/maker-exit.md` (H-661), srv: `money-by-ms.sh` over the scenario `maker` alone (the door's entries, the
# colour exit by a maker's price first), its arms by the engine's exits, then what the colour lots met. Computes nothing itself.
# usage: X=<xdoor> maker-exit.sh   (beside `money-by-ms.sh`; srv /root/tk1129-mk/)
set -euo pipefail
export LC_ALL=C THREADS=${THREADS:-5} X=${X:?the xdoor binary}
W=/root/tk1129-xq2; D=4,11,294:maker
M=$(dirname "$0")/money-by-ms.sh
$M run $D
arms=()
for a in lim up1 ceil t100 t50 t250 n100 n50 n250 a100 a50 a250 limfx t100fx; do arms+=(maker-$a-v4 maker-$a-c); done
$M engine $D $D "${arms[@]}"
$X maker-sum $W/money/$D/p*/maker-*.tsv > $W/money/engine-$D/colour.tsv
