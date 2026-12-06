#!/usr/bin/env python3
"""TK-919 stage 0 null: is «the first next trade after an RL on a coin is never an RL» more than «a coin rarely has two RL»?

  python3 stage0_null.py <tk917 out dir> <out.md>

Statistics on the base list (cell none), first next = the first trade on the coin with entry > the RL exit:
  A = RL among the first-next trades; B = RL among all trades within 7 d after an RL; C = coins with ≥ 2 RL.
Nulls (10 000 draws, seed 919): G = RL labels permuted over all trades of the base × year set (coin and time structure kept);
  C-perm = RL labels permuted within each coin (TK-917 within-coin; keeps each coin's RL count).
"""
import collections
import csv
import sys

import numpy as np

DAY = 86400000


def main():
    d17, outp = sys.argv[1:3]
    rows = collections.defaultdict(list)
    for y in ("2025", "2026"):
        for r in csv.DictReader(open(f"{d17}/rows-{y}.csv")):
            if r["cell"] == "none":
                rows[r["base"]].append(dict(year=r["year"], sym=r["sym"], ent=int(r["ent"]), ext=int(r["ext"]), rl=r["kind"] == "stop" or float(r["pnl"]) <= -10))
    rng = np.random.default_rng(919)
    o = ["# TK-919 stage 0 — null for «after an RL the next trade on the coin is not an RL»\n",
         "A = RL among first-next trades after an RL; B = RL among all trades ≤ 7 d after an RL; C = coins with ≥ 2 RL. "
         "G = labels permuted over all trades (iid null); W = labels permuted within each coin (keeps each coin's RL count). 10 000 draws.\n",
         "| base | years | trades · coins · RL | coins with 1 · 2 · 3+ trades | coins with ≥ 1 RL · ≥ 2 RL | A obs · G mean · P_G(≤ obs) · W mean · P_W(≤ obs) | B obs · G mean · P_G · W mean · P_W | C obs · G mean · P_G(≤ obs) |",
         "|---|---|---|---|---|---|---|---|"]
    for b in ("K0", "K5N", "K0N"):
        for ys in (("2025",), ("2026",), ("2025", "2026")):
            rs = sorted([r for r in rows[b] if r["year"] in ys], key=lambda r: r["ent"])
            n = len(rs)
            coin = collections.defaultdict(list)
            for i, r in enumerate(rs):
                coin[r["sym"]].append(i)
            # structure: for each trade i, the first-next index and the ≤ 7 d followers (entry > exit)
            fn, f7 = {}, {}
            for sym, idx in coin.items():
                for k, i in enumerate(idx):
                    nx = [j for j in idx[k + 1:] if rs[j]["ent"] > rs[i]["ext"]]
                    if nx:
                        fn[i] = nx[0]
                    f7[i] = [j for j in nx if rs[j]["ent"] - rs[i]["ext"] <= 7 * DAY]
            lab = np.array([r["rl"] for r in rs])
            src = np.array(list(fn.keys()), dtype=int)
            dst = np.array([fn[i] for i in src], dtype=int)
            p7s = np.array([i for i in f7 for _ in f7[i]], dtype=int)
            p7d = np.array([j for i in f7 for j in f7[i]], dtype=int)
            cidx = [np.array(v) for v in coin.values()]
            cid = np.zeros(n, dtype=int)
            for c, v in enumerate(cidx):
                cid[v] = c

            def stats(L):
                a = int((L[src] & L[dst]).sum())
                bb = int((L[p7s] & L[p7d]).sum())
                cc = int((np.bincount(cid, weights=L.astype(float), minlength=len(cidx)) >= 2).sum())
                return a, bb, cc
            obs = stats(lab)
            G = np.array([stats(rng.permutation(lab)) for _ in range(10000)])
            Wd = []
            for _ in range(10000):
                L = lab.copy()
                for v in cidx:
                    if len(v) > 1:
                        L[v] = L[rng.permutation(v)]
                Wd.append(stats(L))
            Wd = np.array(Wd)
            nt = collections.Counter(min(len(v), 3) for v in cidx)
            rlc = np.bincount(cid, weights=lab.astype(float))
            o.append(f"| {b} | {'+'.join(ys)} | {n} · {len(cidx)} · {int(lab.sum())} | {nt[1]} · {nt[2]} · {nt[3]} | {int((rlc >= 1).sum())} · {int((rlc >= 2).sum())} "
                     f"| {obs[0]} · {G[:, 0].mean():.1f} · {(G[:, 0] <= obs[0]).mean():.3f} · {Wd[:, 0].mean():.1f} · {(Wd[:, 0] <= obs[0]).mean():.3f} "
                     f"| {obs[1]} · {G[:, 1].mean():.1f} · {(G[:, 1] <= obs[1]).mean():.3f} · {Wd[:, 1].mean():.1f} · {(Wd[:, 1] <= obs[1]).mean():.3f} "
                     f"| {obs[2]} · {G[:, 2].mean():.1f} · {(G[:, 2] <= obs[2]).mean():.3f} |")
    open(outp, "w").write("\n".join(o) + "\n")
    print("\n".join(o))


if __name__ == "__main__":
    main()
