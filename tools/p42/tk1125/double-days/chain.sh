#!/bin/bash
# Glue: TK-1125 В-402, the stages of `reader.sh` for one block as soon as the stage it waits for has ended, so that nothing
# idles. `34` = the 3 / 4 ms tables after the books are warm again; `68` = the 6 / 8 ms news, walk, quotes and tables after the
# engine's second pass. usage: chain.sh <34|68> <dec|as>   (a systemd-run unit with -p EnvironmentFile=/root/.chft.env)
set -euo pipefail
export LC_ALL=C
D=/tmp/tk1125-dd; export OWN=/dev/shm/tk1125-dd/tgt/release/alpha-look TABLES=$D/tables
FLIGHTS=$1; export RANGES=$2; R=$2
# <log> <line>: waits for the line, stops if the unit that writes the log is gone without it
after() {
  until grep -q "$2" $1; do
    systemctl is-active -q $3 || grep -q "$2" $1 || { echo "STOP: $3 ended without '$2'"; exit 1; }
    sleep 10
  done
}
case $FLIGHTS in
  34)
    after $D/rewarm.log "wall $R rewarm" tk1125-dd-rewarm
    bash $D/reader.sh dump ;;
  68)
    after $D/engine68.log "ENGINE-DONE $R" tk1125-dd-engine68
    export W=$D/f68 NEWCELLS="3506 3508 3706 3708" VARIANTS="8506:6:2 8508:8:2 8706:6:2 8708:8:2"
    export QCELLS=8506,8508 QSTOP=6,8 CLOCKS="6:8506:8706 8:8508:8708"
    # the books of the 3 / 4 ms walk hold most of the same coin hours
    mkdir -p $W/$R/books; cp -asn $D/$R/books/. $W/$R/books/ 2>/dev/null || true
    bash $D/reader.sh news walk quotes dump ;;
  *) echo "34|68"; exit 2 ;;
esac
echo "CHAIN-DONE $FLIGHTS $R"
