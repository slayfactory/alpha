#!/usr/bin/env python3
"""TK-1125 N2: tables of the N2 guards (per coin, month 14.10-13.11.2026 by UTC entry date as every K8 table): net $ and % (capital = the most positions open at once x 500 $), drawdown, worst trade, the senseless-things classes with the part the guard itself made or altered
(twin = the same fill (coin, side, rung, entry ms) of the variant's base), the taker-at-arming closes (how 1), the two owner episodes under every variant, the choice rule of the layer. pandas + numpy; run on srv.
Owner: «а нужно чтобы он не денег добавил а идиотизма сократил» · «это тоже какая то невменозная хуйня IRYSUSDT · 23.10 23:10» · «по факту ликвидация. че в сделке делаем? UAIUSDT · 08.11 05:20» · «причем тут 9 месяцев если я говорил вообще про один?» · «если цель уже пройдена в момент входа - позиция закрывается - что за маразм написан?»
Owner (18.12, the metric set of every per-coin table): «какой ёбаный абсурд что ты результаты даёшь в пнл и ни в каких метриках больше ни шарп, ни просадка, ни макс доход макс убыток, ниче такого. и я уже говорил что все нужно в ПРОЦЕНТАХ!»
Per coin (month 14.10-13.11 by UTC entry date, windows of the coin counted together): trades; net % / gross profit % / gross loss % of the capital (capital = the most positions of the coin open at once, both sides, ALL windows, x 500 $); max drawdown % (the running realised $ in the order of
the exits, start 0, of the capital); Sharpe = mean / std of the coin's DAILY return (the $ booked on the UTC day of the exit / capital, every day 14.10 - 13.11 counted, a day without an exit = 0; std with ddof 1) x sqrt(365); best / worst trade % (net bps / 100 = % of its 500 $ position);
max losses in a row (fills with net < 0, in the order of the exits); win rate %; MFE % and MAE % (the best / worst price excursion of the position from its entry, % of the entry price, gross of fees): median and worst. The $ columns (capital, net) are the last ones.
  python wick_n2_agg.py agg <run dir> <kb out dir> <ref dir (stored layers)>   |   python wick_n2_agg.py layer <run dir> <variant label> <windows.csv.gz> <layer run dir>"""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_h6_agg as ha
import wick_h9_risk as rk
import wick_n1_classes as nc
from wick_n1_agg import EPIS, HOW_NAME, KEYCOINS, ms4, hm4

PER = ("2026-10-14", "2026-11-13")
LO, HI = ha.ms(PER[0]), ha.ms(PER[1], True)
CL = ("a", "b", "c", "d", "e")                                     # the classes counted as nonsense (f is information: one print fills several rungs)
HOW_N2 = dict(HOW_NAME)
HOW_N2[10] = "10 maker at break-even after the clock"
BASE_B = "nr+Gd"                                                    # the base of every N2 variant: no re-entry, one order per price
REF_OF = {"h6c+Gd": "h6c", "nr": "h6c", "nr+Gd": "h6c"}            # the reference variants are read against h6c
HEADLINE = ("c: cap1", "a: gate10", "b: gate10+cap1", "d: gate10+BE120", "d2: gate10+tout120", "e: gate10+stop15V", "f: gate10+leg1V", "g: gate10+stop15V+tout120")   # written before the run: the candidates of the layer; the neighbours are shown, not chosen
GOOD = ("AINUSDT", "BULLAUSDT", "AGTUSDT")                          # the coins the choice rule reads (the brief); IRYS is shown beside
HOW_PAGE = {0: 0, 1: 1, 2: 2, 3: 3, 7: 7, 8: 5, 9: 5, 10: 7}       # the kernel's exit code -> the page's (wick_page_runs.HOW); 9 = a stop taker, 10 = a maker at the pulled (break-even) target


def load(outd):
    z = np.load(f"{outd}/run.npz", allow_pickle=False)
    F = pd.DataFrame(z["F"], columns=[str(c) for c in z["fcols"]])
    F["sym"] = [str(z["syms"][int(c)]) for c in F["coin"]]
    F["usd"] = F["net"] * rk.BPS_USD
    names = {300 + int(v): str(nm) for v, nm in zip(z["vids"], z["names"])}
    F["variant"] = F["setting"].astype(int).map(names)
    W = pd.DataFrame(z["W"], columns=[str(c) for c in z["wcols"]])
    W["sym"] = [str(z["syms"][int(c)]) for c in W["coin"]]
    order = [str(nm) for nm in z["names"]]
    lat = float(z["lat"][0]) if "lat" in z.files else 4.0
    return F, W, order, lat


def month(F):
    return F[(F.t_in >= LO) & (F.t_in <= HI)]


def metrics(g):
    """the owner's metric set of one coin and variant (see the module doc): % of the coin's capital, the capital counted over all the coin's windows."""
    net = g["net"].to_numpy(float)
    t_in, t_out = g["t_in"].to_numpy(float), g["t_out"].to_numpy(float)
    usd = net * rk.BPS_USD
    cap = rk.max_open(t_in, t_out) * rk.POS
    day = (t_out // 86_400_000).astype(np.int64)
    d0, d1 = int(LO // 86_400_000), max(int(HI // 86_400_000), int(day.max()))
    daily = np.zeros(d1 - d0 + 1)
    np.add.at(daily, np.clip(day - d0, 0, None), usd)
    r = daily / cap
    sd = float(r.std(ddof=1)) if len(r) > 1 else 0.0
    mfe, mae = g["mfe"].to_numpy(float) / 100.0, g["mae"].to_numpy(float) / 100.0
    return dict(gp_pct=float(usd[usd > 0].sum() / cap * 100.0), gl_pct=float(usd[usd < 0].sum() / cap * 100.0), sharpe=float(r.mean() / sd * np.sqrt(365.0)) if sd > 0 else float("nan"),
                best_pct=float(net.max() / 100.0), win_pct=float((net > 0).mean() * 100.0), mfe_med=float(np.median(mfe)), mfe_min=float(mfe.min()), mae_med=float(np.median(mae)), mae_min=float(mae.min()), days=len(r))


def _arr(g):
    return g["sym"].to_numpy(), g["sd"].to_numpy(), g["rung"].to_numpy(), g["t_in"].to_numpy(float), g["t_out"].to_numpy(float), g["p_in"].to_numpy(float), g["net"].to_numpy(float), g["usd"].to_numpy(float)


def classes_of(g):
    return nc.per_coin(*_arr(g))


def twin_stats(Gv, Gb):
    """The senseless things of a variant split by what the guard did, per coin and class: n = episodes (class e: fills) of the variant; made = none of its fills has a twin in an episode of the same class in the base (the guard made it: the fill is new or was no such thing before);
    altered = it was in the base too but a fill of it has another exit; untouched = the same fills with the same exits. twin = the same (coin, side, rung, entry ms) in the base. -> {(sym, class): (n, untouched, altered, made)}."""
    kv = list(zip(Gv.sym, Gv.sd.astype(int), Gv.rung.astype(int), Gv.t_in.astype(np.int64)))
    kb = {k: i for i, k in enumerate(zip(Gb.sym, Gb.sd.astype(int), Gb.rung.astype(int), Gb.t_in.astype(np.int64)))}
    tw = np.array([kb.get(k, -1) for k in kv], np.int64)
    has = tw >= 0
    same = np.zeros(len(Gv), bool)
    if has.any():
        same[has] = (np.abs(Gv.t_out.to_numpy(float)[has] - Gb.t_out.to_numpy(float)[tw[has]]) < 0.5) & (np.abs(Gv.net.to_numpy(float)[has] - Gb.net.to_numpy(float)[tw[has]]) < 1e-6)
    cv = nc.classify(*_arr(Gv))
    cb = nc.classify(*_arr(Gb)) if len(Gb) else None
    syms = Gv.sym.to_numpy()
    out = {}
    for k in CL:
        if k == "e":
            fl = cv["flag_e"]
            inh = np.zeros(len(Gv), bool)
            if cb is not None and has.any():
                inh[has] = cb["flag_e"][tw[has]]
            df = pd.DataFrame({"sym": syms[fl], "made": ~inh[fl], "alt": inh[fl] & ~same[fl]})
            for s, g in df.groupby("sym"):
                n, mk = len(g), int(g.made.sum())
                al = int(g.alt.sum())
                out[(s, k)] = (n, n - mk - al, al, mk)
            continue
        ep = cv["ep_" + k]
        ok = ep >= 0
        if not ok.any():
            continue
        inh = np.zeros(len(Gv), bool)
        if cb is not None and has.any():
            inh[has] = cb["ep_" + k][tw[has]] >= 0
        df = pd.DataFrame({"ep": ep[ok], "sym": syms[ok], "inh": inh[ok], "diff": ~same[ok]})
        g = df.groupby("ep").agg(sym=("sym", "first"), inh=("inh", "any"), diff=("diff", "any"))
        g["made"] = ~g.inh
        g["alt"] = g.inh & g["diff"]
        for s, x in g.groupby("sym"):
            n, mk = len(x), int(x.made.sum())
            al = int(x.alt.sum())
            out[(s, k)] = (n, n - mk - al, al, mk)
    return out


def risk_rows(F, order):
    """one row per (coin, variant): risk metrics + the class episodes left (a b c d f episodes, e fills) + made / altered / untouched by the guard against the variant's base + the how-1 (taker at arming) closes."""
    G = month(F)
    byv = {v: g for v, g in G.groupby("variant")}
    rows = []
    for v in order:
        gv = byv.get(v)
        if gv is None or gv.empty:
            continue
        cl = classes_of(gv)
        base = BASE_B if v not in ("h6c", "h6c+Gd", "nr", BASE_B) else REF_OF.get(v)
        ts = twin_stats(gv, byv[base]) if base and base in byv else {}
        for sym, g in gv.groupby("sym"):
            r = rk.coin_risk(g)
            r["worst_usd"] = float(g["usd"].min())
            r["worst_pct"] = float(g["net"].min() / 100.0)
            r.update(metrics(g))
            c = cl[sym]
            for k in ("a", "b", "c", "d", "f", "e"):
                r["n_" + k], r["f_" + k], r["usd_" + k] = c[k]
            r["dup"], r["usd_dup"] = c["dup"]
            r["b0"], r["usd_b0"] = c["b0"]
            for k in CL:
                n, un, al, mk = ts.get((sym, k), (0, 0, 0, 0))
                r["un_" + k], r["al_" + k], r["mk_" + k] = un, al, mk
            h1 = g[g.how == 1]
            r["h1_n"] = len(h1)
            r["h1_usd"] = float(h1.usd.sum())
            r["h1_loss_n"] = int((h1.usd < 0).sum())
            r["holds_max_s"] = float(((g.t_out - g.t_in) / 1000.0).max())
            r.update(sym=sym, variant=v, base=base or "")
            rows.append(r)
    R = pd.DataFrame(rows)
    R["nonsense"] = R[["n_" + k for k in CL]].sum(axis=1)
    R["made"] = R[["mk_" + k for k in CL]].sum(axis=1)
    R["altered"] = R[["al_" + k for k in CL]].sum(axis=1)
    # net and drawdown in % of the base's capital of the coin and the $ against the base
    b3 = R[R.variant == BASE_B].set_index("sym")
    R["d_usd_vs_base"] = R.usd - R.sym.map(b3.usd)
    R["cap_base"] = R.sym.map(b3.capital)
    R["net_pct_base_cap"] = R.usd / R.cap_base * 100.0
    R["dd_pct_base_cap"] = R.dd_usd / R.cap_base * 100.0
    R["variant"] = pd.Categorical(R["variant"], order, ordered=True)
    return R.sort_values(["sym", "variant"]).reset_index(drop=True)


def _n(x):
    return int(x)


def md_tables(R, order, coins=None, variants=None):
    """one row per coin and variant: the owner's metric set in % (module doc), the senseless-thing counts, and the two $ columns last."""
    head = ["| coin | variant | trades | net % | gross profit % | gross loss % | max drawdown % | Sharpe | best trade % | worst trade % | max losses in a row | win rate % | MFE % median / worst | MAE % median / worst | episodes a b c d e | made by the guard a b c d e | altered a b c d e | how 1 n | capital $ | net $ |",
            "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    out = list(head)
    for c, x in R.groupby("sym", sort=True):
        if coins is not None and c not in coins:
            continue
        for _, r in x.iterrows():
            if variants is not None and r["variant"] not in variants:
                continue
            ep = " ".join(str(_n(r["n_" + k])) for k in CL)
            mk = " ".join(str(_n(r["mk_" + k])) for k in CL)
            al = " ".join(str(_n(r["al_" + k])) for k in CL)
            sh = "-" if not np.isfinite(r["sharpe"]) else f"{r['sharpe']:.1f}"
            out.append(f"| {c} | {r['variant']} | {_n(r['fills'])} | {r['net_pct']:+.1f} | {r['gp_pct']:.1f} | {r['gl_pct']:.1f} | {r['dd_pct']:.1f} | {sh} | {r['best_pct']:+.1f} | {r['worst_pct']:.1f} | {_n(r['max_loss_run'])} | {r['win_pct']:.0f} | "
                       f"{r['mfe_med']:.2f} / {r['mfe_min']:.2f} | {r['mae_med']:.2f} / {r['mae_min']:.2f} | {ep} | {mk} | {al} | {_n(r['h1_n'])} | {r['capital']:.0f} | {r['usd']:+.0f} |")
    return "\n".join(out) + "\n"


def counts_md(R, order):
    """per variant, over the coin rows of the month: fills, the class episodes (counts, never $), what the guard made / altered, and how many coin rows are above / equal / below the base (nr+Gd) and the cap-1 variant in net $ ($ 1 band)."""
    out = ["| variant | coins | fills | a | b | c | d | e | nonsense a-e | made by the guard | altered | coins net higher / equal / lower than nr+Gd | than c: cap1 | how 1: n / $ (sum over coin rows) |", "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    base = R[R.variant == BASE_B].set_index("sym")
    cap1 = R[R.variant == "c: cap1"].set_index("sym")
    for v in order:
        x = R[R.variant == v].set_index("sym")
        if x.empty:
            continue

        def cmp(b):
            if b.empty:
                return "-"
            ix = b.index.union(x.index)
            d = x.usd.reindex(ix).fillna(0.0) - b.usd.reindex(ix).fillna(0.0)
            return f"{int((d > 1).sum())} / {int((d.abs() <= 1).sum())} / {int((d < -1).sum())}"
        out.append(f"| {v} | {len(x)} | {_n(x.fills.sum())} | " + " | ".join(str(_n(x['n_' + k].sum())) for k in CL) + f" | {_n(x.nonsense.sum())} | {_n(x.made.sum())} | {_n(x.altered.sum())} | {cmp(base)} | {cmp(cap1)} | {_n(x.h1_n.sum())} / {x.h1_usd.sum():+.0f} |")
    return "\n".join(out) + "\n"


def how1_md(R, variants):
    out = ["| coin | " + " | ".join(f"{v}: n / $" for v in variants) + " |", "|---|" + "---|" * len(variants)]
    for c, x in R.groupby("sym", sort=True):
        row = []
        for v in variants:
            y = x[x.variant == v]
            row.append("-" if y.empty else f"{_n(y.h1_n.iloc[0])} / {y.h1_usd.iloc[0]:+.0f} (of {_n(y.fills.iloc[0])})")
        if any(r != "-" and not r.startswith("0 / ") for r in row):
            out.append(f"| {c} | " + " | ".join(row) + " |")
    return "\n".join(out) + "\n"


def choose(R, lat):
    """The layer rule (the brief): among the headline variants the one with the fewest nonsense episodes (a + b + c + d + e, summed as COUNTS over coin rows) that does not cut AIN / BULLA / AGT by more than the cap alone (c: cap1) does, i.e. net $ >= the cap-1 net on each of the three coins (1 $ band);
    ties: fewer made by the guard, then more fills. -> (label, markdown)."""
    cap1 = R[R.variant == "c: cap1"].set_index("sym")
    rows = []
    for v in HEADLINE:
        x = R[R.variant == v].set_index("sym")
        if x.empty:
            continue
        ok = True
        cells = []
        for c in GOOD + ("IRYSUSDT",):
            a = float(x.usd.get(c, 0.0))
            b = float(cap1.usd.get(c, 0.0))
            pc = float(x.net_pct.get(c, np.nan))
            cells.append(f"{pc:+.1f} % / {a:+.0f} $ ({a - b:+.0f} $ vs cap 1)")
            if c in GOOD and a < b - 1.0:
                ok = False
        rows.append(dict(v=v, ep=_n(x.nonsense.sum()), made=_n(x.made.sum()), alt=_n(x.altered.sum()), fills=_n(x.fills.sum()), ok=ok, cells=cells))
    cand = [r for r in rows if r["ok"]]
    best = sorted(cand, key=lambda r: (r["ep"], r["made"], -r["fills"]))[0]["v"] if cand else None
    out = [f"The rule (written before the run): fewest nonsense episodes a-e among the headline variants, subject to net $ >= the cap-1 net on AIN, BULLA and AGT (1 $ band); ties: fewer made by the guard, more fills. Latency {lat:g} ms.\n",
           "| headline variant | nonsense episodes a-e | made by the guard | altered | fills | AIN net % / $ | BULLA net % / $ | AGT net % / $ | IRYS net % / $ (shown, not in the rule) | passes the rule |", "|---|---|---|---|---|---|---|---|---|---|"]
    for r in rows:
        out.append(f"| {r['v']} | {r['ep']} | {r['made']} | {r['alt']} | {r['fills']} | " + " | ".join(r["cells"]) + f" | {'yes' if r['ok'] else 'no'}{' <- chosen' if r['v'] == best else ''} |")
    return best, "\n".join(out) + "\n"


def episode_md(F, key, order):
    sym, a, b, title = EPIS[key]
    lo, hi = ms4(a), ms4(b)
    G = F[(F.sym == sym) & (F.t_in >= lo) & (F.t_in < hi)].sort_values(["t_in", "rung"])
    out = [f"# Episode {key}: {title}: every fill entered {a[11:16]}-{b[11:16]} GMT+4, under every N2 variant\n",
           "how: 0 = maker limit at the live centre, 1 = taker at arrival (the target was already through when the exit order reached the book), 2 = time-out taker, 8 = stop (taker), 9 = the stack leaves with a stopped position, 10 = maker at break-even after the clock. $ after fees, 500 $ a fill.\n",
           "| variant | fills | $ | worst fill $ | held < 1 s | how 1 | first / last exit |", "|---|---|---|---|---|---|---|"]
    for v in order:
        g = G[G.variant == v]
        if g.empty:
            out.append(f"| {v} | 0 | 0 | 0 | 0 | 0 | - |")
            continue
        out.append(f"| {v} | {len(g)} | {g.usd.sum():+.0f} | {g.usd.min():.0f} | {int(((g.t_out - g.t_in) < 1000).sum())} | {int((g.how == 1).sum())} | {hm4(g.t_out.min())} / {hm4(g.t_out.max())} |")
    out.append("")
    for v in order:
        g = G[G.variant == v]
        if g.empty:
            continue
        if len(g) > 40:
            out.append(f"## {v}: {len(g)} fills, {g.usd.sum():+.0f} $ (the list is cut: first 40 below)\n")
            g = g.head(40)
        else:
            out.append(f"## {v}: {len(g)} fills, {g.usd.sum():+.0f} $ (worst {g.usd.min():.0f} $)\n")
        out += ["| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |", "|---|---|---|---|---|---|---|---|---|---|"]
        for i, (_, r) in enumerate(g.iterrows(), 1):
            out.append(f"| {i} | {int(r.rung)} | {'long' if r.sd > 0 else 'short'} | {hm4(r.t_in, True)} | {r.p_in:.5f} | {hm4(r.t_out, True)} | {r.p_out:.5f} | {HOW_N2.get(int(r.how), int(r.how))} | {(r.t_out - r.t_in) / 1000:.3f} | {r.usd:+.1f} |")
        out.append("")
    return "\n".join(out) + "\n"


def owner_cases_md(F, order):
    """the two owner cases in one table per variant: IRYS 23.10 23:10 (the fills entered 23:00-23:30 GMT+4: how many, $, worst fill and the fill nearest 23:10) and UAI 08.11 05:20 (05:15-05:45)."""
    rows = ["| variant | IRYS 23.10 23:00-23:30: fills / $ / worst fill $ | the fill nearest 23:10: entry, $, how, held s | UAI 08.11 05:15-05:45: fills / $ / worst fill $ |", "|---|---|---|---|"]
    ky = ms4("2026-10-23 23:10:00")
    for v in order:
        cells = []
        for key in ("A", "B"):
            sym, a, b, title = EPIS[key]
            g = F[(F.variant == v) & (F.sym == sym) & (F.t_in >= ms4(a)) & (F.t_in < ms4(b))]
            cells.append("0 / 0 / 0" if g.empty else f"{len(g)} / {g.usd.sum():+.0f} / {g.usd.min():.0f}")
        gi = F[(F.variant == v) & (F.sym == "IRYSUSDT") & (F.t_in >= ms4("2026-10-23 23:00:00")) & (F.t_in < ms4("2026-10-23 23:30:00"))]
        if gi.empty:
            near = "none"
        else:
            r = gi.iloc[(gi.t_in - ky).abs().argmin()]
            near = f"{hm4(r.t_in)}, {r.usd:+.0f}, {int(r.how)}, {(r.t_out - r.t_in) / 1000:.1f}"
        rows.append(f"| {v} | {cells[0]} | {near} | {cells[1]} |")
    return "\n".join(rows) + "\n"


def reconcile(F, ref):
    """h6c (variant 0, re-entry on, no guard) against the stored K8 variant 180, fill by fill (coin, window, rung, side, entry ms); valid for the 4 ms run."""
    KEY = ["sym", "D", "rung", "sd", "t_in"]
    z = np.load(f"{ref}/k8-run.npz", allow_pickle=False)
    K = pd.DataFrame(z["F"], columns=[str(c) for c in z["fcols"]])
    K["sym"] = [str(z["syms"][int(c)]) for c in K["coin"]]
    a = F[F.variant == "h6c"][KEY + ["net", "t_out"]]
    b = K[K.setting == 180][KEY + ["net", "t_out"]]
    m = a.merge(b, on=KEY, how="outer", suffixes=("_run", "_stored"), indicator=True)
    both = m[m["_merge"] == "both"]
    return pd.DataFrame([dict(variant="h6c", stored_setting=180, fills_run=len(a), fills_stored=len(b), only_in_run=int((m["_merge"] == "left_only").sum()), only_in_stored=int((m["_merge"] == "right_only").sum()),
                              max_abs_net_diff_bps=float((both.net_run - both.net_stored).abs().max()) if len(both) else float("nan"), max_abs_tout_diff_ms=float((both.t_out_run - both.t_out_stored).abs().max()) if len(both) else float("nan"))])


def layer(outd, variant, windows, rund):
    """The run directory of the Trades-tab exporter (`wick_page_runs.run_fills`) for ONE variant: fills.csv.gz (setting 4 as the headline of the other runs, `pos` = 500), windows.csv.gz (copied from the K8 layer: the same frozen windows),
    per-coin-last-2-months.csv (column `n2_usd`; the layer holds the month's fills only, the file name is the exporter's)."""
    F, _, _, _ = load(outd)
    H = month(F[F.variant == variant]).sort_values(["coin", "t_in"])
    f = pd.DataFrame({"coin": H.coin.astype(int), "D": H.D, "setting": 4, "vid": H.vid, "sd": H.sd, "rung": H.rung, "d_sig": H.mult, "mult": H.mult, "t_in": H.t_in, "p_in": H.p_in, "t_out": H.t_out, "p_out": H.p_out,
                      "how": H.how.astype(int).map(HOW_PAGE).to_numpy(), "net": H.net, "level": H.level, "centre": H.centre, "usd": H.net * rk.POS / 1e4, "sym": H.sym, "k": 0, "pos": rk.POS})
    os.makedirs(rund, exist_ok=True)
    f.to_csv(f"{rund}/fills.csv.gz", index=False)
    pd.read_csv(windows).to_csv(f"{rund}/windows.csv.gz", index=False)
    t = f.groupby("sym").usd.sum().rename("n2_usd").reset_index().rename(columns={"sym": "coin"})
    t.to_csv(f"{rund}/per-coin-last-2-months.csv", index=False)
    print(variant, "layer fills", len(f), "coins", f.sym.nunique(), "usd", round(float(f.usd.sum()), 2))


def main(argv):
    cmd = argv[0]
    if cmd == "layer":
        layer(*argv[1:5])
        return
    outd, kbout, ref = argv[1:4]
    os.makedirs(kbout, exist_ok=True)
    F, W, order, lat = load(outd)
    if lat == 4.0:
        rec = reconcile(F, ref)
        rec.to_csv(f"{kbout}/reconcile.csv", index=False)
        print(rec.to_string(), flush=True)
    G = month(F)
    G.sort_values(["variant", "coin", "t_in"]).to_csv(f"{kbout}/fills.csv.gz", index=False)
    R = risk_rows(F, order)
    R.to_csv(f"{kbout}/risk-month.csv", index=False)
    with open(f"{kbout}/tables-month.md", "w", encoding="utf-8") as fh:
        fh.write(md_tables(R, order))
    with open(f"{kbout}/key-coins-month.md", "w", encoding="utf-8") as fh:
        fh.write(md_tables(R, order, coins=set(KEYCOINS)))
    with open(f"{kbout}/readme-tables.md", "w", encoding="utf-8") as fh:                  # the README's per-coin table: the headline variants + the references on the key coins
        fh.write(md_tables(R, order, coins=set(KEYCOINS), variants=set(HEADLINE) | {"h6c", BASE_B}))
    with open(f"{kbout}/counts-month.md", "w", encoding="utf-8") as fh:
        fh.write(counts_md(R, order))
    best, ch = choose(R, lat)
    with open(f"{kbout}/choice.md", "w", encoding="utf-8") as fh:
        fh.write(f"chosen: {best}\n\n" + ch)
    with open(f"{kbout}/how1-month.md", "w", encoding="utf-8") as fh:
        fh.write("The taker-at-arming closes (how 1: the target was already through when the exit order reached the book, 4 ms after the fill), per coin, month; n / $ (of fills)\n\n" + how1_md(R, ["h6c", BASE_B, "c: cap1", "a: gate10"] + ([best] if best and best not in ("c: cap1", "a: gate10") else [])))
    with open(f"{kbout}/owner-cases.md", "w", encoding="utf-8") as fh:
        fh.write(owner_cases_md(F, order))
    for key in EPIS:
        with open(f"{kbout}/episode-{key}-{EPIS[key][0][:-4].lower()}.md", "w", encoding="utf-8") as fh:
            fh.write(episode_md(F, key, order))
    Wm = W[(W.D >= LO) & (W.D <= HI) & (W.variant >= 0)].copy()
    Wm["variant"] = Wm["variant"].astype(int).map({i: nm for i, nm in enumerate(order)})
    Wm.groupby(["sym", "variant"])[["fills", "n_ref_cap", "n_ref_gate", "n_ref_leg", "n_ref_off", "n_ref_stale", "n_ref_dup", "n_ref_stk"]].sum().reset_index().to_csv(f"{kbout}/refusals-month.csv", index=False)
    print("agg done: latency", lat, "variants", len(order), "chosen", best, "fills", len(F), "coins", F.sym.nunique(), flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
