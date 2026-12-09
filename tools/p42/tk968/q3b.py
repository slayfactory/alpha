#!/usr/bin/env python3
"""TK-968 Q3 re-read by В-267 (amendment 3, PS-1275) with tools/p42/affected.py.

  python3 q3b.py rows <eng root> <out root>     picks (largest affected Δ on year A per family) + the null rows: <out root>/n25/x, <out root>/n26/x
                                                (then TK968_ROOT=<out root>/n25 TK968_SET=25 bash run.sh; same for n26 / 26)
  python3 q3b.py read <eng root> <out root>     the В-267 read -> <out root>/q3b.md, q3b.json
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

W25 = [("y08", "2025-07-12", "2025-08-01", "2025-08-31"), ("y09", "2025-08-12", "2025-09-01", "2025-09-30"), ("y10", "2025-09-11", "2025-10-01", "2025-10-31"),
       ("y11", "2025-10-12", "2025-11-01", "2025-11-30"), ("y12", "2025-11-11", "2025-12-01", "2025-12-31")]
W26 = [("m01", "2025-12-12", "2026-01-01", "2026-01-31"), ("m02", "2026-01-12", "2026-02-01", "2026-02-28"), ("m03", "2026-02-09", "2026-03-01", "2026-03-31"),
       ("m04", "2026-03-12", "2026-04-01", "2026-04-30"), ("m05", "2026-04-11", "2026-05-01", "2026-05-31"), ("m06", "2026-05-12", "2026-06-01", "2026-06-30"),
       ("wa", "2026-06-17", "2026-07-01", "2026-08-25"), ("wb", "2026-07-25", "2026-08-26", "2026-09-24"), ("wc", "2026-09-01", "2026-09-25", "2026-11-13"),
       ("n1", "2026-10-25", "2026-11-14", "2026-11-24"), ("fwd", "2026-11-05", "2026-11-25", "2026-12-04")]
SPAN = {"2025": ("2025-08-01", "2026-01-01"), "2026": ("2026-01-01", "2026-12-05")}
YY = ("2025", "2026")
C5N = "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5 fa=h3n fo=hi fv=0.5 fu=1"
K1 = C5N.replace("e2=0.05", "e2=0")
LAT = 4
FAM = {"skip": "xk", "exit": "xx", "cut": "x2c", "entry": "xe", "lot2": "x2", "boost": "boost"}
FAM_I = {f: i for i, f in enumerate(FAM)}


def load(root, var, years=YY):
    ws = (W25 if "2025" in years else []) + (W26 if "2026" in years else [])
    return A.load_trades(lambda w: f"{root}/{'y25' if w.startswith('y') else 'y26'}/{w}/{var}", ws, fwd_forced_after="2026-12-03")


def setup(eng):
    cj = json.load(open(f"{eng}/x/cells.json"))
    V = cj["variants"]
    rows = collections.defaultdict(dict)
    for r in csv.DictReader(open(f"{eng}/x/xe.csv")):
        rows[int(r["cell"])][(r["sym"], int(r["sig_ms"]))] = int(r["t_ms"])
    feat = {(s.split(",")[0], int(s.split(",")[1])) for s in cj["tinfo"]}
    fam_model, fam_sr = collections.defaultdict(list), collections.defaultdict(list)
    for v, d in V.items():
        if d["fam"] in ("grid", "eat-model-lat"):
            continue
        f = {"xk": "skip", "xx": "exit", "x2c": "cut", "xe": "entry", "x2": "lot2"}[d["key"]]
        (fam_sr if d["fam"] in ("eat-SR", "stall", "adverse") else fam_model)[f].append(v)
    return cj, V, rows, feat, fam_model, fam_sr


def boost_cells(eng, base, cj):
    import pickle
    q1 = pickle.load(open(cj["q1p"], "rb")) if "q1p" in cj else pickle.load(open("/data/tk968/full/q/q1-fires.pkl", "rb"))
    keys = [tuple(k) for k in q1["keys"]]
    out = {}
    for li, lab in enumerate(("stop", "loss")):
        for si, st in enumerate(("N", "A")):
            r = q1["skip"][(lab, st)]
            for qi, q in enumerate((5, 10, 20)):
                ks = {keys[a] for a in range(len(keys)) if keys[a] in base and base[keys[a]]["y"] in r["th"] and np.isfinite(r["p"][a])
                      and r["p"][a] <= r["th"][base[keys[a]]["y"]][-q]}
                out[f"boost{1 + li * 6 + si * 3 + qi}"] = (f"boost ×1,5 · bottom {q} % of P({lab}) at the signal · set {st}", ks)
    return out


def boosted(base, ks):
    return {k: (dict(r, pnl=1.5 * r["pnl"]) if k in ks else r) for k, r in base.items()}


def acting(fam, base, rowmap, y):
    """the picked cell's acting setups in year y: {key: t} (skip: every row on a base trade; else the engine's eligibility)."""
    out = {}
    for k, t in rowmap.items():
        b = base.get(k)
        if b is None or b["y"] != y:
            continue
        if fam == "skip" or b["ent"] <= t + LAT < b["ext"]:
            out[k] = t
    return out


def picks(eng):
    cj, V, rows, feat, fam_model, fam_sr = setup(eng)
    base = load(eng, "c5n")
    D = {v: load(eng, v) for f in fam_model for v in fam_model[f]}
    B = boost_cells(eng, base, cj)
    for v, (nm, ks) in B.items():
        D[v] = boosted(base, ks)
        V[v] = dict(name=nm, key="boost", fam="boost", boosted=sorted(ks))
        fam_model["boost"].append(v)
    P = {}
    for f in FAM:
        for ya, yb in (("2025", "2026"), ("2026", "2025")):
            top = max(fam_model[f], key=lambda v: A.delta(base, D[v], A.affected(base, D[v], ya)))
            P[(f, ya)] = dict(top=top, test=yb)
    return cj, V, rows, feat, fam_model, fam_sr, base, D, P


def make_rows(eng, outr):
    cj, V, rows, feat, fam_model, fam_sr, base, D, P = picks(eng)
    rng = np.random.default_rng(9682)
    meta = {}
    for yb in YY:
        out, var = [], [f"c5n {C5N}", f"k5n1 {K1}"]
        for (f, ya), p in P.items():
            if p["test"] != yb or f == "boost":
                continue
            top = p["top"]
            rm = rows[V[top]["cell"]]
            act = acting(f, base, rm, yb)
            cnt = collections.Counter(base[k]["mo"] for k in act)
            dl = np.array([t - k[1] for k, t in rm.items()], np.int64)
            pool = collections.defaultdict(list)
            for k, r in base.items():
                if r["y"] == yb and (f != "skip" or k in feat):
                    pool[r["mo"]].append(k)

            def elig(k):
                if f == "skip":
                    return k[1] - LAT
                t = k[1] + int(dl[rng.integers(len(dl))])
                return t if base[k]["ent"] <= t + LAT < base[k]["ext"] else None
            c0 = 10000 + FAM_I[f] * 1000
            shorts = []
            for i in range(A.NULL_DRAWS):
                got, short = A.stratified_draw(rng, pool, dict(cnt), eligible=elig)
                shorts += short
                for k, t in got.items():
                    out.append((c0 + i, k[0], k[1], t))
                key = FAM[f]
                var.append(f"n{c0 + i} {K1 if key == 'xe' else C5N} {key}={c0 + i}{' x2m=1' if key == 'x2' else ''}")
            meta[f"{f}|{ya}"] = dict(top=top, test=yb, acting=len(act), per_month=dict(cnt), cells=[c0, c0 + A.NULL_DRAWS - 1], short=len(shorts),
                                    delays_s=[float(np.percentile(dl, q)) / 1000 for q in (10, 50, 90)] if len(dl) else [])
        d = f"{outr}/n{yb[2:]}/x"
        os.makedirs(d, exist_ok=True)
        with open(f"{d}/xe.csv", "w") as fo:
            fo.write("cell,sym,sig_ms,t_ms\n")
            for r in out:
                fo.write("%d,%s,%d,%d\n" % r)
        open(f"{d}/cells.txt", "w").write("\n".join(var) + "\n")
        print(yb, "rows", len(out), "variants", len(var), "last", var[-1].split()[0])
    json.dump(dict(meta=meta, picks={f"{f}|{ya}": p for (f, ya), p in P.items()}), open(f"{outr}/picks.json", "w"), indent=1, ensure_ascii=False)
    for k, m in meta.items():
        print(k, m["top"], "acting", m["acting"], "short", m["short"], "delays s p10/50/90", m["delays_s"])


def f0(x):
    return "—" if x is None or not np.isfinite(x) else f"{x:+.0f}".replace("-", "−")


def f2(x):
    return "—" if x is None or not np.isfinite(x) else f"{x:.2f}".replace(".", ",").replace("-", "−")


def nc(p):
    return f"{p[0]} · {f0(p[1])}"


def read(eng, outr):
    cj, V, rows, feat, fam_model, fam_sr, base, D, P = picks(eng)
    pk = json.load(open(f"{outr}/picks.json"))
    rng = np.random.default_rng(9683)
    span = {y: (A.ms(SPAN[y][0]), A.ms(SPAN[y][1])) for y in YY}
    R, ident = {}, []
    for (f, ya), p in P.items():
        top, yb = p["top"], p["test"]
        assert pk["picks"][f"{f}|{ya}"]["top"] == top, "picks changed since the null rows were written"
        if f == "boost":
            ks0 = V[top]["boosted"]
            act = [k for k in ks0 if base[k]["y"] == yb]
            cnt = collections.Counter(base[k]["mo"] for k in act)
            pool = collections.defaultdict(list)
            for k, r in base.items():
                if r["y"] == yb:
                    pool[r["mo"]].append(k)
            nd = []
            for _ in range(A.NULL_DRAWS):
                got, _s = A.stratified_draw(rng, pool, dict(cnt))
                nb = boosted(base, set(got))
                nd.append(A.delta(base, nb, A.affected(base, nb, yb)))
        else:
            m = pk["meta"][f"{f}|{ya}"]
            nr = f"{outr}/n{yb[2:]}"
            nb0 = load(nr, "c5n", (yb,))
            assert nb0 == {k: r for k, r in base.items() if r["y"] == yb}, "null batch base differs"
            nd = []
            for c in range(m["cells"][0], m["cells"][1] + 1):
                x = load(nr, f"n{c}", (yb,))
                nd.append(A.delta(base, x, A.affected(base, x, yb)))
        rr = A.year_read(base, D[top], yb, *span[yb], nd, rng)
        a, fl = A.check_identity(base, D[top], yb)
        ident.append((top, yb, a, fl))
        rr["side_sr"] = {v: A.delta(base, load(eng, v), A.affected(base, load(eng, v), yb)) for v in fam_sr.get(f, [])} if f != "boost" else {}
        R[(f, yb)] = dict(top=top, rank=ya, read=rr)
    W = ["# TK-968 Q3 re-read by В-267 — affected setups vs a month-stratified same-count null (amendment 3, PS-1275)\n",
         "Pick: per family the model cell with the largest affected Δ on year A, read on year B. Null: 400 draws, month-stratified, through the engine "
         "(boost post-hoc). Money = net × 5. «removed» = base trades of the affected setups, «added» = the action's trades there.\n",
         "Identity check (affected Δ = full-line Δ): " + " · ".join(f"`{t}` {y} {f0(a)} / {f0(fl)}" for t, y, a, fl in ident) + "\n"]
    W.append("## Verdicts\n")
    W.append("| family | verdict | pick → test | affected n | affected Δ $ [CI 95 %] | null p50 / p95 | stops removed / added n · $ | small removed / added n · $ | "
             "wins removed / added n · $ | months Δ ≥ 0 (of ≥ 3-setup months) | − best month / − best coin | guards перехай · stops row |\n|" + "---|" * 12)
    VER = {}
    for f in FAM:
        r25, r26 = R[(f, "2025")]["read"], R[(f, "2026")]["read"]
        v = A.verdict(r25, r26)
        VER[f] = v
        for y in YY:
            x = R[(f, y)]
            r = x["read"]
            s = r["split"]
            W.append(f"| {f} | {v if y == '2025' else ''} | `{x['top']}` {V[x['top']]['name']}: {x['rank']} → {y} | {r['n']} | {f0(r['delta'])} [{f0(r['ci'][0])}; {f0(r['ci'][1])}] | "
                     f"{f0(r['p50'])} / {f0(r['p95'])} | {nc(s['removed']['stop'])} / {nc(s['added']['stop'])} | {nc(s['removed']['small'])} / {nc(s['added']['small'])} | "
                     f"{nc(s['removed']['win'])} / {nc(s['added']['win'])} | {sum(1 for m in r['months'].values() if m[0] >= 3 and m[1] >= 0)} of {r['n_months']} | "
                     f"{f0(r['drop_month'])} / {f0(r['drop_coin'])} | {r['act_line']['gap']:.0f} vs {r['base_line']['gap']:.0f} · {r['act_line']['ss']} vs {r['base_line']['ss']} |")
    W.append("\n## Months (affected n · Δ $ of the picked cells)\n")
    mos = sorted({m for x in R.values() for m in x["read"]["months"]})
    W.append("| family · test year | " + " | ".join(mos) + " |\n|---|" + "---|" * len(mos))
    for (f, y), x in R.items():
        mm = x["read"]["months"]
        W.append(f"| {f} · {y} | " + " | ".join(f"{mm[m][0]} · {f0(mm[m][1])}" if m in mm else "" for m in mos) + " |")
    W.append("\n## Side lines (no decision): full line Sharpe · Σ $ · перехай; money at equal risk (Σ $ scaled; % with 100 % reinvest, base %); simple-rule cells' affected Δ\n")
    W.append("| family · test year | Sharpe action / base | Σ $ action / base | перехай action / base | equal risk dd: × · $ · % | equal risk SD: × · $ · % | base % | best simple-rule affected Δ |\n|---|---|---|---|---|---|---|---|")
    for (f, y), x in R.items():
        r = x["read"]
        al, bl, e = r["act_line"], r["base_line"], r["eqr"]
        sr = max(r["side_sr"].items(), key=lambda z: z[1]) if r["side_sr"] else None
        W.append(f"| {f} · {y} | {f2(al['sh'])} / {f2(bl['sh'])} | {f0(al['tot'])} / {f0(bl['tot'])} | {al['gap']:.0f} / {bl['gap']:.0f} | "
                 f"{f2(e['dd']['f'])} · {f0(e['dd']['usd'])} · {f0(e['dd']['pct'])} % | {f2(e['sd']['f'])} · {f0(e['sd']['usd'])} · {f0(e['sd']['pct'])} % | {f0(e['base_pct'])} % | "
                 f"{(V[sr[0]]['name'] + ' ' + f0(sr[1])) if sr else '—'} |")
    open(f"{outr}/q3b.md", "w").write("\n".join(W) + "\n")
    json.dump(dict(verdicts=VER, reads={f"{f}|{y}": dict(top=x["top"], rank=x["rank"], n=x["read"]["n"], delta=x["read"]["delta"], ci=x["read"]["ci"],
                                                         p50=x["read"]["p50"], p95=x["read"]["p95"], split=x["read"]["split"], months=x["read"]["months"],
                                                         pass_=A.year_pass(x["read"])) for (f, y), x in R.items()}),
              open(f"{outr}/q3b.json", "w"), indent=1, ensure_ascii=False, default=float)
    print("\n".join(W[:4 + 2 * len(FAM) + 2]))


if __name__ == "__main__":
    {"rows": make_rows, "read": read}[sys.argv[1]](*sys.argv[2:4])
