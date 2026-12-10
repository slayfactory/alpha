"""TK-985 amendment 10: the price-alone twin of every rule (PS-1347 §2) and the driver that writes the (trade, rule) rows.

Twin of a rule = the same action at the moments chosen by PRICE ONLY: a logistic of [excursion since entry in bps (our way +) / 100, minutes in the trade, state dummies P / F / B]
for «the trade ends with a stop», fitted on the OTHER period of the same line (2025 <-> 2026; every 10th second of every trade of that line-period, ridge 1e-3, no tuning).
For a rule fired n times in a line-period the twin acts on the n trades whose best eligible-second score is highest (threshold = between the n-th and the (n+1)-th best), at the
FIRST eligible second above the threshold; eligible seconds = the rule's own states and the open position (t > entry, t < base exit). Entry rules E6 / E9 have no price after the
entry: their twin is the random draw of the same count, taken as an exact expectation (twin pnl = (1 - p) x base + p x action, p = n / N; class `exp`).

Driver: `run(meta_jsonl, ev_dir, book_dir, out_dir)` builds `rows.csv` (columns of amendment 10 §3 + `elig`, `twin_kind`) and `samples.npz` (the sampled seconds for the ΔAUC of ev_read:
trade index, rule, minutes in trade, excursion, state, flag = «the rule has fired by this second», the three labels). A `both` record is emitted once per line (own twin threshold per line).
Amendment 13 also writes `uncond.csv` (V3): per (trade, line, rule with a state-free condition) the seconds evaluated / holding of that condition on the 30-min pre-signal window
(`ev_rules.uncond_counts`; E4 counts BTC minute ends), and the rows carry the columns `cls`, `t_min_s`, `btc_liq`, `e3nb_pnl`, `e3nb_cl` of `ev_cf.row`.
"""
from __future__ import annotations

import csv
import json
import os

import numpy as np

from ev_cf import anchor_row, counterfactual, recon_error, row
from ev_rules import ENTRY_RULES, RULES, Ctx, fire, uncond_counts

ELIG = dict(E1=(0, 1), E2=(0,), E3=(0, 1, 2, 3), E4=(0, 1, 2, 3), E5=(2,), E7=(0, 1, 2, 3), E8=(1, 2), E10=(0,), E11=(2,), E12=(0, 1, 2, 3))
STEP = 10
LINES = ("K0N", "K5N")


def load_ctx(meta: dict, ev_dir: str, book_dir: str | None = None, book_status: dict | None = None) -> Ctx:
    z = np.load(f"{ev_dir}/{meta['id']}.npz")
    bars = {k: z[k] for k in z.files}
    book = None
    if book_dir and (book_status or {}).get((meta["sym"], meta["sig"])) == "ok" and os.path.exists(f"{book_dir}/b/{meta['id']}.npz"):
        b = np.load(f"{book_dir}/b/{meta['id']}.npz")
        book = {k: b[k] for k in ("cap_t", "cap_off_b", "bp", "bq")}
    return Ctx(meta, bars, book)


def book_status_map(book_dir: str) -> dict:
    out = {}
    p = f"{book_dir}/meta.jsonl"
    if os.path.exists(p):
        for ln in open(p, encoding="utf-8"):
            d = json.loads(ln)
            out[(d["sym"], d["sig"])] = d.get("status")
    return out


def eligible_ks(ctx: Ctx, rule: str) -> np.ndarray:
    k = np.arange(ctx.ke, ctx.kl + 1)
    if len(k) == 0:
        return k
    return k[np.isin(ctx.states()[k], ELIG[rule])]


def features(ctx: Ctx, ks: np.ndarray) -> np.ndarray:
    st = ctx.states()[ks]
    e = ctx.lots[min(l for l in ctx.lots if l >= 0)]["ent_px"]
    exc = (e - ctx.last[ks].astype(np.float64)) / e * 1e4 / 100.0
    mins = (ctx.t_end[ks] - ctx.ent) / 60_000.0
    return np.column_stack([np.ones(len(ks)), exc, mins, st == 0, st == 1, st == 2]).astype(np.float64)


def fit_logit(X: np.ndarray, y: np.ndarray, l2: float = 1e-3, iters: int = 60):
    if len(y) == 0 or y.min() == y.max():
        return None
    w = np.zeros(X.shape[1])
    for _ in range(iters):
        p = 1.0 / (1.0 + np.exp(-np.clip(X @ w, -30, 30)))
        g = X.T @ (p - y) + l2 * w
        H = X.T @ (X * (p * (1 - p))[:, None]) + l2 * np.eye(X.shape[1])
        step = np.linalg.solve(H, g)
        w -= step
        if np.abs(step).max() < 1e-8:
            break
    return w


def auc(score: np.ndarray, y: np.ndarray) -> float:
    """rank AUC with ties (Mann-Whitney)."""
    y = np.asarray(y).astype(bool)
    n1, n0 = int(y.sum()), int((~y).sum())
    if n1 == 0 or n0 == 0:
        return float("nan")
    order = np.argsort(score, kind="mergesort")
    s = score[order]
    ranks = np.empty(len(s))
    i = 0
    while i < len(s):
        j = i
        while j + 1 < len(s) and s[j + 1] == s[i]:
            j += 1
        ranks[i:j + 1] = (i + j) / 2.0 + 1.0
        i = j + 1
    r = np.empty(len(s))
    r[order] = ranks
    return float((r[y].sum() - n1 * (n1 + 1) / 2.0) / (n1 * n0))


def twin_threshold(maxima: list, n: int):
    """threshold giving exactly n trades above it (maxima = best eligible score per trade, -inf = none)."""
    m = np.sort(np.array([x for x in maxima if np.isfinite(x)]))[::-1]
    if n <= 0 or len(m) == 0:
        return None
    if n >= len(m):
        return float(m[-1]) - 1.0
    return float((m[n - 1] + m[n]) / 2.0)


def twin_select(maxima: list, n: int):
    """(theta, chosen): the n trades with the best score (ties broken by position); theta separates them from the rest when there is no tie, else just below the tied value."""
    fin = [(m, i) for i, m in enumerate(maxima) if np.isfinite(m)]
    if n <= 0 or not fin:
        return None, set()
    order = sorted(fin, key=lambda x: (-x[0], x[1]))
    chosen = {i for _m, i in order[:n]}
    th = twin_threshold([m for m, _i in fin], n)
    if sum(1 for m, _i in fin if m > th) != len(chosen):          # a tie across the n-th place: every tied trade is above theta, the choice is the explicit set
        th = order[min(n, len(order)) - 1][0] - 1e-9 * max(1.0, abs(order[min(n, len(order)) - 1][0]))
    return th, chosen


def twin_k(ctx: Ctx, rule: str, w: np.ndarray, theta: float):
    ks = eligible_ks(ctx, rule)
    if len(ks) == 0:
        return None
    sc = features(ctx, ks) @ w
    hit = np.flatnonzero(sc > theta)
    return int(ks[hit[0]]) if len(hit) else None


def trade_lines(rec: dict):
    return [ln for ln, f in (("K0N", rec.get("fc0")), ("K5N", rec.get("fc5"))) if f == 1]


def run(meta_path: str, ev_dir: str, book_dir: str | None, out_dir: str, rules=RULES, limit: int = 0):
    os.makedirs(out_dir, exist_ok=True)
    metas = [json.loads(x) for x in open(meta_path, encoding="utf-8")]
    metas = [m for m in metas if not m["iso"] and m["n"] > 0]
    if limit:
        metas = metas[:limit]
    bs = book_status_map(book_dir) if book_dir else {}
    # pass 1: training samples per (line, period)
    train: dict = {}
    for m in metas:
        ctx = load_ctx(m, ev_dir, None)
        ks = np.arange(ctx.ke, ctx.kl + 1, STEP)
        if len(ks) == 0:
            continue
        X, y = features(ctx, ks), np.full(len(ks), float(m["cl"] == "stop"))
        for ln in trade_lines(m):
            train.setdefault((ln, m["period"]), []).append((X, y))
    models = {}
    for ln in LINES:
        for per, other in (("2025", "2026"), ("2026", "2025")):
            tr = train.get((ln, other), [])
            models[(ln, per)] = fit_logit(np.vstack([a for a, _ in tr]), np.concatenate([b for _, b in tr])) if tr else None
    # pass 2: fires, counts, best score per trade and rule
    fires: dict = {}
    mx: dict = {}
    for i, m in enumerate(metas):
        ctx = load_ctx(m, ev_dir, book_dir, bs)
        for rule in rules:
            f = fire(ctx, rule)
            fires[(i, rule)] = f
            for ln in trade_lines(m):
                w = models.get((ln, m["period"]))
                if rule in ENTRY_RULES or w is None:
                    mx[(i, rule, ln)] = float("-inf")
                    continue
                ks = eligible_ks(ctx, rule)
                mx[(i, rule, ln)] = float((features(ctx, ks) @ w).max()) if len(ks) else float("-inf")
    theta, chosen, nfire, ntr = {}, {}, {}, {}
    for rule in rules:
        for ln in LINES:
            for per in ("2025", "2026"):
                idx = [i for i, m in enumerate(metas) if m["period"] == per and ln in trade_lines(m)]
                n = sum(1 for i in idx if fires[(i, rule)] is not None)
                nfire[(rule, ln, per)], ntr[(ln, per)] = n, len(idx)
                th, ch = twin_select([mx[(i, rule, ln)] for i in idx], n)
                theta[(rule, ln, per)], chosen[(rule, ln, per)] = th, {idx[j] for j in ch}
    # pass 3: rows + samples
    rows, S, A, U = [], [], [], []
    cols = ("i", "rule", "mins", "exc", "state", "flag", "stop", "minus", "plus", "period", "line")
    for i, m in enumerate(metas):
        ctx = load_ctx(m, ev_dir, book_dir, bs)
        err = recon_error(ctx)
        ar = anchor_row(ctx)
        for ln in trade_lines(m):
            A.append(dict(ar, line=ln))
        for rule in rules:                                          # V3: the state-free condition on the 30-min pre-signal window (seconds evaluated / holding)
            uc = uncond_counts(ctx, rule)
            if uc is not None:
                for ln in trade_lines(m):
                    U.append(dict(sym=m["sym"], sig=m["sig"], line=ln, period=m["period"], month=m["mo"], rule=rule, n_eval=uc[0], n_hold=uc[1]))
        for rule in rules:
            for ln in trade_lines(m):
                tw = {}
                if rule in ENTRY_RULES:
                    p = nfire[(rule, ln, m["period"])] / max(1, ntr[(ln, m["period"])])
                    act = counterfactual(ctx, rule, ctx.sig)
                    tw = dict(t=ctx.sig, cf_pnl=(1 - p) * m["pnl"] + p * act["cf_pnl"], cf_cl="exp", cf_ext=int(m["ext"]))
                else:
                    th, w = theta[(rule, ln, m["period"])], models.get((ln, m["period"]))
                    k = twin_k(ctx, rule, w, th) if (th is not None and w is not None and i in chosen[(rule, ln, m["period"])]) else None
                    if k is not None:
                        t = ctx.t_of_k(k)
                        c = counterfactual(ctx, rule, t)
                        tw = dict(t=t, cf_pnl=c["cf_pnl"], cf_cl=c["cf_cl"], cf_ext=c["cf_ext"])
                r = row(ctx, rule, tw or None)
                r["line"] = ln
                r["rec_line"] = m["line"]
                r["elig"] = int(rule in ENTRY_RULES or len(eligible_ks(ctx, rule)) > 0)
                r["twin_kind"] = "random" if rule in ENTRY_RULES else "price"
                r["recon_err"] = err
                rows.append(r)
        # ΔAUC samples (one per line group; the flag is «the rule has fired by this second»)
        for rule in rules:
            if rule in ENTRY_RULES:
                continue
            ks = eligible_ks(ctx, rule)[::STEP]
            if len(ks) == 0:
                continue
            f = fire(ctx, rule)
            flag = (ctx.t_end[ks] >= f[0]) if f is not None else np.zeros(len(ks), bool)
            X = features(ctx, ks)
            for ln in trade_lines(m):
                S.append(np.column_stack([np.full(len(ks), i), np.full(len(ks), RULES.index(rule)), X[:, 2], X[:, 1], ctx.states()[ks], flag,
                                          np.full(len(ks), m["cl"] == "stop"), np.full(len(ks), m["cl"] != "win"), np.full(len(ks), m["cl"] == "win"),
                                          np.full(len(ks), m["period"] == "2026"), np.full(len(ks), LINES.index(ln))]))
    if rows:
        keys = list(rows[0].keys())
        with open(f"{out_dir}/rows.csv", "w", newline="", encoding="utf-8") as fh:
            wr = csv.DictWriter(fh, fieldnames=keys)
            wr.writeheader()
            wr.writerows(rows)
    if A:
        with open(f"{out_dir}/anchor.csv", "w", newline="", encoding="utf-8") as fh:
            wr = csv.DictWriter(fh, fieldnames=list(A[0].keys()))
            wr.writeheader()
            wr.writerows(A)
    if U:
        with open(f"{out_dir}/uncond.csv", "w", newline="", encoding="utf-8") as fh:
            wr = csv.DictWriter(fh, fieldnames=list(U[0].keys()))
            wr.writeheader()
            wr.writerows(U)
    np.savez_compressed(f"{out_dir}/samples.npz", S=np.vstack(S) if S else np.zeros((0, len(cols))), cols=np.array(cols))
    json.dump({f"{k[0]}|{k[1]}|{k[2]}": v for k, v in nfire.items()}, open(f"{out_dir}/fire-counts.json", "w"), indent=1)
    return rows
