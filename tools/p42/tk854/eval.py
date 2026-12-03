#!/usr/bin/env python3
"""TK-854 (PS-1151): pre-touch exits ax 2 / ax 3 / tu 60 / tu 90 / tu 120 / nx 5 against the base В-254 (= TK-847 x4_t190_p3). Seconds, srv (numpy, pandas).

  python3 eval.py [batch-root]  -> /data/p42-tk854/tk854.sqlite, /data/p42-tk854/tables.md, /data/p42-tk854/result.json

Ids: base (gate vs TK-847 x4_t190_p3), a2 (ax=2), a3 (ax=3), t60 / t90 / t120 (tu), n5 (nx=5). Periods: A = 01.01-24.09.2026, B = 25.09-24.11.2026 (entry day UTC, own-window days); nothing from 25.11 on is read.
Money: engine notional 500 $ = leverage 1; owner money = leverage 3 (x3, 1 500 $ position, % of the 500 $ margin).
Delta: circular block bootstrap by days, 10 000 draws, block ceil(n^(1/3)), seed 854. Holm (m = 6): two-sided bootstrap p of the A+B delta; alpha_i = 0.05 / (m - rank) by ascending p; interval = bootstrap quantiles at alpha_i.
Rule (PS-1151): "better than the base" only if delta > 0 in A AND in B AND the Holm lower bound of the A+B delta > 0; "worse" if the Holm upper bound < 0; otherwise "not seen".
Mechanism: short-lots.csv (lot2 = lot 2 filled; net1 / net2 = lot P&L) joined to the trades on (sym, level, sig_ms).
"""
import json
import math
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, "/data/p42-tk824/code")
import lib824 as G  # noqa: E402
from lib824 import L  # noqa: E402

D = L.D
ROOT = sys.argv[1] if len(sys.argv) > 1 else "/data/p42-tk854/b1"
OUTD = "/data/p42-tk854"
DB = f"{OUTD}/tk854.sqlite"
MD = f"{OUTD}/tables.md"
REF847 = "/data/p42-tk847/batch"
SEED = 854
NB = 10000
BASE = "base"
NEW = ["ax", "tu", "nt"]
VARS = ["a2", "a3", "t60", "t90", "t120", "n5"]
ALL = ["base", "a2", "a3", "t60", "t90", "t120", "n5"]
DAYS = pd.date_range("2026-01-01", "2026-11-24", freq="D").date
POS = {d: i for i, d in enumerate(DAYS)}
SPLIT = D.fromisoformat("2026-09-24")
NA = int(sum(d <= SPLIT for d in DAYS))
SL = {"A": slice(0, NA), "B": slice(NA, len(DAYS)), "AB": slice(0, len(DAYS))}


def load(v, root):
    fr = []
    for w in L.WIN:
        tr = pd.read_csv(f"{root}/{w}/{v}/short-trades.csv")
        lots = pd.read_csv(f"{root}/{w}/{v}/short-lots.csv")
        k = ["sym", "level", "sig_ms"]
        assert not lots.duplicated(k).any() and not tr.duplicated(k).any(), (v, w)
        n0 = len(tr)
        tr = tr.merge(lots[k + ["lot2", "kind1", "net1", "net2"]], on=k, how="left", validate="1:1")
        assert len(tr) == n0 and tr.lot2.notna().all(), (v, w)
        tr["day"] = pd.to_datetime(tr.entry_ms + L.t0_ms(w), unit="ms").dt.date
        lo, hi = L.WIN[w][1], L.WIN[w][2]
        tr = tr[(tr.day >= D.fromisoformat(lo)) & (tr.day <= D.fromisoformat(hi))].copy()
        tr["win"] = w
        fr.append(tr)
    t = pd.concat(fr, ignore_index=True)
    t["usd1"] = t.net
    t["usd3"] = t.net * G.MULT
    t["period"] = t.day.map(L.period_of)
    t["month"] = [str(d)[:7] for d in t.day]
    t["both"] = t.lot2.astype(int) == 1
    return t[t.period.notna()].reset_index(drop=True)


def daily(t, col):
    s = np.zeros(len(DAYS))
    for d, x in zip(t.day, t[col]):
        s[POS[d]] += x
    return s


_IDX = {}


def _idx(n):
    if n not in _IDX:
        b = int(math.ceil(n ** (1 / 3)))
        rng = np.random.default_rng(SEED)
        k = int(math.ceil(n / b))
        st = rng.integers(0, n, size=(NB, k))
        _IDX[n] = ((st[:, :, None] + np.arange(b)[None, None, :]) % n).reshape(NB, -1)[:, :n]
    return _IDX[n]


def bsums(v):
    v = np.asarray(v, float)
    return v[_idx(len(v))].sum(axis=1)


def ci(sums, alpha=0.05):
    return float(np.quantile(sums, alpha / 2)), float(np.quantile(sums, 1 - alpha / 2))


def pval(sums):
    return float(min(1.0, 2 * min((sums <= 0).mean(), (sums >= 0).mean())))


def cell(t, base_ser, per, lev):
    col = f"usd{lev}"
    sl = SL[per]
    tp = t[t.period.isin(["A", "B"] if per == "AB" else [per])]
    s = daily(t, col)[sl]
    m = L.metrics(pd.Series(s), tp[col].values)
    ns, st = tp[tp.kind != "stop"], tp[tp.kind == "stop"]
    wn, ls = ns[ns[col] > 0], ns[ns[col] <= 0]
    r = {"period": per, "lev": lev, "sum_usd": m["sum_usd"], "pct_margin": m["sum_pct_margin"], "n_trades": m["n_trades"],
         "win_n": len(wn), "win_avg": float(wn[col].mean()) if len(wn) else 0.0, "loss_n": len(ls), "loss_avg": float(ls[col].mean()) if len(ls) else 0.0,
         "stops_n": len(st), "stops_usd": float(st[col].sum()), "stops_avg": float(st[col].mean()) if len(st) else 0.0,
         "mdd_usd": m["mdd_usd"], "mdd_pct": m["mdd_pct_margin"], "rehigh_longest": m["rehigh_longest_d"], "rehigh_mean": m["rehigh_mean_d"],
         "st1_n": int((~st.both).sum()), "st1_usd": float(st[~st.both][col].sum()), "st2_n": int(st.both.sum()), "st2_usd": float(st[st.both][col].sum()),
         "nw_n": int(tp.kind1.isin(NEW).sum()), "nw_usd": float(tp[tp.kind1.isin(NEW)][col].sum()),
         "rehigh_tail": m["rehigh_tail_d"], "sharpe_day": m["sharpe_day"], "compound_pct": m["compound_pct"], "win_rate": float((tp[col] > 0).mean()) if len(tp) else float("nan")}
    if base_ser is not None:
        d = s - base_ser[sl]
        lo, hi = ci(bsums(d))
        r.update({"delta_usd": float(d.sum()), "d_lo": lo, "d_hi": hi, "p2": pval(bsums(d)), "days_pos": int((d > 1e-9).sum()), "days_neg": int((d < -1e-9).sum())})
    return r


def main():
    tr = {i: load(i, ROOT) for i in ALL}
    gate = []
    for w in L.WIN:
        x = open(f"{ROOT}/{w}/{BASE}/short-trades.csv", "rb").read()
        y = open(f"{REF847}/{w}/x4_t190_p3/short-trades.csv", "rb").read()
        gate.append({"win": w, "id": BASE, "ref": "p42-tk847:x4_t190_p3", "bytes": len(x), "equal": x == y})
    gate = pd.DataFrame(gate)
    # same trades (signals, lot-2 fills) across lines?
    key = lambda t: set(zip(t.win, t.sym, t.level, t.sig_ms, t.entry_ms))  # noqa: E731
    kb = key(tr[BASE])
    same = {i: {"n": len(tr[i]), "common": len(key(tr[i]) & kb), "only_v": len(key(tr[i]) - kb), "only_base": len(kb - key(tr[i])),
                "lot2_n": int(tr[i].both.sum())} for i in ALL}
    ser = {(i, lev): daily(tr[i], f"usd{lev}") for i in ALL for lev in (1, 3)}
    rows = []
    for i in ALL:
        for per in ("A", "B", "AB"):
            for lev in (1, 3):
                c = cell(tr[i], None if i == BASE else ser[(BASE, lev)], per, lev)
                c["id"] = i
                rows.append(c)
    cells = pd.DataFrame(rows)

    def g(i, per, col, lev=1):
        x = cells[(cells.id == i) & (cells.period == per) & (cells.lev == lev)]
        return float(x[col].iloc[0]) if len(x) else float("nan")

    dsum = {v: bsums(ser[(v, 1)] - ser[(BASE, 1)]) for v in VARS}
    ps = [pval(dsum[v]) for v in VARS]
    order = sorted(range(len(VARS)), key=lambda i: ps[i])
    alpha = [0.0] * len(VARS)
    for r, i in enumerate(order):
        alpha[i] = 0.05 / (len(VARS) - r)
    out = []
    for k, v in enumerate(VARS):
        lo, hi = ci(dsum[v], alpha[k])
        dA, dB, dAB = g(v, "A", "delta_usd"), g(v, "B", "delta_usd"), g(v, "AB", "delta_usd")
        outcome = "better than the base" if (dA > 0 and dB > 0 and lo > 0) else ("worse than the base" if hi < 0 else "not seen")
        d = ser[(v, 1)] - ser[(BASE, 1)]
        top = np.sort(d)[::-1]
        out.append({"id": v, "dA_1": dA, "dB_1": dB, "dAB_1": dAB, "dA_3": g(v, "A", "delta_usd", 3), "dB_3": g(v, "B", "delta_usd", 3), "dAB_3": g(v, "AB", "delta_usd", 3),
                    "ci95_lo": g(v, "AB", "d_lo"), "ci95_hi": g(v, "AB", "d_hi"), "p2": ps[k], "holm_alpha": alpha[k], "holm_lo": lo, "holm_hi": hi, "outcome": outcome,
                    "dAB_minus_best_day": float(dAB - top[0]), "dAB_minus_best3_days": float(dAB - top[:3].sum()), "days_pos": int((d > 1e-9).sum()), "days_neg": int((d < -1e-9).sum())})
    outc = pd.DataFrame(out)
    # mechanism: lot-1-only vs both-lots trades, per period, lev 3
    mech = []
    for i in ALL:
        t = tr[i]
        for per in ("A", "B", "AB"):
            tp = t[t.period.isin(["A", "B"] if per == "AB" else [per])]
            o, b = tp[~tp.both], tp[tp.both]
            mech.append({"id": i, "period": per, "n": len(tp), "only1_n": len(o), "only1_usd3": float(o.usd3.sum()), "only1_stops": int((o.kind == "stop").sum()),
                         "both_n": len(b), "both_usd3": float(b.usd3.sum()), "both_stops": int((b.kind == "stop").sum()),
                         "net1_usd3": float(tp.net1.sum() * G.MULT), "net2_usd3": float(tp.net2.sum() * G.MULT)})
    mech = pd.DataFrame(mech)
    mon = []
    for i in ALL:
        for mo, gg in tr[i].groupby("month"):
            mon.append({"id": i, "month": mo, "n": len(gg), "usd3": float(gg.usd3.sum()), "win_rate": float((gg.usd3 > 0).mean()), "stops": int((gg.kind == "stop").sum())})
    mon = pd.DataFrame(mon)
    for nm, df in (("cells", cells), ("reading", outc), ("mech", mech), ("months", mon), ("gate", gate)):
        G.put(f"ps1151_{nm}", df, DB)
    json.dump({"reading": out, "same": same, "gate_all_equal": bool(gate.equal.all()), "gate_n": len(gate)}, open(f"{OUTD}/result.json", "w"), indent=1, default=str)

    f2 = lambda x: f"{x:+.2f}"  # noqa: E731
    md = ["## Gate (byte for byte, short-trades.csv)\n", f"base vs TK-847 x4_t190_p3: {int(gate.equal.sum())} / {len(gate)} equal\n",
          "Same trades as the base (window, coin, level, signal, entry): " + "; ".join(f"{i} {same[i]['common']}/{same[i]['n']} (only line {same[i]['only_v']}, only base {same[i]['only_base']}, lot 2 filled {same[i]['lot2_n']})" for i in ALL) + "\n"]
    md.append("## Reading (PS-1151, Holm over 6 on the A+B Δ, leverage 3 = owner money; leverage 1 = /3)\n")
    md.append("| cell | Δ A $ | Δ B $ | Δ A+B $ [95 % CI] | p (2-sided) | Holm α | Holm interval $ | Δ A+B minus best day / best 3 days | days Δ+ / Δ- | outcome |")
    md.append("|---|---|---|---|---|---|---|---|---|---|")
    for x in out:
        m3 = G.MULT
        md.append(f"| {x['id']} | {f2(x['dA_3'])} | {f2(x['dB_3'])} | {f2(x['dAB_3'])} [{f2(m3 * x['ci95_lo'])}; {f2(m3 * x['ci95_hi'])}] | {x['p2']:.3f} | {x['holm_alpha']:.4f} | [{f2(m3 * x['holm_lo'])}; {f2(m3 * x['holm_hi'])}] | {f2(m3 * x['dAB_minus_best_day'])} / {f2(m3 * x['dAB_minus_best3_days'])} | {x['days_pos']} / {x['days_neg']} | **{x['outcome']}** |")
    for lev in (3, 1):
        md.append(f"\n## Leverage {lev} ({'1 500 $ position, % of the 500 $ margin — owner money' if lev == 3 else '500 $ position, secondary'})\n")
        md.append("| cell | period | n | Σ $ | % margin | win rate | win n / avg $ | loss n / avg $ | stops n / Σ $ / avg | stops lot-1-only n / $ · both lots n / $ | new pre-touch exits n / $ | drawdown $ (% margin) | re-high longest / mean / tail d | Sharpe | Δ vs base $ [95 % CI] |")
        md.append("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
        for i in ALL:
            for per in ("A", "B", "AB"):
                x = cells[(cells.id == i) & (cells.period == per) & (cells.lev == lev)].iloc[0]
                dl = "—" if i == BASE else f"{f2(x.delta_usd)} [{f2(x.d_lo)}; {f2(x.d_hi)}]"
                md.append(f"| {i}{' (base)' if i == BASE else ''} | {per.replace('AB', 'A+B')} | {int(x.n_trades)} | {x.sum_usd:+.2f} | {x.pct_margin:+.1f} | {100 * x.win_rate:.1f} % | {int(x.win_n)} / {x.win_avg:+.2f} | {int(x.loss_n)} / {x.loss_avg:+.2f} | {int(x.stops_n)} / {x.stops_usd:+.2f} / {x.stops_avg:+.2f} | {int(x.st1_n)} / {x.st1_usd:+.2f} · {int(x.st2_n)} / {x.st2_usd:+.2f} | {int(x.nw_n)} / {x.nw_usd:+.2f} | {x.mdd_usd:.2f} ({x.mdd_pct:.1f}) | {int(x.rehigh_longest)} / {x.rehigh_mean:.1f} / {int(x.rehigh_tail)} | {x.sharpe_day:.2f} | {dl} |")
    md.append("\n## Mechanism: lot-1-only trades vs both-lots trades, leverage 3\n")
    md.append("| cell | period | trades | lot 2 filled n (share) | lot-1-only Σ $ (stops) | both-lots Σ $ (stops) | Σ lot 1 $ | Σ lot 2 $ |")
    md.append("|---|---|---|---|---|---|---|---|")
    for x in mech.itertuples():
        md.append(f"| {x.id} | {x.period.replace('AB', 'A+B')} | {x.n} | {x.both_n} ({100 * x.both_n / max(x.n, 1):.1f} %) | {x.only1_usd3:+.2f} ({x.only1_stops}) | {x.both_usd3:+.2f} ({x.both_stops}) | {x.net1_usd3:+.2f} | {x.net2_usd3:+.2f} |")
    md.append("\n## Cut trades: variant trades whose lot 1 closed by the new pre-touch exit (ax / tu / nt) vs the same signal in the base, leverage 3\n")
    md.append("| cell | base group | n | base Σ $ | variant Σ $ | Δ $ | base win n / loss n |")
    md.append("|---|---|---|---|---|---|---|")
    k = ["win", "sym", "level", "sig_ms"]
    bt = tr[BASE].copy()
    bt["grp"] = np.where(bt.both, "both lots", np.where(bt.kind == "stop", "lot-1-only stop", "lot-1-only other"))
    cutrows = []
    for v in VARS:
        j = tr[v][tr[v].kind1.isin(NEW)].merge(bt[k + ["grp", "usd3"]], on=k, how="left", suffixes=("", "_b"))
        for gname, gg in j.groupby(j.grp.fillna("no base trade")):
            cutrows.append({"id": v, "grp": gname, "n": len(gg), "base_usd3": float(gg.usd3_b.sum()), "var_usd3": float(gg.usd3.sum()),
                            "base_win": int((gg.usd3_b > 0).sum()), "base_loss": int((gg.usd3_b <= 0).sum())})
            md.append(f"| {v} | {gname} | {len(gg)} | {gg.usd3_b.sum():+.2f} | {gg.usd3.sum():+.2f} | {gg.usd3.sum() - gg.usd3_b.sum():+.2f} | {int((gg.usd3_b > 0).sum())} / {int((gg.usd3_b <= 0).sum())} |")
        nb = tr[v][k].merge(bt[k], on=k, how="outer", indicator=True)
        md.append(f"| {v} | signals only in variant / only in base | {int((nb._merge == 'left_only').sum())} / {int((nb._merge == 'right_only').sum())} | | | | |")
    G.put("ps1151_cut", pd.DataFrame(cutrows), DB)
    md.append("\n## Per month, leverage 3: Σ $ (% of margin) · win rate · Δ vs base $ (% margin, win rate pp)\n")
    months = sorted(mon.month.unique())
    md.append("| month | " + " | ".join(f"{i}" for i in ALL) + " |")
    md.append("|---|" + "---|" * len(ALL))
    bm = mon[mon.id == BASE].set_index("month")
    for mo in months:
        cv = []
        for i in ALL:
            mm = mon[mon.id == i].set_index("month")
            if mo not in mm.index:
                cv.append("—")
                continue
            r = mm.loc[mo]
            s = f"{r.usd3:+.1f} ({100 * r.usd3 / 500:+.1f} %) · {100 * r.win_rate:.0f} %"
            if i != BASE and mo in bm.index:
                b = bm.loc[mo]
                s += f" · Δ {r.usd3 - b.usd3:+.1f} ({100 * (r.usd3 - b.usd3) / 500:+.1f} %, {100 * (r.win_rate - b.win_rate):+.1f} pp)"
            cv.append(s)
        md.append(f"| {mo} | " + " | ".join(cv) + " |")
    open(MD, "w", encoding="utf-8").write("\n".join(md) + "\n")
    print("\n".join(md))


if __name__ == "__main__":
    main()
