#!/usr/bin/env python3
"""TK-950 amendment 1 (PS-1226): plain rule triggers at the density at L, event resolution — partial eating X %, eating speed
(% of peak / s and $ / s ÷ normal, w 0,5 / 1 / 2 s, thresholds = percentiles of the 2025 per-setup maxima), eating acceleration
(+ eaten ≥ X %). Entry = market sell at trigger + latency; P&L, setups, pricing, null — model3.load (PS-1225).

  python3 rules3.py <frames prefix> <join.csv> <outdir> [jobs]
"""
import datetime as dt
import json
import os
import sys
from multiprocessing import Pool

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import metrics as M  # noqa: E402
import model3 as M3  # noqa: E402

G = M3.G
ROOT = {"tfill": "/data/tk943/win", "trade": "/data/tk930/run"}
XS = (30, 50, 70, 90, 99)
WS = (0.5, 1.0, 2.0)
PS = (50, 70, 80, 90, 95)
KS = (1.5, 2.0, 3.0, 5.0)
CX = (0, 30, 50, 70)
EAT_FILL = 0.5
FLOOR = 0.01
REPS = 2000


def series(j):
    """ZL changes at L ± 2 ticks (time, $), the clean tape's sells at L (time, cum $)."""
    i = G["info"][j]
    sym, L, tick, t = i["key"][0], i["L"], i["tick"], i["t"]
    z = np.load(f"{ROOT[i['kind']]}/w/{sym}-{t}.npz")
    iL = int(round(L / tick))
    lv = {int(round(p / tick)): q for p, q in zip(z["init_b_px"].tolist(), z["init_b_q"].tolist()) if abs(int(round(p / tick)) - iL) <= 2}
    zt, zz = [t - 60_000], [sum(lv.values()) * L]
    snap_u = None
    for rt, sn, u, bid, px, q in zip(z["u_t"].tolist(), z["u_snap"].tolist(), z["u_u"].tolist(), z["u_bid"].tolist(), z["u_px"].tolist(), z["u_qty"].tolist()):
        if sn:
            if snap_u != u:
                lv, snap_u = {}, u
        else:
            snap_u = None
        if not bid:
            continue
        k = int(round(px / tick))
        if abs(k - iL) > 2:
            if sn:
                pass
            continue
        if q == 0.0:
            lv.pop(k, None)
        else:
            lv[k] = q
        v = sum(lv.values()) * L
        if rt == zt[-1]:
            zz[-1] = v
        elif v != zz[-1]:
            zt.append(rt)
            zz.append(v)
    m = (z["tr_px"] > 0) & (z["tr_qty"] > 0) & z["tr_bm"].astype(bool) & (z["tr_px"] <= L + 2.5 * tick)
    st = z["tr_t"][m].astype(np.int64)
    cs = np.concatenate([[0.0], np.cumsum(z["tr_px"][m] * z["tr_qty"][m])])
    return j, (np.array(zt, np.int64), np.array(zz), st, cs)


def sells(se, a, b):
    st, cs = se[2], se[3]
    return cs[np.searchsorted(st, b, "right")] - cs[np.searchsorted(st, a, "right")]


def zl_at(se, t):
    zt, zz = se[0], se[1]
    i = np.searchsorted(zt, t, "right") - 1
    return zz[np.maximum(i, 0)]


def feats(se, normL):
    """per change point: t, ZL, P, eaten share, valid flags and speeds."""
    zt, zz = se[0], se[1]
    P = np.maximum.accumulate(zz)
    d = dict(t=zt, Z=zz, P=P, eat=np.where(P > 0, 1 - zz / np.maximum(P, 1e-12), 0.0), big=P >= normL)
    d["v10"] = sells(se, zt - 10_000, zt) >= EAT_FILL * (P - zz)
    for w in WS:
        zw = zl_at(se, zt - int(w * 1000))
        dec = zw - zz
        ok = (dec > 0) & (sells(se, zt - int(w * 1000), zt) >= EAT_FILL * dec)
        d[f"rp{w}"] = np.where(ok, dec / np.maximum(P, 1e-12) / w, 0.0)
        d[f"ru{w}"] = np.where(ok, dec / max(normL, 1e-9) / w, 0.0)
    z05, z10 = zl_at(se, zt - 500), zl_at(se, zt - 1000)
    d["ra"] = d["rp0.5"]
    d["rb"] = np.maximum((z10 - z05) / np.maximum(P, 1e-12) / 0.5, 0.0)
    return d


def cells():
    out = [("partial", f"X{x}", dict(x=x)) for x in XS]
    out += [("speed", f"{m}{w}-p{p}", dict(m=m, w=w, p=p)) for m in ("rp", "ru") for w in WS for p in PS]
    out += [("accel", f"k{k}-X{x}", dict(k=k, x=x)) for k in KS for x in CX]
    return out


def main(prefix, join, outdir, jobs=6):
    os.makedirs(outdir, exist_ok=True)
    M3.load(prefix, join)
    S, info = G["S"], G["info"]
    segs = {}
    for si, s in enumerate(S):
        if s["ref"] is None:
            continue
        hi = s["p_exit"] - max(M3.LATS)
        sg = []
        if s["jt"] is not None:
            cut = s["p_entry"] - M3.WIN if s["tf"] and s["jf"] is not None else None
            sg.append((s["jt"], s["b_entry"], min(hi, cut) if cut is not None else hi))
        if s["jf"] is not None:
            sg.append((s["jf"], max(s["b_entry"], info[s["jf"]]["t"] - M3.WIN), hi))
        segs[si] = [x for x in sg if x[2] > x[1]]
    need = sorted({j for sg in segs.values() for j, _, _ in sg})
    with Pool(jobs) as p:
        SE = dict(p.map(series, need, chunksize=8))
    F = {j: feats(SE[j], info[j]["normL"]) for j in need}
    # thresholds from 2025: per-setup maxima inside the decision range
    mx = {f"{m}{w}": [] for m in ("rp", "ru") for w in WS}
    for si, sg in segs.items():
        if S[si]["yr"] != "2025":
            continue
        for k in mx:
            v = 0.0
            for j, lo, hi in sg:
                d = F[j]
                sel = (d["t"] >= lo) & (d["t"] <= hi) & d["big"]
                if sel.any():
                    v = max(v, float(d[k][sel].max()))
            mx[k].append(v)
    TH = {k: {p: float(np.percentile(v, p)) for p in PS} for k, v in mx.items()}
    g = TH["rp0.5"][50]
    json.dump(dict(thresholds=TH, accel_g=g), open(f"{outdir}/thresholds.json", "w"), indent=1)

    def trigger(kind, c, d):
        base = d["big"]
        if kind == "partial":
            return base & d["v10"] & (d["eat"] >= c["x"] / 100)
        if kind == "speed":
            return base & (d[f"{c['m']}{c['w']}"] >= max(TH[f"{c['m']}{c['w']}"][c["p"]], 1e-12))
        r = base & (d["ra"] >= max(g, 1e-12)) & (d["ra"] >= c["k"] * np.maximum(d["rb"], FLOOR))
        if c["x"]:
            r &= d["eat"] >= c["x"] / 100
        return r

    # null pool (decision frames, 4 ms) per year
    li4 = M3.LATS.index(M3.MAIN_LAT)
    rows = np.where((G["dec"] >= 0) & G["hasP"])[0]
    pool = {}
    for r in rows:
        si = int(G["dec"][r])
        pool.setdefault(S[si]["yr"], {}).setdefault(si, []).append(r)
    rng = np.random.default_rng(9501)
    res = []
    FIRED = {}
    for (fam, name, c), pr in [(x, pr) for x in cells() for pr in M3.PROXIES]:
        fired = FIRED.get(name) if name in FIRED else {}
        for si, sg in ([] if name in FIRED else segs.items()):
            for j, lo, hi in sg:
                d = F[j]
                ok = trigger(fam, c, d) & (d["t"] >= lo) & (d["t"] <= hi)
                if ok.any():
                    fired[si] = (j, int(d["t"][np.argmax(ok)]))
                    break
        FIRED[name] = fired
        rec = dict(fam=fam, cell=name, proxy=pr, years={})
        for yr in ("2025", "2026"):
            fy = {si: v for si, v in fired.items() if S[si]["yr"] == yr}
            base = sorted([dict(t=s["b_entry"], pnl=s["b_net"], out=s["b_out"], sym=s["sym"]) for s in S if s["yr"] == yr], key=lambda e: e["t"])
            lat = {}
            tr4 = None
            for li, L_ in enumerate(M3.LATS):
                tr = []
                for si, (j, t0) in fy.items():
                    s = S[si]
                    v = G["price"](si, j, t0, L_, pr)
                    if v is None:
                        continue
                    pn, stp = v
                    tr.append(dict(t=t0 + L_, pnl=pn, out="stop" if stp else ("win" if pn > 0 else "loss"), sym=s["sym"], si=si,
                                   arrived=s["tf"] and t0 >= s["p_entry"] - 5000))
                tr.sort(key=lambda e: e["t"])
                cv = M.curve(tr)
                lat[L_] = dict(lines=M.lines(tr), highs=cv[0], gap=cv[1], dd=cv[2])
                if L_ == M3.MAIN_LAT:
                    tr4 = tr
            n = len(tr4)
            P_ = pool.get(yr, {})
            keys = list(P_)
            pct = p95 = None
            S4 = lat[M3.MAIN_LAT]["lines"]["sum"]
            if n and n <= len(keys):
                vals = np.empty(REPS)
                for k in range(REPS):
                    pick = rng.choice(len(keys), n, replace=False)
                    vals[k] = sum(G["pnl"][pr][P_[keys[i]][rng.integers(len(P_[keys[i]]))], li4] for i in pick)
                pct, p95 = 100.0 * float((vals < S4).mean()), float(np.percentile(vals, 95))
            same = sum(S[e["si"]]["p_net"] for e in tr4)
            cb = M.curve(base)
            rec["years"][yr] = dict(n=n, lat=lat, base=M.lines(base), base_highs=cb[0], base_gap=cb[1], base_dd=cb[2], pct=pct, p95=p95, same_part=same)
            rec[f"tr{yr}"] = tr4
        res.append(rec)
    # ranking on 2025 at 4 ms -> top 5 -> 2026 check; reverse as sensitivity
    for (pick, chk), pr in [(x, pr) for x in (("2025", "2026"), ("2026", "2025")) for pr in M3.PROXIES]:
        rk = sorted([r for r in res if r["proxy"] == pr], key=lambda r: -r["years"][pick]["lat"][M3.MAIN_LAT]["lines"]["sum"])
        for i, r in enumerate(rk):
            r.setdefault("rank", {})[pick] = i + 1
            y = r["years"][chk]
            r.setdefault("pass", {})[chk] = bool(y["n"]) and y["lat"][M3.MAIN_LAT]["lines"]["sum"] > y["base"]["sum"] and y["pct"] is not None and \
                y["pct"] >= 95 and y["lat"][M3.MAIN_LAT]["lines"]["sum"] > y["same_part"]
    for r in res:
        for yr in ("2025", "2026"):
            tag = f"{r['fam']}-{r['cell']}-{r['proxy']}-{yr}"
            base = sorted([dict(t=s["b_entry"], pnl=s["b_net"], out=s["b_out"]) for s in S if s["yr"] == yr], key=lambda e: e["t"])
            if r["rank"]["2025"] <= 5 or r["rank"]["2026"] <= 5:
                with open(f"{outdir}/months-{tag}.md", "w") as fo:
                    fo.write("\n".join(M.table(base, r[f"tr{yr}"])) + "\n")
                with open(f"{outdir}/trades-{tag}.csv", "w") as fo:
                    fo.write("time_utc,sym,arrived,pnl_4ms,out\n")
                    for e in r[f"tr{yr}"]:
                        fo.write(f"{dt.datetime.fromtimestamp(e['t'] / 1000, dt.timezone.utc):%Y-%m-%d %H:%M:%S.%f},{e['sym']},{int(e['arrived'])},{e['pnl']:.2f},{e['out']}\n")
        r.pop("tr2025"), r.pop("tr2026")
    json.dump(res, open(f"{outdir}/results.json", "w"), indent=1, default=float)
    f = lambda d: f"st {d['stop'][0]} ({d['stop'][1]:+.0f}) sm {d['small'][0]} ({d['small'][1]:+.0f}) w {d['win'][0]} ({d['win'][1]:+.0f}) Σ {d['sum']:+.0f}"  # noqa: E731
    for r in sorted(res, key=lambda r: r["rank"]["2025"]):
        for yr in ("2025", "2026"):
            v = r["years"][yr]
            print(f"{r['proxy']} #{r['rank']['2025']:>2}/{r['rank']['2026']:>2} {r['fam']} {r['cell']} {yr} n {v['n']} | 4ms {f(v['lat'][4]['lines'])} hi {v['lat'][4]['highs']} "
                  f"gap {v['lat'][4]['gap']:.0f} | base Σ {v['base']['sum']:+.0f} | same-part {v['same_part']:+.0f} | lat " +
                  " ".join(f"{L_}:{v['lat'][L_]['lines']['sum']:+.0f}" for L_ in M3.LATS) + f" | pct {None if v['pct'] is None else round(v['pct'])} | "
                  f"pass {r['pass'].get(yr)}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]) if len(sys.argv) > 4 else 6)
