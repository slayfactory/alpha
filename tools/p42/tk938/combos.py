#!/usr/bin/env python3
"""TK-938: combinations of the TK-935 pre-entry book shapes as a stop SKIP filter (prereg PS-1208 / L-801).

  python combos.py <measures.csv> <out_dir>

Search in one year, confirm in the other; models trained on one year, tested on the other. Outcome-after-entry measures (A1–A3 and
everything at / after R) are never features. Needs numpy, scipy, scikit-learn.
"""
import collections
import csv
import datetime as dt
import itertools
import math
import os
import sys
import warnings

import numpy as np
from scipy.stats import hypergeom

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk935"))
import shapes  # noqa: E402
from shapes import B10, B30, B60, pre, sm, x  # noqa: E402

SEED = 938
FLAGS = ["S1", "S2", "S3", "S5", "S6", "S7", "S8", "S9", "S10", "S11", "S12", "S13", "S14", "S15", "S16", "S17", "S18", "S19",
         "S1m", "S2m", "S3m", "S4m", "S5m"]
# plain words, the flag and its negation
PLAIN = {
    "S1": ("thick bids between price and L", "no thick bids between price and L"),
    "S2": ("bid wall ≤ 15 bps under the price", "no bid wall right under the price"),
    "S3": ("asks stacking down onto the price (30 s)", "asks not stacking onto the price"),
    "S5": ("ask wall ≥ 10 × within 100 bps above", "no big ask wall above"),
    "S6": ("bids under L pulled ≥ 50 % (30 s)", "bids under L not pulled"),
    "S7": ("taker-sell burst in the last 10 s", "no sell burst in the last 10 s"),
    "S8": ("sells absorbed at the best bid", "sells not absorbed at the best bid"),
    "S9": ("blinking bids (top 25 %)", "bids not blinking"),
    "S10": ("blinking asks (top 25 %)", "asks not blinking"),
    "S11": ("iceberg refill on bids", "no iceberg refill on bids"),
    "S12": ("iceberg refill on asks", "no iceberg refill on asks"),
    "S13": ("ask ladder (layering)", "no ask ladder"),
    "S14": ("bid ladder (layering)", "no bid ladder"),
    "S15": ("update-rate surge (stuffing)", "no update-rate surge"),
    "S16": ("ask-heavy top of book", "top of book not ask-heavy"),
    "S17": ("bid-heavy top of book", "top of book not bid-heavy"),
    "S18": ("quiet tape (bottom 25 %)", "tape not quiet"),
    "S19": ("bids near the price pulled > added", "bids near the price not pulled"),
    "S1m": ("thick bids between price and L (mean unit)", "no thick bids price→L (mean unit)"),
    "S2m": ("bid wall under the price (mean unit)", "no bid wall under the price (mean unit)"),
    "S3m": ("asks stacking onto the price (mean unit)", "asks not stacking (mean unit)"),
    "S4m": ("thin gap under L to the take (mean unit)", "no thin gap under L (mean unit)"),
    "S5m": ("ask wall above (mean unit)", "no ask wall above (mean unit)"),
}
NUMS = ["Zbr_t", "Zbrm_t", "Zur_t", "Zurm_t", "Zar_t", "Zarm_t", "Wb_r_t", "Wb_bps_t", "Wbm_r_t", "Amax_r_t", "Amax_bps_t", "Amm_r_t",
        "ask_growth", "underL_change", "sell_burst", "sell_vs_buy10", "absorb10", "blink_bids", "blink_asks", "refill_bids",
        "ladder_a30", "ladder_b30", "rate_ratio", "imb10", "taker60", "bid_cancel_add"]
CTX = ["dist_bps", "hour_sin", "hour_cos", "coin_heat"]
OUTS3 = ("stop", "loss", "win")
LINE = {"stop": "stops", "loss": "small", "win": "wins"}


def ratio(a, b):
    return None if a is None or b is None or b <= 0 else a / b


def numbers(r, q):
    """The pre-R numbers behind the TK-935 flags (same formulas as shapes.flags)."""
    n = {k: x(r, k) for k in NUMS[:12]}
    n["ask_growth"] = ratio(x(r, "Za_t"), x(r, "Za_m30"))
    n["underL_change"] = ratio(x(r, "Zu_t"), x(r, "Zu_m30"))
    s10, b10 = pre(r, "taker_sell", B10), pre(r, "taker_buy", B10)
    sbase = pre(r, "taker_sell", B60 + ["b-3", "b-2"]) / 5
    have = r.get("b-1_rows") not in (None, "")
    n["sell_burst"] = (s10 / sbase if sbase > 0 else (10.0 if s10 > 0 else 0.0)) if have else None
    n["sell_vs_buy10"] = (s10 / b10 if b10 > 0 else (10.0 if s10 > 0 else 1.0)) if have else None
    n["absorb10"] = x(r, "b-1_absorb")
    rows30 = pre(r, "rows", B30)
    if rows30 > 0:
        n["blink_bids"] = sm(r, [f"{b}_blink_n_{z}" for b in B30 for z in ("bnear", "bL", "bunder")]) / rows30
        n["blink_asks"] = sm(r, [f"{b}_blink_n_{z}" for b in B30 for z in ("anear", "aabove")]) / rows30
        fill = sm(r, [f"{b}_fill_{z}" for b in B30 for z in ("bnear", "bL")])
        refill = sm(r, [f"{b}_refill_{z}" for b in B30 for z in ("bnear", "bL")])
        n["refill_bids"] = refill / fill if fill > 0 else 0.0
        n["ladder_a30"] = pre(r, "ladder_a", B30)
        n["ladder_b30"] = pre(r, "ladder_b", B30)
        cb = sm(r, [f"{b}_cancel_{z}" for b in B30 for z in ("bnear", "bL")])
        ad = sm(r, [f"{b}_add_{z}" for b in B30 for z in ("bnear", "bL")])
        n["bid_cancel_add"] = cb / ad if ad > 0 else (10.0 if cb > 0 else 1.0)
    else:
        for k in ("blink_bids", "blink_asks", "refill_bids", "ladder_a30", "ladder_b30", "bid_cancel_add"):
            n[k] = None
    r10, r60 = x(r, "b-1_rate"), sm(r, [f"{b}_rate" for b in B60]) / 3
    n["rate_ratio"] = None if r10 is None or r60 <= 0 else r10 / r60
    n["imb10"] = x(r, "b-1_imb")
    n["taker60"] = (pre(r, "taker_sell", B60 + B30) + pre(r, "taker_buy", B60 + B30)) if have else None
    return n


def load(path):
    allr = list(csv.DictReader(open(path, encoding="utf-8")))
    rows = [r for r in allr if not r.get("error")]
    q = shapes.quartiles(rows)
    by_sym = collections.defaultdict(list)
    for r in allr:
        by_sym[r["sym"]].append(int(r["t"]))
    ev = []
    for r in rows:
        f = shapes.flags(r, q)
        fl = {}
        for k, v in f.items():
            short = k.split(" ")[0]
            if short in FLAGS:
                fl[short] = None if v is None else int(bool(v))
        t = int(r["t"])
        E, L = float(r["E"]), float(r["L"])
        h = (dt.datetime.utcfromtimestamp(t / 1000) + dt.timedelta(hours=4))
        hr = h.hour + h.minute / 60
        heat = sum(1 for u in by_sym[r["sym"]] if t - 86_400_000 <= u <= t - 600_000)
        ctx = dict(dist_bps=1e4 * (E - L) / L, hour_sin=math.sin(2 * math.pi * hr / 24), hour_cos=math.cos(2 * math.pi * hr / 24),
                   coin_heat=heat, hour=hr)
        ev.append(dict(sym=r["sym"], t=t, ev=r["ev"], out=r["out"], pnl=float(r["pnl"]) if r["pnl"] else 0.0, day=r["day"],
                       year=r["day"][:4], month=r["day"][:7], when=h.strftime("%d.%m.%Y %H:%M"), fl=fl, num=numbers(r, q), ctx=ctx))
    return ev


# ───────────── combos ─────────────

def literals(ev):
    n = len(ev)
    lit = np.zeros((n, 2 * len(FLAGS)), dtype=np.uint8)
    for i, e in enumerate(ev):
        for j, f in enumerate(FLAGS):
            v = e["fl"].get(f)
            if v is None:
                continue
            lit[i, 2 * j] = v == 1
            lit[i, 2 * j + 1] = v == 0
    return lit


def combo_list():
    out = []
    m = len(FLAGS)
    for k in (1, 2, 3):
        for fs in itertools.combinations(range(m), k):
            for pol in itertools.product((0, 1), repeat=k):
                out.append(tuple(2 * f + p for f, p in zip(fs, pol)))
    return out


def cname(c):
    return " & ".join(("not " if l % 2 else "") + FLAGS[l // 2] for l in c)


def cplain(c):
    return " + ".join(PLAIN[FLAGS[l // 2]][l % 2] for l in c)


def match_matrix(lit, combos):
    k = max(len(c) for c in combos)
    idx = np.array([list(c) + [c[-1]] * (k - len(c)) for c in combos])
    M = lit[:, idx[:, 0]].copy()
    for j in range(1, k):
        M &= lit[:, idx[:, j]]
    return M  # events × combos


def year_stats(M, pnl, out, mask):
    """per combo: trades cut, n/$ per line, V. M: trades × combos (uint8)."""
    Mm = M[mask].astype(np.float32)
    p = pnl[mask].astype(np.float32)
    o = out[mask]
    res = {"n": Mm.sum(0)}
    for line in OUTS3:
        sel = (o == line).astype(np.float32)
        res[f"{line}_n"] = sel @ Mm
        res[f"{line}_usd"] = (p * sel) @ Mm
    res["V"] = -(p @ Mm)
    tot_tr, tot_st = mask.sum(), (o == "stop").sum()
    with np.errstate(divide="ignore", invalid="ignore"):
        res["enr"] = np.where(res["n"] > 0, (res["stop_n"] / tot_st) / (res["n"] / tot_tr), 0.0)
    return res


class RandomSkip:
    """V of a random skip of k trades from a year (2 000 draws, seed 938); the distribution depends only on the year's pnl multiset."""

    def __init__(self, pnl_by_year, draws=2000):
        self.p = pnl_by_year
        self.draws = draws
        self.cache = {}

    def dist(self, year, k):
        key = (year, k)
        if key not in self.cache:
            rng = np.random.default_rng(SEED + k + (0 if year == "2025" else 100_000))
            p = self.p[year]
            v = np.array([-p[rng.choice(len(p), k, replace=False)].sum() for _ in range(self.draws)])
            self.cache[key] = v
        return self.cache[key]

    def pct(self, year, k, V):
        d = self.dist(year, k)
        return 100.0 * (d < V).mean(), float(np.percentile(d, 95))


def select(st, years, top=10, M=None, masks=None):
    """top-10 by V in the selection year with the prereg support; with M (amendment PS-1209) keep only distinct filters
    (Jaccard of the selection-year matched sets < 0,7 with every kept one)."""
    out = {}
    for ys, yc in (("2025", "2026"), ("2026", "2025")):
        s = st[ys]
        ok = (s["n"] >= 10) & (s["stop_n"] >= 3) & (s["n"] <= 0.30 * years[ys])
        idx = np.where(ok)[0]
        idx = idx[np.argsort(-s["V"][idx], kind="stable")]
        if M is None:
            out[(ys, yc)] = idx[:top]
            continue
        sub = M[masks[ys]]
        kept = []
        for ci in idx:
            a = sub[:, ci].astype(bool)
            if all((a & b).sum() / (a | b).sum() < 0.7 for b in (sub[:, k].astype(bool) for k in kept)):
                kept.append(ci)
                if len(kept) == top:
                    break
        out[(ys, yc)] = np.array(kept, dtype=int)
    return out


def both_ok(st):
    return ((st["2025"]["V"] > 0) & (st["2026"]["V"] > 0) & (st["2025"]["enr"] >= 1.5) & (st["2026"]["enr"] >= 1.5)
            & (st["2025"]["stop_n"] >= 2) & (st["2026"]["stop_n"] >= 2))


def coin_out(Mcol, ev_tr, mask_y):
    """V without the coin with the largest positive contribution."""
    c = collections.defaultdict(float)
    for i in np.where(mask_y & (Mcol == 1))[0]:
        c[ev_tr[i]["sym"]] -= ev_tr[i]["pnl"]
    if not c:
        return 0.0, None
    top = max(c, key=c.get)
    return sum(c.values()) - c[top], top


def passes(st_c, ci, yc, rs, Mcol, ev_tr, masks):
    s = st_c[yc]
    V, n, sn, enr = float(s["V"][ci]), int(s["n"][ci]), int(s["stop_n"][ci]), float(s["enr"][ci])
    p1 = V > 0 and sn >= 2 and enr >= 1.5
    pc, p95 = rs.pct(yc, n, V) if n > 0 else (0.0, 0.0)
    p2 = n > 0 and V >= p95
    vco, topc = coin_out(Mcol, ev_tr, masks[yc])
    p3 = vco > 0
    return dict(p1=p1, p2=p2, p3=p3, works=p1 and p2 and p3, pct=pc, p95=p95, v_wo_coin=vco, top_coin=topc)


def fmt_lines(s, ci):
    return " · ".join(f"{LINE[l]} {int(s[f'{l}_n'][ci])} · {s[f'{l}_usd'][ci]:+.0f} $" for l in OUTS3)


# ───────────── models ─────────────

def slog(v):
    return math.copysign(math.log1p(abs(v)), v)


def design(ev, cols_flags, cols_num, cols_ctx, train_mask):
    X = []
    for e in ev:
        row = [np.nan if e["fl"].get(f) is None else e["fl"][f] for f in cols_flags]
        row += [np.nan if e["num"].get(k) is None else slog(e["num"][k]) for k in cols_num]
        row += [e["ctx"][k] for k in cols_ctx]
        X.append(row)
    X = np.array(X, dtype=float)
    med = np.nanmedian(X[train_mask], axis=0)
    med = np.where(np.isnan(med), 0.0, med)
    ii = np.where(np.isnan(X))
    X[ii] = med[ii[1]]
    mu, sd = X[train_mask].mean(0), X[train_mask].std(0)
    sd[sd == 0] = 1.0
    return (X - mu) / sd


def models():
    from sklearn.ensemble import GradientBoostingClassifier
    from sklearn.linear_model import LogisticRegression
    from sklearn.tree import DecisionTreeClassifier
    return {
        "M1 L1-logistic": lambda: LogisticRegression(penalty="l1", solver="liblinear", C=0.1, class_weight="balanced"),
        "M2 GBM depth 2": lambda: GradientBoostingClassifier(n_estimators=100, max_depth=2, learning_rate=0.05, subsample=0.8,
                                                            min_samples_leaf=10, random_state=SEED),
        "M3 tree depth 3": lambda: DecisionTreeClassifier(max_depth=3, min_samples_leaf=15, class_weight="balanced", random_state=SEED),
    }


def tree_leaves(clf, names, X, ev, mask_tr, mask_te):
    from sklearn.tree import _tree
    t = clf.tree_
    paths = {}

    def walk(node, conds):
        if t.feature[node] == _tree.TREE_UNDEFINED:
            paths[node] = conds
            return
        nm = names[t.feature[node]]
        walk(t.children_left[node], conds + [f"{nm} ≤ {t.threshold[node]:.2f}"])
        walk(t.children_right[node], conds + [f"{nm} > {t.threshold[node]:.2f}"])
    walk(0, [])
    leaf = clf.apply(X)
    rows = []
    for node, conds in paths.items():
        r = {"rule": " & ".join(conds) or "all"}
        for tag, m in (("train", mask_tr), ("test", mask_te)):
            sel = [i for i in np.where(m & (leaf == node))[0]]
            r[tag] = {l: (sum(1 for i in sel if ev[i]["out"] == l), sum(ev[i]["pnl"] for i in sel if ev[i]["out"] == l)) for l in OUTS3}
            r[tag]["V"] = -sum(ev[i]["pnl"] for i in sel)
            r[tag]["n"] = len(sel)
        rows.append(r)
    rows.sort(key=lambda r: -r["train"]["V"])
    return rows


# ───────────── main ─────────────

def main(path, odir):
    warnings.filterwarnings("ignore")
    os.makedirs(odir, exist_ok=True)
    ev_all = load(path)
    tr = [e for e in ev_all if e["ev"] == "trade"]
    to = [e for e in ev_all if e["ev"] != "trade"]
    md = ["# TK-938 combos of TK-935 pre-entry book shapes as a stop skip filter (generated by tools/p42/tk938/combos.py)", "",
          f"Prereg PS-1208 / L-801. Trades {len(tr)}, held touches with R {len(to)}. A1–A3 and every after-R measure excluded (outcome). "
          "Held-touch column is SUSPECT (TK-937: zero-price prints set R of 215 touches) — side info only, used in no conclusion.", ""]
    years = {y: sum(1 for e in tr if e["year"] == y) for y in ("2025", "2026")}
    yarr = np.array([e["year"] for e in tr])
    masks = {y: yarr == y for y in ("2025", "2026")}
    out = np.array([e["out"] for e in tr])
    pnl = np.array([e["pnl"] for e in tr])
    for y in ("2025", "2026"):
        m = masks[y]
        md.append(f"- base {y}: " + " · ".join(f"{LINE[l]} {(out[m] == l).sum()} · {pnl[m & (out == l)].sum():+.1f} $" for l in OUTS3)
                  + f" · Σ {pnl[m].sum():+.1f} $")
    md.append("")

    combos = combo_list()
    lit_tr, lit_to = literals(tr), literals(to)
    M = match_matrix(lit_tr, combos)
    Mt = match_matrix(lit_to, combos)
    st = {y: year_stats(M, pnl, out, masks[y]) for y in ("2025", "2026")}
    rs = RandomSkip({y: pnl[masks[y]] for y in ("2025", "2026")})
    ev_tr = tr
    # info: pooled Fisher p (one-sided, stop enrichment), Holm, BH over all combos
    Nst = int((out == "stop").sum())
    n_all = M.sum(0)
    s_all = (out == "stop").astype(np.int64) @ M.astype(np.int64)
    pf = hypergeom.sf(s_all - 1, len(tr), Nst, n_all)
    pf = np.where(n_all > 0, pf, 1.0)
    order = np.argsort(pf)
    mtests = len(combos)
    holm = np.empty(mtests)
    holm[order] = np.minimum(1.0, np.maximum.accumulate((mtests - np.arange(mtests)) * pf[order]))
    bh = np.empty(mtests)
    bhv = pf[order] * mtests / (np.arange(mtests) + 1)
    bh[order] = np.minimum(1.0, np.minimum.accumulate(bhv[::-1])[::-1])
    touch_share = len(to) / (len(to) + len(tr))
    md += [f"Combos looked at: {mtests} (46 singles + 1 012 pairs + 14 168 triples of flags / negations). Min pooled BH q over all: "
           f"{bh.min():.3f}; min Holm p: {holm.min():.3f} (info only).", ""]

    real = {}
    cand_rows = []
    for mode in ("prereg", "distinct"):
        sel = select(st, years) if mode == "prereg" else select(st, years, M=M, masks=masks)
        real_works = 0
        for (ys, yc), idx in sel.items():
            md += [f"## {'Prereg' if mode == 'prereg' else 'DISTINCT filters (amendment PS-1209, post-hoc)'}: selected in {ys} → confirmed in {yc} (top 10 by $ saved in {ys})", "",
                   f"| # | combo (book picture) | {ys}: three lines · V | {yc}: three lines · V | enrich {ys} / {yc} | {yc} V vs random (pct; 95th) | "
                   f"{yc} w/o top coin | P1 P2 P3 | touches n (exp) | pooled p · BH q |", "|---|---|---|---|---|---|---|---|---|---|"]
            for rank, ci in enumerate(idx, 1):
                ps = passes(st, ci, yc, rs, M[:, ci], ev_tr, masks)
                real_works += ps["works"]
                nt = int(Mt[:, ci].sum())
                ex = (nt + int(M[:, ci].sum())) * touch_share
                md.append(f"| {rank} | **{cname(combos[ci])}** — {cplain(combos[ci])} | {fmt_lines(st[ys], ci)} · **V {st[ys]['V'][ci]:+.0f} $** | "
                          f"{fmt_lines(st[yc], ci)} · **V {st[yc]['V'][ci]:+.0f} $** | {st[ys]['enr'][ci]:.1f} / {st[yc]['enr'][ci]:.1f} | "
                          f"{ps['pct']:.0f} % ; {ps['p95']:+.0f} $ | {ps['v_wo_coin']:+.0f} $ ({ps['top_coin']}) | "
                          f"{'✓' if ps['p1'] else '·'} {'✓' if ps['p2'] else '·'} {'✓' if ps['p3'] else '·'}{' **works**' if ps['works'] else ''} | "
                          f"{nt} ({ex:.0f}) | {pf[ci]:.3f} · {bh[ci]:.2f} |")
                cand_rows.append((mode, ys, yc, rank, ci, ps))
            md.append("")
        real[mode] = real_works
        md += [f"**{mode}: candidates passing P1–P3 (real): {real_works} of {sum(len(v) for v in sel.values())}.**", ""]

    # global null: shuffle (out, pnl) jointly within each year
    rng = np.random.default_rng(9381)
    null = []
    for _ in range(200):
        perm = np.arange(len(tr))
        for y in ("2025", "2026"):
            ii = np.where(masks[y])[0]
            perm[ii] = rng.permutation(ii)
        o2, p2 = out[perm], pnl[perm]
        st2 = {y: year_stats(M, p2, o2, masks[y]) for y in ("2025", "2026")}
        ev2 = [dict(sym=tr[i]["sym"], pnl=p2[i]) for i in range(len(tr))]
        ww = []
        for sel2 in (select(st2, years), select(st2, years, M=M, masks=masks)):
            w = 0
            for (ys, yc), idx in sel2.items():
                for ci in idx:
                    w += passes(st2, ci, yc, rs, M[:, ci], ev2, masks)["works"]
            ww.append(w)
        null.append(ww)
    null = np.array(null)
    n95 = float(np.percentile(null[:, 0], 95))
    for j, mode in enumerate(("prereg", "distinct")):
        md += [f"Global null, {mode} (200 within-year shuffles of outcome + $): «works» count mean {null[:, j].mean():.2f}, "
               f"95th pct {np.percentile(null[:, j], 95):.0f}, P(null ≥ real {real[mode]}) = {(null[:, j] >= real[mode]).mean():.3f}.", ""]
    real_works = real["prereg"]

    # both-years list (labelled: both years used for selection)
    okb = both_ok(st)
    ib = np.where(okb)[0]
    ib = ib[np.argsort(-np.minimum(st["2025"]["V"][ib], st["2026"]["V"][ib]), kind="stable")][:10]
    md += [f"## Positive in BOTH years (both years used for selection — labelled), {okb.sum()} of {mtests} combos; top 10 by the weaker year",
           "", "| combo | 2025 three lines · V | 2026 three lines · V | enrich 25 / 26 | trades cut 25 / 26 |", "|---|---|---|---|---|"]
    for ci in ib:
        md.append(f"| **{cname(combos[ci])}** — {cplain(combos[ci])} | {fmt_lines(st['2025'], ci)} · V {st['2025']['V'][ci]:+.0f} $ | "
                  f"{fmt_lines(st['2026'], ci)} · V {st['2026']['V'][ci]:+.0f} $ | {st['2025']['enr'][ci]:.1f} / {st['2026']['enr'][ci]:.1f} | "
                  f"{int(st['2025']['n'][ci])} / {int(st['2026']['n'][ci])} |")
    md.append("")
    # null for the both-years count
    nb = []
    rng2 = np.random.default_rng(9382)
    for _ in range(200):
        perm = np.arange(len(tr))
        for y in ("2025", "2026"):
            ii = np.where(masks[y])[0]
            perm[ii] = rng2.permutation(ii)
        st2 = {y: year_stats(M, pnl[perm], out[perm], masks[y]) for y in ("2025", "2026")}
        nb.append(int(both_ok(st2).sum()))
    nb = np.array(nb)
    md += [f"Both-years count under the shuffle null: mean {nb.mean():.0f}, 95th pct {np.percentile(nb, 95):.0f} (real {okb.sum()}).", ""]
    best_real = float(np.minimum(st["2025"]["V"], st["2026"]["V"])[okb].max()) if okb.any() else 0.0
    rng3 = np.random.default_rng(9383)
    bn = []
    for _ in range(200):
        perm = np.arange(len(tr))
        for y in ("2025", "2026"):
            ii = np.where(masks[y])[0]
            perm[ii] = rng3.permutation(ii)
        st2 = {y: year_stats(M, pnl[perm], out[perm], masks[y]) for y in ("2025", "2026")}
        ok2 = both_ok(st2)
        bn.append(float(np.minimum(st2["2025"]["V"], st2["2026"]["V"])[ok2].max()) if ok2.any() else 0.0)
    bn = np.array(bn)
    md += [f"Best both-years combo (amendment PS-1209 b): weaker-year V {best_real:+.0f} $; under the shuffle null the best of 15 226 reaches "
           f"mean {bn.mean():+.0f} $, 95th pct {np.percentile(bn, 95):+.0f} $; P(null ≥ real) = {(bn >= best_real).mean():.3f}.", ""]

    # detail per candidate: months, coins, examples
    md += ["## Candidate detail (months, coins, example trades)", ""]
    detail = [(ys, yc, rank, ci, ps) for mode, ys, yc, rank, ci, ps in cand_rows if mode == "distinct" and rank <= 5]
    detail += [("both", "both", k + 1, ci, None) for k, ci in enumerate(ib[:5])]
    for ys, yc, rank, ci, ps in detail:
        md.append(f"### {cname(combos[ci])} (sel {ys} #{rank}) — {cplain(combos[ci])}")
        hit = [i for i in range(len(tr)) if M[i, ci]]
        mon = collections.defaultdict(lambda: [0, 0, 0.0])
        for i in hit:
            mm = mon[tr[i]["month"]]
            mm[0] += 1
            mm[1] += tr[i]["out"] == "stop"
            mm[2] -= tr[i]["pnl"]
        md.append("- months (trades cut / stops cut / V $): " + ", ".join(f"{k} {v[0]}/{v[1]}/{v[2]:+.0f}" for k, v in sorted(mon.items())))
        coins = collections.defaultdict(lambda: [0, 0.0])
        for i in hit:
            coins[tr[i]["sym"]][0] += 1
            coins[tr[i]["sym"]][1] -= tr[i]["pnl"]
        top = sorted(coins.items(), key=lambda kv: -abs(kv[1][1]))[:5]
        md.append("- coins (largest |V|): " + ", ".join(f"{k.replace('USDT', '')} {v[0]} tr {v[1]:+.0f} $" for k, v in top))
        st_ex = sorted([i for i in hit if tr[i]["out"] == "stop"], key=lambda i: tr[i]["pnl"])[:3]
        w_ex = sorted([i for i in hit if tr[i]["out"] == "win"], key=lambda i: -tr[i]["pnl"])[:2]
        md.append("- examples: " + "; ".join(f"{tr[i]['sym'].replace('USDT', '')} {tr[i]['when']} {LINE[tr[i]['out']][:-1] if tr[i]['out'] != 'loss' else 'small'} "
                                            f"{tr[i]['pnl']:+.1f} $" for i in st_ex + w_ex))
        md.append("")

    # post-hoc context splits for the best 3 of each direction (labelled)
    dist_med = float(np.median([e["ctx"]["dist_bps"] for e in tr]))
    md += [f"## Post-hoc context splits of the best 3 per direction (labelled post-hoc; entry distance median {dist_med:.1f} bps, "
           "hour GMT+4 night 00–08 / day 08–24, coin heat = events on the coin in the prior 24 h)", "",
           "| combo | split | 2025 n / stops / V | 2026 n / stops / V |", "|---|---|---|---|"]
    splits = [("dist ≤ median", lambda e: e["ctx"]["dist_bps"] <= dist_med), ("dist > median", lambda e: e["ctx"]["dist_bps"] > dist_med),
              ("night 00–08", lambda e: e["ctx"]["hour"] < 8), ("day 08–24", lambda e: e["ctx"]["hour"] >= 8),
              ("heat ≥ 2", lambda e: e["ctx"]["coin_heat"] >= 2), ("heat < 2", lambda e: e["ctx"]["coin_heat"] < 2)]
    for ys, yc, rank, ci, ps in [c[1:] for c in cand_rows if c[0] == "distinct" and c[3] <= 3] + [("both", "both", k + 1, ci, None) for k, ci in enumerate(ib[:3])]:
        for nm, fn in splits:
            cells = []
            for y in ("2025", "2026"):
                h = [e for i, e in enumerate(tr) if M[i, ci] and e["year"] == y and fn(e)]
                cells.append(f"{len(h)} / {sum(e['out'] == 'stop' for e in h)} / {-sum(e['pnl'] for e in h):+.0f}")
            md.append(f"| {cname(combos[ci])} (sel {ys}) | {nm} | {cells[0]} | {cells[1]} |")
    md.append("")

    # models
    md += ["## Models (train one year → test the other; skip the top k % by predicted stop probability)", "",
           "| model | features | train → test | k | skipped: three lines | V | random pct (95th) |", "|---|---|---|---|---|---|---|"]
    trees = []
    mod_res = []
    for fset, cf, cn, cc in (("book", FLAGS, NUMS, []), ("book + context", FLAGS, NUMS, CTX)):
        names = cf + cn + cc
        for mname, mk in models().items():
            if fset == "book + context" and mname.startswith("M3"):
                continue
            for ytr, yte in (("2025", "2026"), ("2026", "2025")):
                X = design(tr, cf, cn, cc, masks[ytr])
                yv = (out == "stop").astype(int)
                clf = mk().fit(X[masks[ytr]], yv[masks[ytr]])
                pr = clf.predict_proba(X)[:, 1]
                te = np.where(masks[yte])[0]
                for k in (5, 10, 20):
                    cnt = int(round(k / 100 * len(te)))
                    skip = te[np.argsort(-pr[te], kind="stable")[:cnt]]
                    lines = " · ".join(f"{LINE[l]} {(out[skip] == l).sum()} · {pnl[skip][out[skip] == l].sum():+.0f} $" for l in OUTS3)
                    V = -pnl[skip].sum()
                    pc, p95 = rs.pct(yte, cnt, V)
                    mod_res.append((mname, fset, ytr, yte, k, V, p95))
                    md.append(f"| {mname} | {fset} | {ytr} → {yte} | {k} % ({cnt}) | {lines} | **{V:+.0f} $** | {pc:.0f} % ({p95:+.0f} $) |")
                if mname.startswith("M1"):
                    coef = sorted(zip(names, clf.coef_[0]), key=lambda kv: -abs(kv[1]))
                    nz = [f"{n} {c:+.2f}" for n, c in coef if abs(c) > 1e-6][:8]
                    md.append(f"| ↳ M1 non-zero weights ({ytr}) | {fset} | | | {', '.join(nz) or 'none'} | | |")
                if mname.startswith("M3"):
                    trees.append((ytr, yte, tree_leaves(clf, names, X, tr, masks[ytr], masks[yte])))
    md.append("")
    works_models = []
    for fset in ("book", "book + context"):
        for mname in models():
            r = [m for m in mod_res if m[0] == mname and m[1] == fset and m[4] == 10]
            if len(r) == 2 and all(m[5] > 0 and m[5] >= m[6] for m in r):
                works_models.append(f"{mname} ({fset})")
    md += [f"Models working by the prereg rule (k = 10 %, V > 0 and ≥ random 95th in both directions): {', '.join(works_models) or 'none'}.", ""]
    md += ["## M3 tree leaves (train → test), sorted by train V", ""]
    for ytr, yte, rows in trees:
        md += [f"Train {ytr} → test {yte}:", "", "| leaf rule | train: stops / small / wins · V | test: stops / small / wins · V |", "|---|---|---|"]
        for r in rows:
            cells = []
            for tag in ("train", "test"):
                d = r[tag]
                cells.append(" / ".join(f"{d[l][0]} ({d[l][1]:+.0f})" for l in OUTS3) + f" · V {d['V']:+.0f} $")
            md.append(f"| {r['rule']} | {cells[0]} | {cells[1]} |")
        md.append("")

    open(os.path.join(odir, "combos.md"), "w", encoding="utf-8").write("\n".join(md) + "\n")
    with open(os.path.join(odir, "combos-all.csv"), "w", newline="", encoding="utf-8") as fo:
        w = csv.writer(fo)
        w.writerow(["combo", "n25", "stops25", "small25", "wins25", "V25", "enr25", "n26", "stops26", "small26", "wins26", "V26", "enr26",
                    "touches", "p_pooled", "bh_q", "holm"])
        for ci, c in enumerate(combos):
            w.writerow([cname(c)] + [f"{st[y][k][ci]:.4g}" for y in ("2025", "2026") for k in ("n", "stop_n", "loss_n", "win_n", "V", "enr")]
                       + [int(Mt[:, ci].sum()), f"{pf[ci]:.4g}", f"{bh[ci]:.4g}", f"{holm[ci]:.4g}"])
    print("\n".join(md[:12]))
    print(f"real works {real_works}; null mean {null.mean():.2f} p95 {n95}; both-years {okb.sum()} null p95 {np.percentile(nb, 95)}; models {works_models}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
