#!/usr/bin/env python3
"""TK-992 critic round 4 — sensitivity map of the second-break entry on the stabbed stratum (exploratory, found on these data; NOT a result).
Same population, ticks, trigger and fees as second_break.py (executor); varies ONE thing at a time: the return line, the take distance, the entry moment.
Slip is inside the fill prices only (the executor's bps_net subtracts it a second time). Money = single take of the WHOLE position at k NATR (no ladder), labelled.
Run on srv: python3 critic_sens.py   Output /data/tk992/out/critic_sens.json + stdout."""
import collections, json, statistics as st, sys
import numpy as np
sys.path.insert(0, "/data/tk990/code/tools/p42")
FEE, W = 6.3, 3_600_000
KS = (0.5, 1.0, 2.0, 3.0, 5.0)
MONTHS = {"2025": 4.96, "2026": 10.76}


def legs(t, p, f, p0, sign, natr, line):
    """from fill index f (price p0): exit at the first print beyond `line` (None = stop only) or the 2,5 % stop, 60 min cap. Returns kind, exit net bps, MFE (fraction) before the exit, hold ms."""
    end = int(np.searchsorted(t, t[f] + W, "right"))
    pp = p[f + 1:end]
    if len(pp) == 0:
        return None
    stop = p0 * (1 - sign * 0.025)
    hs = (pp >= stop) if sign < 0 else (pp <= stop)
    hr = np.zeros(len(pp), bool) if line is None else ((pp >= line) if sign < 0 else (pp <= line))
    i_s = int(np.argmax(hs)) if hs.any() else len(pp)
    i_r = int(np.argmax(hr)) if hr.any() else len(pp)
    j = min(i_s, i_r)
    if j == len(pp):
        kind, j, pe = "none", len(pp) - 1, pp[-1]
    else:
        kind, pe = ("stop" if i_s <= i_r else "return"), pp[j] * (1 - sign * 1e-4)
    seg = pp[:j] if j > 0 else pp[:0]
    best = (seg.min() if sign < 0 else seg.max()) if len(seg) else p0
    mfe = max(0.0, sign * (best - p0) / p0)
    # first index where each take k is reached (before the exit) -> only reach matters
    return dict(kind=kind, net=sign * (pe - p0) / p0 * 1e4 - FEE, mfe=mfe, hold=int(t[f + 1 + j] - t[f]))


def case(T, P, ext, ref, sign, natr, lines):
    """entries: 'first' = first print beyond ref (+4 ms, 1 bp slip); 'retest' = after that trigger, a limit at ref filled by the first print back at / beyond ref (no slip)."""
    m = (T > ext)
    t, p = T[m], P[m]
    w = t <= ext + W
    hit = ((p < ref) if sign < 0 else (p > ref)) & w
    if not hit.any():
        return None
    k = int(np.argmax(hit))
    out = dict(delay=int(t[k] - ext))
    f = int(np.searchsorted(t, t[k] + 4, "left"))
    if f < len(p) - 1:
        p0 = p[f] * (1 + sign * 1e-4)
        out["first"] = {n: legs(t, p, f, p0, sign, natr, ln) for n, ln in lines.items()}
    back = ((p >= ref) if sign < 0 else (p <= ref)) & (np.arange(len(p)) > k) & (t <= t[k] + W)
    if back.any():
        r = int(np.argmax(back))
        if r < len(p) - 1:
            out["retest"] = {n: legs(t, p, r, ref, sign, natr, ln) for n, ln in lines.items()}
            out["retest_wait"] = int(t[r] - t[k])
    return out


def cell(rs, entry, line, k, months):
    x = [(r[entry][line], r["natr"]) for r in rs if r.get(entry) and r[entry].get(line)]
    if not x:
        return None
    tk = [(g, n) for g, n in x if g["mfe"] >= k * n]
    rest = [g for g, n in x if g["mfe"] < k * n]
    win = [k * n * 1e4 - FEE for g, n in tk]
    ret = [g["net"] for g in rest if g["kind"] == "return"]
    stp = [g["net"] for g in rest if g["kind"] == "stop"]
    non = [g["net"] for g in rest if g["kind"] == "none"]
    tot = sum(win) + sum(ret) + sum(stp) + sum(non)
    mean = lambda v: round(sum(v) / len(v), 1) if v else 0.0
    return dict(n=len(x), take=len(win), take100=round(100 * len(win) / len(x), 1), win_bps=mean(win), ret_n=len(ret), ret_bps=mean(ret), stop_n=len(stp), stop_bps=mean(stp),
                none_n=len(non), none_bps=mean(non), pp=round(tot / 1e4 / months * 100, 2), pp_d2=round((tot - 4.0 * len(x)) / 1e4 / months * 100, 2))


def main():
    from tk990.tape import Store
    store = Store()
    D = json.load(open("/data/tk992/out/count.json"))
    rows = [r for r in D["rows"] if "bad" not in r and r["depth"] is not None and r["depth"] > r["tol"] and r["n_ticks"] > 0]
    paths = {}
    for i in (0, 1):
        for l in open(f"/data/tk990/out/paths-{i}.jsonl"):
            r = json.loads(l); paths[(r["w"], r["sym"], r["sig"])] = r
    res = []
    for r in rows:
        pr = paths.get((r["w"], r["sym"], r["sig_abs"]))
        natr = (pr or {}).get("natr")
        if not natr:
            continue
        ext = r["abs_ext"]
        T, P, V, B, ok = store.span(r["sym"], ext, ext + 2 * W + 5000)
        if len(P) == 0:
            continue
        P = P.astype(np.float64)
        L = float(r["L"]); E = L - r["depth"]; X = float(P[0]); d = (X - E) / X
        dl = (L * 1.002 - E) / E                       # relative distance trigger ref -> the ORIGINAL level's return line
        o = case(T, P, ext, E, -1, natr, {"Eline": E * 1.002, "Lline": L * 1.002, "stoponly": None})
        refm = X * (1 + d)
        mrr = case(T, P, ext, refm, +1, natr, {"Eline": refm * 0.998, "Lline": refm * (1 - dl), "stoponly": None})
        fat = r.get("post60_bps") is not None and r["post60_bps"] >= 670
        base = dict(line=r["line"], yr=r["yr"], mo=r["mo"], sym=r["sym"], w=r["w"], natr=natr, fat=fat, depth_bps=r["depth_bps"], hold1=(r["ext"] - r["ent"]) / 1000, pnl1=r["pnl"], takes1=r["takes"],
                    D_bps=d * 1e4, dl_bps=dl * 1e4, post60=r.get("post60_bps"), day=str(np.datetime64(int(ext), "ms"))[:10])
        res.append(dict(base, twin=0, **(o or {})))
        res.append(dict(base, twin=1, **(mrr or {})))
    json.dump(res, open("/data/tk992/out/critic_sens.json", "w"))
    for line in ("K0N", "K5N"):
        for tw in (0, 1):
            print(f"\n##### {line} {'MIRROR twin' if tw else 'second break (short)'}: cells = entry x return line x take k NATR (single take, whole position); per year: n | take of 100 | win bps | return n·bps | stop n·bps | none n·bps | pp a month E | E+2bps/leg")
            for entry in ("first", "retest"):
                for ln in ("Eline", "Lline", "stoponly"):
                    for k in KS:
                        s = f"{entry:6s} {ln:8s} k{k:3.1f}"
                        for yr in ("2025", "2026"):
                            rs = [r for r in res if r["line"] == line and r["twin"] == tw and r["yr"] == yr]
                            c = cell(rs, entry, ln, k, MONTHS[yr])
                            if c:
                                s += f" || {yr} n{c['n']:4d} | {c['take100']:5.1f} | {c['win_bps']:6.1f} | {c['ret_n']:3d}·{c['ret_bps']:6.1f} | {c['stop_n']:3d}·{c['stop_bps']:7.1f} | {c['none_n']:3d}·{c['none_bps']:6.1f} | {c['pp']:6.2f} | {c['pp_d2']:6.2f}"
                        print(s)
    # cuts of the base cell (first, Eline, k 1) and what the fat look like before the entry -- K0N, short
    K = [r for r in res if r["line"] == "K0N" and r["twin"] == 0 and r.get("first") and r["first"].get("Eline")]
    print("\n##### K0N base cell cuts (first print, E line, take 1 NATR): n | take of 100 | mean net bps (single take whole)")
    def cut(name, f):
        x = [r for r in K if f(r)]
        if not x: return
        tk = [r for r in x if r["first"]["Eline"]["mfe"] >= r["natr"]]
        net = [(r["natr"] * 1e4 - FEE) if r["first"]["Eline"]["mfe"] >= r["natr"] else r["first"]["Eline"]["net"] for r in x]
        print(f"  {name:38s} n {len(x):4d} | {100*len(tk)/len(x):5.1f} | {sum(net)/len(x):6.1f} | fat {sum(1 for r in x if r['fat'])}")
    cut("all", lambda r: True)
    cut("trigger < 10 s after our exit", lambda r: r["delay"] < 10_000)
    cut("trigger 10 s - 5 min", lambda r: 10_000 <= r["delay"] < 300_000)
    cut("trigger >= 5 min (outside cooldown)", lambda r: r["delay"] >= 300_000)
    cut("first trade was a win", lambda r: r["pnl1"] > 0)
    cut("first trade was a small minus", lambda r: r["pnl1"] <= 0)
    cut("first trade took >= 1 take", lambda r: r["takes1"] >= 1)
    md = st.median(r["depth_bps"] for r in K); mn = st.median(r["natr"] for r in K); mD = st.median(r["D_bps"] for r in K)
    cut(f"stab depth >= median {md:.0f} bps", lambda r: r["depth_bps"] >= md); cut("stab depth < median", lambda r: r["depth_bps"] < md)
    cut(f"NATR >= median {mn*100:.2f} %", lambda r: r["natr"] >= mn); cut("NATR < median", lambda r: r["natr"] < mn)
    cut(f"D exit->E >= median {mD:.0f} bps", lambda r: r["D_bps"] >= mD); cut("D < median", lambda r: r["D_bps"] < mD)
    print("\n##### K0N: fat (>= 670 bps beyond L within 60 min after our exit) vs the rest, BEFORE the second entry (medians); all S2 cases with a trigger")
    A = [r for r in res if r["line"] == "K0N" and r["twin"] == 0 and "delay" in r]
    for nm, f in (("fat", lambda r: r["fat"]), ("rest", lambda r: not r["fat"])):
        x = [r for r in A if f(r)]
        print(f"  {nm:5s} n {len(x):4d} | stab depth {st.median(r['depth_bps'] for r in x):6.1f} bps | NATR {st.median(r['natr'] for r in x)*100:5.2f} % | depth/NATR {st.median(r['depth_bps']/(r['natr']*1e4) for r in x):5.2f} | hold of trade 1 {st.median(r['hold1'] for r in x):6.0f} s | trade 1 win {100*sum(1 for r in x if r['pnl1']>0)/len(x):5.1f} % | trigger delay {st.median(r['delay'] for r in x)/1000:6.0f} s | < 10 s {100*sum(1 for r in x if r['delay']<10000)/len(x):5.1f} %")
    print("  of 100 with the mark -> fat N (base", round(100 * sum(1 for r in A if r["fat"]) / len(A), 1), ")")
    for nm, f in (("NATR >= median", lambda r: r["natr"] >= mn), ("stab depth >= median", lambda r: r["depth_bps"] >= md), ("trigger < 10 s", lambda r: r["delay"] < 10_000), ("trade 1 win", lambda r: r["pnl1"] > 0), ("trade 1 hold < 10 s", lambda r: r["hold1"] < 10)):
        a = [r for r in A if f(r)]; b = [r for r in A if not f(r)]
        print(f"    {nm:24s} with {100*sum(1 for r in a if r['fat'])/max(1,len(a)):5.1f} (n {len(a)}) | without {100*sum(1 for r in b if r['fat'])/max(1,len(b)):5.1f} (n {len(b)})")
    print("\n##### K0N fat cases: where does the fat one end under each return line (first print entry)? reach of 670 bps from the fill before the exit")
    F = [r for r in res if r["line"] == "K0N" and r["twin"] == 0 and r["fat"] and r.get("first")]
    for ln in ("Eline", "Lline", "stoponly"):
        x = [r["first"][ln] for r in F if r["first"].get(ln)]
        print(f"  {ln:8s} n {len(x)} | reach 1 NATR {sum(1 for g, r in zip(x, F) if g['mfe'] >= r['natr'])} | reach 670 bps {sum(1 for g in x if g['mfe'] >= 0.067)} | closed by the return line {sum(1 for g in x if g['kind']=='return')} | stop {sum(1 for g in x if g['kind']=='stop')}")
    print("\n##### concentration, K0N, cell first / Lline / k 2: top-3 days share of the positive sum, months positive")
    for ln, k in (("Eline", 1.0), ("Lline", 2.0), ("stoponly", 3.0)):
        by_m, by_d = collections.Counter(), collections.Counter()
        for r in K:
            g = r["first"].get(ln)
            if not g: continue
            net = (k * r["natr"] * 1e4 - FEE) if g["mfe"] >= k * r["natr"] else g["net"]
            by_m[r["mo"]] += net; by_d[r["day"]] += net
        pos = sorted((v for v in by_d.values() if v > 0), reverse=True)
        print(f"  {ln:8s} k{k}: months positive {sum(1 for v in by_m.values() if v>0)} of {len(by_m)} | top-3 days {sum(pos[:3]):.0f} bps of total {sum(by_d.values()):.0f} bps")


if __name__ == "__main__":
    main()
