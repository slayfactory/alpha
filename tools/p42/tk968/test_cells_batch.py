#!/usr/bin/env python3
"""TK-968 R2 check: the two cells.py batches (TK968_CELLS=A / B) are a partition of the unbatched run (unset).

  python3 test_cells_batch.py <feature dir> <q dir> <work dir>      (srv: cells.py needs /data/tk951 and the feature dir)

Runs cells.py three times (unset, A, B) into <work>/all, <work>/A, <work>/B and asserts:
  1. every variant line of «all» is in exactly one batch, except the two base variants c5n / k5n1 (in both: each engine root is self-contained);
  2. the row cells of «all» = A ∪ B with the same rows; the grid rows (101…190) are in both and equal;
  3. A has no row of cells 61…96 / 261…290 except adverse 91…96, B has no row of cells 1…52 / 91…96;
  4. the cell ids are the same everywhere (no renumbering): the cells.json cell names of A and B agree with «all» on the common ids.
"""
import collections
import csv
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))


def run(d, qd, out, batch):
    env = dict(os.environ)
    env.pop("TK968_CELLS", None)
    if batch:
        env["TK968_CELLS"] = batch
    os.makedirs(out, exist_ok=True)
    r = subprocess.run([sys.executable, f"{HERE}/cells.py", d, qd, out], env=env, capture_output=True, text=True)
    if r.returncode:
        raise SystemExit(f"cells.py {batch or 'all'} failed:\n{r.stdout[-2000:]}\n{r.stderr[-2000:]}")


def load(out):
    rows = collections.defaultdict(list)
    for r in csv.DictReader(open(f"{out}/xe.csv")):
        rows[int(r["cell"])].append((r["sym"], int(r["sig_ms"]), int(r["t_ms"])))
    var = [l.split(" ", 1)[0] for l in open(f"{out}/cells.txt").read().splitlines() if l]
    cj = json.load(open(f"{out}/cells.json"))
    return rows, var, cj


def main(d, qd, work):
    for b in (None, "A", "B"):
        run(d, qd, f"{work}/{b or 'all'}", b)
    (ra, va, ca), (rA, vA, cA), (rB, vB, cB) = load(f"{work}/all"), load(f"{work}/A"), load(f"{work}/B")
    ok = True

    def check(name, cond, detail=""):
        nonlocal ok
        ok &= bool(cond)
        print(("PASS " if cond else "FAIL ") + name + (" — " + detail if detail else ""), flush=True)

    base = {"c5n", "k5n1"}
    check("batch label in cells.json", (ca["batch"], cA["batch"], cB["batch"]) == ("all", "A", "B"), f"{ca['batch']} / {cA['batch']} / {cB['batch']}")
    check("base variants in both batches", base <= set(vA) and base <= set(vB))
    sa, sA, sB = set(va) - base, set(vA) - base, set(vB) - base
    check("variants: A ∩ B empty, A ∪ B = all", not (sA & sB) and (sA | sB) == sa, f"all {len(sa)} · A {len(sA)} · B {len(sB)}")
    check("no variant lost or duplicated inside a batch", len(vA) == len(set(vA)) and len(vB) == len(set(vB)))
    grid = [c for c in ra if 101 <= c <= 190]
    check("grid rows in both batches, equal to «all»", all(rA.get(c) == ra[c] and rB.get(c) == ra[c] for c in grid), f"{len(grid)} grid cells")
    rest = [c for c in ra if not 101 <= c <= 190]
    only = collections.Counter(("A" if c in rA else "") + ("B" if c in rB else "") for c in rest)
    check("every non-grid row cell in exactly one batch with the same rows", all(((c in rA) != (c in rB)) and (rA.get(c) or rB.get(c)) == ra[c] for c in rest),
          str(dict(only)))
    check("A holds only skip / coming / adverse cells", all(c < 61 or 91 <= c <= 96 or 101 <= c <= 190 for c in rA), f"{sorted(c for c in rA if 61 <= c < 91)}")
    check("B holds only eat / SR / stall / causal cells", all(61 <= c <= 89 or 261 <= c <= 290 or 101 <= c <= 190 for c in rB), f"{sorted(c for c in rB if c < 61 or 90 <= c < 101)}")
    gk = lambda out_: {c["key"] for n_, c in json.load(open(f"{out_}/cells.json"))["variants"].items() if 101 <= c["cell"] <= 190}  # noqa: E731
    check("grid action keys per batch", gk(f"{work}/A") == {"xx", "x2c"} and gk(f"{work}/B") == {"xe", "x2"}, f"A {gk(f'{work}/A')} B {gk(f'{work}/B')}")
    same = all(ca["cells"][k]["name"] == cA["cells"][k]["name"] for k in cA["cells"]) and all(ca["cells"][k]["name"] == cB["cells"][k]["name"] for k in cB["cells"])
    check("cell ids / names not renumbered", same)
    print("ALL PASS" if ok else "SOME FAIL")
    return ok


if __name__ == "__main__":
    sys.exit(0 if main(*sys.argv[1:4]) else 1)
