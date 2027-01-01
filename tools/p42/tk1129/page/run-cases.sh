#!/bin/bash
# Glue (TK-1129), on srv: the click test's made states from the made exchange's folder, packed. usage (srv): run-cases.sh <tree>
set -euo pipefail
cd "$1"
for d in made-tmp/*/leave; do
  bash cases.sh /root/bot-page/alpha-botpage "$d" "$1/click"
done
tar -cf click.tar -C click .
head -c 900 click/made.json
echo
