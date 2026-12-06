#!/usr/bin/env bash
# TK-907 gate (copy of TK-901 tk901_gate.sh for the spot store): 20 random aggTrades coin-days (seed 907) re-downloaded through tk907_dl.py,
# `store-fill` into a scratch store; each fresh `.tk` must equal the spot store file in every byte except the zip mtime field (header bytes 16..27).
# Plus 2 coin-days (one millisecond day of 2024-12, one microsecond day of 2025+) checked against the raw CSV by tk907_rawcheck.py
# (trade count, Σ qty, buyer-maker count, Σ price). The scratch zips and store are deleted afterwards (В-258). Exit 1 on any difference.
set -u
ROOT=/data/spot
G=$ROOT/gate
BIN=/data/spot/bin/alpha-tk907
rm -rf $G; mkdir -p $G
python3 - <<'PY'
import json, random
P = "/data/spot/plan"
rows = []
for b in json.load(open(P + "/batches.json")):
    rows += [l.rstrip("\n").split("\t") for l in open(f"{P}/{b['id']}/missing.tsv", encoding="utf-8") if l.startswith("aggTrades\t")]
random.seed(907)
pick = random.sample(rows, 20)
ms = [r for r in rows if r[2] < "2025-01-01" and int(r[3]) > 200_000]
us = [r for r in rows if r[2] >= "2025-01-01" and int(r[3]) > 200_000]
raw = [random.choice(ms), random.choice(us)]
open("/data/spot/gate/missing.tsv", "w", encoding="utf-8").write("".join("\t".join(r) + "\n" for r in pick + raw))
open("/data/spot/gate/raw.tsv", "w", encoding="utf-8").write("".join("\t".join(r) + "\n" for r in raw))
print("picked", len(pick), "+ raw", [r[1] + " " + r[2] for r in raw], "of", len(rows))
PY
python3 $ROOT/code/tk907_dl.py $G $G/dl 8 | tail -1
P42_T0=2024-12-12 $BIN breakout store-fill --trades $G/dl/aggtrades --store $G/store --threads 2 --min-free-gb 5 --report $G/sf | tail -1
python3 - <<'PY'
import sys
G, S = "/data/spot/gate", "/data/spot/tick-store"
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
sys.exit(1 if bad or n != 22 else 0)
PY
RC=$?
while IFS=$'\t' read -r _ s d _ _; do
  python3 -I $ROOT/code/tk907_rawcheck.py $G/dl/aggtrades/$s/$s-aggTrades-$d.zip $ROOT/tick-store/$s/$s-$d.tk > $G/raw-$s-$d.json || RC=1
  echo "RAW $s $d $(python3 -c "import json,sys;r=json.load(open(sys.argv[1]));print('ok' if r['ok'] else 'DIFF', r['raw']['rows'], r['raw']['sum_qty'], 'us_rows', r['raw']['us_rows'])" $G/raw-$s-$d.json)"
done < $G/raw.tsv
rm -rf $G/dl $G/store
exit $RC
