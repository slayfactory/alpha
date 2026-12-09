#!/usr/bin/env python3
"""TK-968 Q3 critic FIX 1: the random-skip null through the engine (amendment 1 item 6: the post-hoc null is invalid — skipping frees slots).
For each direction's top skip cell (ranked on year A, tested on year B): 200 random skips of the same count among the feature-pass base trades of year B
(rows t = signal − 4 ms, `xk`). Cells 201…400 = direction 2025 → 2026, 401…600 = 2026 → 2025.

  python3 skipnull.py <eng root> <q3.json> <out dir>      (then TK968_ROOT=<out dir> TK968_LAST=vn600 bash run.sh)
"""
import csv
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import money as M  # noqa: E402

C5N = "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5 fa=h3n fo=hi fv=0.5 fu=1"


def main(root, q3j, outd):
    os.makedirs(f"{outd}/x", exist_ok=True)
    J = json.load(open(q3j))
    cj = json.load(open(f"{root}/x/cells.json"))
    base = M.load(root, "c5n")
    rows = {}
    for r in csv.DictReader(open(f"{root}/x/xe.csv")):
        rows.setdefault(int(r["cell"]), set()).add((r["sym"], int(r["sig_ms"])))
    feat = {tuple([s.split(",")[0], int(s.split(",")[1])]) for s in cj["tinfo"]}
    rng = np.random.default_rng(9681)
    out, meta = [], {}
    for d, c0 in zip(J["verdicts"]["skip"]["res"], (201, 401)):
        top, yb = d["top"], d["test"]
        cell = cj["variants"][top]["cell"]
        n = sum(1 for k in rows[cell] if k in base and base[k]["y"] == yb)
        pool = sorted(k for k in feat if k in base and base[k]["y"] == yb)
        meta[f"{d['rank']}->{yb}"] = dict(top=top, n=n, pool=len(pool), cells=[c0, c0 + 199])
        for i in range(200):
            for j in rng.choice(len(pool), n, replace=False):
                k = pool[j]
                out.append((c0 + i, k[0], k[1], k[1] - 4))
    with open(f"{outd}/x/xe.csv", "w") as fo:
        fo.write("cell,sym,sig_ms,t_ms\n")
        for r in out:
            fo.write("%d,%s,%d,%d\n" % r)
    var = [f"c5n {C5N}"] + [f"vn{c} {C5N} xk={c}" for c in list(range(201, 401)) + list(range(401, 601))]
    open(f"{outd}/x/cells.txt", "w").write("\n".join(var) + "\n")
    json.dump(meta, open(f"{outd}/x/meta.json", "w"), indent=1)
    print(meta, len(out))


def evaluate(root, nroot, q3j, outp):
    """the engine null: Sharpe p95 of the 200 random skips in the test year; the rule; stop enrichment (п. 46) of the 2 top cells per year."""
    J = json.load(open(q3j))
    cj = json.load(open(f"{root}/x/cells.json"))
    meta = json.load(open(f"{nroot}/x/meta.json"))
    base = M.load(root, "c5n")
    assert M.load(nroot, "c5n") == base
    rows = {}
    for r in csv.DictReader(open(f"{root}/x/xe.csv")):
        rows.setdefault(int(r["cell"]), set()).add((r["sym"], int(r["sig_ms"])))
    W = ["# TK-968 Q3 — skip: the random-skip null through the engine (critic Q3 FIX 1)\n",
         "| direction | top cell | skipped n | Sharpe top / base | null p50 / p95 (200 engine runs) | перехай top / base | pass |\n|---|---|---|---|---|---|---|"]
    ok = []
    for d in J["verdicts"]["skip"]["res"]:
        top, yb = d["top"], d["test"]
        m = meta[f"{d['rank']}->{yb}"]
        sh = [M.metrics(M.load(nroot, f"vn{c}").values(), yb, months=False)["sh"] for c in range(m["cells"][0], m["cells"][1] + 1)]
        p50, p95 = np.percentile(sh, [50, 95])
        t = M.metrics(M.load(root, top).values(), yb, months=False)
        b = M.metrics(base.values(), yb, months=False)
        r = t["sh"] > b["sh"] and t["sh"] >= p95 and t["gap"] <= b["gap"]
        ok.append(r)
        W.append(f"| {d['rank']} → {yb} | `{top}` {cj['variants'][top]['name']} | {m['n']} | {M.f2(t['sh'])} / {M.f2(b['sh'])} | {M.f2(p50)} / {M.f2(p95)} | "
                 f"{t['gap']:.0f} / {b['gap']:.0f} | {'yes' if r else 'no'} |")
    W.append(f"\nVerdict (PS-1267, engine null): **{'работает' if all(ok) else 'не ясно' if any(ok) else 'не работает'}** (directions passed {sum(ok)} of 2).\n")
    W.append("Stop enrichment of the 2 top skip cells (п. 46): stops skipped % vs trades skipped % (base trades of the year with a skip row).\n")
    W.append("| cell | year | trades skipped / all | stops skipped / all | small skipped / all | wins skipped / all | stops cut % vs trades cut % |\n|---|---|---|---|---|---|---|")
    for d in J["verdicts"]["skip"]["res"]:
        top = d["top"]
        sk = rows[cj["variants"][top]["cell"]]
        for y in M.YY:
            B = {k: r for k, r in base.items() if r["y"] == y}
            S = [B[k] for k in sk if k in B]
            n = {c: sum(1 for r in B.values() if r["cl"] == c) for c in ("stop", "small", "win")}
            s = {c: sum(1 for r in S if r["cl"] == c) for c in ("stop", "small", "win")}
            W.append(f"| `{top}` | {y} | {len(S)} / {len(B)} | {s['stop']} / {n['stop']} | {s['small']} / {n['small']} | {s['win']} / {n['win']} | "
                     f"{100 * s['stop'] / max(1, n['stop']):.0f} % vs {100 * len(S) / max(1, len(B)):.0f} % |")
    open(outp, "w").write("\n".join(W) + "\n")
    print("\n".join(W))


if __name__ == "__main__":
    if sys.argv[1] == "eval":
        evaluate(*sys.argv[2:6])
    else:
        main(*sys.argv[1:4])
