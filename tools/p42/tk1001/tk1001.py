#!/usr/bin/env python3
"""TK-1001: month / week / day result of the base cell against the market (rules: kb/task/TK-1001/prereg.md, Chronicle L-929).

  /data/tk592/venv/bin/python -I tk1001.py <market.npz> <out dir>            (srv; numpy + scipy; imports ev_tape from /data/tk985/code-s1b-a3)

Rows = `ev_tape.load_cell`, first-come one-position set (`fc`), entry day UTC, % of the deposit = pnl / 25 (position = deposit, TK-999 / TK-1000 convention).
K0N + e = `x_e25_cn` from the TK-1000 root (the window `fwd` rebuilt from the exchange archive, entry days to 10.12.2026); K5N + e = `k5n_e25` from the TK-999 root (the stored `fwd` of the bot's tree, to 08.12.2026, `forced` rows after 24.11 dropped as in ev_tape).
Market = `market.py` output. Writes report.txt, report.json, month.csv, week.csv, day.csv, trade_btc.csv into <out dir>.
"""
import csv
import datetime as dt
import json
import math
import os
import sys

import numpy as np
from scipy.stats import rankdata

sys.path.insert(1, "/data/tk985/code-s1b-a3")
import ev_tape as T  # noqa: E402

SEED, B = 1001, 10000
ROOT_K0, ROOT_K5 = "/data/tk1000/p/run", "/data/tk999/p/run"
D0, D1 = dt.date(2025, 8, 1), dt.date(2026, 12, 10)
CRITIC = {  # TK-999 critic table (docs/research/reviews/tk999-critic-2026-12-11.md), base 2,5 % stop, K0N: month % (stops n)
    "2025-08": (-2.14, 5), "2025-09": (-0.22, 4), "2025-10": (-0.01, 7), "2025-11": (10.46, 2), "2025-12": (7.16, 2), "2026-01": (5.22, 4), "2026-02": (4.28, 1), "2026-03": (1.36, 2),
    "2026-04": (3.58, 3), "2026-05": (8.48, 2), "2026-06": (-0.12, 4), "2026-07": (1.87, 2), "2026-08": (1.90, 2), "2026-09": (5.30, 1), "2026-10": (0.04, 1), "2026-11": (3.30, 0)}
OUT = []


def P(s=""):
    OUT.append(s)


def f(v, d=2, sign=True):
    if v is None or (isinstance(v, float) and not math.isfinite(v)):
        return "—"
    s = f"{v:+.{d}f}" if sign else f"{v:.{d}f}"
    return s.replace(".", ",")


# ───────────────────────────── statistics ─────────────────────────────
def pear(x, y):
    x, y = np.asarray(x, float), np.asarray(y, float)
    xm, ym = x - x.mean(), y - y.mean()
    d = math.sqrt((xm ** 2).sum() * (ym ** 2).sum())
    return float((xm * ym).sum() / d) if d > 0 else float("nan")


def spear(x, y):
    return pear(rankdata(x), rankdata(y))


def rowcorr(X, Y):
    Xm, Ym = X - X.mean(1, keepdims=True), Y - Y.mean(1, keepdims=True)
    d = np.sqrt((Xm ** 2).sum(1) * (Ym ** 2).sum(1))
    with np.errstate(invalid="ignore", divide="ignore"):
        return (Xm * Ym).sum(1) / d


def boot_idx(rng, n, block):
    if block <= 1:
        return rng.integers(0, n, size=(B, n))
    nb = -(-n // block)
    st = rng.integers(0, n - block + 1, size=(B, nb))
    return (st[:, :, None] + np.arange(block)[None, None, :]).reshape(B, -1)[:, :n]


def analyse(x, y, block=1, seed=SEED):
    """Spearman and Pearson of x, y; 90 % bootstrap interval of the Spearman (moving blocks if block > 1); permutation p (two-sided and toward negative / positive)."""
    x, y = np.asarray(x, float), np.asarray(y, float)
    n = len(x)
    r = spear(x, y)
    rng = np.random.default_rng(seed)
    idx = boot_idx(rng, n, block)
    rs = rowcorr(rankdata(x[idx], axis=1), rankdata(y[idx], axis=1))
    lo, hi = np.nanpercentile(rs, [5, 95])
    ry = rankdata(y)
    rx = rankdata(x)
    perm = rowcorr(np.broadcast_to(rx, (B, n)), np.stack([rng.permutation(ry) for _ in range(B)]))
    return dict(n=n, rho=r, lo=float(lo), hi=float(hi), pearson=pear(x, y), p2=float((np.abs(perm) >= abs(r) - 1e-12).mean()), p_neg=float((perm <= r + 1e-12).mean()), p_pos=float((perm >= r - 1e-12).mean()))


def cell(a):
    return f"{f(a['rho'])} [{f(a['lo'])}; {f(a['hi'])}]"


# ───────────────────────────── market ─────────────────────────────
class Mkt:
    def __init__(self, path):
        z = np.load(path)
        self.O, self.H, self.L, self.C = z["O"], z["H"], z["L"], z["C"]
        self.syms = [str(s) for s in z["syms"]]
        self.day0 = int(z["day0"][0])
        self.btc = self.syms.index("BTCUSDT")
        self.btc_min, self.btc_t0 = z["btc_min"], int(z["btc_t0_min"][0])

    def ix(self, d):
        return (d - D0).days

    def period(self, a, b, cover=0.9):
        """Market numbers of the days a..b (day indices, inclusive)."""
        O, H, L, C = self.O, self.H, self.L, self.C
        nd = b - a + 1
        cnt = np.isfinite(O[:, a:b + 1]).sum(1)
        ok = np.isfinite(O[:, a]) & np.isfinite(C[:, b]) & (cnt >= math.ceil(cover * nd))
        ret = C[ok, b] / O[ok, a] - 1
        rg = ((H[:, a:b + 1] - L[:, a:b + 1]) / O[:, a:b + 1])
        rg = rg[np.isfinite(rg)]
        brg = (H[self.btc, a:b + 1] - L[self.btc, a:b + 1]) / O[self.btc, a:b + 1]
        return dict(n_c=int(ok.sum()), med=float(np.median(ret) * 100) if len(ret) else float("nan"), down=float((ret < 0).mean() * 100) if len(ret) else float("nan"),
                    btc=float((C[self.btc, b] / O[self.btc, a] - 1) * 100), vol=float(np.median(rg) * 100), btc_vol=float(np.nanmedian(brg) * 100),
                    mean=float(ret.mean() * 100) if len(ret) else float("nan"))


def months():
    out, d = [], D0
    while d <= D1:
        nxt = dt.date(d.year + (d.month == 12), d.month % 12 + 1, 1)
        e = min(nxt - dt.timedelta(1), D1)
        out.append((f"{d.year}-{d.month:02d}", d, e))
        d = nxt
    return out


def weeks():
    d = D0 + dt.timedelta((7 - D0.weekday()) % 7)          # first Monday
    out = []
    while d + dt.timedelta(6) <= D1:
        out.append((d.isoformat(), d, d + dt.timedelta(6)))
        d += dt.timedelta(7)
    return out


# ───────────────────────────── rows ─────────────────────────────
def load(root, cell_name, fwd_last):
    T.WINDOWS["fwd"] = ("2026-11-05", "2026-11-25", fwd_last)
    T.FWD_FORCED_AFTER = "2026-11-24"
    return [r for r in T.load_cell(root, cell_name)]


def agg(rows, lo, hi, fc=True):
    sel = [r for r in rows if lo <= r["day"] <= hi and (r["fc"] or not fc)]
    o = dict(n=len(sel), res=sum(r["pnl"] for r in sel) / 25.0)
    for c in ("stop", "small", "win"):
        v = [r["pnl"] / 25.0 for r in sel if r["cl"] == c]
        o[c] = (len(v), sum(v))
    o["stop_share"] = o["stop"][0] / o["n"] * 100 if o["n"] else float("nan")
    return o


def main(npz, out):
    os.makedirs(out, exist_ok=True)
    M = Mkt(npz)
    k0 = load(ROOT_K0, "x_e25_cn", "2026-12-10")
    k5 = load(ROOT_K5, "k5n_e25", "2026-12-08")
    P("# TK-1001 — month / week / day result of the base cell against the market")
    P(f"K0N + e = x_e25_cn, {sum(r['fc'] for r in k0)} first-come trades, entry days 2025-08-01 … 2026-12-10 (rows: {len(k0)} incl. overlapping); K5N + e = k5n_e25, {sum(r['fc'] for r in k5)} trades, entry days to 2026-12-08 (the stored forward window; the TK-1000 window has no K5N cell and no engine run was allowed).")
    P("Position = deposit; % of the deposit = P&L / 25; entry day UTC. Market: 539 contracts (c539), UTC days, 1-minute bars from the store.")
    # ── months
    ms = months()
    mrow = []
    for lab, a, b in ms:
        ia, ib = M.ix(a), M.ix(b)
        r0, r5 = agg(k0, a.isoformat(), b.isoformat()), agg(k5, a.isoformat(), min(b, dt.date(2026, 12, 8)).isoformat())
        r0all = agg(k0, a.isoformat(), b.isoformat(), fc=False)
        mk = M.period(ia, ib)
        mrow.append(dict(label=lab, a=a.isoformat(), b=b.isoformat(), days=(b - a).days + 1, k0=r0, k5=r5, setups=r0all["n"], **mk))
    # reproduction of the critic's table
    chk = {m["label"]: (m["k0"]["res"], m["k0"]["stop"][0]) for m in mrow}
    n13 = agg(k0, "2026-11-01", "2026-11-13")
    chk["2026-11"] = (n13["res"], n13["stop"][0])           # the critic's last month is the 13 days to 13.11
    bad = [(lab, chk[lab], CRITIC[lab]) for lab in CRITIC if abs(chk[lab][0] - CRITIC[lab][0]) > 0.006 or chk[lab][1] != CRITIC[lab][1]]
    P(f"Check against the TK-999 critic's 16-month table (K0N base, month % and stops n; Nov 2026 = the 13 days to 13.11): {len(CRITIC) - len(bad)} of {len(CRITIC)} months equal to 0,01 and the same stops n; differing: {bad if bad else 'none'}.")
    P()
    P("## Owner table — month | result % of the deposit | stops / small minuses / wins (n) | BTC month % | median of our 539 coins % | volatility (median daily range %)")
    P()
    P("| month | result % | stops / small / wins | BTC % | our coins median % | volatility % |")
    P("|---|---|---|---|---|---|")
    for m in mrow:
        k = m["k0"]
        lab = m["label"] + (f" ({m['days']} d)" if m["days"] < 28 else "")
        P(f"| {lab} | {f(k['res'])} | {k['stop'][0]} / {k['small'][0]} / {k['win'][0]} | {f(m['btc'], 1)} | {f(m['med'], 1)} | {f(m['vol'], 1, False)} |")
    tot = agg(k0, "2025-08-01", "2026-12-10")
    P(f"| Σ 17 months | {f(tot['res'])} | {tot['stop'][0]} / {tot['small'][0]} / {tot['win'][0]} | | | |")
    P()
    P("## Month detail — both cost lines (stops n · Σ %, small minuses n · Σ %, wins n · Σ %), setups, breadth, volatility, K5N beside")
    P()
    P("| month | K0N result | stops n · Σ | small n · Σ | wins n · Σ | trades | setups (all rows) | stop share % | win rate % | share of coins down % | BTC daily range % | coins in the median | K5N result | K5N stops / small / wins |")
    P("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for m in mrow:
        k, k5r = m["k0"], m["k5"]
        lab = m["label"] + (f" ({m['days']} d)" if m["days"] < 28 else "") + (" ·K5N to 08.12" if m["label"] == "2026-12" else "")
        P(f"| {lab} | {f(k['res'])} | {k['stop'][0]} · {f(k['stop'][1])} | {k['small'][0]} · {f(k['small'][1])} | {k['win'][0]} · {f(k['win'][1])} | {k['n']} | {m['setups']} | {f(k['stop_share'], 0, False)} | {f(k['win'][0] / max(k['n'], 1) * 100, 0, False)} | {f(m['down'], 0, False)} | {f(m['btc_vol'], 1, False)} | {m['n_c']} | "
          f"{f(k5r['res'])} | {k5r['stop'][0]} / {k5r['small'][0]} / {k5r['win'][0]} |")
    # ── weeks
    wk = []
    for lab, a, b in weeks():
        r0 = agg(k0, a.isoformat(), b.isoformat())
        r5 = agg(k5, a.isoformat(), b.isoformat()) if b <= dt.date(2026, 12, 8) else None
        mk = M.period(M.ix(a), M.ix(b), cover=1.0)
        wk.append(dict(label=lab, k0=r0, k5=r5, setups=agg(k0, a.isoformat(), b.isoformat(), fc=False)["n"], **mk))
    # ── days
    dy = []
    for i in range((D1 - D0).days + 1):
        d = D0 + dt.timedelta(i)
        s = d.isoformat()
        r0 = agg(k0, s, s)
        mk = M.period(i, i, cover=1.0)
        dy.append(dict(label=s, k0=r0, setups=agg(k0, s, s, fc=False)["n"], **mk))

    fall_d = np.array([d["med"] < 0 for d in dy], float)
    for m in mrow:
        m["fall"] = float(fall_d[M.ix(dt.date.fromisoformat(m["a"])):M.ix(dt.date.fromisoformat(m["b"])) + 1].mean() * 100)
    for w_ in wk:
        a_ = M.ix(dt.date.fromisoformat(w_["label"]))
        w_["fall"] = float(fall_d[a_:a_ + 7].mean() * 100)

    def vec(rows, key):
        out_ = []
        for r in rows:
            if key == "res":
                out_.append(r["k0"]["res"])
            elif key == "stop_share":
                out_.append(r["k0"]["stop_share"])
            elif key == "trades":
                out_.append(r["k0"]["n"])
            elif key == "setups":
                out_.append(r["setups"])
            else:
                out_.append(r[key])
        return np.array(out_, float)

    # ── C1 / C2
    P()
    P("## Correlation of the result with the market (Spearman ρ, 90 % bootstrap interval; permutation p one-sided toward the claim)")
    P()
    P(f"Months: 17 points (the last one is 10 days). Weeks: {len(wk)} full ISO weeks 04.08.2025 – 06.12.2026, blocks of 4. Days: {len(dy)} days, blocks of 7 (days without a trade = 0 %). Draws {B}, seed {SEED}.")
    P()
    P("| level | result vs | n | ρ [90 % interval] | Pearson | p (ρ ≤ observed) | verdict by the rule |")
    P("|---|---|---|---|---|---|---|")
    res = {}
    levels = [("month", mrow, 1), ("week", wk, 4), ("day", dy, 7)]
    for lv, rows, blk in levels:
        y = vec(rows, "res")
        for vn, key in (("median coin %", "med"), ("BTC %", "btc")):
            x = vec(rows, key)
            ok = np.isfinite(x)
            a = analyse(x[ok], y[ok], blk)
            v = "supported" if a["hi"] < 0 else ("contradicted" if a["rho"] >= 0 else "not shown")
            res[(lv, "res", key)] = a
            P(f"| {lv} | {vn} | {a['n']} | {cell(a)} | {f(a['pearson'])} | {f(a['p_neg'], 3, False)} | {v} |")
        if lv != "day":
            x, y2 = vec(rows, "med"), vec(rows, "stop_share")
            ok = np.isfinite(x) & np.isfinite(y2)
            a = analyse(x[ok], y2[ok], blk)
            res[(lv, "stop_share", "med")] = a
            v = "supported" if a["lo"] > 0 else ("contradicted" if a["rho"] <= 0 else "not shown")
            P(f"| {lv} | stop share vs median coin % (C2, claim: ρ > 0) | {a['n']} | {cell(a)} | {f(a['pearson'])} | {f(a['p_pos'], 3, False)} | {v} |")
    for lv, rows, blk in levels[:2]:
        y5 = np.array([r["k5"]["res"] if r["k5"] else np.nan for r in rows])
        x = vec(rows, "med")
        ok = np.isfinite(x) & np.isfinite(y5)
        a = analyse(x[ok], y5[ok], blk)
        res[(lv, "res_k5", "med")] = a
        P(f"| {lv} | K5N result vs median coin % (beside) | {a['n']} | {cell(a)} | {f(a['pearson'])} | {f(a['p_neg'], 3, False)} | beside |")
    # C3
    P()
    by = {m["label"]: m for m in mrow}
    c3 = [(lab, by[lab]["med"], by[lab]["med"] >= 0) for lab in ("2025-08", "2025-09", "2025-10")] + [(lab, by[lab]["med"], by[lab]["med"] < 0) for lab in ("2025-11", "2025-12")]
    P("C3 the named months (claim: Aug–Oct 2025 median coin ≥ 0, Nov–Dec 2025 < 0): " + "; ".join(f"{lab} {f(v, 1)} % → {'yes' if ok else 'NO'}" for lab, v, ok in c3) + f" → {sum(ok for _, _, ok in c3)} of 5.")
    # C4, leave-out
    P()
    P("C4 both years (months, median coin %; no interval, n too small): " + "; ".join(
        f"{nm} n={len(ix)} ρ {f(spear(vec([mrow[i] for i in ix], 'med'), vec([mrow[i] for i in ix], 'res')))} (BTC {f(spear(vec([mrow[i] for i in ix], 'btc'), vec([mrow[i] for i in ix], 'res')))})"
        for nm, ix in (("2025 (Aug–Dec)", [i for i, m in enumerate(mrow) if m['label'].startswith('2025')]), ("2026 (Jan–Dec, 12 mo)", [i for i, m in enumerate(mrow) if m['label'].startswith('2026')]))))
    y, x = vec(mrow, "res"), vec(mrow, "med")
    big = np.argsort(-np.abs(y))[:2]
    keep = [i for i in range(len(mrow)) if i not in big]
    a1 = analyse(x[keep], y[keep], 1)
    keep2 = [i for i, m in enumerate(mrow) if m["label"] not in ("2025-11", "2025-12")]
    a2 = analyse(x[keep2], y[keep2], 1)
    P(f"Leave-out (months, median coin %): without the two largest |result| ({', '.join(mrow[i]['label'] for i in big)}; found on these data) n={a1['n']} ρ {cell(a1)}; without Nov–Dec 2025 n={a2['n']} ρ {cell(a2)}.")
    # verdict
    sm = res[("month", "res", "med")]
    sw = res[("week", "res", "med")]
    sc2 = res[("month", "stop_share", "med")]
    c1m, c1w, c2m = sm["hi"] < 0, sw["hi"] < 0, sc2["lo"] > 0
    verdict = "supported" if (c1m and c1w and c2m) else "partly" if (c1m or c1w) else "contradicted" if (sm["rho"] >= 0 and sw["rho"] >= 0) else "not shown"
    P()
    P(f"Verdict by the written rule: C1 months {'yes' if c1m else 'no'}, C1 weeks {'yes' if c1w else 'no'}, C2 months {'yes' if c2m else 'no'} → «{verdict}».")
    # ── other variables
    P()
    P("## What else differs — Spearman ρ of the result with each variable (description; every cell is a look: 9 variables × 3 levels − 2 undefined = 25 looks; about 35 distinct looks in this report)")
    P()
    P("| variable | month ρ [90 %] | week ρ [90 %] | day ρ [90 %] |")
    P("|---|---|---|---|")
    vars_ = [("trades n", "trades"), ("setups n (all rows)", "setups"), ("stop share %", "stop_share"), ("volatility (median daily range)", "vol"), ("BTC daily range", "btc_vol"),
             ("share of coins down", "down"), ("share of falling days (median coin day < 0)", "fall"), ("median coin return", "med"), ("BTC return", "btc")]
    other = {}
    for nm, key in vars_:
        cells = []
        for lv, rows, blk in levels:
            if key in ("stop_share", "fall") and lv == "day":
                cells.append("—")
                continue
            x, y = vec(rows, key), vec(rows, "res")
            ok = np.isfinite(x)
            a = analyse(x[ok], y[ok], blk)
            other[(lv, key)] = a
            cells.append(cell(a))
        P(f"| {nm} | {cells[0]} | {cells[1]} | {cells[2]} |")
    P("Stop share and share of falling days are not defined at the day level (days with 0 trades; a day is one day).")
    # good vs bad months
    P()
    P("## Good and bad months side by side (months sorted by result; medians of the five best and the five worst, found on these data — a description, not a split)")
    P()
    srt = sorted(mrow, key=lambda m: -m["k0"]["res"])
    top, bot = srt[:5], srt[-5:]
    P("| group | months | result % median | trades n median | stop share % median | win rate % median | setups median | volatility % median | share of coins down % median | median coin % median | BTC % median |")
    P("|---|---|---|---|---|---|---|---|---|---|---|")
    for nm, g in (("5 best", top), ("5 worst", bot)):
        md = lambda fn: float(np.median([fn(m) for m in g]))
        P(f"| {nm} | {', '.join(m['label'] for m in g)} | {f(md(lambda m: m['k0']['res']))} | {md(lambda m: m['k0']['n']):.0f} | {f(md(lambda m: m['k0']['stop_share']), 0, False)} | {f(md(lambda m: m['k0']['win'][0] / max(m['k0']['n'], 1) * 100), 0, False)} | {md(lambda m: m['setups']):.0f} | {f(md(lambda m: m['vol']), 1, False)} | {f(md(lambda m: m['down']), 0, False)} | {f(md(lambda m: m['med']), 1)} | {f(md(lambda m: m['btc']), 1)} |")
    # ── trade level
    P()
    P("## Trade level — BTC move during each trade's hold (entry minute open → exit minute close) against the trade's %")
    P()
    t0 = M.btc_t0
    tr = []
    for r in k0:
        if not r["fc"]:
            continue
        i, j = r["ent"] // 60000 - t0, r["ext"] // 60000 - t0
        if 0 <= i < len(M.btc_min) and 0 <= j < len(M.btc_min) and M.btc_min[i, 0] > 0 and M.btc_min[j, 3] > 0:
            tr.append((r["day"], r["sym"], r["cl"], r["pnl"] / 25.0, (M.btc_min[j, 3] / M.btc_min[i, 0] - 1) * 100, (r["ext"] - r["ent"]) / 60000.0))
    with open(f"{out}/trade_btc.csv", "w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(["day", "sym", "class", "pct", "btc_move_pct", "hold_min"])
        w.writerows(tr)
    pc, bm, hold = np.array([t[3] for t in tr]), np.array([t[4] for t in tr]), np.array([t[5] for t in tr])
    P(f"{len(tr)} of {sum(r['fc'] for r in k0)} trades have a BTC minute at both ends. Median hold {np.median(hold):.1f} min (p90 {np.percentile(hold, 90):.0f} min); stops {np.median([t[5] for t in tr if t[2] == 'stop']):.0f} min, small minuses {np.median([t[5] for t in tr if t[2] == 'small']):.1f} min, wins {np.median([t[5] for t in tr if t[2] == 'win']):.1f} min.")
    P()
    P("| class | n | median BTC move during the hold % | mean % | share with BTC down % |")
    P("|---|---|---|---|---|")
    for cl in ("stop", "small", "win"):
        v = np.array([t[4] for t in tr if t[2] == cl])
        P(f"| {cl} | {len(v)} | {f(np.median(v), 3)} | {f(v.mean(), 3)} | {f((v < 0).mean() * 100, 0, False)} |")
    from scipy.stats import fisher_exact
    cls = np.array([t[2] for t in tr])
    dn = bm < 0
    P()
    P(f"BTC down during the hold: stops {int(dn[cls == 'stop'].sum())} of {int((cls == 'stop').sum())} against the other trades {int(dn[cls != 'stop'].sum())} of {int((cls != 'stop').sum())}; Fisher exact p = {fisher_exact([[int(dn[cls == 'stop'].sum()), int((cls == 'stop').sum() - dn[cls == 'stop'].sum())], [int(dn[cls != 'stop'].sum()), int((cls != 'stop').sum() - dn[cls != 'stop'].sum())]])[1]:.3f} (a look).")
    a = analyse(bm, pc, 1)
    P()
    P(f"Spearman(BTC move during the hold, trade %) over trades = {cell(a)} (trade-level resample: trades of one day overlap in time, so the interval is too narrow — a description). Trade P&L per 1 % of BTC move (slope, OLS) {f(float(np.polyfit(bm, pc, 1)[0]), 2)} % per %.")
    # ── day split: the claim on its own clock
    P()
    P("## The claim on days — result on days when the market (median coin of the 539, UTC day) fell against days when it rose (threshold 0 = the claim itself, not chosen after the outcome)")
    P()
    upd = np.array([d["med"] > 0 for d in dy])
    rd = vec(dy, "res")
    P("| days | n days | days with a trade | trades | stops n · Σ % | small n · Σ % | wins n · Σ % | Σ % | Σ % per day | stop share % |")
    P("|---|---|---|---|---|---|---|---|---|---|")
    for nm, msk in (("market fell (median coin < 0)", ~upd), ("market rose (median coin > 0)", upd)):
        g = [d for d, mk_ in zip(dy, msk) if mk_]
        st = lambda c: (sum(d["k0"][c][0] for d in g), sum(d["k0"][c][1] for d in g))
        n_ = sum(d["k0"]["n"] for d in g)
        P(f"| {nm} | {len(g)} | {sum(d['k0']['n'] > 0 for d in g)} | {n_} | {st('stop')[0]} · {f(st('stop')[1])} | {st('small')[0]} · {f(st('small')[1])} | {st('win')[0]} · {f(st('win')[1])} | {f(sum(d['k0']['res'] for d in g))} | {f(sum(d['k0']['res'] for d in g) / max(len(g), 1))} | {f(st('stop')[0] / max(n_, 1) * 100, 1, False)} |")
    rng2 = np.random.default_rng(SEED + 2)
    idx = boot_idx(rng2, len(dy), 7)
    mu = lambda m_: (rd[idx] * m_[idx]).sum(1) / np.maximum(m_[idx].sum(1), 1)
    dif = mu(upd.astype(float)) - mu((~upd).astype(float))
    lo_, hi_ = np.percentile(dif, [5, 95])
    P()
    P(f"Mean daily result on rising days minus on falling days: {f(rd[upd].mean() - rd[~upd].mean(), 3)} pp a day, 90 % interval (blocks of 7 days) [{f(lo_, 3)}; {f(hi_, 3)}] (the claim says this is negative).")
    # ── stops
    P()
    P("## Stops — are they clustered in time (description; the 3-month split is post hoc)")
    P()
    st_all = [r for r in k0 if r["fc"] and r["cl"] == "stop"]
    pstop = len(st_all) / sum(r["fc"] for r in k0)
    rng3 = np.random.default_rng(SEED + 3)
    obs = np.array([m["k0"]["stop"][0] for m in mrow], float)
    tn = np.array([m["k0"]["n"] for m in mrow])
    exp_ = tn * pstop
    chi = ((obs - exp_) ** 2 / exp_).sum()
    sim = rng3.binomial(tn[None, :], pstop, size=(20000, len(tn)))
    chis = ((sim - exp_) ** 2 / exp_).sum(1)
    P(f"Pooled stop rate {pstop * 100:.1f} % ({len(st_all)} of {sum(r['fc'] for r in k0)}). Months: observed stops {obs.astype(int).tolist()} against expected at the pooled rate {[round(float(x), 1) for x in exp_]}; χ² = {chi:.1f}, Monte-Carlo p = {(chis >= chi).mean():.3f} (20 000 binomial draws).")
    a_ = sum(m["k0"]["stop"][0] for m in mrow[:3])
    an = sum(m["k0"]["n"] for m in mrow[:3])
    b_, bn = len(st_all) - a_, sum(r["fc"] for r in k0) - an
    from scipy.stats import fisher_exact
    P(f"Aug–Oct 2025 {a_} stops of {an} trades ({a_ / an * 100:.1f} %) against the other 14 months {b_} of {bn} ({b_ / bn * 100:.1f} %); Fisher exact p = {fisher_exact([[a_, an - a_], [b_, bn - b_]])[1]:.3f} (a split chosen after the outcome: «фрейминг» until a second period shows it).")
    wa_ = sum(m["k0"]["win"][0] for m in mrow[:3])
    wb_ = sum(r["fc"] and r["cl"] == "win" for r in k0) - wa_
    P(f"Win rate Aug–Oct 2025 {wa_} of {an} ({wa_ / an * 100:.1f} %) against the other 14 months {wb_} of {bn} ({wb_ / bn * 100:.1f} %); Fisher exact p = {fisher_exact([[wa_, an - wa_], [wb_, bn - wb_]])[1]:.3f} (same post hoc split).")
    sA = {c: (sum(m["k0"][c][0] for m in mrow[:3]), sum(m["k0"][c][1] for m in mrow[:3])) for c in ("stop", "small", "win")}
    sN = {c: (sum(m["k0"][c][0] for m in mrow[3:5]), sum(m["k0"][c][1] for m in mrow[3:5])) for c in ("stop", "small", "win")}
    P(f"Cost lines, Aug–Oct 2025 (147 trades): stops {sA['stop'][0]} · {f(sA['stop'][1])}, small minuses {sA['small'][0]} · {f(sA['small'][1])}, wins {sA['win'][0]} · {f(sA['win'][1])} = {f(sum(v[1] for v in sA.values()))}; Nov–Dec 2025 ({sum(v[0] for v in sN.values())} trades): stops {sN['stop'][0]} · {f(sN['stop'][1])}, small {sN['small'][0]} · {f(sN['small'][1])}, wins {sN['win'][0]} · {f(sN['win'][1])} = {f(sum(v[1] for v in sN.values()))}.")
    P()
    P("Stops of Aug–Oct 2025 (entry day UTC, coin, trade %, hold min, BTC move during the hold %, the day's median coin %):")
    P()
    P("| day | coin | trade % | hold min | BTC move % | day median coin % |")
    P("|---|---|---|---|---|---|")
    dmed = {d["label"]: d["med"] for d in dy}
    with open(f"{out}/stops.csv", "w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(["day", "sym", "pct", "hold_min", "btc_move_pct", "day_med_coin_pct"])
        for r in st_all:
            i, j = r["ent"] // 60000 - t0, r["ext"] // 60000 - t0
            bmv = (M.btc_min[j, 3] / M.btc_min[i, 0] - 1) * 100
            w.writerow([r["day"], r["sym"], f"{r['pnl'] / 25:.3f}", f"{(r['ext'] - r['ent']) / 60000:.1f}", f"{bmv:.3f}", f"{dmed[r['day']]:.2f}"])
            if r["day"] < "2025-11-01":
                P(f"| {r['day']} | {r['sym']} | {f(r['pnl'] / 25)} | {(r['ext'] - r['ent']) / 60000:.0f} | {f(bmv, 2)} | {f(dmed[r['day']], 1)} |")
    sd = np.array([dmed[r["day"]] for r in st_all])
    P()
    P(f"All {len(st_all)} stops: the day's median coin return < 0 on {int((sd < 0).sum())}, > 0 on {int((sd > 0).sum())}; for all 639 trades: < 0 on {sum(1 for r in k0 if r['fc'] and dmed[r['day']] < 0)}, > 0 on {sum(1 for r in k0 if r['fc'] and dmed[r['day']] > 0)}.")
    # ── year split of the coin / market regime (description)
    P()
    P("## Market regime by month, our trades and breadth (descriptive)")
    P()
    P("| month | mean coin return % | median coin return % | BTC % | share down % | coins | volatility % |")
    P("|---|---|---|---|---|---|---|")
    for m in mrow:
        P(f"| {m['label']} | {f(m['mean'], 1)} | {f(m['med'], 1)} | {f(m['btc'], 1)} | {f(m['down'], 0, False)} | {m['n_c']} | {f(m['vol'], 1, False)} |")
    # power
    P()
    rng = np.random.default_rng(SEED + 1)
    P("## What the check can see — under a pure null (result independent of the market), the 95th percentile of |ρ| at each n")
    P()
    for n_, lab in ((17, "17 months"), (len(wk), f"{len(wk)} weeks"), (len(dy), f"{len(dy)} days")):
        z = np.abs(rowcorr(np.stack([rankdata(rng.permutation(n_)) for _ in range(4000)]), np.broadcast_to(np.arange(1, n_ + 1, dtype=float), (4000, n_))))
        P(f"- {lab}: |ρ| ≥ {np.percentile(z, 95):.2f} is needed to leave the null (iid; autocorrelation of weeks / days makes the real bar higher).")
    # write
    open(f"{out}/report.txt", "w").write("\n".join(OUT) + "\n")
    for nm, rows in (("month", mrow), ("week", wk), ("day", dy)):
        with open(f"{out}/{nm}.csv", "w", newline="") as fh:
            w = csv.writer(fh)
            w.writerow(["period", "result_pct", "stops_n", "stops_pct", "small_n", "small_pct", "wins_n", "wins_pct", "trades", "setups", "btc_pct", "med_coin_pct", "mean_coin_pct", "share_down_pct", "vol_pct", "btc_vol_pct", "coins"])
            for m in rows:
                k = m["k0"]
                w.writerow([m["label"], f"{k['res']:.4f}", k["stop"][0], f"{k['stop'][1]:.4f}", k["small"][0], f"{k['small'][1]:.4f}", k["win"][0], f"{k['win'][1]:.4f}", k["n"], m["setups"],
                            f"{m['btc']:.4f}", f"{m['med']:.4f}", f"{m['mean']:.4f}", f"{m['down']:.2f}", f"{m['vol']:.4f}", f"{m['btc_vol']:.4f}", m["n_c"]])
    js = {f"{lv}:{a}:{b}": v for (lv, a, b), v in res.items()}
    js.update({f"other:{lv}:{k}": v for (lv, k), v in other.items()})
    js["verdict"] = verdict
    json.dump(js, open(f"{out}/report.json", "w"), ensure_ascii=False, indent=1)
    print("\n".join(OUT))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
