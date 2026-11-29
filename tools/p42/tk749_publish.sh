#!/usr/bin/env bash
# TK-749: данные вкладки «Воронка» на :8090 — data/funnel.json, funnel-setups.json, funnel/<№>.json (из tk749_report.py на srv); код страницы — единая publish.sh (TK-764).
# Стенд --stage снят (п. 37: без тестовых стендов).
#   bash tools/p42/tk749_publish.sh [--out <каталог tk749_report.py на srv>]
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../_ssh.sh"
cd "$(dirname "$0")"
OUT=/data/p42-tk749/out
while [ $# -gt 0 ]; do case $1 in --out) OUT=$2; shift 2;; *) echo "неизвестный ключ $1"; exit 2;; esac; done
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
R=/data/pages/ml/data
ssh "${KEY[@]}" root@5.231.25.224 "set -e; cp -f $OUT/funnel.json $OUT/funnel-setups.json $R/ && rm -rf $R/funnel.new && cp -al $OUT/funnel $R/funnel.new && rm -rf $R/funnel.old && { [ ! -e $R/funnel ] || mv $R/funnel $R/funnel.old; } && mv $R/funnel.new $R/funnel && rm -rf $R/funnel.old"
bash publish.sh
