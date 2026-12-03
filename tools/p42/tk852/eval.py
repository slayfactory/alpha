#!/usr/bin/env python3
"""TK-852 (PS-1149): lot 1 in thirds (e = 0,30 / 0,25 / 0,20 %; keys e1b, e1c) against the base (R2 + nc24 = 190 000) and the single-e 0,25 reference line of TK-851. Seconds, srv (numpy, pandas).

  python3 eval.py [batch-root]  -> /data/p42-tk852/tk852.sqlite, /data/p42-tk852/tables.md, /data/p42-tk852/result.json

Ids of the batch: t3 (thirds), e30 (= base, gate), t3_p1, e30_p1 (p = 1, reference column). Reference: e25, e25_p1 from /data/p42-tk851/b1 (TK-851, not re-run).
Periods: A = 01.01-24.09.2026, B = 25.09-24.11.2026 (entry day UTC, own-window days); nothing from 25.11 on is read. Money: engine notional 500 $ = leverage 1 (% of the 500 $ margin); x3 = leverage 3.
Delta: circular block bootstrap by days, 10 000 draws, block ceil(n^(1/3)), seed 852, 95 % interval. Rule (PS-1149): "better than the base" only if delta > 0 in A AND in B AND the lower 95 % bound of the A+B delta > 0; "worse" if the upper bound < 0; otherwise "not seen".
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
ROOT = sys.argv[1] if len(sys.argv) > 1 else "/data/p42-tk852/b1"
OUTD = "/data/p42-tk852"
DB = f"{OUTD}/tk852.sqlite"
MD = f"{OUTD}/tables.md"
REF847 = "/data/p42-tk847/batch"
REF851 = "/data/p42-tk851/b1"
SEED = 852
NB = 10000
DAYS = pd.date_range("2026-01-01", "2026-11-24", freq="D").date
POS = {d: i for i, d in enumerate(DAYS)}
SPLIT = D.fromisoformat("2026-09-24")
NA = int(sum(d <= SPLIT for d in DAYS))
SL = {"A": slice(0, NA), "B": slice(NA, len(DAYS)), "AB": slice(0, len(DAYS))}


def load(v, root):
    """Own-window trades of an id: csv + detail joined on (sym, level, sig_ms, entry_ms); usd1 = engine net, usd3 = x3. Detail adds the level price and, for thirds, the parts (ladder)."""
    fr = []
    for w in L.WIN:
        tr = pd.read_csv(f"{root}/{w}/{v}/short-trades.csv")
        det = {}
        try:
            for s in open(f"{root}/{w}/{v}/short-detail.jsonl", encoding="utf-8"):
                d = json.loads(s)
                lad = d.get("ladder", [])
                fills = [g for g in lad if g.get("filled")]
                e1 = d["entry_px_e8"]
                det[(d["sym"], int(d["level"]), int(d["sig_ms"]), int(d["entry_ms"]))] = {
                    "level_px_e8": d.get("level_px_e8", float("nan")),
                    "nparts": 1 + len(fills),
                    "nplaced": 1 + len(lad),
                    "imm": sum(1 for g in fills if str(g.get("why", "")).startswith("immediate")),
                    "bp2": (e1 - fills[0]["entry_px_e8"]) / e1 * 1e4 if len(fills) >= 1 else float("nan"),
                    "bp3": (e1 - fills[1]["entry_px_e8"]) / e1 * 1e4 if len(fills) >= 2 else float("nan"),
                    "f2": bool(len(lad) >= 1 and lad[0].get("filled")),
                    "f3": bool(len(lad) >= 2 and lad[1].get("filled")),
                    "i2": bool(len(lad) >= 1 and lad[0].get("filled") and str(lad[0].get("why", "")).startswith("immediate")),
                    "i3": bool(len(lad) >= 2 and lad[1].get("filled") and str(lad[1].get("why", "")).startswith("immediate")),
                    "stop_parts": sum(1 for g in fills if g.get("kind") == "stop"),
                }
        except FileNotFoundError:
            pass
        keys = [(r.sym, int(r.level), int(r.sig_ms), int(r.entry_ms)) for r in tr.itertuples()]
        for col, dflt in (("level_px_e8", float("nan")), ("nparts", 1), ("nplaced", 1), ("imm", 0), ("bp2", float("nan")), ("bp3", float("nan")), ("f2", False), ("f3", False), ("i2", False), ("i3", False), ("stop_parts", 0)):
            tr[col] = [det.get(k, {}).get(col, dflt) for k in keys]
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


def mech(tv, tb):
    """By levels (window, coin, level) against the base: common / new / lost; common split by the number of parts filled (1, 2, 3) with the Σ of T3 and of the base on the same levels; lev 1."""
    def agg(t):
        m = {}
        for r in t.itertuples():
            a = m.setdefault(r.lv, {"u1": 0.0, "n": 0, "stop": False, "np": r.nparts})
            a["u1"] += r.usd1
            a["n"] += 1
            a["stop"] |= r.kind == "stop"
        return m
    v, b = agg(tv), agg(tb)
    com = [k for k in v if k in b]
    new = [k for k in v if k not in b]
    lost = [k for k in b if k not in v]
    s = lambda m, ks, f="u1": sum(m[k][f] for k in ks)  # noqa: E731
    d = {"n_v": len(v), "n_b": len(b), "com_n": len(com), "new_n": len(new), "lost_n": len(lost), "com_d1": s(v, com) - s(b, com),
         "new_u1": s(v, new), "new_stops_n": sum(1 for k in new if v[k]["stop"]), "lost_u1": s(b, lost), "lost_stops_n": sum(1 for k in lost if b[k]["stop"]),
         "com_stop_new_n": sum(1 for k in com if v[k]["stop"] and not b[k]["stop"]), "com_stop_gone_n": sum(1 for k in com if b[k]["stop"] and not v[k]["stop"])}
    d["delta_u1"] = d["com_d1"] + d["new_u1"] - d["lost_u1"]
    byp = []
    for npart in (1, 2, 3):
        ks = [k for k in com if v[k]["np"] == npart]
        byp.append({"parts": npart, "levels": len(ks), "t3_u1": s(v, ks), "base_u1": s(b, ks), "delta": s(v, ks) - s(b, ks),
                    "t3_stops": sum(1 for k in ks if v[k]["stop"]), "base_stops": sum(1 for k in ks if b[k]["stop"])})
    return d, byp


def main():
    t3, e30 = load("t3", ROOT), load("e30", ROOT)
    t3p, e30p = load("t3_p1", ROOT), load("e30_p1", ROOT)
    e25, e25p = load("e25", REF851), load("e25_p1", REF851)
    tr = {"t3": t3, "e30": e30, "e25": e25, "t3_p1": t3p, "e30_p1": e30p, "e25_p1": e25p}
    gate = []
    for w in L.WIN:
        for a, root, b, rootb in (("e30", ROOT, "x4_t190_p3", REF847), ("e30_p1", ROOT, "x4_t190_p1", REF847), ("e30", ROOT, "e30", REF851), ("e30_p1", ROOT, "e30_p1", REF851)):
            x = open(f"{root}/{w}/{a}/short-trades.csv", "rb").read()
            y = open(f"{rootb}/{w}/{b}/short-trades.csv", "rb").read()
            gate.append({"win": w, "id": a, "ref": f"{rootb.split('/')[2]}:{b}", "bytes": len(x), "equal": x == y})
    gate = pd.DataFrame(gate)
    ser = {(i, lev): daily(tr[i], f"usd{lev}") for i in tr for lev in (1, 3)}
    rows = []
    for i, b in (("t3", "e30"), ("e30", None), ("e25", "e30"), ("t3_p1", "e30_p1"), ("e30_p1", None), ("e25_p1", "e30_p1")):
        for per in ("A", "B", "AB"):
            for lev in (1, 3):
                c = cell(tr[i], ser[(b, lev)] if b else None, per, lev)
                c["id"] = i
                rows.append(c)
        if i == "t3":  # against the single-e 0,25 reference
            for per in ("A", "B", "AB"):
                for lev in (1, 3):
                    c = cell(tr[i], ser[("e25", lev)], per, lev)
                    c["id"] = "t3_vs_e25"
                    rows.append(c)
    cells = pd.DataFrame(rows)

    def g(i, per, col, lev=1):
        x = cells[(cells.id == i) & (cells.period == per) & (cells.lev == lev)]
        return float(x[col].iloc[0]) if len(x) else float("nan")

    dA, dB, dAB, lo, hi = g("t3", "A", "delta_usd"), g("t3", "B", "delta_usd"), g("t3", "AB", "delta_usd"), g("t3", "AB", "d_lo"), g("t3", "AB", "d_hi")
    outcome = "better than the base" if (dA > 0 and dB > 0 and lo > 0) else ("worse than the base" if hi < 0 else "not seen")
    d = ser[("t3", 1)] - ser[("e30", 1)]
    top = np.sort(d)[::-1]
    reading = {"dA_1": dA, "dB_1": dB, "dAB_1": dAB, "dAB_3": g("t3", "AB", "delta_usd", 3), "ci95_lo": lo, "ci95_hi": hi, "p2": g("t3", "AB", "p2"), "outcome": outcome,
               "dAB_minus_best_day": float(dAB - top[0]), "dAB_minus_best3_days": float(dAB - top[:3].sum()), "days_pos": int((d > 1e-9).sum()), "days_neg": int((d < -1e-9).sum()),
               "vs_e25_AB_1": g("t3_vs_e25", "AB", "delta_usd"), "vs_e25_lo": g("t3_vs_e25", "AB", "d_lo"), "vs_e25_hi": g("t3_vs_e25", "AB", "d_hi"),
               "vs_e25_A": g("t3_vs_e25", "A", "delta_usd"), "vs_e25_B": g("t3_vs_e25", "B", "delta_usd")}
    md_, byp = mech(t3, e30)
    # parts: how often parts 2 and 3 fill (A+B, owned days)
    n = len(t3)
    parts = {"trades": n, "f2": int(t3.f2.sum()), "f3": int(t3.f3.sum()), "i2": int(t3.i2.sum()), "i3": int(t3.i3.sum()), "n1": int((t3.nparts == 1).sum()), "n2": int((t3.nparts == 2).sum()), "n3": int((t3.nparts == 3).sum()),
             "bp2_mean": float(t3.bp2.mean()), "bp3_mean": float(t3.bp3.mean()), "stop_parts_trades": int((t3.stop_parts > 0).sum())}
    for per in ("A", "B"):
        x = t3[t3.period == per]
        parts[f"{per}_n"] = len(x)
        parts[f"{per}_f2"] = int(x.f2.sum())
        parts[f"{per}_f3"] = int(x.f3.sum())
    mon = []
    for i in ("t3", "e30", "e25"):
        for mo, gg in tr[i].groupby("month"):
            mon.append({"id": i, "month": mo, "n": len(gg), "usd1": float(gg.usd1.sum()), "stops": int((gg.kind == "stop").sum())})
    mon = pd.DataFrame(mon)
    win_rows = [{"id": "t3", "win": w, "delta_usd1": float(t3[t3.win == w].usd1.sum() - e30[e30.win == w].usd1.sum())} for w in L.WIN]
    winr = pd.DataFrame(win_rows)
    for nm, df in (("cells", cells), ("mech_parts", pd.DataFrame(byp)), ("months", mon), ("windows", winr), ("gate", gate)):
        G.put(f"ps1149_{nm}", df, DB)
    json.dump({"reading": reading, "mech": md_, "by_parts": byp, "parts": parts, "gate_all_equal": bool(gate.equal.all()), "gate_n": len(gate)}, open(f"{OUTD}/result.json", "w"), indent=1, default=str)

    f2 = lambda x: f"{x:+.2f}"  # noqa: E731
    md = []
    md.append("## Gate (byte for byte, short-trades.csv)\n")
    md.append(f"{int(gate.equal.sum())} / {len(gate)} equal; " + ", ".join(f"{a} vs {r}: {int(gate[(gate.id == a) & (gate.ref == r)].equal.sum())}/10" for a, r in gate[["id", "ref"]].drop_duplicates().itertuples(index=False)) + "\n")
    for lev in (1, 3):
        md.append(f"\n## Leverage {lev} ({'500 $ position, % of margin 500 $' if lev == 1 else '1 500 $ position = margin 500 $ x 3'})\n")
        md.append("| line | period | n | Σ $ | % margin | win rate | win n / avg $ | loss n / avg $ | stops n / Σ $ (avg) | drawdown $ (% margin) | re-high longest / mean / tail d | Sharpe | Δ vs base $ [95 % CI] | days Δ+ / Δ- |")
        md.append("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
        for i, nm in (("t3", "T3 thirds"), ("e30", "base e=0,30"), ("e25", "single e=0,25")):
            for per in ("A", "B", "AB"):
                x = cells[(cells.id == i) & (cells.period == per) & (cells.lev == lev)].iloc[0]
                dl = "—" if i == "e30" else f"{f2(x.delta_usd)} [{f2(x.d_lo)}; {f2(x.d_hi)}]"
                dp = "—" if i == "e30" else f"{int(x.days_pos)} / {int(x.days_neg)}"
                md.append(f"| {nm} | {per.replace('AB', 'A+B')} | {int(x.n_trades)} | {x.sum_usd:+.2f} | {x.pct_margin:+.1f} | {100 * x.win_rate:.1f} % | {int(x.win_n)} / {x.win_avg:+.2f} | {int(x.loss_n)} / {x.loss_avg:+.2f} | {int(x.stops_n)} / {x.stops_usd:+.2f} ({x.stops_avg:+.2f}) | {x.mdd_usd:.2f} ({x.mdd_pct:.1f}) | {int(x.rehigh_longest)} / {x.rehigh_mean:.1f} / {int(x.rehigh_tail)} | {x.sharpe_day:.2f} | {dl} | {dp} |")
        md.append("\nT3 against the single-e 0,25 line (Δ = T3 − e25): " + "; ".join(
            f"{p.replace('AB', 'A+B')} {f2(g('t3_vs_e25', p, 'delta_usd', lev))} [{f2(g('t3_vs_e25', p, 'd_lo', lev))}; {f2(g('t3_vs_e25', p, 'd_hi', lev))}]" for p in ("A", "B", "AB")))
    md.append("\n## Reading (PS-1149, one comparison, no Holm, leverage 1; leverage 3 = x3)\n")
    md.append("| Δ A | Δ B | Δ A+B [95 % CI] | p (2-sided) | Δ A+B minus best day / best 3 days | days Δ+ / Δ- | outcome |")
    md.append("|---|---|---|---|---|---|---|")
    md.append(f"| {f2(dA)} | {f2(dB)} | {f2(dAB)} [{f2(lo)}; {f2(hi)}] | {reading['p2']:.3f} | {f2(reading['dAB_minus_best_day'])} / {f2(reading['dAB_minus_best3_days'])} | {reading['days_pos']} / {reading['days_neg']} | **{outcome}** |")
    md.append("\n## Reference: one position at a time (p=1, leverage 1; Δ against e30_p1)\n")
    md.append("| line | A Σ $ | A Δ | B Σ $ | B Δ | A+B Σ $ | A+B Δ [95 % CI] | n | stops | drawdown $ |")
    md.append("|---|---|---|---|---|---|---|---|---|---|")
    for j, nm in (("t3_p1", "T3"), ("e30_p1", "base"), ("e25_p1", "single e=0,25")):
        r = lambda per, col: g(j, per, col)  # noqa: E731
        dd = "—" if j == "e30_p1" else f"{f2(r('AB', 'delta_usd'))} [{f2(r('AB', 'd_lo'))}; {f2(r('AB', 'd_hi'))}]"
        md.append(f"| {nm} | {r('A', 'sum_usd'):+.2f} | {'—' if j == 'e30_p1' else f2(r('A', 'delta_usd'))} | {r('B', 'sum_usd'):+.2f} | {'—' if j == 'e30_p1' else f2(r('B', 'delta_usd'))} | {r('AB', 'sum_usd'):+.2f} | {dd} | {int(r('AB', 'n_trades'))} | {int(r('AB', 'stops_n'))} | {r('AB', 'mdd_usd'):.2f} |")
    md.append("\n## Fills per part (T3, A+B owned days)\n")
    md.append(f"trades {parts['trades']}; part 2 (0,25 %) filled {parts['f2']} ({100 * parts['f2'] / n:.1f} %), of them at once at part 1's price {parts['i2']}; part 3 (0,20 %) filled {parts['f3']} ({100 * parts['f3'] / n:.1f} %), at once {parts['i3']}; "
              f"parts filled 1 / 2 / 3: {parts['n1']} / {parts['n2']} / {parts['n3']}; A: {parts['A_n']} trades, part 2 {parts['A_f2']}, part 3 {parts['A_f3']}; B: {parts['B_n']} trades, part 2 {parts['B_f2']}, part 3 {parts['B_f3']}; "
              f"fill price of part 2 / 3 against part 1: {parts['bp2_mean']:+.2f} / {parts['bp3_mean']:+.2f} bp (+ = lower price than part 1, i.e. deeper toward the level; filled parts only); trades with a stopped part {parts['stop_parts_trades']}.")
    md.append("\n## Mechanism by levels (window, coin, level) against the base, leverage 1; A+B owned days\n")
    md.append(f"levels T3 / base {md_['n_v']} / {md_['n_b']}; common {md_['com_n']}, new {md_['new_n']} (Σ {f2(md_['new_u1'])}, stops {md_['new_stops_n']}), lost {md_['lost_n']} (Σ {f2(md_['lost_u1'])}, stops {md_['lost_stops_n']}); common Δ {f2(md_['com_d1'])}; stop appeared / gone on common {md_['com_stop_new_n']} / {md_['com_stop_gone_n']}; total Δ {f2(md_['delta_u1'])}\n")
    md.append("| parts filled | common levels | T3 Σ $ | base Σ $ | Δ $ | stops T3 / base |")
    md.append("|---|---|---|---|---|---|")
    for x in byp:
        md.append(f"| {x['parts']} | {x['levels']} | {x['t3_u1']:+.2f} | {x['base_u1']:+.2f} | {f2(x['delta'])} | {x['t3_stops']} / {x['base_stops']} |")
    md.append("\n## Per month, Σ $ leverage 1 (n trades, stops); Δ vs base in brackets\n")
    months = sorted(mon.month.unique())
    md.append("| line | " + " | ".join(months) + " |")
    md.append("|---|" + "---|" * len(months))
    bm = mon[mon.id == "e30"].set_index("month")
    for i, nm in (("t3", "T3"), ("e30", "base"), ("e25", "e=0,25")):
        mm = mon[mon.id == i].set_index("month")
        cv = []
        for mo in months:
            if mo in mm.index:
                r = mm.loc[mo]
                dd = "" if i == "e30" else f" [{r.usd1 - (bm.loc[mo].usd1 if mo in bm.index else 0.0):+.1f}]"
                cv.append(f"{r.usd1:+.1f} ({int(r.n)}, {int(r.stops)}){dd}")
            else:
                cv.append("—")
        md.append(f"| {nm} | " + " | ".join(cv) + " |")
    md.append("\n## Δ T3 − base by window, leverage 1 (A+B owned days)\n")
    md.append("| " + " | ".join(winr.win) + " | windows Δ>0 |")
    md.append("|" + "---|" * (len(winr) + 1))
    md.append("| " + " | ".join(f"{x:+.1f}" for x in winr.delta_usd1) + f" | {int((winr.delta_usd1 > 1e-9).sum())} / 10 |")
    open(MD, "w", encoding="utf-8").write("\n".join(md) + "\n")
    print("\n".join(md))


if __name__ == "__main__":
    main()
