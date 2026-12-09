#!/usr/bin/env python3
"""TK-977 step-1 read (prereg `kb/task/TK-977/prereg.md`): net money per row × hold × year × month, the 4 cells, baselines a / b / c,
the cross-year hold choice and the verdict rule.

  python3 read.py <out dir>      → <out>/read.md, <out>/read.json, <out>/trades.npz
"""
import glob
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from run import HOLDS, LATS, ROWS  # noqa: E402

FEE = 7.0
SMALL = -15.0
POS = (2500.0, 500.0)
WALL_MIN = 5.0 * POS[0]
NDRAW = 400
NBOOT = 500
BINS = np.array([-10.0, -3.0, 0.0, 3.0, 10.0, 30.0])
HN = ["2s", "10s", "60s", "300s", "1800s"]
CELLS = ["eaten", "pulled", "other", "held"]


def net_of(dirn, ent, ex):
    r = ex / ent
    return np.where(dirn == 1, (r - 1) * 1e4, (1 - r) * 1e4) - FEE


def load(out):
    E, N = [], []
    for p in sorted(glob.glob(f"{out}/f/*/*.npz")):
        sym, day = os.path.basename(os.path.dirname(p)), os.path.basename(p)[:10]
        z = np.load(p)
        n = len(z["row"])
        d = {k: z[k] for k in ("row", "ep", "tau", "side", "dirn", "dk", "s", "wsize", "cov", "clean", "cell", "speed", "spread", "ent",
                               "ex", "zl", "t_exit", "by_model")}
        d["sym"] = np.full(n, sym, object)
        d["day"] = np.full(n, day, object)
        E.append(d)
        m = len(z["n_t"])
        N.append(dict(sym=np.full(m, sym, object), day=np.full(m, day, object), t=z["n_t"], dmid=z["n_dmid"], free=z["n_free"],
                      buy=z["n_buy"], sell=z["n_sell"], xbuy=z["n_xbuy"], xsell=z["n_xsell"]))
    cat = lambda L, k: np.concatenate([x[k] for x in L])  # noqa: E731
    return {k: cat(E, k) for k in E[0]}, {k: cat(N, k) for k in N[0]}


def accept(T, valid):
    """one position per coin per row per hold (4-ms timing): an entry is taken iff its arrival ≥ the previous taken exit."""
    n = len(T["row"])
    acc = np.zeros((n, len(HOLDS)), bool)
    key = np.array([f"{a}|{b}|{c}" for a, b, c in zip(T["sym"], T["day"], T["row"])])
    o = np.lexsort((T["tau"], key))
    arr = T["tau"] + LATS[0]
    ko = key[o]
    brk = np.r_[True, ko[1:] != ko[:-1]]
    for hi in range(len(HOLDS)):
        last = -1
        for j, i in enumerate(o):
            if brk[j]:
                last = -1
            if not valid[i]:
                continue
            if arr[i] >= last:
                acc[i, hi] = True
                last = T["t_exit"][i, 0, hi]
    return acc


def stats(net, usd, day, rng=None):
    n = len(net)
    if n == 0:
        return dict(n=0)
    w, sm, st = net > 0, (net <= 0) & (net >= SMALL), net < SMALL
    lw = net[w].mean() if w.any() else np.nan
    ll = net[~w].mean() if (~w).any() else np.nan
    r = dict(n=int(n), mean=float(net.mean()), usd=float(usd.sum()), wr=float(w.mean()), rr=float(lw / abs(ll)) if ll == ll and ll != 0 else None,
             wins_n=int(w.sum()), wins_usd=float(usd[w].sum()), small_n=int(sm.sum()), small_usd=float(usd[sm].sum()), stops_n=int(st.sum()),
             stops_usd=float(usd[st].sum()))
    if rng is not None:
        ud, inv = np.unique(day, return_inverse=True)
        s_ = np.bincount(inv, net)
        c_ = np.bincount(inv)
        bs = []
        for _ in range(NBOOT):
            k = rng.integers(0, len(ud), len(ud))
            bs.append(s_[k].sum() / max(c_[k].sum(), 1))
        r["ci"] = [float(np.quantile(bs, 0.025)), float(np.quantile(bs, 0.975))]
    return r


def main(out):
    T, Nn = load(out)
    yr = np.array([d[:4] for d in T["day"]])
    mo = np.array([d[:7] for d in T["day"]])
    cd = np.array([f"{a}|{b}" for a, b in zip(T["sym"], T["day"])])
    fin = np.isfinite(T["ent"]).all(axis=(1, 2)) & np.isfinite(T["ex"]).all(axis=(1, 2, 3))
    wall_ok = T["zl"][:, 0] >= WALL_MIN
    valid = T["cov"] & fin & wall_ok
    drops = {}
    for ri, rn in enumerate(ROWS):
        m = T["row"] == ri
        for mm in sorted(set(mo[m])):
            k = m & (mo == mm)
            drops[f"{rn} {mm}"] = dict(entries=int(k.sum()), no_cover=int((k & ~T["cov"]).sum()), no_fill=int((k & T["cov"] & ~fin).sum()),
                                       wall_lt5x=int((k & T["cov"] & fin & ~wall_ok).sum()), valid=int((k & valid).sum()))
    acc = accept(T, valid)
    # net per lat × hold × size
    NET = np.stack([np.stack([np.stack([net_of(T["dirn"], T["ent"][:, li, z], T["ex"][:, li, hi, z]) for z in range(2)], -1)
                              for hi in range(len(HOLDS))], 1) for li in range(len(LATS))], 1)  # [n, lat, hold, size]
    rng = np.random.default_rng(977)
    res = dict(drops=drops, rows={})
    for ri, rn in enumerate(ROWS):
        rr = {}
        for hi, hn in enumerate(HN):
            k = (T["row"] == ri) & acc[:, hi]
            h = {}
            for y in ("2025", "2026"):
                ky = k & (yr == y)
                net = NET[ky, 0, hi, 0]
                h[y] = stats(net, net * POS[0] / 1e4, cd[ky], rng)
                h[y]["usd500"] = float((NET[ky, 0, hi, 1] * POS[1] / 1e4).sum())
                h[y]["mean_200ms"] = float(NET[ky, 1, hi, 0].mean()) if ky.any() else None
                h[y]["by_model_exit"] = int(T["by_model"][ky, 0, hi].sum())
                mos = {}
                for mm in sorted(set(mo[ky])):
                    km = ky & (mo == mm)
                    net_m = NET[km, 0, hi, 0]
                    mos[mm] = stats(net_m, net_m * POS[0] / 1e4, None)
                    mos[mm]["mean_200ms"] = float(NET[km, 1, hi, 0].mean())
                h[y]["months"] = mos
                h[y]["months_pos"] = f"{sum(v['mean'] > 0 for v in mos.values())}/{len(mos)}"
                # without the top-3 coins / coin-days (by Σ $)
                if ky.any():
                    us = net * POS[0] / 1e4
                    for nm, keyv in (("wo_top3_coins", T["sym"][ky]), ("wo_top3_days", cd[ky])):
                        u, inv = np.unique(keyv, return_inverse=True)
                        top = np.argsort(np.bincount(inv, us))[::-1][:3]
                        kk = ~np.isin(inv, top)
                        h[y][nm] = dict(mean=float(net[kk].mean()) if kk.any() else None, top=[str(u[t]) for t in top])
                    h[y]["clean"] = stats(NET[ky & T["clean"], 0, hi, 0], NET[ky & T["clean"], 0, hi, 0] * POS[0] / 1e4, None)
                    # 4 cells, sides, wall size (descriptive)
                    h[y]["cells"] = {c: stats(net[T["cell"][ky] == ci], us[T["cell"][ky] == ci], None) for ci, c in enumerate(CELLS)}
                    h[y]["sides"] = {s: stats(net[T["side"][ky] == si], us[T["side"][ky] == si], None) for si, s in enumerate(("bid", "ask"))}
                    ws = T["wsize"][ky]
                    h[y]["wsize"] = {nm: stats(net[(ws >= a) & (ws < b)], us[(ws >= a) & (ws < b)], None)
                                     for nm, a, b in (("3-5", 0, 5), ("5-10", 5, 10), (">10", 10, np.inf))}
            rr[hn] = h
        res["rows"][rn] = rr
    # baseline b: no-wall null, per row E / B / Bc at 4 ms
    res["null"] = null_b(T, Nn, acc, NET, yr, mo, rng)
    # hold choice + verdict
    res["verdict"] = {rn: verdict(res, rn) for rn in ("E", "B")}
    json.dump(res, open(f"{out}/read.json", "w"), indent=1, default=float)
    write_md(res, out)
    keep = acc.any(1)
    np.savez(f"{out}/trades.npz", **{k: (v[keep].astype(str) if v.dtype == object else v[keep]) for k, v in T.items()}, acc=acc[keep],
             net=NET[keep])
    print(open(f"{out}/read.md").read()[:3000])


def null_b(T, Nn, acc, NET, yr, mo, rng):
    sides = []
    for sd in (0, 1):
        sgn = -1.0 if sd == 0 else 1.0
        spd = sgn * Nn["dmid"]
        b = np.searchsorted(BINS, spd)
        # with = toward the side (bid: sell / ask: buy); bounce = the other
        w_buy = sd == 1
        net_with = np.stack([np.stack([net_of(np.full(len(spd), 1 if w_buy else -1), Nn["buy" if w_buy else "sell"][:, li],
                                              Nn["xsell" if w_buy else "xbuy"][:, li, hi]) for hi in range(len(HOLDS))], 1)
                             for li in range(len(LATS))], 1)
        net_bnc = np.stack([np.stack([net_of(np.full(len(spd), -1 if w_buy else 1), Nn["sell" if w_buy else "buy"][:, li],
                                             Nn["xbuy" if w_buy else "xsell"][:, li, hi]) for hi in range(len(HOLDS))], 1)
                            for li in range(len(LATS))], 1)
        ok = Nn["free"][:, sd] & np.isfinite(spd) & np.isfinite(net_with).all((1, 2)) & np.isfinite(net_bnc).all((1, 2))
        sides.append(dict(bin=b, ok=ok, net_with=net_with, net_bnc=net_bnc))
    nmo = np.array([d[:7] for d in Nn["day"]])
    out = {}
    for rn, ri, kind in (("E", 0, "net_with"), ("B", 1, "net_bnc"), ("Bc", 2, "net_bnc")):
        rr = {}
        for hi, hn in enumerate(HN):
            k = (T["row"] == ri) & acc[:, hi]
            tb = np.searchsorted(BINS, T["speed"])
            h = {}
            for y in ("2025", "2026"):
                idx = np.flatnonzero(k & (yr == y) & np.isfinite(T["speed"]))
                if not len(idx):
                    continue
                pools, fb = {}, 0
                offs, lens, allv = [], [], []
                pos = 0
                for i in idx:
                    sd = int(T["side"][i])
                    S = sides[sd]
                    key = (T["sym"][i], mo[i], sd, int(tb[i]))
                    if key not in pools:
                        m = S["ok"] & (Nn["sym"] == key[0]) & (nmo == key[1]) & (S["bin"] == key[3])
                        if not m.any():
                            m = S["ok"] & (Nn["sym"] == key[0]) & (S["bin"] == key[3])
                            fb += 1
                        v = S[kind][m, 0, hi]
                        pools[key] = (pos, len(v))
                        allv.append(v)
                        pos += len(v)
                    o_, l_ = pools[key]
                    offs.append(o_)
                    lens.append(l_)
                allv = np.concatenate(allv)
                offs, lens = np.array(offs), np.array(lens)
                has = lens > 0
                means = []
                for _ in range(NDRAW):
                    j = offs[has] + (rng.random(has.sum()) * lens[has]).astype(np.int64)
                    means.append(allv[j].mean())
                real = NET[idx[has], 0, hi, 0].mean()
                h[y] = dict(n=int(has.sum()), no_match=int((~has).sum()), fallback_cells=fb, real=float(real), null_mean=float(np.mean(means)),
                            null_p95=float(np.quantile(means, 0.95)), pct=float((np.array(means) < real).mean() * 100))
            rr[hn] = h
        out[rn] = rr
    return out


def verdict(res, rn):
    R = res["rows"][rn]
    mean = {y: [R[h][y].get("mean", np.nan) for h in HN] for y in ("2025", "2026")}
    pick = {y: int(np.nanargmax(mean[y])) for y in mean}
    v = dict(pick_on_2025=HN[pick["2025"]], pick_on_2026=HN[pick["2026"]], checks={})
    ok_all = True
    for src, dst in (("2025", "2026"), ("2026", "2025")):
        hi = pick[src]
        h = HN[hi]
        c = {}
        c["1_both_years_pos"] = all(R[h][y]["mean"] > 0 for y in ("2025", "2026"))
        c["1_months"] = {y: R[h][y]["months_pos"] for y in ("2025", "2026")}
        c["1_months_ok"] = all(int(R[h][y]["months_pos"].split("/")[0]) * 3 >= 2 * int(R[h][y]["months_pos"].split("/")[1])
                               for y in ("2025", "2026"))
        c["2_holds_other"] = R[h][dst]["mean"] > 0
        nb = [x for x in (hi - 1, hi + 1) if 0 <= x < len(HN)]
        c["2_neighbours_same_sign"] = all(R[HN[x]][y]["mean"] > 0 for x in nb for y in ("2025", "2026"))
        bases = ["Ea"] if rn == "E" else ["Ba", "Bc"]
        c["3_above_a_c"] = all(R[h][y]["mean"] > res["rows"][b][h][y]["mean"] for b in bases for y in ("2025", "2026"))
        nl = res["null"][rn][h]
        c["3_above_null_p95"] = all(nl[y]["real"] > nl[y]["null_p95"] for y in ("2025", "2026") if y in nl) and len(nl) == 2
        c["4_wo_top3"] = all((R[h][y]["wo_top3_coins"]["mean"] or -1) > 0 and (R[h][y]["wo_top3_days"]["mean"] or -1) > 0
                             for y in ("2025", "2026"))
        c["200ms_pos"] = all((R[h][y]["mean_200ms"] or -1) > 0 for y in ("2025", "2026"))
        rule = (c["1_both_years_pos"] and c["1_months_ok"] and c["2_holds_other"] and c["2_neighbours_same_sign"] and c["3_above_a_c"]
                and c["3_above_null_p95"] and c["4_wo_top3"])
        c["pass"] = rule
        v["checks"][f"pick {src} → {h}"] = c
        ok_all &= rule
    pass200 = all(c["200ms_pos"] for c in v["checks"].values())
    v["verdict"] = ("работает" if pass200 else "не ясно (only at 4 ms)") if ok_all else "не работает"
    return v


def fm(x, d=1):
    return "—" if x is None or (isinstance(x, float) and x != x) else f"{x:,.{d}f}".replace(",", " ")


def write_md(res, out):
    L = ["# TK-977 step 1 read (prereg kb/task/TK-977/prereg.md)", "", "Net bps per trade after 7 bps fees, 2 500 $ position, 4 ms; 200 ms beside.", ""]
    for rn in ("E", "B"):
        L.append(f"## Verdict {rn}: **{res['verdict'][rn]['verdict']}** (picked on 2025 {res['verdict'][rn]['pick_on_2025']}, "
                 f"on 2026 {res['verdict'][rn]['pick_on_2026']})")
        for k, c in res["verdict"][rn]["checks"].items():
            L.append(f"- {k}: " + ", ".join(f"{a}={b}" for a, b in c.items()))
        L.append("")
    L += ["## Rows × holds × years", "", "| row | hold | year | n | mean bps | CI | Σ $ | Σ $ 500 | WR | R:R | wins n·$ | small n·$ | stops n·$ | months + | 200 ms | null p95 / pct |",
          "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for rn in ROWS:
        for h in HN:
            for y in ("2025", "2026"):
                s = res["rows"][rn][h][y]
                if not s.get("n"):
                    continue
                nl = res["null"].get(rn, {}).get(h, {}).get(y)
                L.append(f"| {rn} | {h} | {y} | {s['n']} | {fm(s['mean'])} | {fm(s['ci'][0])} … {fm(s['ci'][1])} | {fm(s['usd'], 0)} | "
                         f"{fm(s['usd500'], 0)} | {s['wr']:.2f} | {fm(s['rr'], 2)} | {s['wins_n']}·{fm(s['wins_usd'], 0)} | "
                         f"{s['small_n']}·{fm(s['small_usd'], 0)} | {s['stops_n']}·{fm(s['stops_usd'], 0)} | {s['months_pos']} | "
                         f"{fm(s['mean_200ms'])} | {fm(nl['null_p95']) + ' / ' + fm(nl['pct'], 0) if nl else '—'} |")
    open(f"{out}/read.md", "w").write("\n".join(L) + "\n")


if __name__ == "__main__":
    main(sys.argv[1])
