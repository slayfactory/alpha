#!/usr/bin/env python3
"""TK-968 shared: load the feature pass (feat.py) into one frame table, the 24 TK-935 shape flags per frame, families, LightGBM cross-year
fits (PS-1267 params), AUC with ties, setup-level bootstrap CIs (weighted Mann-Whitney, one sort per score vector)."""
import csv
import json
import os

import numpy as np

DAY = 86_400_000
PARAMS = dict(objective="binary", num_leaves=7, max_depth=3, learning_rate=0.03, bagging_fraction=0.8, bagging_freq=1, feature_fraction=0.7,
              lambda_l2=1.0, is_unbalance=True, seed=968, verbose=-1, num_threads=4)
TREES = 100
MIN_CHILD_OF, MIN_CHILD_FRAC = "rows", 0.01  # PS-1267: min_child_samples = max(15, 1 % of the training rows)
SHAPES = ["S1", "S2", "S3", "S4", "S5", "S6", "S7", "S8", "S9", "S10", "S11", "S12", "S13", "S14", "S15", "S16", "S17", "S18", "S19",
          "S1m", "S2m", "S3m", "S4m", "S5m"]
SHAPE_NAMES = {"S1": "thick bids between price and L", "S2": "bid wall under the price, above L", "S3": "asks stacking onto the price",
               "S4": "thin gap under L", "S5": "ask wall within 100 bps above", "S6": "bids under L pulled (30 s)", "S7": "taker-sell burst (10 s)",
               "S8": "sells absorbed at the best bid", "S9": "blinking bids", "S10": "blinking asks", "S11": "iceberg refill on bids",
               "S12": "iceberg refill on asks", "S13": "ask ladder (layering)", "S14": "bid ladder (layering)", "S15": "update-rate surge (stuffing)",
               "S16": "ask-heavy top of book", "S17": "bid-heavy top of book", "S18": "quiet tape", "S19": "bids near the price pulled > added",
               "S1m": "thick bids, mean unit", "S2m": "bid wall, mean unit", "S3m": "asks stacking, mean unit", "S4m": "thin gap under L, mean unit",
               "S5m": "ask wall above, mean unit"}
BLINK_B, BLINK_A, QUIET = 0.0357, 0.0440, 36.2  # TK-935 outcome-blind pooled cuts (shapes.md): top 25 % / top 25 % / bottom 25 % over all events
# PS amendment 2 (critic FIX 2): the TK-955 row stream has ≈ 8 % fewer book rows than TK-930's (no raw rows outside the ±1,5 % view, no
# no-change rows) -> blink shares ×≈ 1,09; the three cuts are recomputed by the TK-935 rule (same percentiles, all setups at the signal frame,
# outcome-blind) on this data; the fixed TK-935 cuts are reported beside.
DROP_W = {"y06", "y07"}  # PS amendment 2 item 12 (В-266): engine windows whose warm-up starts before 28.06.2025
CUT_Q = {"blink_bids": 75, "blink_asks": 75, "quiet": 25}


class Frames:
    """all frames of the feature pass: X (n, F) float32 = park 129 + extra 7 + TK-950 28 + 24 shape flags; tau; s = setup row; bad."""

    def __init__(self, d, cuts=None):
        """cuts = {blink_bids, blink_asks, quiet} given (TK-968 968-A: the warm replay of the exact windows takes the STORED cuts, so a flag
        flip is the book's, not the cuts'); None = the TK-935 rule on these setups."""
        self.d = d
        info = [json.loads(l) for l in open(f"{d}/info.jsonl")]
        self.err = [r for r in info if "err" in r]  # error records carry no window: y06 / y07 errors included
        self.dropped = [r for r in info if r.get("w") in DROP_W]
        self.S = sorted([r for r in info if "err" not in r and r.get("w") not in DROP_W], key=lambda r: r["i"])
        fe = list(csv.DictReader(open(f"{d}/features.tsv"), delimiter="\t"))
        self.names = [r["name"] for r in fe] + SHAPES
        self.fam = {r["name"]: r["family"] for r in fe}
        for s in SHAPES:
            self.fam[s] = "shapes"
        cache = f"{d}/frames.npz"
        if os.path.exists(cache):
            z = np.load(cache)
            self.X, self.tau, self.s, self.bad = z["X"], z["tau"], z["s"], z["bad"]
            self.cuts = dict(zip(("blink_bids", "blink_asks", "quiet"), z["cuts"].tolist()))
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
            fn = [r["name"] for r in fe]
            self.cuts = cuts if cuts is not None else self._cuts(X, fn)
            self.X = np.hstack([X, self._flags(X, fn, self.cuts)]).astype(np.float32)
            np.savez(cache, X=self.X, tau=self.tau, s=self.s, bad=self.bad, cuts=np.array([self.cuts[k] for k in ("blink_bids", "blink_asks", "quiet")]))
        if os.environ.get("TK968_NO_K"):  # PS amendment 2 item 1: sensitivity run without the k > 1 setups (cuts / flags as in the full run)
            keep = np.array([int(r.get("k") or 1) == 1 for r in self.S])
            new = np.cumsum(keep) - 1
            m = keep[self.s]
            self.X, self.tau, self.bad, self.s = self.X[m], self.tau[m], self.bad[m], new[self.s[m]].astype(np.int32)
            self.S = [r for r, k in zip(self.S, keep) if k]
        # Fable 968-B: TK-955 window format per setup (annot.py): exact = snapshot-anchored, wu = warm-up age at the signal, minutes
        self.exact = np.array([bool(r.get("exact")) for r in self.S])
        self.wu = np.array([float(r["wu_min"]) if r.get("wu_min") is not None else np.nan for r in self.S])
        self.ix = {n: i for i, n in enumerate(self.names)}
        self.start = np.searchsorted(self.s, np.arange(len(self.S) + 1))
        for r in self.S:
            r["yr"], r["mo"] = r["day"][:4], r["day"][:7]
            r["t"] = int(r["t"])
            r["exit"] = int(r["exit"]) if r.get("exit") else None

    def _cuts(self, X, names):
        """the TK-935 cut rule on this data: percentile CUT_Q over all setups at the signal frame (last good frame τ <= t), outcome-blind."""
        start = np.searchsorted(self.s, np.arange(len(self.S) + 1))
        k = []
        for j, r in enumerate(self.S):
            a, b = start[j], start[j + 1]
            i = a + int(np.searchsorted(self.tau[a:b], int(r["t"]), "right")) - 1
            while i >= a and self.bad[i]:
                i -= 1
            if i >= a:
                k.append(i)
        c = {n: X[k, names.index(n)].astype(float) for n in ("blink_bids", "blink_asks", "sell60", "buy60")}
        return {"blink_bids": float(np.nanpercentile(c["blink_bids"], CUT_Q["blink_bids"])),
                "blink_asks": float(np.nanpercentile(c["blink_asks"], CUT_Q["blink_asks"])),
                "quiet": float(np.nanpercentile(c["sell60"] + c["buy60"], CUT_Q["quiet"]))}

    @staticmethod
    def _flags(X, names, cuts=None):
        """24 shape flags; cuts = {blink_bids, blink_asks, quiet} (None -> the fixed TK-935 cuts)."""
        cb, ca, cq = (cuts["blink_bids"], cuts["blink_asks"], cuts["quiet"]) if cuts else (BLINK_B, BLINK_A, QUIET)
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
        put("S9", c["blink_bids"] >= cb, fin(c["blink_bids"]))
        put("S10", c["blink_asks"] >= ca, fin(c["blink_asks"]))
        put("S11", c["refill_bids"] >= 0.5, fin(c["refill_bids"]))
        put("S12", c["refill_asks"] >= 0.5, fin(c["refill_asks"]))
        put("S13", c["ladder_a30"] >= 1, fin(c["ladder_a30"]))
        put("S14", c["ladder_b30"] >= 1, fin(c["ladder_b30"]))
        put("S15", c["rate_ratio"] >= 3, fin(c["rate_ratio"]))
        put("S16", c["imb1_10"] <= -0.5, fin(c["imb1_10"]))
        put("S17", c["imb1_10"] >= 0.5, fin(c["imb1_10"]))
        put("S18", c["sell60"] + c["buy60"] <= cq, fin(c["sell60"]))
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
    """setup-level bootstrap of AUC: weights = multiplicity of each setup in the draw.

    Two bit-equal ways to the same 2 000 values (speed item 1, Fable third pass; proof: bitequal.py, all draws on a real frame-level CI):
    «ref» = one weighted Mann-Whitney per draw over all frames (one unique / inverse per score vector); «pair» = the setup-pair matrix C[g, h] =
    Σ over positive frames of setup g and negative frames of setup h of [p_pos > p_neg] + ½ [p_pos = p_neg], built once, then U(draw) = mᵀ C m with
    m = the draw's setup multiplicities. Every number on both paths is an integer or a half-integer below 2^52, so every sum is exact in float64
    in ANY order (BLAS included) and the quotient U / (W1 · W0) is the same IEEE division: the same bits. The draws come from the same RNG calls in
    the same order on both paths (also the draws skipped for W1 = 0 or W0 = 0)."""

    def __init__(self, y, p, grp, draws=2000, seed=968):
        y = np.asarray(y, bool)
        p = np.asarray(p, float)
        ok = np.isfinite(p)
        self.y, self.p, self.g = y[ok], p[ok], np.asarray(grp)[ok]
        ug, self.gi = np.unique(self.g, return_inverse=True)
        self.ng = len(ug)
        self.u, self.inv = np.unique(self.p, return_inverse=True)
        self.draws, self.rng = draws, np.random.default_rng(seed)
        self._C = None

    def ci(self, lo=2.5, hi=97.5, method=None):
        """method None = the cheaper path by the cost estimate; 'ref' / 'pair' force one (the tests)."""
        if self.ng < 3 or self.y.all() or not self.y.any():
            return np.nan, np.nan
        vals = self.values(method)
        return (float(np.percentile(vals, lo)), float(np.percentile(vals, hi))) if len(vals) else (np.nan, np.nan)

    def values(self, method=None):
        if method is None:
            method = "pair" if self._pair_cheaper() else "ref"
        return self._values_pair() if method == "pair" else self._values_ref()

    def _pair_cheaper(self):
        """cost model (s, one core, measured order of magnitude): ref = 63 ns per frame per draw; pair = matrix 12 ns × setups × smaller class + gemm."""
        n, n1 = len(self.y), int(self.y.sum())
        small = min(n1, n - n1)
        pair = 12e-9 * self.ng * small + 4e-10 * self.draws * self.ng * self.ng
        return pair < 0.7 * 63e-9 * self.draws * n

    def _values_ref(self):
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
        return vals

    def pair_matrix(self):
        """C[g, h] (see the class doc); the outer loop runs over the smaller class, the inner one over the setups of the other class."""
        if self._C is not None:
            return self._C
        ng, gi, inv, y = self.ng, self.gi, self.inv, self.y
        pos, neg = np.flatnonzero(y), np.flatnonzero(~y)
        C = np.zeros((ng, ng))
        if len(pos) <= len(neg):
            order = np.lexsort((inv[neg], gi[neg]))
            ns = neg[order]
            gs, rs = gi[ns], inv[ns]
            bounds = np.searchsorted(gs, np.arange(ng + 1))
            pr, pg = inv[pos], gi[pos]
            for h in range(ng):
                a, b = bounds[h], bounds[h + 1]
                if a == b:
                    continue
                seg = rs[a:b]
                lt, le = np.searchsorted(seg, pr, "left"), np.searchsorted(seg, pr, "right")
                C[:, h] = np.bincount(pg, lt + 0.5 * (le - lt), ng)
        else:
            order = np.lexsort((inv[pos], gi[pos]))
            ps = pos[order]
            gs, rs = gi[ps], inv[ps]
            bounds = np.searchsorted(gs, np.arange(ng + 1))
            nr, ng_ = inv[neg], gi[neg]
            for g in range(ng):
                a, b = bounds[g], bounds[g + 1]
                if a == b:
                    continue
                seg = rs[a:b]
                lt, le = np.searchsorted(seg, nr, "left"), np.searchsorted(seg, nr, "right")
                C[g, :] = np.bincount(ng_, (b - a - le) + 0.5 * (le - lt), ng)
        self._C = C
        return C

    def _values_pair(self):
        state = self.rng.bit_generator.state
        M = np.stack([np.bincount(self.rng.integers(0, self.ng, self.ng), minlength=self.ng) for _ in range(self.draws)]).astype(float)
        n1g = np.bincount(self.gi, self.y.astype(float), self.ng)
        n0g = np.bincount(self.gi, (~self.y).astype(float), self.ng)
        W1, W0 = M @ n1g, M @ n0g
        if (W1 * W0).max() >= 2.0 ** 52:  # exactness bound of the class doc; never hit at 1 M frames, kept as a guard: back to «ref» on the same draws
            self.rng.bit_generator.state = state
            return self._values_ref()
        U = ((M @ self.pair_matrix()) * M).sum(1)
        ok = (W1 != 0) & (W0 != 0)
        return list(U[ok] / (W1[ok] * W0[ok]))


def paired_diff_ci(y, p0, p1, grp, draws=2000, seed=968, lo=2.5, hi=97.5):
    """paired setup-level bootstrap of AUC(p1) − AUC(p0) on the SAME rows: the rows where either score is non-finite drop out of both; each draw
    resamples the setups once and weights both AUCs by the same multiplicities. -> (observed difference, CI low, CI high, rows)."""
    y, p0, p1, g = np.asarray(y, bool), np.asarray(p0, float), np.asarray(p1, float), np.asarray(grp)
    ok = np.isfinite(p0) & np.isfinite(p1)
    y, p0, p1, g = y[ok], p0[ok], p1[ok], g[ok]
    n = int(ok.sum())
    ug, gi = np.unique(g, return_inverse=True)
    if len(ug) < 3 or y.all() or not y.any():
        return np.nan, np.nan, np.nan, n
    d = auc(y, p1) - auc(y, p0)
    rng = np.random.default_rng(seed)
    vals = []
    for _ in range(draws):
        w = np.bincount(rng.integers(0, len(ug), len(ug)), minlength=len(ug))[gi].astype(float)
        a1, a0 = auc(y, p1, w), auc(y, p0, w)
        if np.isfinite(a1) and np.isfinite(a0):
            vals.append(a1 - a0)
    return (float(d), float(np.percentile(vals, lo)), float(np.percentile(vals, hi)), n) if vals else (float(d), np.nan, np.nan, n)


BIG_ROWS = 200_000  # coordinator 09.12 speed fix: trade / setup-level fits (< 200k rows) on one thread (OpenMP spin under load: ~6× slower)


def threads(n):
    """LightGBM threads: env TK968_LGB_THREADS; else 1 below BIG_ROWS rows, PARAMS["num_threads"] (frame-level) above."""
    e = os.environ.get("TK968_LGB_THREADS")
    return int(e) if e else (1 if n < BIG_ROWS else int(PARAMS["num_threads"]))


def holdout_idx(order):
    """positions (in the training array) of the inner hold-out of `fit`: the last 25 % of the rows by time (stable)."""
    o = np.argsort(order, kind="stable")
    return o[int(len(o) * 0.75):]


def fit(X, y, order, qs=(2, 5, 10), child_of=None, raw=False, theta=True):
    """LightGBM on the training rows (PS-1267: min_child_samples = max(15, 1 % of rows)); θ_q from a time-ordered inner 75 / 25 hold-out.
    order = the rows' time (ms). -> (booster, {q: θ}, inner booster). Fable third pass U7 / FIX 31: the inner model (75 % of the rows) is returned
    too: a threshold matched to a rule on the hold-out must be read from the inner model's scores on the 25 % it never saw
    (`holdout_idx`), not from the full model that trained on them. raw=True: θ on the raw margin (predict(raw_score=True), FIX 25), else on the
    probability. theta=False: no inner fit (th = {}, inner = None) — the booster `b` is the same bits (its own seed), the call only saves the fit."""
    import lightgbm as lgb
    if os.environ.get("TK968_CHILD_ROWS"):  # critic Q1/Q2 FIX 5: beside run with the PS-1267 rule (1 % of the training rows) for every model
        child_of = "rows"
    base = int(y.sum()) if (child_of or MIN_CHILD_OF) == "pos" else len(y)  # "pos": frame-level models (PS amendment 2 item 13)
    prm = dict(PARAMS, min_child_samples=max(15, int(MIN_CHILD_FRAC * base)))
    prm["num_threads"] = threads(len(y))
    if prm["num_threads"] > 1:
        # R1 asserts the descriptive pass bit-equal to the fires pass: a multi-thread LightGBM fit is NOT reproducible by default (float summation order:
        # two identical 4-thread fits of 300 k frames differ by up to 5e-14 on 57 % of the frames, detcheck.py). deterministic + row-wise histograms fix the
        # order (same thread count -> the same bits, 15 s vs 18 s); a computation-order flag, not a model parameter. 1-thread fits are reproducible as they are.
        prm.update(deterministic=True, force_row_wise=True)
    th, inner = {}, None
    if theta:
        o = np.argsort(order, kind="stable")
        cut = int(len(o) * 0.75)
        inner = lgb.train(prm, lgb.Dataset(X[o[:cut]], y[o[:cut]].astype(float)), num_boost_round=TREES)
        ph = inner.predict(X[o[cut:]], raw_score=raw)
        th = {q: float(np.quantile(ph, 1 - q / 100)) for q in qs}
        th.update({-q: float(np.quantile(ph, q / 100)) for q in qs})  # bottom q (the boost side, PS amendment 2)
    b = lgb.train(prm, lgb.Dataset(X, y.astype(float)), num_boost_round=TREES)
    return b, th, inner


def xw(y, p, grp, m, ex, boot=True):
    """Fable 968-B: the same AUC on the snapshot-anchored (exact) and the warm part of the mask m -> «exact a [CI] · n / warm a [CI] · n»."""
    y, p, grp = np.asarray(y, bool), np.asarray(p, float), np.asarray(grp)
    out = []
    for nm, mm in (("exact", m & ex), ("warm", m & ~ex)):
        mm = mm & np.isfinite(p)
        n, k = int(mm.sum()), int(y[mm].sum())
        if k < 3 or n - k < 3:
            out.append(f"{nm} — · {n}")
            continue
        a = f3(auc(y[mm], p[mm]))
        if boot:
            lo, hi = Boot(y[mm], p[mm], grp[mm], draws=500).ci()
            a += f" [{f3(lo)}; {f3(hi)}]"
        out.append(f"{nm} {a} · {n}")
    return " / ".join(out)


def f2(x):
    return "—" if x is None or not np.isfinite(x) else f"{x:.2f}".replace(".", ",").replace("-", "−")


def f3(x):
    return "—" if x is None or not np.isfinite(x) else f"{x:.3f}".replace(".", ",").replace("-", "−")


def _leaf_paths(booster):
    """per tree {leaf index: (leaf value, [(feature index, threshold, '≤' | '>')])} from dump_model()."""
    out = []
    for t in booster.dump_model()["tree_info"]:
        d = {}

        def walk(node, path):
            if "leaf_index" in node:
                d[node["leaf_index"]] = (float(node["leaf_value"]), path)
                return
            f, thr = node["split_feature"], node["threshold"]
            walk(node["left_child"], path + [(f, thr, "≤")])
            walk(node["right_child"], path + [(f, thr, ">")])

        walk(t["tree_structure"], [])
        out.append(d)
    return out


def _leaf_counts(booster, X, n_trees, chunk=100_000):
    """[{leaf: frames}] per tree over X, in chunks (pred_leaf of 1 M frames × 100 trees would be 800 MB)."""
    cnt = [dict() for _ in range(n_trees)]
    for a in range(0, len(X), chunk):
        lf = booster.predict(X[a:a + chunk], pred_leaf=True).astype(np.int64)
        for t in range(n_trees):
            v, c = np.unique(lf[:, t], return_counts=True)
            for vi, ci in zip(v.tolist(), c.tolist()):
                cnt[t][vi] = cnt[t].get(vi, 0) + ci
    return cnt


def margin_cause(b, Xtr, Xte, names, trn_label="2025", te_label="2026", top=6, hi_pct=99.0):
    """Fable third pass FIX 25(c) (the cause table, printed before any eat row of the test year, only where ties remain on the raw margin, R4 ruling):
    which trees / leaves carry the margin of the highest test frames, and is ONE feature out of the training range the cause. -> markdown lines.

    Top frames = the test frames at the hi_pct percentile of the raw margin and above. The leaves are ranked by lift = leaf value × (share of the top
    frames in the leaf − share of the training frames in it): the margin the tree adds at the top over what it adds on the data it was fitted on.
    Per leaf: leaf value, the split path (feature, threshold), the share of the training-year frames and of the test-year frames that reach it.
    Per feature on those paths: the share of the training / test / top frames outside [min, max] of the training frames, and the counterfactual
    «only this feature set to its training median» -> the share of the top frames that fall below the percentile cut (a tree model gives a frame beyond
    the training range the same leaf as the most extreme training frame, so clipping would change nothing). A feature is named as THE out-of-range cause
    when ≥ 50 % of the top frames are outside its training range AND neutralizing it alone moves ≥ 50 % of them below the cut; the largest single carrier
    is printed in any case."""
    Xtr, Xte = np.asarray(Xtr), np.asarray(Xte)
    rt, re_ = b.predict(Xtr, raw_score=True), b.predict(Xte, raw_score=True)
    cut = float(np.percentile(re_, hi_pct))
    hi = np.flatnonzero(re_ >= cut)
    nT = b.num_trees()
    paths = _leaf_paths(b)
    c_tr, c_te, c_hi = _leaf_counts(b, Xtr, nT), _leaf_counts(b, Xte, nT), _leaf_counts(b, Xte[hi], nT)
    fmax = float(np.nanmax(rt))
    lines = [f"Raw margin, model on {trn_label}: {trn_label} frames p50 {np.percentile(rt, 50):.2f} · p99 {np.percentile(rt, 99):.2f} · max {fmax:.2f}; "
             f"{te_label} frames p50 {np.percentile(re_, 50):.2f} · p99 {np.percentile(re_, 99):.2f} · max {float(re_.max()):.2f}; share above the {trn_label} max: "
             f"{100 * np.mean(re_ > fmax):.1f} % of the {te_label} frames (a float32 sigmoid is exactly 1 above 16.6: {100 * np.mean(re_ > 16.6):.1f} % of them); "
             f"top frames = ≥ the p{hi_pct:g} of the {te_label} margin ({cut:.2f}), {len(hi)} frames.", ""]
    lift = []
    for t in range(nT):
        for lf, (v, pth) in paths[t].items():
            sh_tr, sh_te, sh_hi = c_tr[t].get(lf, 0) / len(Xtr), c_te[t].get(lf, 0) / len(Xte), c_hi[t].get(lf, 0) / len(hi)
            lift.append((v * (sh_hi - sh_tr), t, lf, v, pth, sh_tr, sh_te, sh_hi))
    lift.sort(key=lambda r: -r[0])
    lo_f, hi_f, med_f = np.nanmin(Xtr, 0), np.nanmax(Xtr, 0), np.nanmedian(Xtr, 0)
    lines += [f"| tree | leaf | leaf value | split path | share of {trn_label} frames in the leaf | {te_label} | top {te_label} frames | lift |", "|---|---|---|---|---|---|---|---|"]
    feats = []
    for lf_, t, lf, v, pth, sh_tr, sh_te, sh_hi in lift[:top]:
        lines.append(f"| {t} | {lf} | {v:+.3f} | " + " & ".join(f"{names[f]} {op} {thr:.4g}" for f, thr, op in pth) +
                     f" | {100 * sh_tr:.2f} % | {100 * sh_te:.2f} % | {100 * sh_hi:.1f} % | {lf_:+.4f} |")
        feats += [f for f, _, _ in pth if f not in feats]
    lines += ["", f"| feature on those paths | training range [min; max] | frames outside the range: {trn_label} / {te_label} / top | "
              "top frames below the cut when only this feature is set to its training median |", "|---|---|---|---|"]
    named, carriers = [], []
    for f in feats:
        out_hi = float(np.mean((Xte[hi, f] < lo_f[f]) | (Xte[hi, f] > hi_f[f])))
        Xc = Xte[hi].copy()
        Xc[:, f] = med_f[f]
        moved = float(np.mean(b.predict(Xc, raw_score=True) < cut))
        o_tr = float(np.mean((Xtr[:, f] < lo_f[f]) | (Xtr[:, f] > hi_f[f])))
        o_te = float(np.mean((Xte[:, f] < lo_f[f]) | (Xte[:, f] > hi_f[f])))
        lines.append(f"| {names[f]} | [{lo_f[f]:.4g}; {hi_f[f]:.4g}] | {100 * o_tr:.1f} % / {100 * o_te:.1f} % / {100 * out_hi:.1f} % | {100 * moved:.1f} % |")
        carriers.append((moved, names[f], out_hi))
        if out_hi >= 0.5 and moved >= 0.5:
            named.append((moved, names[f]))
    lines.append("")
    if named:
        named.sort(reverse=True)
        lines.append(f"**Cause: {named[0][1]} is outside its {trn_label} range for most of the top frames and setting it to its {trn_label} median alone moves "
                     f"{100 * named[0][0]:.0f} % of them below the cut**" + (f" (also: {', '.join(n for _, n in named[1:])})" if len(named) > 1 else "") + ".")
    else:
        lines.append("No single feature is both outside its training range for ≥ 50 % of the top frames and enough, set to its median alone, to move ≥ 50 % of them below the cut.")
    if carriers:
        m_, n_, o_ = max(carriers)
        lines.append(f"Largest single carrier: {n_} (set to its {trn_label} median alone it moves {100 * m_:.0f} % of the top frames below the cut; "
                     f"{100 * o_:.0f} % of them are outside its {trn_label} range).")
    return lines
