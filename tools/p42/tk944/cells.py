#!/usr/bin/env python3
"""TK-944 (PS-1214): coin-character measures as SKIP filters and SIZE levers on K5N / K0, selection in one year → confirmation in the other.

  python3 cells.py <features.csv> <out dir> [nshuf=200]

Writes <out>/cells.csv (every cell × year), <out>/confirm.csv (top-10 per track, base, direction with P1–P3), <out>/null.csv, <out>/both.csv.
Skip = removal of matched trades; size = linear in pnl, budget-neutral (mean size 1 per year). Money = rows pnl (500 $, lev 5).
"""
import collections
import csv
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from feat import COLS  # noqa: E402

BASES = ("K5N", "K0")
YEARS = ("2025", "2026")
QS = (0.1, 0.2, 0.3)
NR = 2000
SEED = 944
RANK = os.environ.get("TK944_RANK") == "1"     # PS-1216 (a): causal 180-day rolling rank


def load(p):
    T = collections.defaultdict(list)
    for r in csv.DictReader(open(p)):
        x = dict(year=r["year"], base=r["base"], sym=r["sym"], sig=int(r["sig"]), ext=int(r["ext"]), day=r["day"], kind=r["kind"], pnl=float(r["pnl"]))
        x["v"] = np.array([float(r[c]) if r[c] != "" else np.nan for c in COLS])
        T[(x["base"], x["year"])].append(x)
    if RANK:
        for b in {k[0] for k in T}:
            tr = sorted(T[(b, "2025")] + T[(b, "2026")], key=lambda e: e["sig"])
            sig = np.array([e["sig"] for e in tr])
            X = np.stack([e["v"] for e in tr])
            R = np.full(X.shape, np.nan)
            for i in range(len(tr)):
                a = np.searchsorted(sig, sig[i] - 180 * 86400000)
                P = X[a:i]
                for j in range(X.shape[1]):
                    if not np.isfinite(X[i, j]):
                        continue
                    pj = P[:, j]
                    pj = pj[np.isfinite(pj)]
                    if len(pj) >= 30:
                        R[i, j] = (np.sum(pj < X[i, j]) + 0.5 * np.sum(pj == X[i, j])) / len(pj)
            for i, e in enumerate(tr):
                e["v"] = R[i]
    D = {}
    for k, tr in T.items():
        tr.sort(key=lambda e: (e["ext"], e["sym"]))
        D[k] = dict(tr=tr, pnl=np.array([e["pnl"] for e in tr]), stop=np.array([e["kind"] == "stop" for e in tr]),
                    X=np.stack([e["v"] for e in tr]), sym=np.array([e["sym"] for e in tr]))
        D[k]["small"] = (~D[k]["stop"]) & (D[k]["pnl"] <= 0)
        D[k]["win"] = D[k]["pnl"] > 0
    return D


def cell_defs(Xsel):
    """Cells from the selection year's distribution: list of (name, col, kind, params)."""
    out = []
    for j, c in enumerate(COLS):
        x = Xsel[:, j]
        x = x[np.isfinite(x)]
        if len(x) < 30 or np.nanstd(x) == 0:
            continue
        qf = (lambda v: v) if RANK else (lambda v: float(np.quantile(x, v)))
        for q in QS:
            out.append((f"{c}|skip_top{int(q * 100)}", j, "top", qf(1 - q)))
            out.append((f"{c}|skip_bot{int(q * 100)}", j, "bot", qf(q)))
        t33, t67 = qf(1 / 3), qf(2 / 3)
        out.append((f"{c}|size_hi", j, "szhi", (t33, t67)))
        out.append((f"{c}|size_lo", j, "szlo", (t33, t67)))
    return out


def apply(defs, X):
    """→ skip mask matrix (cells × trades) for skip cells, size matrix for size cells."""
    M, Z = [], []
    for name, j, kind, p in defs:
        x = X[:, j]
        f = np.isfinite(x)
        if kind == "top":
            M.append(f & (x >= p))
        elif kind == "bot":
            M.append(f & (x <= p))
        else:
            t33, t67 = p
            s = np.ones(len(x))
            hi, lo = f & (x >= t67), f & (x <= t33)
            if kind == "szhi":
                s[hi], s[lo] = 1.5, 0.5
            else:
                s[hi], s[lo] = 0.5, 1.5
            s = s / s.mean()
            Z.append(s)
    return np.array(M), np.array(Z)


def dd(p):
    eq = np.concatenate([[0.0], np.cumsum(p)])
    return float(np.max(np.maximum.accumulate(eq) - eq))


def jacc(a, b):
    u = (a | b).sum()
    return (a & b).sum() / u if u else 0.0


def topcoin_v(sym, contrib):
    """V after removing the coin with the largest positive contribution."""
    by = collections.defaultdict(float)
    for s, v in zip(sym, contrib):
        by[s] += v
    return sum(by.values()) - max(max(by.values()), 0.0)


class Rand:
    def __init__(self, d, seed):
        self.d = d
        self.rng = np.random.default_rng(seed)
        self.cache = {}

    def skip(self, k):
        if k not in self.cache:
            n = len(self.d["pnl"])
            idx = np.argsort(self.rng.random((NR, n)), axis=1)[:, :k]
            V = -self.d["pnl"][idx].sum(axis=1)
            L = (self.d["stop"][idx] | self.d["small"][idx]).sum(axis=1)
            self.cache[k] = (np.quantile(V, 0.95), np.quantile(L, 0.95), V)
        return self.cache[k]


def select_skip(M, pnl, stop, small, track, n10=10):
    n = M.shape[1]
    k = M.sum(1)
    sc = (M & stop).sum(1)
    V = -(M * pnl).sum(1)
    elig = (k >= 10) & (sc >= 3) & (k <= 0.3 * n)
    if track == "money":
        key = np.where(elig, V, -np.inf)
    else:
        lc = (M & (stop | small)).sum(1)
        key = np.where(elig, lc / np.maximum(k, 1) + 1e-6 * V, -np.inf)
    order = np.argsort(-key)
    kept = []
    for i in order:
        if not np.isfinite(key[i]) or len(kept) == n10:
            break
        if all(jacc(M[i], M[j]) < 0.7 for j in kept):
            kept.append(i)
    return kept


def confirm_skip(m, d, R, track):
    k = int(m.sum())
    st = int((m & d["stop"]).sum())
    sm = int((m & d["small"]).sum())
    V = float(-(d["pnl"][m]).sum())
    n = len(m)
    enr = (st / max(d["stop"].sum(), 1)) / (k / n) if k else 0.0
    out = dict(k=k, stops=st, small=sm, wins=int((m & d["win"]).sum()), V=V, enr=enr)
    if k == 0:
        out.update(P1=False, P2=False, P3=False, L=False, works=False)
        return out
    q95, l95, _ = R.skip(k)
    v3 = topcoin_v(d["sym"][m], -d["pnl"][m])
    exp_st = d["stop"].sum() * k / n
    out.update(P1=V > 0 and st >= 2 and enr >= 1.5, P2=V >= q95, P3=v3 > 0, V3=v3, q95=q95,
               L=(st + sm) >= l95 and st >= exp_st, l95=l95, exp_st=exp_st)
    out["works"] = out["P1"] and out["P2"] and out["P3"]
    return out


def confirm_size(s, d, rng, base_dd):
    p = d["pnl"]
    V = float(((s - 1) * p).sum())
    perm = np.array([((rng.permutation(s) - 1) * p).sum() for _ in range(NR)])
    v3 = topcoin_v(d["sym"], (s - 1) * p)
    ddv = dd(s * p)
    out = dict(V=V, q95=float(np.quantile(perm, 0.95)), V3=v3, dd=ddv, base_dd=base_dd)
    out.update(P1=V > 0, P2=V >= out["q95"], P3=v3 > 0, DD=ddv <= 1.2 * base_dd)
    out["works"] = out["P1"] and out["P2"] and out["P3"] and out["DD"]
    return out


def main():
    fp, od = sys.argv[1], sys.argv[2]
    nshuf = int(sys.argv[3]) if len(sys.argv) > 3 else 200
    os.makedirs(od, exist_ok=True)
    D = load(fp)
    rows_c, rows_conf, rows_null = [], [], []
    for b in BASES:
        for ys, yc in (("2025", "2026"), ("2026", "2025")):
            ds, dc = D[(b, ys)], D[(b, yc)]
            defs = cell_defs(ds["X"])
            sk = [x for x in defs if x[2] in ("top", "bot")]
            sz = [x for x in defs if x[2] in ("szhi", "szlo")]
            Ms, Zs = apply(defs, ds["X"])
            Mc, Zc = apply(defs, dc["X"])
            Rc = Rand(dc, SEED)
            rng = np.random.default_rng(SEED)
            # every cell, both years
            for i, x in enumerate(sk):
                for yr, M, d in ((ys, Ms, ds), (yc, Mc, dc)):
                    m = M[i]
                    rows_c.append(dict(base=b, sel=ys, year=yr, cell=x[0], k=int(m.sum()), stops=int((m & d["stop"]).sum()),
                                       small=int((m & d["small"]).sum()), wins=int((m & d["win"]).sum()), V=round(float(-d["pnl"][m].sum()), 2)))
            for i, x in enumerate(sz):
                for yr, Z, d in ((ys, Zs, ds), (yc, Zc, dc)):
                    rows_c.append(dict(base=b, sel=ys, year=yr, cell=x[0], k="", stops="", small="", wins="",
                                       V=round(float(((Z[i] - 1) * d["pnl"]).sum()), 2)))
            # skip tracks
            for track in ("money", "loss"):
                kept = select_skip(Ms, ds["pnl"], ds["stop"], ds["small"], track)
                for rk, i in enumerate(kept):
                    m = Ms[i]
                    sel = dict(k=int(m.sum()), stops=int((m & ds["stop"]).sum()), small=int((m & ds["small"]).sum()), V=float(-ds["pnl"][m].sum()))
                    c = confirm_skip(Mc[i], dc, Rc, track)
                    rows_conf.append(dict(base=b, sel=ys, conf=yc, track=track, rank=rk + 1, cell=sk[i][0], thr=sk[i][3],
                                          **{f"s_{a}": v for a, v in sel.items()}, **{f"c_{a}": v for a, v in c.items()}))
            # size track
            Vs = ((Zs - 1) * ds["pnl"]).sum(1)
            seen, kept = set(), []
            for i in np.argsort(-Vs):
                meas = sz[i][0].split("|")[0].rsplit("_", 1)[0]
                if meas in seen:
                    continue
                seen.add(meas)
                kept.append(i)
                if len(kept) == 10:
                    break
            bdd = dd(dc["pnl"])
            for rk, i in enumerate(kept):
                c = confirm_size(Zc[i], dc, rng, bdd)
                rows_conf.append(dict(base=b, sel=ys, conf=yc, track="size", rank=rk + 1, cell=sz[i][0], thr=str(sz[i][3]),
                                      s_V=float(Vs[i]), **{f"c_{a}": v for a, v in c.items()}))
            # global null for the skip-money track
            real = sum(1 for r in rows_conf if r["base"] == b and r["sel"] == ys and r["track"] == "money" and r["c_works"])
            nrng = np.random.default_rng(9441)
            cnts = []
            for s_ in range(nshuf):
                ps, pc = nrng.permutation(len(ds["pnl"])), nrng.permutation(len(dc["pnl"]))
                dss = dict(pnl=ds["pnl"][ps], stop=ds["stop"][ps], small=ds["small"][ps], sym=ds["sym"][ps])
                dcs = dict(pnl=dc["pnl"][pc], stop=dc["stop"][pc], small=dc["small"][pc], win=dc["win"][pc], sym=dc["sym"][pc])
                kept = select_skip(Ms, dss["pnl"], dss["stop"], dss["small"], "money")
                cnts.append(sum(confirm_skip(Mc[i], dcs, Rc, "money")["works"] for i in kept))
            cnts = np.array(cnts)
            rows_null.append(dict(base=b, sel=ys, real=real, null_mean=float(cnts.mean()), null_p95=float(np.quantile(cnts, 0.95)),
                                  P=float(np.mean(cnts >= real)) if real else 1.0))
            print(b, ys, "done", real, cnts.mean(), flush=True)
    # both years used: thresholds pooled over both years
    rows_both = []
    for b in BASES:
        defs = {y: [x for x in cell_defs(D[(b, y)]["X"]) if x[2] in ("top", "bot")] for y in YEARS}
        common = set(x[0] for x in defs["2025"]) & set(x[0] for x in defs["2026"])
        defs = {y: [x for x in defs[y] if x[0] in common] for y in YEARS}
        names = [x[0] for x in defs["2025"]]
        assert names == [x[0] for x in defs["2026"]]
        Ms = {y: apply(defs[y], D[(b, y)]["X"])[0] for y in YEARS}
        RR = {y: Rand(D[(b, y)], SEED + 1) for y in YEARS}
        for i, nm in enumerate(names):
            st = {}
            for y in YEARS:
                d, m = D[(b, y)], Ms[y][i]
                k = int(m.sum())
                s = int((m & d["stop"]).sum())
                V = float(-d["pnl"][m].sum())
                enr = (s / max(d["stop"].sum(), 1)) / (k / len(m)) if k else 0
                q95, l95, _ = RR[y].skip(k) if k else (0, 0, None)
                st[y] = dict(k=k, stops=s, small=int((m & d["small"]).sum()), wins=int((m & d["win"]).sum()), V=round(V, 2), enr=round(enr, 2),
                             pctV=float(np.mean(RR[y].skip(k)[2] < V)) if k else 0, lossok=k > 0 and (s + int((m & d["small"]).sum())) >= l95)
            money = all(st[y]["V"] > 0 for y in YEARS)
            loss = all(st[y]["lossok"] for y in YEARS)
            if money or loss:
                rows_both.append(dict(base=b, cell=nm, money=money, loss=loss, minV=min(st[y]["V"] for y in YEARS),
                                      **{f"{y}_{a}": v for y in YEARS for a, v in st[y].items()}))
    rows_both.sort(key=lambda r: -r["minV"])
    for name, rows in (("cells", rows_c), ("confirm", rows_conf), ("null", rows_null), ("both", rows_both)):
        if not rows:
            open(f"{od}/{name}.csv", "w").close()
            continue
        keys = list(dict.fromkeys(k for r in rows for k in r))
        with open(f"{od}/{name}.csv", "w", newline="") as f:
            w = csv.DictWriter(f, keys)
            w.writeheader()
            w.writerows(rows)


if __name__ == "__main__":
    main()
