#!/usr/bin/env python3
"""TK-851 (PS-1148): first-lot zone `e` grid 0,40 ... 0,10 on the base (R2 + nc24 = 190 000). Reads engine outputs of run.sh (var.txt); seconds. srv (numpy, pandas).

  python3 eval.py [batch-root]  -> /data/p42-tk851/tk851.sqlite, /data/p42-tk851/tables.md, /data/p42-tk851/result.json

Ids: e40 e35 e30(= base) e25 e20 e15 e10; `<id>_p1` = the same with p=1 (one position at a time, reference column, preferences p. 44).
Periods: A = 01.01-24.09.2026, B = 25.09-24.11.2026 (entry day UTC, own-window days); nothing from 25.11 on is read. Money: engine notional 500 $ = leverage 1 (% of the 500 $ margin); x3 = leverage 3 (1 500 $ position).
Delta against the base e30: circular block bootstrap by days, 10 000 draws, block ceil(n^(1/3)), seed 851. Reading (PS-1148): "a better point" for a variant only if delta > 0 in A AND in B AND the Holm-adjusted (m = 6) lower bound of the A+B delta > 0; otherwise "0,30 stands / not seen".
Holm (as TK-850): two-sided bootstrap p of the A+B delta; levels alpha_i = 0.05 / (m - rank) by ascending p; the interval of variant i = bootstrap quantiles at alpha_i.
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
ROOT = sys.argv[1] if len(sys.argv) > 1 else "/data/p42-tk851/b1"
OUTD = "/data/p42-tk851"
DB = f"{OUTD}/tk851.sqlite"
MD = f"{OUTD}/tables.md"
REF847 = "/data/p42-tk847/batch"
SEED = 851
NB = 10000
EV = {"e40": 0.40, "e35": 0.35, "e30": 0.30, "e25": 0.25, "e20": 0.20, "e15": 0.15, "e10": 0.10}
BASE = "e30"
VARS = [i for i in EV if i != BASE]
ALL = list(EV)
DAYS = pd.date_range("2026-01-01", "2026-11-24", freq="D").date
POS = {d: i for i, d in enumerate(DAYS)}
SPLIT = D.fromisoformat("2026-09-24")
NA = int(sum(d <= SPLIT for d in DAYS))
SL = {"A": slice(0, NA), "B": slice(NA, len(DAYS)), "AB": slice(0, len(DAYS))}


def load(v, root=None):
    """Own-window trades of an id: csv + detail (level price) joined on (sym, level, sig_ms, entry_ms); usd1 = engine net, usd3 = x3."""
    root = root or ROOT
    fr = []
    for w in L.WIN:
        tr = pd.read_csv(f"{root}/{w}/{v}/short-trades.csv")
        det = {}
        try:
            for s in open(f"{root}/{w}/{v}/short-detail.jsonl", encoding="utf-8"):
                d = json.loads(s)
                det[(d["sym"], int(d["level"]), int(d["sig_ms"]), int(d["entry_ms"]))] = (d.get("level_px_e8", float("nan")), d.get("old_entry_px_e8", float("nan")))
        except FileNotFoundError:
            pass
        lp = [det.get((r.sym, int(r.level), int(r.sig_ms), int(r.entry_ms)), (float("nan"), float("nan"))) for r in tr.itertuples()]
        tr["level_px_e8"] = [x[0] for x in lp]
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
    t["lv"] = list(zip(t.win, t.sym, t.level))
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
         "rehigh_tail": m["rehigh_tail_d"], "sharpe_day": m["sharpe_day"], "compound_pct": m["compound_pct"], "win_rate": float((tp[col] > 0).mean()) if len(tp) else float("nan")}
    if base_ser is not None:
        d = s - base_ser[sl]
        lo, hi = ci(bsums(d))
        r.update({"delta_usd": float(d.sum()), "d_lo": lo, "d_hi": hi, "p2": pval(bsums(d)), "days_pos": int((d > 1e-9).sum()), "days_neg": int((d < -1e-9).sum())})
    return r


def mech(tv, tb, e):
    """By levels (window, coin, level) against the base e30: common / new (traded at e, not by the base) / lost (base only); lev 1 sums; lot-1 price vs base on common levels in bp (short: higher fill = better)."""
    def agg(t):
        m = {}
        for r in t.itertuples():
            a = m.setdefault(r.lv, {"u1": 0.0, "n": 0, "stop": False, "px": r.entry_px_e8, "lvl": r.level_px_e8})
            a["u1"] += r.usd1
            a["n"] += 1
            a["stop"] |= r.kind == "stop"
        return m
    v, b = agg(tv), agg(tb)
    com = [k for k in v if k in b]
    new = [k for k in v if k not in b]
    lost = [k for k in b if k not in v]
    s = lambda m, ks, f="u1": sum(m[k][f] for k in ks)  # noqa: E731
    gain = [(v[k]["px"] - b[k]["px"]) / b[k]["px"] * 1e4 for k in com if b[k]["px"] > 0 and v[k]["px"] > 0]
    dist = [(v[k]["lvl"] - v[k]["px"]) / v[k]["lvl"] * 1e4 for k in v if v[k]["lvl"] == v[k]["lvl"] and v[k]["lvl"] > 0]
    eps = 0.005 / 3
    d = {"e": e, "n_v": len(v), "n_b": len(b), "com_n": len(com), "new_n": len(new), "lost_n": len(lost),
         "share_v_in_base": len(com) / len(v) if v else float("nan"), "share_base_kept": len(com) / len(b) if b else float("nan"),
         "gain_bp_mean": float(np.mean(gain)) if gain else float("nan"), "gain_bp_med": float(np.median(gain)) if gain else float("nan"),
         "dist_bp_mean": float(np.mean(dist)) if dist else float("nan"),
         "com_d1": s(v, com) - s(b, com), "com_better": sum(1 for k in com if v[k]["u1"] > b[k]["u1"] + eps), "com_worse": sum(1 for k in com if v[k]["u1"] < b[k]["u1"] - eps),
         "com_stop_new_n": sum(1 for k in com if v[k]["stop"] and not b[k]["stop"]), "com_stop_gone_n": sum(1 for k in com if b[k]["stop"] and not v[k]["stop"]),
         "new_u1": s(v, new), "new_stops_n": sum(1 for k in new if v[k]["stop"]), "new_stops_u1": s(v, [k for k in new if v[k]["stop"]]),
         "lost_u1": s(b, lost), "lost_stops_n": sum(1 for k in lost if b[k]["stop"]), "lost_stops_u1": s(b, [k for k in lost if b[k]["stop"]])}
    d["delta_u1"] = d["com_d1"] + d["new_u1"] - d["lost_u1"]
    return d


def main():
    ids = ALL + [f"{i}_p1" for i in ALL]
    tr = {i: load(i) for i in ids}
    gate = []
    for w in L.WIN:
        for a, b in (("e30", "x4_t190_p3"), ("e30_p1", "x4_t190_p1")):
            x = open(f"{ROOT}/{w}/{a}/short-trades.csv", "rb").read()
            y = open(f"{REF847}/{w}/{b}/short-trades.csv", "rb").read()
            gate.append({"win": w, "id": a, "ref": b, "bytes": len(x), "equal": x == y})
    gate = pd.DataFrame(gate)
    ser = {(i, lev): daily(tr[i], f"usd{lev}") for i in ids for lev in (1, 3)}
    rows = []
    for i in ids:
        b = f"{BASE}_p1" if i.endswith("_p1") else BASE
        for per in ("A", "B", "AB"):
            for lev in (1, 3):
                c = cell(tr[i], ser[(b, lev)] if i != b else None, per, lev)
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
        better = dA > 0 and dB > 0 and lo > 0
        d = ser[(v, 1)] - ser[(BASE, 1)]
        top = np.sort(d)[::-1]
        out.append({"id": v, "e": EV[v], "dA_1": dA, "dB_1": dB, "dAB_1": dAB, "dAB_3": g(v, "AB", "delta_usd", 3), "ci95_lo": g(v, "AB", "d_lo"), "ci95_hi": g(v, "AB", "d_hi"), "p2": ps[k],
                    "holm_alpha": alpha[k], "holm_lo": lo, "holm_hi": hi, "A_pos": dA > 0, "B_pos": dB > 0,
                    "outcome": "a better point" if better else "0,30 stands / not seen", "dAB_minus_best_day": float(dAB - top[0]), "dAB_minus_best3_days": float(dAB - top[:3].sum()),
                    "days_pos": int((d > 1e-9).sum()), "days_neg": int((d < -1e-9).sum())})
    outc = pd.DataFrame(out)
    mrows = [mech(tr[v], tr[BASE], EV[v]) | {"id": v} for v in VARS]
    mech_df = pd.DataFrame(mrows)
    mon = []
    for i in ALL:
        for mo, gg in tr[i].groupby("month"):
            mon.append({"id": i, "month": mo, "n": len(gg), "usd1": float(gg.usd1.sum()), "stops": int((gg.kind == "stop").sum())})
    mon = pd.DataFrame(mon)
    win_rows = []
    for v in VARS:
        for w in L.WIN:
            a = tr[v][tr[v].win == w].usd1.sum() - tr[BASE][tr[BASE].win == w].usd1.sum()
            win_rows.append({"id": v, "win": w, "delta_usd1": float(a)})
    winr = pd.DataFrame(win_rows)
    for nm, df in (("cells", cells), ("outcome", outc), ("mech", mech_df), ("months", mon), ("windows", winr), ("gate", gate)):
        G.put(f"ps1148_{nm}", df, DB)
    json.dump({"outcome": out, "gate_all_equal": bool(gate.equal.all()), "gate_n": len(gate)}, open(f"{OUTD}/result.json", "w"), indent=1, default=str)

    f2 = lambda x: f"{x:+.2f}"  # noqa: E731
    md = []
    md.append("## Gate (e30 line against the TK-847 batch, byte for byte, short-trades.csv)\n")
    md.append(f"{int(gate.equal.sum())} / {len(gate)} equal; " + ", ".join(f"{a}:{int(gate[gate.id == a].equal.sum())}/10" for a in ("e30", "e30_p1")) + "\n")
    md.append("## The curve over e (leverage 1, 500 $ position; A+B Σ and Δ vs e30)\n")
    md.append("| e % | A Σ $ | B Σ $ | A+B Σ $ | % of 500 $ | trades | stops n / Σ $ | Δ A | Δ B | Δ A+B [95 % CI] | Holm interval | outcome |")
    md.append("|---|---|---|---|---|---|---|---|---|---|---|---|")
    for i in ALL:
        a, b, ab = (cells[(cells.id == i) & (cells.period == p) & (cells.lev == 1)].iloc[0] for p in ("A", "B", "AB"))
        if i == BASE:
            md.append(f"| {EV[i]:.2f} (base) | {a.sum_usd:+.2f} | {b.sum_usd:+.2f} | {ab.sum_usd:+.2f} | {ab.pct_margin:+.1f} | {int(ab.n_trades)} | {int(ab.stops_n)} / {ab.stops_usd:+.2f} | — | — | — | — | — |")
        else:
            x = next(o for o in out if o["id"] == i)
            md.append(f"| {EV[i]:.2f} | {a.sum_usd:+.2f} | {b.sum_usd:+.2f} | {ab.sum_usd:+.2f} | {ab.pct_margin:+.1f} | {int(ab.n_trades)} | {int(ab.stops_n)} / {ab.stops_usd:+.2f} | {f2(x['dA_1'])} | {f2(x['dB_1'])} | {f2(x['dAB_1'])} [{f2(x['ci95_lo'])}; {f2(x['ci95_hi'])}] | [{f2(x['holm_lo'])}; {f2(x['holm_hi'])}] | {x['outcome']} |")
    for lev in (1, 3):
        md.append(f"\n## Leverage {lev} ({'500 $ position, % of margin 500 $' if lev == 1 else '1 500 $ position = margin 500 $ x 3'})\n")
        md.append("| e % | period | n | Σ $ | % margin | win rate | win n / avg $ | loss n / avg $ | stops n / Σ $ (avg) | drawdown $ (% margin) | re-high longest / mean / tail d | Sharpe | Δ vs e30 $ [95 % CI] | days Δ+ / Δ- |")
        md.append("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
        for i in ALL:
            for per in ("A", "B", "AB"):
                x = cells[(cells.id == i) & (cells.period == per) & (cells.lev == lev)].iloc[0]
                dl = "—" if i == BASE else f"{f2(x.delta_usd)} [{f2(x.d_lo)}; {f2(x.d_hi)}]"
                dp = "—" if i == BASE else f"{int(x.days_pos)} / {int(x.days_neg)}"
                md.append(f"| {EV[i]:.2f} | {per.replace('AB', 'A+B')} | {int(x.n_trades)} | {x.sum_usd:+.2f} | {x.pct_margin:+.1f} | {100 * x.win_rate:.1f} % | {int(x.win_n)} / {x.win_avg:+.2f} | {int(x.loss_n)} / {x.loss_avg:+.2f} | {int(x.stops_n)} / {x.stops_usd:+.2f} ({x.stops_avg:+.2f}) | {x.mdd_usd:.2f} ({x.mdd_pct:.1f}) | {int(x.rehigh_longest)} / {x.rehigh_mean:.1f} / {int(x.rehigh_tail)} | {x.sharpe_day:.2f} | {dl} | {dp} |")
    md.append("\n## Reference: one position at a time (p=1, leverage 1; Δ against e30_p1)\n")
    md.append("| e % | A Σ $ | A Δ | B Σ $ | B Δ | A+B Σ $ | A+B Δ [95 % CI] | n | stops | drawdown $ |")
    md.append("|---|---|---|---|---|---|---|---|---|---|")
    for i in ALL:
        j = f"{i}_p1"
        r = lambda per, col: g(j, per, col)  # noqa: E731
        d = "—" if i == BASE else f"{f2(r('AB', 'delta_usd'))} [{f2(r('AB', 'd_lo'))}; {f2(r('AB', 'd_hi'))}]"
        md.append(f"| {EV[i]:.2f} | {r('A', 'sum_usd'):+.2f} | {'—' if i == BASE else f2(r('A', 'delta_usd'))} | {r('B', 'sum_usd'):+.2f} | {'—' if i == BASE else f2(r('B', 'delta_usd'))} | {r('AB', 'sum_usd'):+.2f} | {d} | {int(r('AB', 'n_trades'))} | {int(r('AB', 'stops_n'))} | {r('AB', 'mdd_usd'):.2f} |")
    md.append("\n## Reading (PS-1148, Holm over 6 on the A+B Δ, leverage 1; leverage 3 = x3)\n")
    md.append("| e % | Δ A | Δ B | Δ A+B [95 % CI] | p (2-sided) | Holm α | Holm interval | Δ A+B minus best day / best 3 days | days Δ+ / Δ- | outcome |")
    md.append("|---|---|---|---|---|---|---|---|---|---|")
    for x in out:
        md.append(f"| {x['e']:.2f} | {f2(x['dA_1'])} | {f2(x['dB_1'])} | {f2(x['dAB_1'])} [{f2(x['ci95_lo'])}; {f2(x['ci95_hi'])}] | {x['p2']:.3f} | {x['holm_alpha']:.4f} | [{f2(x['holm_lo'])}; {f2(x['holm_hi'])}] | {f2(x['dAB_minus_best_day'])} / {f2(x['dAB_minus_best3_days'])} | {x['days_pos']} / {x['days_neg']} | **{x['outcome']}** |")
    md.append("\n## Mechanism by levels (window, coin, level) against e30, leverage 1 (leverage 3 = x3); A+B owned days\n")
    md.append("| e % | levels at e / base | common | new (at e, not base) | lost (base only) | share of e levels in base | share of base levels kept | lot-1 fill vs base on common, bp (mean / median; + = higher short fill) | Δ Σ $ | common Δ $ (better / worse) | new Σ $ (stops n, $) | lost Σ $ (stops n, $) | stop appeared / gone on common |")
    md.append("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for x in mrows:
        md.append(f"| {x['e']:.2f} | {x['n_v']} / {x['n_b']} | {x['com_n']} | {x['new_n']} | {x['lost_n']} | {100 * x['share_v_in_base']:.0f} % | {100 * x['share_base_kept']:.0f} % | {x['gain_bp_mean']:+.2f} / {x['gain_bp_med']:+.2f} | {f2(x['delta_u1'])} | {f2(x['com_d1'])} ({x['com_better']} / {x['com_worse']}) | {f2(x['new_u1'])} ({x['new_stops_n']}, {f2(x['new_stops_u1'])}) | {f2(x['lost_u1'])} ({x['lost_stops_n']}, {f2(x['lost_stops_u1'])}) | {x['com_stop_new_n']} / {x['com_stop_gone_n']} |")
    md.append("\n## Per month, Σ $ leverage 1 (n trades, stops); Δ vs e30 in brackets\n")
    months = sorted(mon.month.unique())
    md.append("| e % | " + " | ".join(months) + " |")
    md.append("|---|" + "---|" * len(months))
    bm = mon[mon.id == BASE].set_index("month")
    for i in ALL:
        mm = mon[mon.id == i].set_index("month")
        cellv = []
        for mo in months:
            if mo in mm.index:
                r = mm.loc[mo]
                dd = "" if i == BASE else f" [{r.usd1 - (bm.loc[mo].usd1 if mo in bm.index else 0.0):+.1f}]"
                cellv.append(f"{r.usd1:+.1f} ({int(r.n)}, {int(r.stops)}){dd}")
            else:
                cellv.append("—")
        md.append(f"| {EV[i]:.2f} | " + " | ".join(cellv) + " |")
    md.append("\n## Δ vs e30 by window, leverage 1 (A+B owned days)\n")
    piv = winr.pivot(index="id", columns="win", values="delta_usd1").reindex(VARS)[list(L.WIN)]
    md.append("| e % | " + " | ".join(piv.columns) + " | windows Δ>0 |")
    md.append("|---|" + "---|" * (len(piv.columns) + 1))
    for i, r in piv.iterrows():
        md.append(f"| {EV[i]:.2f} | " + " | ".join(f"{x:+.1f}" for x in r) + f" | {int((r > 1e-9).sum())} / 10 |")
    open(MD, "w", encoding="utf-8").write("\n".join(md) + "\n")
    print("\n".join(md))


if __name__ == "__main__":
    main()
