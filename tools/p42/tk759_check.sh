#!/usr/bin/env bash
# TK-759: клик-тест «Воронки» v2 на Софии (1280, 1920, 390); снимки → data/tk759/<фаза>/ на ПК.
#   bash tools/p42/tk759_check.sh <фаза> [скрипт.js]
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../_ssh.sh"
cd "$(dirname "$0")"
PH=${1:-p1}; JS=${2:-tk759_check.js}
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
H=root@13.140.29.171; D=/root/tk759-check
ssh "${KEY[@]}" "$H" "mkdir -p $D && rm -rf $D/out"
ssh "${KEY[@]}" "$H" "cat > $D/check.js" < "$JS"
for w in 1280 1920 390; do
  echo "== $w"
  ssh "${KEY[@]}" "$H" "cd $D && PW=/root/arb-settings-test/node_modules/playwright-core timeout 300 node check.js http://5.231.25.224:8090/ out $w $PH 2>&1 | tail -40"
done
mkdir -p ../../data/tk759/$PH
ssh "${KEY[@]}" "$H" "cd $D/out && tar -c ." | tar -x -C ../../data/tk759/$PH
ls ../../data/tk759/$PH
