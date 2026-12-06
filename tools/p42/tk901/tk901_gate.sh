#!/usr/bin/env bash
# TK-901 gate (as TK-898 gate B): 20 random aggTrades coin-days of the 2025 store (seed 901) re-downloaded through tk901_dl.py, `store-fill`
# into a scratch store; each fresh `.tk` must equal the 2025 store file in every byte except the zip mtime field (header bytes 16..27).
# The scratch zips and store are deleted afterwards (В-258). Exit 1 on any difference.
set -u
ROOT=/data/tk901
G=$ROOT/gate
BIN=/data/p42-tk616/alpha-mk.396989e9
rm -rf $G; mkdir -p $G
python3 - <<'PY'
import json, random
P = "/data/tk901/plan"
rows = []
for b in json.load(open(P + "/batches.json")):
    rows += [l.rstrip("\n").split("\t") for l in open(f"{P}/{b['id']}/missing.tsv", encoding="utf-8") if l.startswith("aggTrades\t")]
random.seed(901)
pick = random.sample(rows, 20)
open("/data/tk901/gate/missing.tsv", "w", encoding="utf-8").write("".join("\t".join(r) + "\n" for r in pick))
print("picked", len(pick), "of", len(rows))
PY
python3 $ROOT/code/tk901_dl.py $G $G/dl 8 | tail -1
P42_T0=2024-12-12 $BIN breakout store-fill --trades $G/dl/aggtrades --store $G/store --threads 2 --min-free-gb 15 --report $G/sf | tail -1
python3 - <<'PY'
import sys
G, S = "/data/tk901/gate", "/data/tk901/tick-store"
n = full = masked = 0
bad = []
for l in open(G + "/missing.tsv", encoding="utf-8"):
    _, s, d, _, _ = l.rstrip("\n").split("\t")
    try:
        a = open(f"{G}/store/{s}/{s}-{d}.tk", "rb").read()
    except OSError:
        bad.append((s, d, "no fresh .tk")); continue
    b = open(f"{S}/{s}/{s}-{d}.tk", "rb").read()
    n += 1
    if a == b:
        full += 1
    elif len(a) == len(b) and a[:16] == b[:16] and a[28:] == b[28:]:
        masked += 1
    else:
        bad.append((s, d, len(a), len(b)))
print(f"GATE n {n} byte-equal {full} equal-except-mtime-bytes-16..27 {masked} differ {len(bad)}", bad)
sys.exit(1 if bad or n != 20 else 0)
PY
RC=$?
rm -rf $G/dl $G/store
exit $RC
