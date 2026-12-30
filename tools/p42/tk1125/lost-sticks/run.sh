#!/bin/bash
# Glue: TK-1125 H-645 on srv. The programs built from the branch in $B, the stored 4 ms tables, the engine's files of
# box:offload-srv-2026-12-28/tk1125-double-set-lots.tar.zst unpacked into $W (v/in, v/sn). usage: run.sh
set -euo pipefail
export LC_ALL=C
W=/tmp/tk1125-lost; B=$W/tgt/release; T=/dev/shm/tk1125-rows/tables
$B/alpha-rows --rows $W/rows $T/lots-*-4ms.tsv.zst | awk -F'\t' '$1=="row" && $4=="all" && $2!="all ranges"{print "row\t"$2"\t"$3"\t$ "$10"\tfall "$7"\trr "$9"\tlots "$12}'
$B/alpha-rows --lots --rows $W/rows $T/lots-*-4ms.tsv.zst > $W/lots.tsv
$B/lost-sticks $W/lots.tsv 2026-02-01_2026-07-31=$W/fj 2026-10-01_2026-12-18=$W/oct > $W/lost.tsv
wc -l $W/lots.tsv $W/lost.tsv
grep ^diag $W/lost.tsv
