#!/usr/bin/env python3
"""TK-968 P-3 (amendment 11, Fable fable-all 3.2): the В-267 read of two new families on the batch eng3 (`cells3.py`) with tools/p42/affected.py and the q3b machinery
(pick on year A by affected Δ above the same-count chance, read on year B; month-stratified null of 400 draws through the engine; R1 stop line; exact / warm split):
  stop-be  key `xbe`  — the stop of every lot open at the fire moves to its own entry price (cells 301…312 model cells; 321…332 the adverse-move twins = side)
  addon    key `x2` with `x2m=3 x2f=50` — an extra lot of 50 % of lot 1 at entry + 60 / 180 s (cells 341…352; 361 / 362 in profit only = side)

  python3 q3c.py rows <eng root> <out root>     picks + the null rows: <out root>/n25/x, <out root>/n26/x (then TK968_ROOT=<out root>/n25 TK968_SET=25 bash run.sh; same for n26 / 26)
  python3 q3c.py read <eng root> <out root>     the read -> <out root>/q3c.md, q3c.json
Smoke: TK968_SMOKE_W=y12,n1 keeps only those windows (code path check on a narrowed batch; never a result).
"""
import collections
import csv
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.dirname(HERE))
import affected as A  # noqa: E402
import q3b as B  # noqa: E402

FAM = {"stopbe": "xbe", "addon": "x2"}
FAM_I = {f: i for i, f in enumerate(FAM)}
EXTRA = {"stopbe": "", "addon": " x2m=3 x2f=50"}
TWIN = 20  # stop-be: the adverse twin of cell c is c + 20
PROFIT0 = 361  # add-on: the in-profit-only side cell of delay index d is 361 + d (60 s / 180 s)
IMMEDIATE_MS = 1000  # stop-be side split: the trade's last exit within this of the row's arrival = the position was already beyond its entry price
LAT, YY, C5N = B.LAT, B.YY, B.C5N
SMOKE = [w for w in os.environ.get("TK968_SMOKE_W", "").split(",") if w]
if SMOKE:
    B.W25 = [w for w in B.W25 if w[0] in SMOKE]
    B.W26 = [w for w in B.W26 if w[0] in SMOKE]
    A.NULL_DRAWS = int(os.environ.get("TK968_SMOKE_NULL", "20"))  # smoke only: a short null (the verdict then reads «нулевая неполная»)


def setup(eng):
    cj = json.load(open(f"{eng}/x/cells.json"))
    V = cj["variants"]
    rows = collections.defaultdict(dict)
    for r in csv.DictReader(open(f"{eng}/x/xe.csv")):
        c = int(r["cell"])
        if c < 400:  # the grids (401…589) are not needed row by row
            rows[c][(r["sym"], int(r["sig_ms"]))] = int(r["t_ms"])
    fam_model = {f: sorted(v for v, d in V.items() if d["fam"] == f) for f in FAM}
    return cj, V, rows, fam_model


def grid_unit(f, base, y, cj, eng, G):
    """per grid delay d: the mean per-trade Δ $ over the base trades of year y eligible at d (entry ≤ sig + d + lat < exit) in the grid cell where every
    trade acted at signal + d (variant `v<key><grid0 + g>`): the chance Δ of one random acting trade at that delay (as q3b.grid_unit, own cell offset)."""
    if (f, y) in G:
        return G[(f, y)]
    key = FAM[f]
    c0 = cj["grid0"][key]
    out = []
    for g, dm in enumerate(cj["grid_ms"]):
        x = B.load(eng, f"v{key}{c0 + g}", (y,))
        ds = [(x[k]["pnl"] if k in x else 0.0) - r["pnl"] for k, r in base.items() if r["y"] == y and r["ent"] <= k[1] + dm + LAT < r["ext"]]
        out.append(float(np.mean(ds)) if ds else 0.0)
    G[(f, y)] = (np.array(cj["grid_ms"]), np.array(out))
    return G[(f, y)]


def excess(f, v, base, act, rows, V, ya, cj, eng, G):
    """the pick score on year A = affected Δ − the same-count chance expectation: Σ over the acting rows of the grid per-trade Δ at the nearest grid delay."""
    raw = A.delta(base, act, A.affected(base, act, ya))
    ac = {k: t for k, t in B.acting("exit", base, rows[V[v]["cell"]], ya).items() if k in base}
    gd, gu = grid_unit(f, base, ya, cj, eng, G)
    e = float(sum(gu[np.argmin(np.abs(gd - (t - k[1])))] for k, t in ac.items()))
    return dict(raw=raw, n=len(ac), chance=e, adj=raw - e)


def picks(eng):
    cj, V, rows, fam_model = setup(eng)
    base = B.load(eng, "c5n")
    D = {v: B.load(eng, v) for f in fam_model for v in fam_model[f]}
    P, G, ALL = {}, {}, {}
    for f in FAM:
        for ya, yb in (("2025", "2026"), ("2026", "2025")):
            sc = {v: excess(f, v, base, D[v], rows, V, ya, cj, eng, G) for v in fam_model[f]}
            top = max(fam_model[f], key=lambda v: sc[v]["adj"])
            P[(f, ya)] = dict(top=top, test=yb, score=sc[top], n_cells=len(sc))
            ALL[(f, ya)] = sc
    return cj, V, rows, fam_model, base, D, P, ALL


def make_rows(eng, outr):
    cj, V, rows, fam_model, base, D, P, ALL = picks(eng)
    rng = np.random.default_rng(9684)
    meta = {}
    for yb in YY:
        out, var = [], [f"c5n {C5N}"]
        for (f, ya), p in P.items():
            if p["test"] != yb:
                continue
            top = p["top"]
            act = B.acting("exit", base, rows[V[top]["cell"]], yb)
            cnt = collections.Counter(base[k]["mo"] for k in act)
            dl = np.array([t - k[1] for k, t in act.items() if k in base], np.int64)  # the acting rows' delays after the signal
            pool = collections.defaultdict(list)
            for k, r in base.items():
                if r["y"] == yb:
                    pool[r["mo"]].append(k)

            def elig(k):
                t = k[1] + int(dl[rng.integers(len(dl))])
                return t if base[k]["ent"] <= t + LAT < base[k]["ext"] else None
            c0 = 10000 + FAM_I[f] * 1000
            shorts, short_draws = [], 0
            for i in range(A.NULL_DRAWS):
                got, short = A.stratified_draw(rng, pool, dict(cnt), eligible=elig)
                shorts += short
                short_draws += bool(short)
                for k, t in got.items():
                    out.append((c0 + i, k[0], k[1], t))
                var.append(f"n{c0 + i} {C5N} {FAM[f]}={c0 + i}{EXTRA[f]}")
            meta[f"{f}|{ya}"] = dict(top=top, test=yb, acting=len(act), per_month={str(s_): n for s_, n in cnt.items()}, cells=[c0, c0 + A.NULL_DRAWS - 1],
                                    short=len(shorts), short_draws=short_draws,
                                    delays_s=[float(np.percentile(dl, q)) / 1000 for q in (10, 50, 90)] if len(dl) else [])
        d = f"{outr}/n{yb[2:]}/x"
        os.makedirs(d, exist_ok=True)
        with open(f"{d}/xe.csv", "w") as fo:
            fo.write("cell,sym,sig_ms,t_ms\n")
            for r in out:
                fo.write("%d,%s,%d,%d\n" % r)
        open(f"{d}/cells.txt", "w").write("\n".join(var) + "\n")
        print(yb, "rows", len(out), "variants", len(var), "last", var[-1].split()[0])
    json.dump(dict(meta=meta, picks={f"{f}|{ya}": p for (f, ya), p in P.items()},
                   scores={f"{f}|{ya}": {v: s for v, s in sc.items()} for (f, ya), sc in ALL.items()}),
              open(f"{outr}/picks.json", "w"), indent=1, ensure_ascii=False, default=float)
    for k, m in meta.items():
        print(k, m["top"], "acting", m["acting"], "short", m["short"], "short draws", m["short_draws"], "delays s p10/50/90", m["delays_s"])


def per_lot(root, var, years=YY):
    """{setup: dict(k1, k2 exit kinds of lot 1 / 2, lot3 = the add-on lot filled)} from short-lots.csv (+ short-x2.csv when present)."""
    out = {}
    for w, t0, lo, hi in (B.W25 if "2025" in years else []) + (B.W26 if "2026" in years else []):
        b = A.ms(t0)
        d = f"{root}/{'y25' if w.startswith('y') else 'y26'}/{w}/{var}"
        for r in csv.DictReader(open(f"{d}/short-lots.csv")):
            out.setdefault((r["sym"], b + int(r["sig_ms"])), dict(k1=r["kind1"], k2=r["kind2"], lot3=0))
        if os.path.exists(f"{d}/short-x2.csv"):
            for r in csv.DictReader(open(f"{d}/short-x2.csv")):
                k = (r["sym"], b + int(r["sig_ms"]))
                if k in out:
                    out[k]["lot3"] = int(r["lot3"])
    return out


def count_gap(f, fb, act, rm, ac, yb, pl):
    """acting rows on base trades vs the affected base-traded setups of the picked cell (as q3b.count_gap, rules of these two actions):
    stop-be — an acting row without any change is the normal case (the price never came back to the entry after the arrival); an affected setup with a
    row must show a break-even exit (`be`) in the variant's lots; an affected setup without a row is a knock-on (slots).
    add-on — an acting row without an add-on lot is explained (lot 1 already out / no print: engine rules), with an add-on lot but unaffected is not;
    an affected setup without a row is a knock-on. unexplained / acting > 10 % → this family's read stops."""
    acT = {k for k in ac if k in fb}
    ks = set(A.affected(fb, act, yb))
    ksT = {k for k in ks if k in fb}
    unexp, why = [], collections.Counter()
    for k in acT - ksT:
        if f == "stopbe":
            why["row acts, the price never came back to the entry"] += 1
        elif pl.get(k, {}).get("lot3", 0) == 0:
            why["no add-on lot (lot 1 already out / no print)"] += 1
        else:
            unexp.append(k)
    for k in ksT - acT:
        if k not in rm:
            why["knock-on (no row)"] += 1
        else:
            unexp.append(k)
    if f == "stopbe":
        for k in acT & ksT:
            if "be" not in (pl.get(k, {}).get("k1"), pl.get(k, {}).get("k2")):
                unexp.append(k)
    else:
        for k in acT & ksT:
            if pl.get(k, {}).get("lot3", 0) == 0:
                unexp.append(k)
    return dict(acting=len(acT), affected=len(ksT), new=len(ks - ksT), both=len(acT & ksT), explained=dict(why), unexplained=len(unexp),
                share=len(unexp) / max(1, len(acT)), stop=len(unexp) > B.GAP_MAX * max(1, len(acT)), unexp_keys=sorted(unexp)[:5])


def read(eng, outr):
    cj, V, rows, fam_model, base, D, P, ALL = picks(eng)
    B.EXACT = B.exact_of()
    pk = json.load(open(f"{outr}/picks.json"))
    rng = np.random.default_rng(9685)
    span = {y: (A.ms(B.SPAN[y][0]), A.ms(B.SPAN[y][1])) for y in YY}
    R, ident = {}, []
    for (f, ya), p in P.items():
        top, yb = p["top"], p["test"]
        assert pk["picks"][f"{f}|{ya}"]["top"] == top, "picks changed since the null rows were written"
        m = pk["meta"][f"{f}|{ya}"]
        nr = f"{outr}/n{yb[2:]}"
        assert dict(B.load(nr, "c5n", (yb,))) == {k: r for k, r in base.items() if r["y"] == yb}, "null batch c5n differs from the base"
        nd, nds = [], []
        for c in range(m["cells"][0], m["cells"][1] + 1):
            x = B.load(nr, f"n{c}", (yb,))
            ks_ = A.affected(base, x, yb)
            nd.append(A.delta(base, x, ks_))
            nds.append(B.net_stops(A.split(base, x, ks_)))
        rr = A.year_read(base, D[top], yb, *span[yb], nd, rng, short=m["short_draws"])
        rm = rows[V[top]["cell"]]
        pl = per_lot(eng, top, (yb,))
        rr["gap"] = count_gap(f, base, D[top], rm, B.acting("exit", base, rm, yb), yb, pl)
        sp_ = rr["split"]
        ns = B.net_stops(sp_)
        nb_st = sum(1 for r_ in base.values() if r_["y"] == yb and r_["cl"] == "stop")
        nb_tr = sum(1 for r_ in base.values() if r_["y"] == yb)
        ntr = sum(v[0] for v in sp_["removed"].values()) - sum(v[0] for v in sp_["added"].values())
        rr["r1"] = dict(net=ns, p50=float(np.percentile(nds, 50)) if nds else float("nan"), p95=float(np.percentile(nds, 95)) if nds else float("nan"),
                        ratio=(ns / max(nb_st, 1)) / (ntr / nb_tr) if ntr and nb_tr else float("nan"), base_stops=nb_st)
        ks = A.affected(base, D[top], yb)
        rr["xw"] = A.by_group(base, D[top], ks, lambda k, b_, a_: "exact" if B.EXACT.get(k) else "warm")
        if f == "stopbe":  # the position was already beyond its entry price at the arrival → the market exit at the first print (the `xx` of the fire) vs a later break-even stop
            rr["imm"] = A.by_group(base, D[top], [k for k in ks if k in rm and k in D[top]],
                                   lambda k, b_, a_: "immediate" if a_["ext"] - (rm[k] + LAT) <= IMMEDIATE_MS else "later")
        a, fl = A.check_identity(base, D[top], yb)
        ident.append((top, yb, a, fl))
        side = {}
        c = V[top]["cell"]
        sv = f"v{FAM[f]}{c + TWIN}" if f == "stopbe" else f"v{FAM[f]}{PROFIT0 + (0 if c < 347 else 1)}"
        x = B.load(eng, sv, (yb,))
        ks2 = A.affected(base, x, yb)
        sp2 = A.split(base, x, ks2)
        side = dict(var=sv, name=V[sv]["name"], n=len(ks2), delta=A.delta(base, x, ks2), net_stops=B.net_stops(sp2))
        rr["side"] = side
        R[(f, yb)] = dict(top=top, rank=ya, read=rr)
    W = ["# TK-968 P-3 — stop-coming fire used for the stop (xbe) and the add-on (x2 x2m=3 x2f=50), В-267 read (amendment 11)\n",
         "Pick: per family the model cell with the largest affected Δ above the same-count chance on year A (grid per-trade Δ at the nearest delay), read on year B. "
         "Null: 400 draws, month-stratified, same count and same delays after the signal, through the engine. Base: c5n. «removed» = base trades of the affected "
         "setups, «added» = the action's trades there. Money = net × 5.\n",
         "Identity check (affected Δ vs the full-line Δ from the raw csv rows): " + " · ".join(f"`{t}` {y} {B.f0(a)} / {B.f0(fl)}" for t, y, a, fl in ident) + "\n",
         "Null completeness (draws · short draws): " + " · ".join(f"{f} {y} {x['read']['null_n']} · {x['read']['null_short']}" for (f, y), x in R.items()) + "\n"]
    W.append("## Pick scores on year A (all model cells; affected Δ · acting rows · chance Δ · excess)\n")
    W.append("| family · pick year | cell · n · raw Δ · chance · excess |\n|---|---|")
    for (f, ya), sc in ALL.items():
        W.append(f"| {f} · {ya} | " + " · ".join(f"{V[v]['cell']}: {s['n']} · {B.f0(s['raw'])} · {B.f0(s['chance'])} · {B.f0(s['adj'])}" for v, s in sorted(sc.items())) + " |")
    W.append("\n## Acting rows vs affected setups (unexplained > 10 % of acting → the family's read stops)\n")
    W.append("| family · test year | acting rows on base trades | affected base trades | both | new setups (no base trade) | explained by the engine rules | "
             "unexplained · share |\n|---|---|---|---|---|---|---|")
    for (f, y), x in R.items():
        g = x["read"]["gap"]
        W.append(f"| {f} · {y} | {g['acting']} | {g['affected']} | {g['both']} | {g['new']} | "
                 f"{'; '.join(f'{a} {b}' for a, b in g['explained'].items()) or '—'} | {g['unexplained']} · {100 * g['share']:.0f} % |")
    W.append("\n## Verdicts\n")
    W.append("Wording (amendment 9 item 4, unchanged): until the power line (R2) a stop-be «не работает» reads «не работает по деньгам; стопы — не проверено» (the R1 line is "
             "below, not a verdict); the add-on reads as measured. Raw В-267 verdict in brackets.\n")
    W.append("| family | verdict | pick → test | affected n | affected Δ $ [CI 95 %] · Δ > 0 | null p50 / p95 | stops removed / added n · $ | small removed / added n · $ | "
             "wins removed / added n · $ | months Δ ≥ 0 (of ≥ 3-setup months) | − best month / − best coin | guards перехай · stops row |\n|" + "---|" * 12)
    VER = {}
    for f in FAM:
        r25, r26 = R[(f, "2025")]["read"], R[(f, "2026")]["read"]
        v = A.verdict(r25, r26)
        if any(R[(f, y)]["read"]["gap"]["stop"] for y in YY):
            v = "остановлено: acting ≠ affected > 10 %"
        raw = v
        if f == "stopbe" and raw == "не работает":
            v = f"не работает по деньгам; стопы — не проверено [{raw}]"
        VER[f] = v
        for y in YY:
            x = R[(f, y)]
            r = x["read"]
            s = r["split"]
            W.append(f"| {f} | {v if y == '2025' else ''} | `{x['top']}` {V[x['top']]['name']}: {x['rank']} → {y} | {r['n']} | {B.f0(r['delta'])} [{B.f0(r['ci'][0])}; {B.f0(r['ci'][1])}] · "
                     f"{'yes' if r['delta'] > 0 else 'NO'} | {B.f0(r['p50'])} / {B.f0(r['p95'])} | {B.nc(s['removed']['stop'])} / {B.nc(s['added']['stop'])} | "
                     f"{B.nc(s['removed']['small'])} / {B.nc(s['added']['small'])} | {B.nc(s['removed']['win'])} / {B.nc(s['added']['win'])} | "
                     f"{sum(1 for m_ in r['months'].values() if m_[0] >= 3 and m_[1] >= 0)} of {r['n_months']} | {B.f0(r['drop_month'])} / {B.f0(r['drop_coin'])} | "
                     f"{r['act_line']['gap']:.0f} vs {r['base_line']['gap']:.0f} · {r['act_line']['ss']} vs {r['base_line']['ss']} |")
    W.append("\n## Stops (critic R1), window format (Fable 968-B) and the side cells of the picked cells\n")
    W.append("| family · test year | stops removed − added n | null p50 / p95 | stops-cut % ÷ trades-cut % | base stops | affected n · Δ $ exact | affected n · Δ $ warm | "
             "side cell: affected n · Δ $ · stops removed − added | immediate (position beyond its entry at the arrival) / later: n · Δ $ |\n|---|---|---|---|---|---|---|---|---|")
    for (f, y), x in R.items():
        r = x["read"]
        r1, xw, sd = r["r1"], r["xw"], r["side"]
        im = r.get("imm")
        W.append(f"| {f} · {y} | {r1['net']} | {r1['p50']:.0f} / {r1['p95']:.0f} | {B.f2(r1['ratio'])} | {r1['base_stops']} | "
                 + " | ".join(f"{xw[g][0]} · {B.f0(xw[g][1])}" if g in xw else "0" for g in ("exact", "warm"))
                 + f" | `{sd['var']}` {sd['name']}: {sd['n']} · {B.f0(sd['delta'])} · {sd['net_stops']} | "
                 + (" / ".join(f"{im[g][0]} · {B.f0(im[g][1])}" if g in im else "0" for g in ("immediate", "later")) if im is not None else "—") + " |")
    W.append("\n## Months (affected n · Δ $ of the picked cells)\n")
    mos = sorted({m_ for x in R.values() for m_ in x["read"]["months"]})
    W.append("| family · test year | " + " | ".join(mos) + " |\n|---|" + "---|" * len(mos))
    for (f, y), x in R.items():
        mm = x["read"]["months"]
        W.append(f"| {f} · {y} | " + " | ".join(f"{mm[m_][0]} · {B.f0(mm[m_][1])}" if m_ in mm else "" for m_ in mos) + " |")
    W.append("\n## Side lines (no decision): full line Sharpe · Σ $ · перехай; money at equal risk (Σ $ scaled; % with 100 % reinvest, base %)\n")
    W.append("| family · test year | Sharpe action / base | Σ $ action / base | перехай action / base | equal risk dd: × · $ · % | equal risk SD: × · $ · % | base % |\n|---|---|---|---|---|---|---|")
    for (f, y), x in R.items():
        r = x["read"]
        al, bl, e = r["act_line"], r["base_line"], r["eqr"]
        W.append(f"| {f} · {y} | {B.f2(al['sh'])} / {B.f2(bl['sh'])} | {B.f0(al['tot'])} / {B.f0(bl['tot'])} | {al['gap']:.0f} / {bl['gap']:.0f} | "
                 f"{B.f2(e['dd']['f'])} · {B.f0(e['dd']['usd'])} · {B.f0(e['dd']['pct'])} % | {B.f2(e['sd']['f'])} · {B.f0(e['sd']['usd'])} · {B.f0(e['sd']['pct'])} % | "
                 f"{B.f0(e['base_pct'])} % |")
    open(f"{outr}/q3c.md", "w").write("\n".join(W) + "\n")
    json.dump(dict(verdicts=VER, reads={f"{f}|{y}": dict(top=x["top"], rank=x["rank"], n=x["read"]["n"], delta=x["read"]["delta"], ci=x["read"]["ci"],
                                                         p50=x["read"]["p50"], p95=x["read"]["p95"], split=x["read"]["split"], months=x["read"]["months"],
                                                         pass_=A.year_pass(x["read"]), gap=x["read"]["gap"], r1=x["read"]["r1"], side=x["read"]["side"])
                                        for (f, y), x in R.items()}),
              open(f"{outr}/q3c.json", "w"), indent=1, ensure_ascii=False, default=float)
    print("\n".join(W[:4]))
    for f in FAM:
        print(f, VER[f])


if __name__ == "__main__":
    {"rows": make_rows, "read": read}[sys.argv[1]](*sys.argv[2:4])
