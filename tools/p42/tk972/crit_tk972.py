import sys, random, collections, statistics as S
sys.path.insert(0, "/data/tk972"); sys.path.insert(0, "/data/tk960/code")
import lev as L
MONS = L.MONS
def mstat(rows):
    o = {m: dict(n=0, st_n=0, st_usd=0.0, sm_n=0, sm_usd=0.0, w_n=0, w_usd=0.0) for m in MONS}
    for r in rows:
        x = o[r["mo"]]; x["n"] += 1; c = {"stop": "st", "small": "sm", "win": "w"}[r["cl"]]
        x[c + "_n"] += 1; x[c + "_usd"] += r["pnl"]
    for x in o.values(): x["usd"] = x["st_usd"] + x["sm_usd"] + x["w_usd"]
    return o
def decomp(ms, weak, good):
    g = lambda ks, k: sum(ms[m][k] for m in ks) / len(ks)
    W, G = {k: g(weak, k) for k in ms[MONS[0]]}, {k: g(good, k) for k in ms[MONS[0]]}
    aw = lambda X: X["w_usd"] / X["w_n"] if X["w_n"] else 0
    gap = G["usd"] - W["usd"]
    # simple: smaller wins = (aw_G - aw_W) * wn_W ; fewer wins = (wn_G - wn_W)*aw_G ; stops $ total
    return dict(gap=gap, smaller_wins=(aw(G) - aw(W)) * W["w_n"], fewer_wins=(G["w_n"] - W["w_n"]) * aw(G),
                stops=G["st_usd"] - W["st_usd"], small=G["sm_usd"] - W["sm_usd"], awW=aw(W), awG=aw(G), stW=W["st_n"], stG=G["st_n"], nW=W["n"], nG=G["n"])
def split(ms, ks, nweak):
    s = sorted(ks, key=lambda m: ms[m]["usd"]); return s[:nweak], s[nweak:]
def vardec(ms, ks):
    T = [ms[m]["usd"] for m in ks]; vt = S.pvariance(T); mt = S.mean(T)
    out = {}
    for k in ("st_usd", "sm_usd", "w_usd"):
        X = [ms[m][k] for m in ks]; mx = S.mean(X)
        out[k] = sum((a - mx) * (b - mt) for a, b in zip(X, T)) / len(T) / vt
    # wins split: count vs size (at mean)
    return out
random.seed(7)
for name, (run, cell, bare) in L.LINES.items():
    rows = sorted(L.load(run, cell), key=lambda r: r["ent"])
    ms = mstat(rows)
    print(f"\n=== {name}: {len(rows)} trades")
    for lab, ks, nweak in (("all 23 @0,6 % (bottom 8/9)", MONS, sum(ms[m]["usd"] / 75 < 0.6 for m in MONS)),
                           ("2025 @0,6", [m for m in MONS if m < "2026"], sum(ms[m]["usd"] / 75 < 0.6 for m in MONS if m < "2026")),
                           ("2026 @0,6", [m for m in MONS if m >= "2026"], sum(ms[m]["usd"] / 75 < 0.6 for m in MONS if m >= "2026")),
                           ("all @ bottom-half 11", MONS, 11)):
        w, g = split(ms, ks, nweak)
        d = decomp(ms, w, g)
        # null: shuffle trades over months within year, keep each month's trade count
        nul = collections.defaultdict(list)
        for it in range(2000):
            rr = []
            for y in ("2025", "2026"):
                ry = [r for r in rows if r["mo"].startswith(y)]
                mo = [r["mo"] for r in ry]; random.shuffle(mo)
                rr += [dict(r, mo=m) for r, m in zip(ry, mo)]
            mn = mstat(rr)
            wn, gn = split(mn, ks, nweak)
            dn = decomp(mn, wn, gn)
            for k, v in dn.items(): nul[k].append(v)
        def pct(k):
            v = sorted(nul[k]); return f"null med {v[len(v)//2]:+.0f} [{v[int(.05*len(v))]:+.0f};{v[int(.95*len(v))]:+.0f}] p(null>=obs)={sum(x >= d[k] for x in v)/len(v):.2f}"
        print(f"-- {lab}: weak {len(w)} good {len(g)}; gap {d['gap']:+.0f} $ ({pct('gap')})")
        for k in ("smaller_wins", "fewer_wins", "stops", "small"):
            print(f"   {k:13s} obs {d[k]:+.0f} ({100*d[k]/d['gap']:.0f} % of gap) | {pct(k)} | null share med {100*S.median([a/b for a,b in zip(nul[k],nul['gap'])]):.0f} %")
        print(f"   avg win W/G {d['awW']:.1f}/{d['awG']:.1f}; stops/mo {d['stW']:.1f}/{d['stG']:.1f}; trades {d['nW']:.1f}/{d['nG']:.1f}")
    # dispersion of monthly avg win vs sampling noise
    aw = [ms[m]["w_usd"] / ms[m]["w_n"] for m in MONS if ms[m]["w_n"]]
    nulsd = []
    for it in range(2000):
        rr = []
        for y in ("2025", "2026"):
            ry = [r for r in rows if r["mo"].startswith(y)]; mo = [r["mo"] for r in ry]; random.shuffle(mo); rr += [dict(r, mo=m) for r, m in zip(ry, mo)]
        mn = mstat(rr); nulsd.append(S.pstdev([mn[m]["w_usd"] / mn[m]["w_n"] for m in MONS if mn[m]["w_n"]]))
    print(f"   sd of monthly avg win: obs {S.pstdev(aw):.2f}, null med {S.median(nulsd):.2f}, p(null>=obs)={sum(x >= S.pstdev(aw) for x in nulsd)/2000:.3f}")
    stn = [ms[m]["st_n"] for m in MONS]
    print(f"   stops/month var/mean {S.pvariance(stn)/S.mean(stn):.2f} (Poisson=1)")
    print("   var share of monthly $ (cov/var), all / 2025 / 2026:", {k: tuple(round(vardec(ms, ks)[k], 2) for ks in (MONS, [m for m in MONS if m < '2026'], [m for m in MONS if m >= '2026'])) for k in ('st_usd', 'sm_usd', 'w_usd')})
    # far take transfer: per-trade matched
    fbr = L.load("/data/tk929/run/hist", bare, fwd="/data/tk929/run/fwd")
    for c in ("h10", "Y2"):
        fcr = L.load("/data/tk929/run/hist", bare + c, fwd="/data/tk929/run/fwd")
        kb = {(r["sym"], r["ent"] // 60000): r for r in fbr}; kc = {(r["sym"], r["ent"] // 60000): r for r in fcr}
        both = set(kb) & set(kc)
        line = {(r["sym"], r["ent"] // 60000) for r in rows}
        line_sig = collections.defaultdict(list)
        for r in rows: line_sig[r["sym"]].append(r["sig"])
        def online(r): return any(abs(s - r["sig"]) <= 60000 for s in line_sig[r["sym"]])
        onl = [k for k in both if online(kb[k])]
        dm_all = collections.Counter(); dm_on = collections.Counter()
        for r in fcr: dm_all[r["mo"]] += r["pnl"]
        for r in fbr: dm_all[r["mo"]] -= r["pnl"]
        for k in onl: dm_on[kb[k]["mo"]] += kc[k]["pnl"] - kb[k]["pnl"]
        onlyb = len(set(kb) - set(kc)); onlyc = len(set(kc) - set(kb))
        unmatched_line = sum(1 for r in rows if not any(abs(r["sig"] - kb[k]["sig"]) <= 60000 for k in kb if k[0] == r["sym"]))
        pb = {m: ms[m]["usd"] / 75 for m in MONS}; weak = [m for m in MONS if pb[m] < 3]
        la = sum((ms[m]["usd"] + dm_all[m]) / 75 >= 3 for m in weak); lo = sum((ms[m]["usd"] + dm_on[m]) / 75 >= 3 for m in weak)
        print(f"   far {c}: base {len(fbr)} cell {len(fcr)} matched {len(both)} only-base {onlyb} only-cell {onlyc}; line trades w/o TK-929 match {unmatched_line}/{len(rows)}; "
              f"matched-on-line {len(onl)}; Δ$ all {sum(dm_all.values()):+.0f} vs on-line-only {sum(dm_on.values()):+.0f}; weak→≥3 %: transfer {la}, on-line-only {lo}; "
              f"Δpp/weak {sum(dm_all[m] for m in weak)/len(weak)/75:+.2f} vs {sum(dm_on[m] for m in weak)/len(weak)/75:+.2f}")
        # stops in far cell: how many stop exits had been non-stop in base
        tr = collections.Counter((kb[k]["cl"], kc[k]["cl"]) for k in both)
        sp = [kc[k]["pnl"] for k in both if kc[k]["cl"] == "stop" and kb[k]["cl"] != "stop"]
        print(f"     class transitions base→cell {dict(tr)}; new stop exits {len(sp)}, their $ sum {sum(sp):+.0f}, mean {S.mean(sp) if sp else 0:+.1f}; base-stop $ mean {S.mean([r['pnl'] for r in fbr if r['cl']=='stop']):+.1f}")
