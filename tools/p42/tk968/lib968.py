#!/usr/bin/env python3
"""TK-968 shared: load the feature pass (feat.py) into one frame table, the 24 TK-935 shape flags per frame, families, LightGBM cross-year
fits (PS-1267 params), AUC with ties, setup-level bootstrap CIs (weighted Mann-Whitney, one sort per score vector)."""
import csv
import json
import os

import numpy as np

DAY = 86_400_000
PARAMS = dict(objective="binary", num_leaves=7, max_depth=3, learning_rate=0.03, bagging_fraction=0.8, bagging_freq=1, feature_fraction=0.7,
              lambda_l2=1.0, is_unbalance=True, seed=968, verbose=-1, num_threads=6)
TREES = 100
SHAPES = ["S1", "S2", "S3", "S4", "S5", "S6", "S7", "S8", "S9", "S10", "S11", "S12", "S13", "S14", "S15", "S16", "S17", "S18", "S19",
          "S1m", "S2m", "S3m", "S4m", "S5m"]
SHAPE_NAMES = {"S1": "thick bids between price and L", "S2": "bid wall under the price, above L", "S3": "asks stacking onto the price",
               "S4": "thin gap under L", "S5": "ask wall within 100 bps above", "S6": "bids under L pulled (30 s)", "S7": "taker-sell burst (10 s)",
               "S8": "sells absorbed at the best bid", "S9": "blinking bids", "S10": "blinking asks", "S11": "iceberg refill on bids",
               "S12": "iceberg refill on asks", "S13": "ask ladder (layering)", "S14": "bid ladder (layering)", "S15": "update-rate surge (stuffing)",
               "S16": "ask-heavy top of book", "S17": "bid-heavy top of book", "S18": "quiet tape", "S19": "bids near the price pulled > added",
               "S1m": "thick bids, mean unit", "S2m": "bid wall, mean unit", "S3m": "asks stacking, mean unit", "S4m": "thin gap under L, mean unit",
               "S5m": "ask wall above, mean unit"}
BLINK_B, BLINK_A, QUIET = 0.0357, 0.0440, 36.2  # TK-935 outcome-blind pooled cuts (shapes.md)


class Frames:
    """all frames of the feature pass: X (n, F) float32 = park 129 + extra 7 + TK-950 28 + 24 shape flags; tau; s = setup row; bad."""

    def __init__(self, d):
        self.d = d
        info = [json.loads(l) for l in open(f"{d}/info.jsonl")]
        self.err = [r for r in info if "err" in r]
        self.S = sorted([r for r in info if "err" not in r], key=lambda r: r["i"])
        fe = list(csv.DictReader(open(f"{d}/features.tsv"), delimiter="\t"))
        self.names = [r["name"] for r in fe] + SHAPES
        self.fam = {r["name"]: r["family"] for r in fe}
        for s in SHAPES:
            self.fam[s] = "shapes"
        cache = f"{d}/frames.npz"
        if os.path.exists(cache):
            z = np.load(cache)
            self.X, self.tau, self.s, self.bad = z["X"], z["tau"], z["s"], z["bad"]
        else:
            Xs, Ts, Ss, Bs = [], [], [], []
            for j, r in enumerate(self.S):
                z = np.load(f"{d}/f/{r['i']}.npz")
                Xs.append(np.hstack([z["X"], z["XE"], z["X9"]]))
                Ts.append(z["tau"])
                Ss.append(np.full(len(z["tau"]), j, np.int32))
                Bs.append(z["bad"])
            X = np.concatenate(Xs)
            self.tau, self.s, self.bad = np.concatenate(Ts), np.concatenate(Ss), np.concatenate(Bs)
            self.X = np.hstack([X, self._flags(X, [r["name"] for r in fe])]).astype(np.float32)
            np.savez(cache, X=self.X, tau=self.tau, s=self.s, bad=self.bad)
        self.ix = {n: i for i, n in enumerate(self.names)}
        self.start = np.searchsorted(self.s, np.arange(len(self.S) + 1))
        for r in self.S:
            r["yr"], r["mo"] = r["day"][:4], r["day"][:7]
            r["t"] = int(r["t"])
            r["exit"] = int(r["exit"]) if r.get("exit") else None

    @staticmethod
    def _flags(X, names):
        c = {n: X[:, i].astype(np.float64) for i, n in enumerate(names)}
        nn = lambda v, d: np.nan_to_num(v, nan=d)  # noqa: E731
        F = np.full((len(X), len(SHAPES)), np.nan)
        put = lambda k, v, ok: F.__setitem__((slice(None), SHAPES.index(k)), np.where(ok, v.astype(float), np.nan))  # noqa: E731
        fin = np.isfinite
        put("S1", c["zb_n"] >= 2, fin(c["zb_n"]))
        put("S2", (nn(c["wb_r"], 0) >= 5) & (nn(c["wb_bps"], 1e9) <= 15), fin(c["zb_n"]))
        put("S3", (nn(c["za_g30"], 0) >= 1.5) & (nn(c["za_n"], 0) >= 1.5), fin(c["za_g30"]) & fin(c["za_n"]))
        put("S4", c["zu_n"] <= 0.5, fin(c["zu_n"]))
        put("S5", (nn(c["amax_r"], 0) >= 10) & (nn(c["amax_bps"], 1e9) <= 100), fin(c["amax_r"]))
        put("S6", c["zu_g30"] <= 0.5, fin(c["zu_g30"]))
        put("S7", c["s7"] >= 0.5, fin(c["s7"]))
        put("S8", (nn(c["absorb10"], 0) >= 0.7) & (c["sell_vs_buy10"] >= 0.5), fin(c["absorb10"]))
        put("S9", c["blink_bids"] >= BLINK_B, fin(c["blink_bids"]))
        put("S10", c["blink_asks"] >= BLINK_A, fin(c["blink_asks"]))
        put("S11", c["refill_bids"] >= 0.5, fin(c["refill_bids"]))
        put("S12", c["refill_asks"] >= 0.5, fin(c["refill_asks"]))
        put("S13", c["ladder_a30"] >= 1, fin(c["ladder_a30"]))
        put("S14", c["ladder_b30"] >= 1, fin(c["ladder_b30"]))
        put("S15", c["rate_ratio"] >= 3, fin(c["rate_ratio"]))
        put("S16", c["imb1_10"] <= -0.5, fin(c["imb1_10"]))
        put("S17", c["imb1_10"] >= 0.5, fin(c["imb1_10"]))
        put("S18", c["sell60"] + c["buy60"] <= QUIET, fin(c["sell60"]))
        put("S19", c["bid_cancel_add"] >= 1.2, fin(c["bid_cancel_add"]))
        put("S1m", c["zb_m"] >= 2, fin(c["zb_m"]))
        put("S2m", (nn(c["wbm_r"], 0) >= 5) & (nn(c["wbm_bps"], 1e9) <= 15), fin(c["zb_m"]))
        put("S3m", (nn(c["za_g30"], 0) >= 1.5) & (nn(c["za_m"], 0) >= 1.5), fin(c["za_g30"]) & fin(c["za_m"]))
        put("S4m", c["zu_m"] <= 0.5, fin(c["zu_m"]))
        put("S5m", (nn(c["amm_r"], 0) >= 10) & (nn(c["amm_bps"], 1e9) <= 100), fin(c["amm_r"]))
        return F

    def rows(self, j):
        return np.arange(self.start[j], self.start[j + 1])

    def at(self, j, t):
        """the last good frame with τ <= t of setup j, -1 none."""
        a, b = self.start[j], self.start[j + 1]
        k = a + int(np.searchsorted(self.tau[a:b], t, "right")) - 1
        while k >= a and self.bad[k]:
            k -= 1
        return k if k >= a else -1

    def cols(self, fams):
        """column indices of a feature set: 'T' TK-950, 'N' T + depth + tape, 'A' all, 'A-liq', 'T+<family>', '<family>'."""
        tk = [i for i, n in enumerate(self.names) if self.fam[n] == "tk950"]
        if fams == "T":
            return tk
        if fams == "N":
            return tk + [i for i, n in enumerate(self.names) if self.fam[n] in ("depth", "tape")]
        if fams == "A":
            return list(range(len(self.names)))
        if fams == "A-liq":
            return [i for i, n in enumerate(self.names) if self.fam[n] != "liq"]
        if fams.startswith("T+"):
            return tk + [i for i, n in enumerate(self.names) if self.fam[n] == fams[2:]]
        return [i for i, n in enumerate(self.names) if self.fam[n] == fams]

    def families(self):
        return sorted({f for f in self.fam.values() if f != "tk950"})


def auc(y, p, w=None):
    """Mann-Whitney AUC with ties (average rank); w = optional frame weights."""
    y = np.asarray(y, bool)
    p = np.asarray(p, float)
    if w is None:
        w = np.ones(len(y))
    ok = np.isfinite(p)
    y, p, w = y[ok], p[ok], w[ok]
    W1, W0 = w[y].sum(), w[~y].sum()
    if W1 == 0 or W0 == 0:
        return np.nan
    u, inv = np.unique(p, return_inverse=True)
    g1 = np.bincount(inv, w * y, len(u))
    g0 = np.bincount(inv, w * ~y, len(u))
    below0 = np.concatenate([[0.0], np.cumsum(g0)[:-1]])
    return float((g1 * (below0 + 0.5 * g0)).sum() / (W1 * W0))


class Boot:
    """setup-level bootstrap of AUC: weights = multiplicity of each setup in the draw; one unique / inverse per score vector."""

    def __init__(self, y, p, grp, draws=2000, seed=968):
        y = np.asarray(y, bool)
        p = np.asarray(p, float)
        ok = np.isfinite(p)
        self.y, self.p, self.g = y[ok], p[ok], np.asarray(grp)[ok]
        ug, self.gi = np.unique(self.g, return_inverse=True)
        self.ng = len(ug)
        self.u, self.inv = np.unique(self.p, return_inverse=True)
        self.draws, self.rng = draws, np.random.default_rng(seed)

    def ci(self, lo=2.5, hi=97.5):
        if self.ng < 3 or self.y.all() or not self.y.any():
            return np.nan, np.nan
        vals = []
        for _ in range(self.draws):
            m = np.bincount(self.rng.integers(0, self.ng, self.ng), minlength=self.ng)
            w = m[self.gi].astype(float)
            W1, W0 = (w * self.y).sum(), (w * ~self.y).sum()
            if W1 == 0 or W0 == 0:
                continue
            g1 = np.bincount(self.inv, w * self.y, len(self.u))
            g0 = np.bincount(self.inv, w * ~self.y, len(self.u))
            below0 = np.concatenate([[0.0], np.cumsum(g0)[:-1]])
            vals.append((g1 * (below0 + 0.5 * g0)).sum() / (W1 * W0))
        return (float(np.percentile(vals, lo)), float(np.percentile(vals, hi))) if vals else (np.nan, np.nan)


def fit(X, y, order, qs=(2, 5, 10)):
    """LightGBM on the training rows (PS-1267: min_child_samples = max(15, 1 % of rows)); θ_q from a time-ordered inner 75 / 25 hold-out.
    order = the rows' time (ms). -> (booster, {q: θ})."""
    import lightgbm as lgb
    prm = dict(PARAMS, min_child_samples=max(15, int(0.01 * len(y))))
    o = np.argsort(order, kind="stable")
    cut = int(len(o) * 0.75)
    inner = lgb.train(prm, lgb.Dataset(X[o[:cut]], y[o[:cut]].astype(float)), num_boost_round=TREES)
    ph = inner.predict(X[o[cut:]])
    th = {q: float(np.quantile(ph, 1 - q / 100)) for q in qs}
    b = lgb.train(prm, lgb.Dataset(X, y.astype(float)), num_boost_round=TREES)
    return b, th


def f2(x):
    return "—" if x is None or not np.isfinite(x) else f"{x:.2f}".replace(".", ",").replace("-", "−")


def f3(x):
    return "—" if x is None or not np.isfinite(x) else f"{x:.3f}".replace(".", ",").replace("-", "−")
