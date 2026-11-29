#!/usr/bin/env bash
# TK-754: данные интерактивной «Воронки» на :8090 — data/universe[-prior].json (+ .json.gz, сервер отдаёт сжатыми); код страницы — единая publish.sh (TK-764).
#   bash tools/p42/tk754_publish.sh [--out <каталог упаковки на srv>]
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../_ssh.sh"
cd "$(dirname "$0")"
OUT=/data/p42-tk754/out
while [ $# -gt 0 ]; do case $1 in --out) OUT=$2; shift 2;; *) echo "неизвестный ключ $1"; exit 2;; esac; done
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
ssh "${KEY[@]}" root@5.231.25.224 "set -e; ROOT=/data/pages/ml
for n in universe universe-prior; do
  [ -s $OUT/\$n.json ] || { [ \$n = universe ] && { echo 'нет $OUT/universe.json'; exit 3; } || continue; }
  cp -f $OUT/\$n.json \$ROOT/data/\$n.json.new && gzip -9 -c $OUT/\$n.json > \$ROOT/data/\$n.json.gz.new
  mv -f \$ROOT/data/\$n.json.new \$ROOT/data/\$n.json && mv -f \$ROOT/data/\$n.json.gz.new \$ROOT/data/\$n.json.gz
done"
bash publish.sh
