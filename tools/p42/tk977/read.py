#!/usr/bin/env python3
"""TK-977 step-1 read (prereg `kb/task/TK-977/prereg.md`, amended by Fable review 1): net money per row × hold × year × month, the
4 cells, baselines a / b / c, the cross-year hold choice and the verdict rule, on the full set and the gap-clean subset.

  python3 read.py <out dir>      → <out>/read.md, <out>/read.json, <out>/trades.npz
"""
import glob
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from run import FEE, HOLDS, LATS, ROWS, SIZES  # noqa: E402

SMALL = -15.0
WALL_MIN = 5.0 * SIZES[0]
NDRAW = 400
NBOOT = 2000
Z_CONF = 0.05 / 4
B10 = np.array([-10.0, -3.0, 0.0, 3.0, 10.0, 30.0])
B1 = np.array([-1.0, 1.0])
HN = ["2s", "10s", "60s", "300s", "1800s"]
CELLS = ["eaten", "pulled", "other", "held"]
YEARS = ("2025", "2026")
VAR = ("4ms", "200ms", "nb")
KEYS = ("row", "ep", "tau", "side", "dirn", "dk", "s", "wsize", "dirty", "cov", "clean", "far", "zl_dec", "spd10", "spd1", "spread", "gap",
        "t10e", "why", "tend", "cell", "ent", "ex", "exalt", "exfl", "exfar", "dk_rep", "t_exit", "by_model")


def net_of(dirn, ent, ex):
    r = ex / ent
    return np.where(dirn == 1, (r - 1) * 1e4, (1 - r) * 1e4) - FEE


def load(out):
    E, N = [], []
    for p in sorted(glob.glob(f"{out}/f/*/*.npz")):
        sym, day = os.path.basename(os.path.dirname(p)), os.path.basename(p)[:10]
        z = np.load(p)
        d = {k: z[k] for k in KEYS}
        n = len(d["row"])
        d["sym"] = np.full(n, sym, object)
        d["day"] = np.full(n, day, object)
        E.append(d)
        m = len(z["n_t"])
        N.append(dict(sym=np.full(m, sym, object), day=np.full(m, day, object), d10=z["n_d10"], d1=z["n_d1"], free=z["n_free"],
                      long=z["n_long"], short=z["n_short"]))
    cat = lambda L, k: np.concatenate([x[k] for x in L])  # noqa: E731
    return {k: cat(E, k) for k in E[0]}, {k: cat(N, k) for k in N[0]}


def accept(T, valid, rows):
    """one position per coin per row per hold (4-ms timing): an entry is taken iff its arrival ≥ the previous taken exit."""
    n = len(T["row"])
    acc = np.zeros((n, len(HOLDS)), bool)
    key = np.array([f"{a}|{b}|{c}" for a, b, c in zip(T["sym"], T["day"], T["row"])])
    o = np.lexsort((T["tau"], key))
    o = o[np.isin(T["row"][o], rows) & valid[o]]
    arr = T["tau"] + LATS[0]
    ko = key[o]
    brk = np.r_[True, ko[1:] != ko[:-1]] if len(o) else np.zeros(0, bool)
    for hi in range(len(HOLDS)):
        last = -1
        for j, i in enumerate(o):
            if brk[j]:
                last = -1
            if arr[i] >= last:
                acc[i, hi] = True
                last = T["t_exit"][i, hi]
    return acc


def runs(flags, keys):
    """max consecutive True per key (time-ordered input)."""
    best, cur, prev = 0, 0, None
    for f, k in zip(flags, keys):
        if k != prev:
            cur, prev = 0, k
        cur = cur + 1 if f else 0
        best = max(best, cur)
    return int(best)


def boot_mean(net, cday, rng, q=(0.025, 0.975), n=NBOOT):
    ud, inv = np.unique(cday, return_inverse=True)
    s_, c_ = np.bincount(inv, net), np.bincount(inv)
    k = rng.integers(0, len(ud), (n, len(ud)))
    bs = s_[k].sum(1) / np.maximum(c_[k].sum(1), 1)
    return [float(np.quantile(bs, x)) for x in q]


def boot_diff(a_net, a_day, b_net, b_day, rng, n=NBOOT):
    """difference of means, calendar days resampled jointly."""
    ud = np.unique(np.r_[a_day, b_day])
    ia, ib = np.searchsorted(ud, a_day), np.searchsorted(ud, b_day)
    sa, ca = np.bincount(ia, a_net, len(ud)), np.bincount(ia, None, len(ud))
    sb, cb = np.bincount(ib, b_net, len(ud)), np.bincount(ib, None, len(ud))
    k = rng.integers(0, len(ud), (n, len(ud)))
    d = sa[k].sum(1) / np.maximum(ca[k].sum(1), 1) - sb[k].sum(1) / np.maximum(cb[k].sum(1), 1)
    return [float(np.quantile(d, 0.025)), float(np.quantile(d, 0.975))]


def stats(net, sym=None, tau=None):
    n = len(net)
    if n == 0:
        return dict(n=0)
    usd = net * SIZES[0] / 1e4
    w, sm, st = net > 0, (net <= 0) & (net >= SMALL), net < SMALL
    lw = net[w].mean() if w.any() else np.nan
    ll = net[~w].mean() if (~w).any() else np.nan
    r = dict(n=int(n), mean=float(net.mean()), usd=float(usd.sum()), wr=float(w.mean()),
             rr=float(lw / abs(ll)) if ll == ll and ll != 0 and lw == lw else None, wins_n=int(w.sum()), wins_usd=float(usd[w].sum()),
             small_n=int(sm.sum()), small_usd=float(usd[sm].sum()), stops_n=int(st.sum()), stops_usd=float(usd[st].sum()))
    if sym is not None:
        o = np.lexsort((tau, sym))
        r["max_stops_row"] = runs(st[o], sym[o])
        r["max_minus_row"] = runs(~w[o], sym[o])
    return r


def main(out):
    T, Nn = load(out)
    TH = json.load(open(f"{out}/theta.json"))
    yr = np.array([d[:4] for d in T["day"]])
    mo = np.array([d[:7] for d in T["day"]])
    cday = T["day"].astype(str)
    beyond = np.isin(T["row"], (1, 2, 4)) & (T["dk"] < 0)
    efin = np.isfinite(T["ent"]).all(axis=(1, 2))
    wall_ok = T["zl_dec"] >= WALL_MIN
    base = T["cov"] & ~beyond & wall_ok & ~T["far"] & efin
    res = dict(theta=TH, drops={}, rows={}, causal={}, dirty={}, book={})
    for ri, rn in enumerate(ROWS):
        m = (T["row"] == ri) & ~T["dirty"]
        for y in YEARS:
            k = m & (yr == y)
            res["drops"][f"{rn} {y}"] = dict(entries=int(k.sum()), no_cover=int((k & ~T["cov"]).sum()), beyond=int((k & T["cov"] & beyond).sum()),
                                             wall_lt5x=int((k & T["cov"] & ~beyond & ~wall_ok).sum()),
                                             entry_fail=int((k & T["cov"] & ~beyond & wall_ok & (T["far"] | ~efin)).sum()),
                                             valid=int((k & base).sum()))
    # dirty census (item 3)
    for y in YEARS:
        for ri, rn in ((0, "E"), (1, "B")):
            k = (T["row"] == ri) & (yr == y) & base
            res["dirty"][f"{rn} {y}"] = dict(valid_all=int(k.sum()), lost_by_flag=int((k & T["dirty"]).sum()),
                                             share=float((k & T["dirty"]).sum() / max(k.sum(), 1)))
    # book batches (item 10)
    for ri, rn in ((0, "E"), (1, "B")):
        g = T["gap"][(T["row"] == ri) & base & (T["gap"] >= 0)]
        res["book"][rn] = dict(median_ms=float(np.median(g)) if len(g) else None, p90_ms=float(np.quantile(g, 0.9)) if len(g) else None)
    # nets [n, variant, hold, size]
    NET = net_of(T["dirn"][:, None, None, None], T["ent"][:, :, None, :], T["ex"])
    NB = np.fmin(NET[:, 0], NET[:, 2])  # the worse of (arrival) and (next batch)
    NETA = net_of(T["dirn"][:, None, None, None], T["ent"][:, :, None, :], T["exalt"])  # G2: crossed / empty-book exits at the worst print
    # realised Ea / E fired episodes per month (item 11: within 10 %)
    res["ea_vs_e"] = {}
    for mm in sorted(set(mo)):
        ne = int(((T["row"] == 0) & (mo == mm) & ~T["dirty"]).sum())
        na_ = int(((T["row"] == 3) & (mo == mm) & ~T["dirty"]).sum())
        res["ea_vs_e"][mm] = dict(E=ne, Ea=na_, ok=bool(abs(na_ - ne) <= 0.1 * max(ne, 1)))
    rng = np.random.default_rng(977)
    for pop, valid in (("main", base & ~T["dirty"]), ("causal", base)):
        acc = accept(T, valid, (0, 1, 3, 4, 5))
        # Bc = exactly B's taken entries (row 2 sits right after its B entry)
        ib = np.flatnonzero(T["row"] == 2)
        assert (T["row"][ib - 1] == 1).all() and (T["ep"][ib - 1] == T["ep"][ib]).all() and (T["tau"][ib - 1] == T["tau"][ib]).all()
        acc[ib] = acc[ib - 1]
        lines = {}
        for subset in ("full", "clean"):
            sub = np.ones(len(yr), bool) if subset == "full" else T["clean"]
            lines[subset] = table(T, NET, NB, NETA, acc & sub[:, None], yr, mo, cday, rng)
        res["rows" if pop == "main" else "causal"] = lines
        if pop == "main":
            res["acc_main"] = acc
    acc = res.pop("acc_main")
    res["null"] = null_b(T, Nn, acc, NET, yr, mo, rng)
    res["diffs"] = {"full": diffs(T, NET, acc, yr, cday, rng), "clean": diffs(T, NET, acc & T["clean"][:, None], yr, cday, rng)}
    res["verdict"] = {}
    for subset in ("full", "clean"):
        for rn in ("E", "B"):
            res["verdict"][f"{rn} {subset}"] = verdict(res["rows"][subset], res["null"], res["diffs"][subset], rn, T, NET, acc, yr, cday, rng,
                                                       subset)
    for rn in ("E", "B"):
        vf, vc = res["verdict"][f"{rn} full"]["verdict"], res["verdict"][f"{rn} clean"]["verdict"]
        res["verdict"][rn] = vf if vf == vc else f"не ясно: данные (full {vf}, clean {vc})"
        g2 = any((res["rows"]["full"][rn][h][y].get("exit_fail_share") or 0) > 0.01 for h in HN for y in YEARS)
        if g2:
            R2 = json.loads(json.dumps(res["rows"]["full"], default=float))
            for h in HN:
                for y in YEARS:
                    if R2[rn][h][y].get("n"):
                        R2[rn][h][y]["mean"] = R2[rn][h][y]["mean_g2"]
            vg = verdict(R2, res["null"], res["diffs"]["full"], rn, T, NETA, acc, yr, cday, rng, "full")
            res["verdict"][f"{rn} G2"] = vg
            if vg["verdict"] != vf:
                res["verdict"][rn] = f"не ясно: данные (exit failures: full {vf}, G2 {vg['verdict']})"
        need = any(res["dirty"][f"{rn} {y}"]["share"] > 0.02 for y in YEARS)
        if need:
            vs = verdict(res["causal"]["full"], res["null"], res["diffs"]["full"], rn, T, NET, acc, yr, cday, rng, "full", causal=True)
            res["verdict"][f"{rn} causal"] = vs
            if vs["verdict"] != vf:
                res["verdict"][rn] = f"не ясно: данные (main {vf}, causal {vs['verdict']})"
    json.dump(res, open(f"{out}/read.json", "w"), indent=1, default=float)
    write_md(res, out)
    keep = acc.any(1)
    np.savez(f"{out}/trades.npz", **{k: (v[keep].astype(str) if v.dtype == object else v[keep]) for k, v in T.items()}, acc=acc[keep],
             net=NET[keep])
    print(open(f"{out}/read.md", encoding="utf-8").read()[:4000])


def table(T, NET, NB, NETA, acc, yr, mo, cday, rng):
    out = {}
    for ri, rn in enumerate(ROWS):
        rr = {}
        for hi, hn in enumerate(HN):
            h = {}
            for y in YEARS:
                k0_ = (T["row"] == ri) & acc[:, hi] & (yr == y)
                k = k0_ & np.isfinite(NET[:, 0, hi, 0])
                net = NET[k, 0, hi, 0]
                s = stats(net, T["sym"][k], T["tau"][k])
                if not s["n"]:
                    h[y] = s
                    continue
                s["ci95"] = boot_mean(net, cday[k], rng)
                s["usd500"] = float((NET[k, 0, hi, 1] * SIZES[1] / 1e4).sum())
                s["mean_200ms"] = float(np.nanmean(NET[k, 1, hi, 0]))
                s["mean_nb"] = float(np.nanmean(NB[k, hi, 0]))
                s["exit_fail"] = int((T["exfl"][k, 0, hi, 0] > 0).sum())
                s["exit_fail_crossed"] = int((T["exfl"][k, 0, hi, 0] == 3).sum())
                s["exit_fail_share"] = s["exit_fail"] / s["n"]
                s["exit_nothing_to_price"] = int((k0_ & ~k).sum())
                s["exit_far"] = int(T["exfar"][k, hi].sum())
                s["mean_g2"] = float(np.nanmean(NETA[k, 0, hi, 0]))
                s["by_model_exit"] = int(T["by_model"][k, hi].sum())
                mos = {}
                for mm in sorted(set(mo[k])):
                    km = k & (mo == mm)
                    mos[mm] = stats(NET[km, 0, hi, 0])
                    mos[mm]["mean_200ms"] = float(np.nanmean(NET[km, 1, hi, 0]))
                s["months"] = mos
                s["months_pos"] = [sum(v["mean"] > 0 for v in mos.values()), len(mos)]
                us = net * SIZES[0] / 1e4
                for nm, keyv in (("wo_top3_coins", T["sym"][k]), ("wo_top3_days", cday[k])):
                    u, inv = np.unique(keyv, return_inverse=True)
                    top = np.argsort(np.bincount(inv, us))[::-1][:3]
                    kk = ~np.isin(inv, top)
                    s[nm] = dict(mean=float(net[kk].mean()) if kk.any() else None, top=[str(u[t]) for t in top])
                s["cells"] = {c: stats(net[T["cell"][k] == ci]) for ci, c in enumerate(CELLS)}
                if rn in ("B", "Ba", "Bc"):
                    tx = T["t_exit"][k, hi]
                    gone = (T["t10e"][k] <= tx) | ((T["tend"][k] <= tx) & np.isin(T["why"][k], (1, 4)))
                    s["exit_wall"] = dict(gone=stats(net[gone]), standing=stats(net[~gone]))
                s["sides"] = {sn: stats(net[T["side"][k] == si]) for si, sn in enumerate(("bid", "ask"))}
                ws = T["wsize"][k]
                s["wsize"] = {nm: stats(net[(ws >= a) & (ws < b)]) for nm, a, b in (("3-5", 0, 5), ("5-10", 5, 10), (">10", 10, np.inf))}
                o = np.argsort(us)
                s["top_stops"] = [(str(T["sym"][k][i]), str(cday[k][i]), int(T["tau"][k][i]), float(net[i])) for i in o[:10]]
                s["top_wins"] = [(str(T["sym"][k][i]), str(cday[k][i]), int(T["tau"][k][i]), float(net[i])) for i in o[::-1][:10]]
                h[y] = s
            rr[hn] = h
        out[rn] = rr
    return out


def diffs(T, NET, acc, yr, cday, rng):
    out = {}
    for hi, hn in enumerate(HN):
        for y in YEARS:
            ky = (yr == y) & np.isfinite(NET[:, 0, hi, 0])
            for a, b in (("E", "Ea"), ("B", "Ba")):
                ka = (T["row"] == ROWS.index(a)) & acc[:, hi] & ky
                kb = (T["row"] == ROWS.index(b)) & acc[:, hi] & ky
                if ka.any() and kb.any():
                    out[f"{a}-{b} {hn} {y}"] = dict(diff=float(NET[ka, 0, hi, 0].mean() - NET[kb, 0, hi, 0].mean()),
                                                     ci95=boot_diff(NET[ka, 0, hi, 0], cday[ka], NET[kb, 0, hi, 0], cday[kb], rng))
            kb_ = (T["row"] == 1) & acc[:, hi] & ky
            ib = np.flatnonzero(kb_)
            ib = ib[np.isfinite(NET[ib + 1, 0, hi, 0])]
            if len(ib):
                d = NET[ib, 0, hi, 0] - NET[ib + 1, 0, hi, 0]
                out[f"B-Bc {hn} {y}"] = dict(diff=float(d.mean()), ci95=boot_mean(d, cday[ib], rng))
    return out


def null_b(T, Nn, acc, NET, yr, mo, rng):
    nmo = np.array([d[:7] for d in Nn["day"]])
    side_v = []
    for sd in (0, 1):
        sg = -1.0 if sd == 0 else 1.0
        s10, s1 = sg * Nn["d10"], sg * Nn["d1"]
        w_long = sd == 1  # with the eaters: buy into an ask wall, sell into a bid wall
        nw = Nn["long"] if w_long else Nn["short"]
        nbn = Nn["short"] if w_long else Nn["long"]
        ok = Nn["free"][:, sd] & np.isfinite(s10) & np.isfinite(s1) & np.isfinite(nw).all(1) & np.isfinite(nbn).all(1)
        side_v.append(dict(b10=np.searchsorted(B10, s10), b1=np.digitize(s1, B1), s10=s10,
                           s1=s1, ok=ok, with_=nw, bounce=nbn))
    out = {}
    tb10 = np.searchsorted(B10, T["spd10"])
    tb1 = np.digitize(T["spd1"], B1)
    for rn, ri, kind in (("E", 0, "with_"), ("B", 1, "bounce"), ("Bc", 2, "bounce")):
        rr = {}
        for hi, hn in enumerate(HN):
            k = (T["row"] == ri) & acc[:, hi]
            h = {}
            for y in YEARS:
                idx = np.flatnonzero(k & (yr == y) & np.isfinite(T["spd10"]) & np.isfinite(T["spd1"]) & np.isfinite(NET[:, 0, hi, 0]))
                if not len(idx):
                    continue
                pools, fb, offs, lens, allv, alls10, alls1 = {}, 0, [], [], [], [], []
                pos = 0
                for i in idx:
                    sd = int(T["side"][i])
                    S = side_v[sd]
                    key = (T["sym"][i], mo[i], sd, int(tb10[i]), int(tb1[i]))
                    if key not in pools:
                        base = S["ok"] & (Nn["sym"] == key[0]) & (S["b10"] == key[3]) & (S["b1"] == key[4])
                        mm = base & (nmo == key[1])
                        if not mm.any():
                            mm = base
                            fb += 1
                        pools[key] = (pos, int(mm.sum()))
                        allv.append(S[kind][mm, hi])
                        alls10.append(np.abs(S["s10"][mm]))
                        alls1.append(np.abs(S["s1"][mm]))
                        pos += int(mm.sum())
                    o_, l_ = pools[key]
                    offs.append(o_)
                    lens.append(l_)
                allv, alls10, alls1 = np.concatenate(allv), np.concatenate(alls10), np.concatenate(alls1)
                offs, lens = np.array(offs), np.array(lens)
                has = lens > 0
                means, d10, d1 = [], [], []
                for _ in range(NDRAW):
                    j = offs[has] + (rng.random(has.sum()) * lens[has]).astype(np.int64)
                    means.append(allv[j].mean())
                    d10.append(alls10[j].mean())
                    d1.append(alls1[j].mean())
                real = float(NET[idx[has], 0, hi, 0].mean())
                e10, e1 = float(np.abs(T["spd10"][idx[has]]).mean()), float(np.abs(T["spd1"][idx[has]]).mean())
                weak = np.mean(d10) < 0.8 * e10 or np.mean(d1) < 0.8 * e1
                h[y] = dict(n=int(has.sum()), no_match=int((~has).sum()), fallback_cells=fb, real=real, null_mean=float(np.mean(means)),
                            null_p95=float(np.quantile(means, 0.95)), pct=float((np.array(means) < real).mean() * 100), entries_spd10=e10,
                            draws_spd10=float(np.mean(d10)), entries_spd1=e1, draws_spd1=float(np.mean(d1)), weak_match=bool(weak))
            rr[hn] = h
        out[rn] = rr
    return out


def verdict(R, NULL, DIFF, rn, T, NET, acc, yr, cday, rng, subset, causal=False):
    mean = {y: [R[rn][h][y].get("mean", np.nan) for h in HN] for y in YEARS}
    if any(np.all(np.isnan(mean[y])) for y in YEARS):
        return dict(verdict="не работает (no trades)")
    pick = {y: int(np.nanargmax(mean[y])) for y in YEARS}
    v = dict(subset=subset, causal=causal, pick_on_2025=HN[pick["2025"]], pick_on_2026=HN[pick["2026"]], checks={})
    ok_all, ok200, oknb = True, True, True
    for src, dst in (("2025", "2026"), ("2026", "2025")):
        hi = pick[src]
        h = HN[hi]
        S = R[rn][h]
        c = {}
        c["1_both_years_pos"] = all(S[y].get("mean", -1) > 0 for y in YEARS)
        c["1_months"] = {y: S[y].get("months_pos") for y in YEARS}
        c["1_months_ok"] = all(S[y].get("months_pos") and 3 * S[y]["months_pos"][0] >= 2 * S[y]["months_pos"][1] for y in YEARS)
        k = (T["row"] == ROWS.index(rn)) & acc[:, hi] & (yr == dst)
        if subset == "clean":
            k &= T["clean"]
        k &= np.isfinite(NET[:, 0, hi, 0])
        ci = boot_mean(NET[k, 0, hi, 0], cday[k], rng, (Z_CONF / 2, 1 - Z_CONF / 2)) if k.any() else [np.nan, np.nan]
        c["1_ci_confirming"] = ci
        c["1_ci_excl0"] = bool(ci[0] > 0)
        c["2_holds_other"] = S[dst].get("mean", -1) > 0
        nb = [x for x in (hi - 1, hi + 1) if 0 <= x < len(HN)]
        c["2_neighbours_same_sign"] = all(R[rn][HN[x]][y].get("mean", -1) > 0 for x in nb for y in YEARS)
        keys = [f"E-Ea {h} {y}" for y in YEARS] if rn == "E" else [f"B-Ba {h} {y}" for y in YEARS] + [f"B-Bc {h} {y}" for y in YEARS]
        c["3_diffs"] = {kk: DIFF.get(kk) for kk in keys}
        c["3_diffs_ok"] = all(DIFF.get(kk) and DIFF[kk]["ci95"][0] > 0 for kk in keys)
        nl = NULL[rn][h]
        c["3_null"] = {y: (nl[y]["real"], nl[y]["null_p95"], nl[y]["weak_match"]) for y in YEARS if y in nl}
        weak = any(nl[y]["weak_match"] for y in YEARS if y in nl)
        c["3_null_ok"] = len(nl) == 2 and all(nl[y]["real"] > nl[y]["null_p95"] for y in YEARS) and not weak
        c["3_null_weak"] = weak
        c["4_wo_top3"] = all((S[y].get("wo_top3_coins", {}).get("mean") or -1) > 0 and (S[y].get("wo_top3_days", {}).get("mean") or -1) > 0
                             for y in YEARS)
        rule = (c["1_both_years_pos"] and c["1_months_ok"] and c["1_ci_excl0"] and c["2_holds_other"] and c["2_neighbours_same_sign"]
                and c["3_diffs_ok"] and c["3_null_ok"] and c["4_wo_top3"])
        c["pass"] = bool(rule)
        ok200 &= all(S[y].get("mean_200ms", -1) > 0 for y in YEARS)
        oknb &= all(np.sign(S[y].get("mean_nb", 0)) == np.sign(S[y].get("mean", 0)) for y in YEARS)
        v["checks"][f"pick {src} → {h}"] = c
        ok_all &= rule
        if not rule and c["1_both_years_pos"] and c["1_months_ok"] and c["1_ci_excl0"] and c["2_holds_other"] and \
                c["2_neighbours_same_sign"] and c["3_diffs_ok"] and c["4_wo_top3"] and weak:
            v["weak_only"] = True
    if ok_all:
        v["verdict"] = "работает" if ok200 and oknb else ("не ясно (only at 4 ms)" if not ok200 else "не ясно: книга между пакетами")
    elif v.get("weak_only"):
        v["verdict"] = "не ясно (null b weak match)"
    else:
        v["verdict"] = "не работает"
        v["not_tested"] = ["maker entries", "other exits (take / trail / out when the wall is not eaten in 2 s)", "θ other than the top 2 %",
                           "K > 3", "step-2 money model"]
    return v


def fm(x, d=1):
    return "—" if x is None or (isinstance(x, float) and x != x) else f"{x:,.{d}f}".replace(",", " ")


def write_md(res, out):
    L = ["# TK-977 step 1 read (prereg kb/task/TK-977/prereg.md)", "",
         "Net bps per trade after 7 bps fees, 2 500 $ position, 4 ms; 200 ms and «worse of two book batches» beside. Main population.", ""]
    for rn in ("E", "B"):
        L.append(f"## Verdict {rn}: **{res['verdict'][rn]}**")
        for nm in (f"{rn} full", f"{rn} clean", f"{rn} causal", f"{rn} G2"):
            if nm in res["verdict"]:
                V = res["verdict"][nm]
                L.append(f"- {nm}: {V['verdict']} (picked on 2025 {V.get('pick_on_2025')}, on 2026 {V.get('pick_on_2026')})")
                for k, c in V.get("checks", {}).items():
                    L.append(f"  - {k}: " + ", ".join(f"{a}={b}" for a, b in c.items() if a not in ("3_diffs",)))
        L.append("")
    L += ["## Rows × holds × years (full set)", "",
          "| row | hold | year | n | mean bps | CI95 | Σ $ | Σ $ 500 | WR | R:R | wins n·$ | small n·$ | stops n·$ | max stops / minus row | "
          "months + | exit fail | 200 ms | nb | null p95 / pct |", "|" + "---|" * 19]
    R = res["rows"]["full"]
    for rn in ROWS:
        for h in HN:
            for y in YEARS:
                s = R[rn][h][y]
                if not s.get("n"):
                    continue
                nl = res["null"].get(rn, {}).get(h, {}).get(y)
                L.append(f"| {rn} | {h} | {y} | {s['n']} | {fm(s['mean'])} | {fm(s['ci95'][0])} … {fm(s['ci95'][1])} | {fm(s['usd'], 0)} | "
                         f"{fm(s['usd500'], 0)} | {s['wr']:.2f} | {fm(s['rr'], 2)} | {s['wins_n']}·{fm(s['wins_usd'], 0)} | "
                         f"{s['small_n']}·{fm(s['small_usd'], 0)} | {s['stops_n']}·{fm(s['stops_usd'], 0)} | {s['max_stops_row']} / "
                         f"{s['max_minus_row']} | {s['months_pos'][0]}/{s['months_pos'][1]} | {s['exit_fail']} | {fm(s['mean_200ms'])} | "
                         f"{fm(s['mean_nb'])} | {(fm(nl['null_p95']) + ' / ' + fm(nl['pct'], 0) + (' weak' if nl['weak_match'] else '')) if nl else '—'} |")
    L += ["", "## Differences to baselines (CI95, calendar-day blocks)", ""]
    for k, v in res["diffs"]["full"].items():
        L.append(f"- {k}: {fm(v['diff'])} [{fm(v['ci95'][0])} … {fm(v['ci95'][1])}]")
    L += ["", "## Drops / dirty / book batches / fire share", ""]
    for k, v in res["drops"].items():
        L.append(f"- {k}: {v}")
    for k, v in res["ea_vs_e"].items():
        L.append(f"- Ea vs E fired {k}: {v}")
    for k, v in res["dirty"].items():
        L.append(f"- dirty {k}: {v}")
    L.append(f"- book gap around the 4-ms arrival: {res['book']}")
    for mo, t in res["theta"].items():
        L.append(f"- {mo}: episodes fired E {t['fired_E']} / {t['episodes']} ({t['share_ep_E']:.4f}), frames ≥ θ {t['share_fr_E']:.4f}, "
                 f"θ_a {t['th_a']:.4g} tie p {t['p_tie']:.3f}")
    open(f"{out}/read.md", "w", encoding="utf-8").write("\n".join(L) + "\n")


if __name__ == "__main__":
    main(sys.argv[1])
