#!/usr/bin/env python3
"""TK-850 (PS-1147): slope-line variants J2 / J5 / J6 / V2 / V3 / V11 on the new base (R2 + nc24 = 190 000). Reads engine outputs of run.sh (var.txt of mkvar.py); seconds. srv (numpy, pandas).

  python3 eval.py [batch-root]  -> /data/p42-tk850/tk850.sqlite, /data/p42-tk850/tables.md, /data/p42-tk850/result.json

Ids: base (R2 + nc24=190000), r2 (reference), J2 J5 J6 V2 V3 V11 (line + nc24=190000); `<id>_p1` = the same with p=1 (one position at a time, reference column, preferences p. 44).
Periods: A = 01.01-24.09.2026, B = 25.09-24.11.2026 (entry day UTC, own-window days); nothing from 25.11 on is read. Money: engine notional 500 $ = leverage 1 (% of the 500 $ margin); x3 = leverage 3 (1 500 $ position).
Delta against the base: circular block bootstrap by days, 10 000 draws, block ceil(n^(1/3)), seed 850. Reading (PS-1147, exclusive, in order, per variant, Holm over the 6 on the A+B delta):
  better than the base = delta > 0 in A AND in B, Holm-adjusted lower bound of the A+B delta > 0, drawdown (leverage 3) not above the base's + 20 %;
  worse than the base = Holm-adjusted upper bound < 0; otherwise not seen.
Holm (as TK-813 / TK-814): two-sided bootstrap p of the A+B delta; levels alpha_i = 0.05 / (m - rank) by ascending p; the interval of variant i is the bootstrap quantiles at alpha_i.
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
ROOT = sys.argv[1] if len(sys.argv) > 1 else "/data/p42-tk850/batch"
OUTD = "/data/p42-tk850"
DB = f"{OUTD}/tk850.sqlite"
MD = f"{OUTD}/tables.md"
REF847 = "/data/p42-tk847/batch"
SEED = 850
NB = 10000
VARS = ["J2", "J5", "J6", "V2", "V3", "V11"]
ALL = ["base", "r2"] + VARS
DAYS = pd.date_range("2026-01-01", "2026-11-24", freq="D").date
POS = {d: i for i, d in enumerate(DAYS)}
SPLIT = D.fromisoformat("2026-09-24")
SL = {"A": slice(0, int(sum(d <= SPLIT for d in DAYS))), "B": slice(int(sum(d <= SPLIT for d in DAYS)), len(DAYS)), "AB": slice(0, len(DAYS))}
DEV_END = D.fromisoformat("2026-06-30")  # m01..m06 owned days = the development windows of TK-813 / TK-814


def load(v, root=None, wins=None):
    """Own-window trades of an id: csv + detail (line flag) joined on (sym, level, sig_ms, entry_ms); usd1 = engine net, usd3 = x3."""
    root = root or ROOT
    fr = []
    for w in (wins or L.WIN):
        tr = pd.read_csv(f"{root}/{w}/{v}/short-trades.csv")
        det = {}
        try:
            for s in open(f"{root}/{w}/{v}/short-detail.jsonl", encoding="utf-8"):
                d = json.loads(s)
                det[(d["sym"], int(d["level"]), int(d["sig_ms"]), int(d["entry_ms"]))] = ("line_px_e8" in d)
        except FileNotFoundError:
            pass
        tr["line"] = [det.get((r.sym, int(r.level), int(r.sig_ms), int(r.entry_ms)), False) for r in tr.itertuples()]
        tr["day"] = pd.to_datetime(tr.entry_ms + L.t0_ms(w), unit="ms").dt.date
        lo, hi = L.WIN[w][1], L.WIN[w][2]
        tr = tr[(tr.day >= D.fromisoformat(lo)) & (tr.day <= D.fromisoformat(hi))].copy()
        tr["win"] = w
        if det and len(det) < len(pd.read_csv(f"{root}/{w}/{v}/short-trades.csv")):
            print(f"WARN detail rows < trades: {v} {w}")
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


def mech(tv, tb, dev_only=False):
    """By levels (window, coin, level): common with the base / new / removed; lev 1 and lev 3 sums."""
    def agg(t):
        t = t[t.day <= DEV_END] if dev_only else t
        m = {}
        for r in t.itertuples():
            a = m.setdefault(r.lv, {"u1": 0.0, "n": 0, "stop": False, "stop_u1": 0.0, "line": False})
            a["u1"] += r.usd1
            a["n"] += 1
            a["stop"] |= r.kind == "stop"
            a["stop_u1"] += r.usd1 if r.kind == "stop" else 0.0
            a["line"] |= bool(r.line)
        return m
    v, b = agg(tv), agg(tb)
    com = [k for k in v if k in b]
    new = [k for k in v if k not in b]
    rem = [k for k in b if k not in v]
    line = [k for k in v if v[k]["line"]]
    line_com = [k for k in line if k in b]
    eps = 0.005 / 3
    s = lambda m, ks, f="u1": sum(m[k][f] for k in ks)  # noqa: E731
    d = {"line_n": len(line), "line_common_n": len(line_com), "line_new_n": len(line) - len(line_com),
         "reach_share": len(line_com) / len(line) if line else float("nan"),
         "com_n": len(com), "com_d1": s(v, com) - s(b, com), "com_better": sum(1 for k in com if v[k]["u1"] > b[k]["u1"] + eps), "com_worse": sum(1 for k in com if v[k]["u1"] < b[k]["u1"] - eps),
         "line_com_d1": s(v, line_com) - s(b, line_com), "nonline_com_d1": s(v, [k for k in com if k not in line_com]) - s(b, [k for k in com if k not in line_com]),
         "new_n": len(new), "new_u1": s(v, new), "new_stops_n": sum(1 for k in new if v[k]["stop"]), "new_stops_u1": s(v, [k for k in new if v[k]["stop"]], "u1"),
         "new_rest_u1": s(v, [k for k in new if not v[k]["stop"]]), "rem_n": len(rem), "rem_u1": s(b, rem), "rem_stops_n": sum(1 for k in rem if b[k]["stop"]),
         "com_stop_new_n": sum(1 for k in com if v[k]["stop"] and not b[k]["stop"]), "com_stop_gone_n": sum(1 for k in com if b[k]["stop"] and not v[k]["stop"])}
    d["delta_u1"] = d["com_d1"] + d["new_u1"] - d["rem_u1"]
    return d


def main():
    ids = ALL + [f"{i}_p1" for i in ALL]
    tr = {i: load(i) for i in ids}
    gate = []
    for w in L.WIN:
        for a, b in (("base", "x4_t190_p3"), ("r2", "x4_t0_p3"), ("base_p1", "x4_t190_p1"), ("r2_p1", "x4_t0_p1")):
            x = open(f"{ROOT}/{w}/{a}/short-trades.csv", "rb").read()
            y = open(f"{REF847}/{w}/{b}/short-trades.csv", "rb").read()
            gate.append({"win": w, "id": a, "ref": b, "bytes": len(x), "equal": x == y})
    gate = pd.DataFrame(gate)
    ser = {(i, lev): daily(tr[i], f"usd{lev}") for i in ids for lev in (1, 3)}
    rows = []
    for i in ids:
        b = "base_p1" if i.endswith("_p1") else "base"
        for per in ("A", "B", "AB"):
            for lev in (1, 3):
                c = cell(tr[i], ser[(b, lev)] if i != b else None, per, lev)
                c["id"] = i
                rows.append(c)
    cells = pd.DataFrame(rows)

    def g(i, per, col, lev=1):
        x = cells[(cells.id == i) & (cells.period == per) & (cells.lev == lev)]
        return float(x[col].iloc[0]) if len(x) else float("nan")

    # Holm over the 6 on the A+B delta (leverage 1; leverage 3 is x3 exactly, the signs and the rule do not change)
    dsum = {v: bsums(ser[(v, 1)] - ser[("base", 1)]) for v in VARS}
    ps = [pval(dsum[v]) for v in VARS]
    order = sorted(range(6), key=lambda i: ps[i])
    alpha = [0.0] * 6
    for r, i in enumerate(order):
        alpha[i] = 0.05 / (6 - r)
    out = []
    for k, v in enumerate(VARS):
        lo, hi = ci(dsum[v], alpha[k])
        dA, dB, dAB = g(v, "A", "delta_usd"), g(v, "B", "delta_usd"), g(v, "AB", "delta_usd")
        ddv, ddb = g(v, "AB", "mdd_usd", 3), g("base", "AB", "mdd_usd", 3)
        dd_ok = ddv <= ddb * 1.2 + 1e-9
        dd_ok_per = all(g(v, p, "mdd_usd", 3) <= g("base", p, "mdd_usd", 3) * 1.2 + 1e-9 for p in ("A", "B"))
        better = dA > 0 and dB > 0 and lo > 0 and dd_ok
        worse = hi < 0
        name = "better than the base" if better else ("worse than the base" if worse else "not seen")
        d = ser[(v, 1)] - ser[("base", 1)]
        top = np.sort(d)[::-1]
        out.append({"id": v, "dA_1": dA, "dB_1": dB, "dAB_1": dAB, "dAB_3": g(v, "AB", "delta_usd", 3), "ci95_lo": g(v, "AB", "d_lo"), "ci95_hi": g(v, "AB", "d_hi"), "p2": ps[k],
                    "holm_alpha": alpha[k], "holm_lo": lo, "holm_hi": hi, "dd3_v": ddv, "dd3_base": ddb, "dd3_ok_AB": dd_ok, "dd3_ok_each_period": dd_ok_per,
                    "A_pos": dA > 0, "B_pos": dB > 0, "outcome": name, "dAB_minus_best_day": float(dAB - top[0]), "dAB_minus_best3_days": float(dAB - top[:3].sum()),
                    "days_pos": int((d > 1e-9).sum()), "days_neg": int((d < -1e-9).sum())})
    outc = pd.DataFrame(out)
    # mechanism: A+B (10 windows) and dev windows (m01..m06 = the TK-813 / TK-814 development period), against the base
    mrows = []
    for v in VARS:
        for nm, dev in (("A+B 01.01-24.11", False), ("dev 01.01-30.06", True)):
            d = mech(tr[v], tr["base"], dev)
            d.update({"id": v, "span": nm})
            mrows.append(d)
    # mechanism of the same variants against the R2 line without the filter is NOT run (no such variant in PS-1147); the old R2 numbers are quoted from L-579 / L-580.
    mech_df = pd.DataFrame(mrows)
    # the same method on the stored development runs against bare R2 (no filter): TK-813 dev (J), TK-814 dev (V), windows m01..m06, own days 01.01-30.06
    W6 = ["m01", "m02", "m03", "m04", "m05", "m06"]
    r2dev = load("R2", "/data/p42-tk813/dev", W6)
    oldrows = []
    for v in VARS:
        tv = load(v, "/data/p42-tk813/dev" if v.startswith("J") else "/data/p42-tk814/dev", W6)
        d = mech(tv, r2dev)
        d["id"] = v
        d["new_u3"], d["com_d3"] = 3 * d["new_u1"], 3 * d["com_d1"]
        oldrows.append(d)
    old_df = pd.DataFrame(oldrows)
    # by month, by window (leverage 1)
    mon = []
    for i in ALL:
        for mo, gg in tr[i].groupby("month"):
            mon.append({"id": i, "month": mo, "n": len(gg), "usd1": float(gg.usd1.sum()), "stops": int((gg.kind == "stop").sum())})
    mon = pd.DataFrame(mon)
    win_rows = []
    for v in VARS:
        for w in L.WIN:
            a = tr[v][tr[v].win == w].usd1.sum() - tr["base"][tr["base"].win == w].usd1.sum()
            win_rows.append({"id": v, "win": w, "delta_usd1": float(a)})
    winr = pd.DataFrame(win_rows)
    for nm, df in (("cells", cells), ("outcome", outc), ("mech", mech_df), ("mech_r2_dev", old_df), ("months", mon), ("windows", winr), ("gate", gate)):
        G.put(f"ps1147_{nm}", df, DB)
    json.dump({"outcome": out, "gate_all_equal": bool(gate.equal.all()), "gate_n": len(gate)}, open(f"{OUTD}/result.json", "w"), indent=1, default=str)

    f2 = lambda x: f"{x:+.2f}"  # noqa: E731
    md = []
    md.append("## Gate (batch lines against the TK-847 batch, byte for byte, short-trades.csv)\n")
    md.append(f"{int(gate.equal.sum())} / {len(gate)} equal; base = x4_t190_p3, r2 = x4_t0_p3 (and the p=1 pair): " + ", ".join(f"{a}:{int(gate[gate.id == a].equal.sum())}/10" for a in ("base", "r2", "base_p1", "r2_p1")) + "\n")
    for lev in (1, 3):
        md.append(f"\n## Leverage {lev} ({'500 $ position, % of margin 500 $' if lev == 1 else '1 500 $ position = margin 500 $ x 3'})\n")
        md.append("| id | period | n | Σ $ | % margin | win n / avg $ | loss n / avg $ | stops n / Σ $ (avg) | drawdown $ (% margin) | re-high longest / mean / tail d | Sharpe | Δ vs base $ [95 % CI] | days Δ+ / Δ- |")
        md.append("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
        for i in ALL:
            for per in ("A", "B", "AB"):
                x = cells[(cells.id == i) & (cells.period == per) & (cells.lev == lev)].iloc[0]
                dl = "—" if i == "base" else f"{f2(x.delta_usd)} [{f2(x.d_lo)}; {f2(x.d_hi)}]"
                dp = "—" if i == "base" else f"{int(x.days_pos)} / {int(x.days_neg)}"
                md.append(f"| {i} | {per.replace('AB', 'A+B')} | {int(x.n_trades)} | {x.sum_usd:+.2f} | {x.pct_margin:+.1f} | {int(x.win_n)} / {x.win_avg:+.2f} | {int(x.loss_n)} / {x.loss_avg:+.2f} | {int(x.stops_n)} / {x.stops_usd:+.2f} ({x.stops_avg:+.2f}) | {x.mdd_usd:.2f} ({x.mdd_pct:.1f}) | {int(x.rehigh_longest)} / {x.rehigh_mean:.1f} / {int(x.rehigh_tail)} | {x.sharpe_day:.2f} | {dl} | {dp} |")
    md.append("\n## Reference: one position at a time (p=1, leverage 1; Δ against base_p1)\n")
    md.append("| id | A Σ $ | A Δ | B Σ $ | B Δ | A+B Σ $ | A+B Δ [95 % CI] | n | stops | drawdown $ |")
    md.append("|---|---|---|---|---|---|---|---|---|---|")
    for i in ALL:
        j = f"{i}_p1"
        r = lambda per, col: g(j, per, col)  # noqa: E731
        d = "—" if i == "base" else f"{f2(r('AB', 'delta_usd'))} [{f2(r('AB', 'd_lo'))}; {f2(r('AB', 'd_hi'))}]"
        md.append(f"| {j} | {r('A', 'sum_usd'):+.2f} | {'—' if i == 'base' else f2(r('A', 'delta_usd'))} | {r('B', 'sum_usd'):+.2f} | {'—' if i == 'base' else f2(r('B', 'delta_usd'))} | {r('AB', 'sum_usd'):+.2f} | {d} | {int(r('AB', 'n_trades'))} | {int(r('AB', 'stops_n'))} | {r('AB', 'mdd_usd'):.2f} |")
    md.append("\n## Reading (PS-1147, Holm over 6 on the A+B Δ, leverage 1; leverage 3 = x3)\n")
    md.append("| variant | Δ A | Δ B | Δ A+B [95 % CI] | p (2-sided) | Holm α | Holm interval | drawdown lev 3 var / base (A+B) | dd ok (A+B) | dd ok (A and B each) | Δ A+B minus best day / best 3 days | outcome |")
    md.append("|---|---|---|---|---|---|---|---|---|---|---|---|")
    for x in out:
        md.append(f"| {x['id']} | {f2(x['dA_1'])} | {f2(x['dB_1'])} | {f2(x['dAB_1'])} [{f2(x['ci95_lo'])}; {f2(x['ci95_hi'])}] | {x['p2']:.3f} | {x['holm_alpha']:.4f} | [{f2(x['holm_lo'])}; {f2(x['holm_hi'])}] | {x['dd3_v']:.2f} / {x['dd3_base']:.2f} | {x['dd3_ok_AB']} | {x['dd3_ok_each_period']} | {f2(x['dAB_minus_best_day'])} / {f2(x['dAB_minus_best3_days'])} | **{x['outcome']}** |")
    md.append("\n## Mechanism by levels (window, coin, level) against the base, leverage 1 (leverage 3 = x3); reach = line levels also traded by the base (its 0,3 % zone reached)\n")
    md.append("| variant | span | Δ Σ $ | line levels | reach (common) / new | reach share | common levels: n, Δ $ (better / worse) | of which line levels Δ $ / non-line Δ $ | new levels: n, Σ $ (stops n, Σ $; rest Σ $) | removed (base only): n, Σ $ (stops) | stop appeared / gone on common |")
    md.append("|---|---|---|---|---|---|---|---|---|---|---|")
    for x in mrows:
        md.append(f"| {x['id']} | {x['span']} | {f2(x['delta_u1'])} | {x['line_n']} | {x['line_common_n']} / {x['line_new_n']} | {100 * x['reach_share']:.0f} % | {x['com_n']}, {f2(x['com_d1'])} ({x['com_better']} / {x['com_worse']}) | {f2(x['line_com_d1'])} / {f2(x['nonline_com_d1'])} | {x['new_n']}, {f2(x['new_u1'])} ({x['new_stops_n']}, {f2(x['new_stops_u1'])}; {f2(x['new_rest_u1'])}) | {x['rem_n']}, {f2(x['rem_u1'])} ({x['rem_stops_n']}) | {x['com_stop_new_n']} / {x['com_stop_gone_n']} |")
    md.append("\n## Break-even reach share per variant (line levels: average Δ on reached levels g, average on new levels l; break-even share = -l / (g - l)), leverage 1\n")
    md.append("| variant | span | reached line levels n, avg Δ $ g | new levels n, avg $ l | break-even share | actual share |")
    md.append("|---|---|---|---|---|---|")
    for x in mrows:
        gg = x["line_com_d1"] / x["line_common_n"] if x["line_common_n"] else float("nan")
        ll = x["new_u1"] / x["new_n"] if x["new_n"] else float("nan")
        be = (-ll / (gg - ll)) if (gg > 0 and ll < 0) else float("nan")
        md.append(f"| {x['id']} | {x['span']} | {x['line_common_n']}, {f2(gg)} | {x['new_n']}, {f2(ll)} | {'—' if be != be else f'{100 * be:.0f} %'} | {100 * x['reach_share']:.0f} % |")
    md.append("\n## Same method on bare R2 (no filter), stored development runs TK-813 / TK-814, m01-m06 own days 01.01-30.06 (the L-579 / L-580 scale: leverage 3 columns)\n")
    md.append("| variant | line levels | reach (common) / new | reach share | common levels Δ $ lev 3 (better / worse) | new levels n, Σ $ lev 3 (stops n, Σ $ lev 1) | removed |")
    md.append("|---|---|---|---|---|---|---|")
    for x in oldrows:
        md.append(f"| {x['id']} | {x['line_n']} | {x['line_common_n']} / {x['line_new_n']} | {100 * x['reach_share']:.0f} % | {f2(x['com_d3'])} ({x['com_better']} / {x['com_worse']}) | {x['new_n']}, {f2(x['new_u3'])} ({x['new_stops_n']}, {f2(x['new_stops_u1'])}) | {x['rem_n']} |")
    md.append("\n## Per month, Σ $ leverage 1 (n trades, stops); Δ vs base in brackets\n")
    months = sorted(mon.month.unique())
    md.append("| id | " + " | ".join(months) + " |")
    md.append("|---|" + "---|" * len(months))
    bm = mon[mon.id == "base"].set_index("month")
    for i in ALL:
        mm = mon[mon.id == i].set_index("month")
        cellv = []
        for mo in months:
            if mo in mm.index:
                r = mm.loc[mo]
                dd = "" if i == "base" else f" [{r.usd1 - (bm.loc[mo].usd1 if mo in bm.index else 0.0):+.1f}]"
                cellv.append(f"{r.usd1:+.1f} ({int(r.n)}, {int(r.stops)}){dd}")
            else:
                cellv.append("—")
        md.append(f"| {i} | " + " | ".join(cellv) + " |")
    md.append("\n## Δ vs base by window, leverage 1 (A+B owned days)\n")
    piv = winr.pivot(index="id", columns="win", values="delta_usd1").reindex(VARS)[list(L.WIN)]
    md.append("| id | " + " | ".join(piv.columns) + " | windows Δ>0 |")
    md.append("|---|" + "---|" * (len(piv.columns) + 1))
    for i, r in piv.iterrows():
        md.append(f"| {i} | " + " | ".join(f"{x:+.1f}" for x in r) + f" | {int((r > 1e-9).sum())} / 10 |")
    open(MD, "w", encoding="utf-8").write("\n".join(md) + "\n")
    print("\n".join(md))


if __name__ == "__main__":
    main()
