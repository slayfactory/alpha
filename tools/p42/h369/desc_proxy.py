#!/usr/bin/env python3
"""H-369 design critic, descriptive (NOT a prereg read): do the wall model's own first-order proxies of the park signals show any
gradient in the hit share or in the money of the TK-977 entries?  Existing outputs only (TK-977 fill files + TK-956 wall frames).

  python3 desc_proxy.py collect <tk977 out> <walls dir> <out.npz> [workers=3]
  python3 desc_proxy.py table <out.npz> <out.md>

Population: rows E (model fire, with the eaters), Bc (bounce held to H, 0 <= dist <= 1 tick), K (never-wrong eat, look-ahead); dirty
episodes out, entry filled at 4 ms / 2 500 $, wall left at the decision >= 12 500 $; covered and uncovered kept apart. Per signal, no
one-position filter (as tools/p42/tk977/critic_desc.py). Net = taker + taker 7,0 bps.
"""
import glob
import os
import sys
from multiprocessing import Pool

import numpy as np

sys.path.insert(0, "/data/tk977/code/tk956")
FEE = 7.0
PULL = ["add10_P", "dec10_P", "canc10_P", "fill10_P", "add30_P", "canc30_P", "cancL3_P", "rows3_rel", "age_s", "P_open_norm", "oppwall50_r",
        "nwalls_same50", "opp10_norm", "ZL_P", "P_norm", "imb1", "imb10", "tow_burst", "aga_burst", "dZL3_P", "towL3_P", "tow10_P", "aga10_P",
        "dist_bps", "spread_bps", "N"]
ZMIN = 12500.0


def one(a):
    p, walls = a
    sym, day = os.path.basename(os.path.dirname(p)), os.path.basename(p)[:10]
    z = np.load(p)
    row = z["row"].astype(np.int8)
    k = np.isin(row, (0, 2, 5)) & ~z["dirty"].astype(bool) & (z["zl_dec"] >= ZMIN)
    k &= ~((row == 2) & ((z["dk"] < 0) | (z["dk"] > 1)))
    ent = z["ent"][:, 0, 0]
    k &= np.isfinite(ent) & ~z["far"].astype(bool)
    ix = np.flatnonzero(k)
    if not len(ix):
        return None
    from walls import FI
    w = np.load(f"{walls}/{sym}/{day}.npz")
    M = w["M"]
    t0 = int(M[:, 1].min())
    key = M[:, 0] * 1_000_000_000 + (M[:, 1] - t0)
    o = np.argsort(key, kind="stable")
    q = z["ep"][ix] * 1_000_000_000 + (z["tau"][ix] - t0)
    j = np.searchsorted(key[o], q)
    j = np.minimum(j, len(o) - 1)
    hit = key[o][j] == q
    fr = o[j]
    X = w["X"][np.sort(np.unique(fr))]
    pos = np.searchsorted(np.sort(np.unique(fr)), fr)
    F = X[pos][:, [FI[f] for f in PULL]].astype(np.float32)
    F[~hit] = np.nan
    e = ent[ix]
    ex = z["ex"][ix][:, 0, :, 0]  # 4 ms, 5 holds, 2 500 $
    dirn = z["dirn"][ix].astype(np.float64)
    r = ex / e[:, None]
    net = (np.where(dirn[:, None] == 1, (r - 1) * 1e4, (1 - r) * 1e4) - FEE).astype(np.float32)
    tau, t10, tend = z["tau"][ix], z["t10e"][ix], z["tend"][ix]
    gone = np.stack([np.minimum(t10, tend) <= tau + 4 + h + 4 for h in (2_000, 10_000, 60_000, 300_000, 1_800_000)], 1)
    return dict(sym=np.full(len(ix), sym), day=np.full(len(ix), day), row=row[ix], cov=z["cov"][ix].astype(bool), zl=z["zl_dec"][ix].astype(np.float32),
                cell=z["cell"][ix].astype(np.int8), side=z["side"][ix].astype(np.int8), s=z["s"][ix], net=net, gone=gone, F=F, miss=~hit,
                spread=z["spread"][ix].astype(np.float32))


def collect(out, walls, dst, workers=3):
    files = sorted(glob.glob(f"{out}/f/*/*.npz"))
    acc = {}
    with Pool(workers, maxtasksperchild=20) as P:
        for r in P.imap_unordered(one, [(p, walls) for p in files], chunksize=4):
            if r is None:
                continue
            for kk, v in r.items():
                acc.setdefault(kk, []).append(v)
    np.savez(dst, feats=np.array(PULL), **{kk: np.concatenate(v) for kk, v in acc.items()})
    print("files", len(files), "entries", sum(len(v) for v in acc["row"]), "unmatched", int(np.concatenate(acc["miss"]).sum()))


def auc(x, y):
    f = np.isfinite(x)
    x, y = x[f], y[f].astype(bool)
    if y.sum() < 20 or (~y).sum() < 20:
        return np.nan
    o = np.argsort(x, kind="stable")
    rk = np.empty(len(x))
    xs = x[o]
    # mid-ranks for ties
    st = np.flatnonzero(np.r_[True, xs[1:] != xs[:-1]])
    en = np.r_[st[1:], len(xs)]
    for a, b in zip(st, en):
        rk[o[a:b]] = (a + b - 1) / 2 + 1
    n1, n0 = y.sum(), (~y).sum()
    return float((rk[y].sum() - n1 * (n1 + 1) / 2) / (n1 * n0))


def table(src, dst):
    z = np.load(src, allow_pickle=False)
    feats = z["feats"].tolist()
    F = {f: z["F"][:, i].astype(np.float64) for i, f in enumerate(feats)}
    P = dict(F)
    P["refill=min(add10,fill10)"] = np.minimum(F["add10_P"], F["fill10_P"])
    P["blink=min(add10,canc10)"] = np.minimum(F["add10_P"], F["canc10_P"])
    P["cancel_share=canc10/(canc10+fill10)"] = F["canc10_P"] / (F["canc10_P"] + F["fill10_P"] + 1e-9)
    P["wall_usd"] = z["zl"].astype(np.float64)
    P["model_score"] = z["s"].astype(np.float64)
    order = ["refill=min(add10,fill10)", "fill10_P", "blink=min(add10,canc10)", "canc10_P", "cancel_share=canc10/(canc10+fill10)", "add10_P",
             "age_s", "rows3_rel", "oppwall50_r", "opp10_norm", "nwalls_same50", "imb1", "tow_burst", "P_norm", "wall_usd", "model_score"]
    yr = np.array([d[:4] for d in z["day"].tolist()])
    row, cov, cell, net, gone = z["row"], z["cov"], z["cell"], z["net"], z["gone"]
    L = ["# H-369 — descriptive proxy check on the TK-977 entries (not a prereg read)", "",
         f"Entries with the wall left >= 12 500 $ at the decision, per signal (no one-position filter): {len(row)}; frame not matched: {int(z['miss'].sum())}.",
         "Net bps after 7,0 bps (taker + taker), 2 500 $, 4 ms. Bins: zero / terciles of the positive values, cuts from both years pooled.", ""]
    SPEC = [("E (model fire, with the eaters)", 0, 0, "eaten <= 2 s", lambda m: cell[m] == 0),
            ("K (never-wrong eat, look-ahead)", 5, 0, "net > 0", None),
            ("Bc (bounce, held 5 min)", 2, 3, "wall standing at the exit", lambda m: ~gone[m, 3]),
            ("Bc (bounce, held 60 s)", 2, 2, "wall standing at the exit", lambda m: ~gone[m, 2])]
    for cv, cvn in ((True, "covered"), (False, "uncovered")):
        for name, ri, hi, evn, evf in SPEC:
            L += [f"## {name} · {cvn}", ""]
            base = (row == ri) & (cov == cv) & np.isfinite(net[:, hi])
            L += ["| year | n | coin-days | " + evn + ", of 100 | net bps | net > 0, of 100 | stops (< −15) of 100 |", "|---|---|---|---|---|---|---|"]
            for y in ("2025", "2026"):
                m = base & (yr == y)
                if not m.any():
                    continue
                ev = evf(m) if evf else net[m, hi] > 0
                nd = len(set(zip(z["sym"][m].tolist(), z["day"][m].tolist())))
                L.append(f"| {y} | {m.sum()} | {nd} | {100 * ev.mean():.0f} | {net[m, hi].mean():+.1f} | {100 * (net[m, hi] > 0).mean():.0f} | {100 * (net[m, hi] < -15).mean():.0f} |")
            L += ["", "| proxy | AUC event 2025 / 2026 | AUC net > 0 2025 / 2026 | bins (2025): n · event of 100 · net | bins (2026): n · event of 100 · net |", "|---|---|---|---|---|"]
            for pn in order:
                x = P[pn]
                okx = base & np.isfinite(x)
                pos = x[okx & (x > 0)]
                if len(pos) < 30:
                    continue
                c1, c2 = np.quantile(pos, [1 / 3, 2 / 3])
                b = np.where(x <= 0, 0, np.where(x <= c1, 1, np.where(x <= c2, 2, 3)))
                cells, aucs_e, aucs_n = [], [], []
                for y in ("2025", "2026"):
                    m = okx & (yr == y)
                    ev = np.zeros(len(row), bool)
                    ev[m] = evf(m) if evf else net[m, hi] > 0
                    aucs_e.append(auc(x[m], ev[m]))
                    aucs_n.append(auc(x[m], net[m, hi] > 0))
                    parts = []
                    for bi in range(4):
                        mm = m & (b == bi)
                        parts.append(f"{mm.sum()} · {100 * ev[mm].mean():.0f} · {net[mm, hi].mean():+.1f}" if mm.sum() >= 20 else f"{mm.sum()} · — · —")
                    cells.append(" ‖ ".join(parts))
                L.append(f"| {pn} (cuts {c1:.3g}, {c2:.3g}) | {aucs_e[0]:.2f} / {aucs_e[1]:.2f} | {aucs_n[0]:.2f} / {aucs_n[1]:.2f} | {cells[0]} | {cells[1]} |")
            L.append("")
    open(dst, "w").write("\n".join(L) + "\n")
    print("\n".join(L[:6]))


if __name__ == "__main__":
    if sys.argv[1] == "collect":
        collect(sys.argv[2], sys.argv[3], sys.argv[4], int(sys.argv[5]) if len(sys.argv) > 5 else 3)
    else:
        table(sys.argv[2], sys.argv[3])
