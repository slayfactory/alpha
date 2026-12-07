#!/usr/bin/env python3
"""TK-951 (prereg PS-…): the one engine batch read by the prereg rules — model looks (cells 3, 4), eat cells (11…61, rank 2025 → 2026 and back),
exit «the wall holds» (c5n + xx 201…205), causal random-timing nulls (N1 same setups, N2 random setups; cells 101…140), engine-equality gate (x1 vs k5n1),
engine fill vs the TK-950 CHFT fill. Money = net × 5 (500 $ margin, lev 5, 2 500 $ position).

  python3 analyze.py <batch root /data/tk951> <join.csv> <fires.pkl> <outdir>
"""
import csv
import datetime as dt
import json
import os
import pickle
import sys

import numpy as np

sys.path.insert(0, "/data/tk943/code")
import metrics as M  # noqa: E402

T0 = {"y07": "2025-06-11", "y08": "2025-07-12", "y09": "2025-08-12", "y10": "2025-09-11", "y11": "2025-10-12", "y12": "2025-11-11",
      "m01": "2025-12-12", "m02": "2026-01-12", "m03": "2026-02-09", "m04": "2026-03-12", "m05": "2026-04-11", "m06": "2026-05-12",
      "wa": "2026-06-17", "wb": "2026-07-25", "wc": "2026-09-01", "n1": "2026-10-25", "fwd": "2026-11-05"}
X = 5.0
REPS = 200
LATS = ("", "l0", "l200")
EAT = list(range(11, 62))
NULL = {"model": list(range(101, 121)), "eat": list(range(121, 141))}
HS = {201: 1, 202: 2, 203: 5, 204: 10, 205: 30}


def ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def main(root, join, fires_pkl, outdir):
    os.makedirs(outdir, exist_ok=True)
    J = list(csv.DictReader(open(join)))
    P = {(r["sym"], int(r["t"])): r for r in J}
    by_w = {}
    for k, r in P.items():
        by_w.setdefault(r["w"], set()).add(k)
    cache = {}

    def load(v):
        """variant -> {setup key: trade dict(t, pnl, out, exit, px)} over the population, each setup from its own base window."""
        if v in cache:
            return cache[v]
        out = {}
        for w, keys in by_w.items():
            b0 = ms(T0[w])
            f = f"{root}/{'y25' if w.startswith('y') else 'y26'}/{w}/{v}/short-trades.csv"
            for r in csv.DictReader(open(f)):
                k = (r["sym"], b0 + int(r["sig_ms"]))
                if k in keys:
                    net = X * float(r["net"])
                    out[k] = dict(t=b0 + int(r["entry_ms"]), pnl=net, out="stop" if r["kind"] == "stop" else ("win" if net > 0 else "loss"),
                                  exit=b0 + int(r["exit_ms"]), px=int(r["entry_px_e8"]) / 1e8, kind=r["kind"], sym=r["sym"])
        cache[v] = out
        return out

    rows = {}
    for r in csv.DictReader(open(f"{root}/x/xe.csv")):
        rows.setdefault(int(r["cell"]), set()).add((r["sym"], int(r["sig_ms"])))
    cells = json.load(open(f"{root}/x/cells.json"))["cells"]
    F = dict(pickle.load(open(fires_pkl, "rb")))
    mmonths = {3: set(F[("a", "w2")]["W"]["months"]), 4: set(F[("a", "pt2")]["W"]["months"])}
    yr = lambda k: P[k]["day"][:4]  # noqa: E731
    mo = lambda k: P[k]["day"][:7]  # noqa: E731
    base = load("c5n")
    rep = []
    say = lambda s: (print(s), rep.append(s))  # noqa: E731
    fmt = lambda d: f"st {d['stop'][0]} ({d['stop'][1]:+.0f}) · sm {d['small'][0]} ({d['small'][1]:+.0f}) · w {d['win'][0]} ({d['win'][1]:+.0f}) · Σ {d['sum']:+.0f}"  # noqa: E731

    def line(tr):
        tr = sorted(tr, key=lambda e: e["t"])
        c = M.curve(tr)
        return dict(lines=M.lines(tr), highs=c[0], gap=c[1], dd=c[2], tr=tr)

    def ldesc(L):
        return f"{fmt(L['lines'])} · hi {L['highs']} · gap {L['gap']:.0f} d · dd {L['dd']:.0f} $ ({100 * L['dd'] / 500:.0f} %)"

    # gate: x1 (xe at the base entry) vs k5n1 (one lot at the base entry)
    a, b = load("x1"), load("k5n1")
    same = sum(1 for k in b if k in a and (a[k]["t"], a[k]["exit"], a[k]["kind"], round(a[k]["pnl"], 6), a[k]["px"]) ==
               (b[k]["t"], b[k]["exit"], b[k]["kind"], round(b[k]["pnl"], 6), b[k]["px"]))
    say(f"GATE x1 vs k5n1: identical {same} of {len(b)} k5n1 trades (x1 {len(a)}) — {'PASS' if same >= 0.99 * len(b) else 'FAIL'}")
    # base check vs join (TK-943 b_net)
    dif = sum(1 for k, r in P.items() if k in base and abs(base[k]["pnl"] - float(r["b_net"])) > 1e-6)
    say(f"base c5n: {len(base)} of {len(P)} setups, net != join b_net: {dif}")

    def null(setups, fam, rng, pool=None, n=None):
        """N1 (pool None): the given setups, a random delay cell each; N2: n random setups of the pool, a random cell each."""
        tabs = [load(f"x{c}") for c in NULL[fam]]
        vals = np.empty(REPS)
        S = list(setups) if pool is None else list(pool)
        for i in range(REPS):
            pick = S if pool is None else [S[j] for j in rng.choice(len(S), n, replace=False)]
            vals[i] = sum(tabs[rng.integers(len(tabs))].get(k, {}).get("pnl", 0.0) for k in pick)
        return vals

    def look(cell, y, months, fam, rng, tag, write=False):
        keys = [k for k in rows.get(cell, ()) if yr(k) == y and mo(k) in months]
        res = {}
        for lt in LATS:
            v = f"x{cell}{lt}"
            if not os.path.isdir(f"{root}/y25/y08/{v}"):
                continue
            t = load(v)
            res[lt or "l4"] = line([t[k] for k in keys if k in t])
        bl = line([base[k] for k in P if yr(k) == y and mo(k) in months and k in base])
        tch = load("x2")
        touch = line([tch[k] for k in keys if k in tch])
        S4 = res["l4"]["lines"]["sum"]
        v1 = null(keys, fam, rng)
        pool = [k for k in P if yr(k) == y and mo(k) in months]
        v2 = null(None, fam, rng, pool, min(len(keys), len(pool)))
        pct1, pct2 = 100 * float((v1 < S4).mean()), 100 * float((v2 < S4).mean())
        ok = S4 > bl["lines"]["sum"] and pct1 >= 95 and S4 > touch["lines"]["sum"]
        r = dict(cell=cell, y=y, rows=len(keys), L=res, base=bl, touch=touch, n1=(float(v1.mean()), float(np.percentile(v1, 95)), pct1),
                 n2=(float(v2.mean()), float(np.percentile(v2, 95)), pct2), ok=ok)
        if write:
            with open(f"{outdir}/months-{tag}-{y}.md", "w") as fo:
                fo.write("\n".join(M.table(bl["tr"], res["l4"]["tr"], "base", tag)) + "\n")
            with open(f"{outdir}/trades-{tag}-{y}.csv", "w") as fo:
                fo.write("entry_utc,sym,pnl_4ms,out,exit_kind,hold_s\n")
                for e in res["l4"]["tr"]:
                    fo.write(f"{dt.datetime.fromtimestamp(e['t'] / 1000, dt.timezone.utc):%Y-%m-%d %H:%M:%S.%f},{e['sym']},{e['pnl']:.2f},{e['out']},{e['kind']},"
                             f"{(e['exit'] - e['t']) / 1000:.1f}\n")
        return r

    def show(r, name):
        L = r["L"]
        lat = " / ".join(f"{L[k]['lines']['sum']:+.0f}" for k in ("l0", "l4", "l200") if k in L)
        say(f"{name} {r['y']}: rows {r['rows']} trades {L['l4']['lines']['n']} | {ldesc(L['l4'])} | 0/4/200 ms Σ {lat} | base {fmt(r['base']['lines'])} hi {r['base']['highs']} "
            f"gap {r['base']['gap']:.0f} | touch same setups {fmt(r['touch']['lines'])} | N1 mean {r['n1'][0]:+.0f} p95 {r['n1'][1]:+.0f} pct {r['n1'][2]:.0f} | "
            f"N2 mean {r['n2'][0]:+.0f} p95 {r['n2'][1]:+.0f} pct {r['n2'][2]:.0f} | pass {r['ok']}")

    rng = np.random.default_rng(951)
    out = {"model": [], "eat": [], "exit": []}
    say("== model looks (q 2 %, W) ==")
    for cell in (3, 4):
        rr = []
        for y in ("2025", "2026"):
            ms_ = {m for m in mmonths[cell] if m.startswith(y)}
            r = look(cell, y, ms_, "model", rng, f"model-{cells[str(cell)]['name'].split()[2]}", write=True)
            show(r, cells[str(cell)]["name"])
            rr.append(r)
        say(f"  -> look passes both years: {all(r['ok'] for r in rr)}")
        out["model"].append(rr)
    say("== eat cells (all months of the year) ==")
    allm = {y: {mo(k) for k in P if yr(k) == y} for y in ("2025", "2026")}
    E = {}
    for c in EAT:
        E[c] = {y: look(c, y, allm[y], "eat", rng, f"eat-{c}") for y in ("2025", "2026")}
    for pick, chk in (("2025", "2026"), ("2026", "2025")):
        rk = sorted(EAT, key=lambda c: -E[c][pick]["L"]["l4"]["lines"]["sum"])
        say(f"-- rank on {pick} -> check {chk}")
        for i, c in enumerate(rk[:5]):
            rank_chk = sorted(EAT, key=lambda c2: -E[c2][chk]["L"]["l4"]["lines"]["sum"]).index(c) + 1
            show(E[c][pick], f"#{i + 1} {cells[str(c)]['name']} (pick)")
            show(E[c][chk], f"#{i + 1} {cells[str(c)]['name']} (check, rank there {rank_chk})")
        say(f"   cells passing the {chk} rule anywhere: {[cells[str(c)]['name'] for c in EAT if E[c][chk]['ok']]}")
    for c in EAT:
        for y in ("2025", "2026"):
            L = E[c][y]
            out["eat"].append(dict(cell=c, name=cells[str(c)]["name"], y=y, n=L["L"]["l4"]["lines"]["n"], s4=L["L"]["l4"]["lines"]["sum"],
                                   s0=L["L"].get("l0", {}).get("lines", {}).get("sum"), s200=L["L"].get("l200", {}).get("lines", {}).get("sum"),
                                   stop=L["L"]["l4"]["lines"]["stop"], small=L["L"]["l4"]["lines"]["small"], win=L["L"]["l4"]["lines"]["win"],
                                   touch=L["touch"]["lines"]["sum"], base=L["base"]["lines"]["sum"], n1p95=L["n1"][1], n1pct=L["n1"][2], ok=L["ok"]))
    best = sorted(EAT, key=lambda c: -E[c]["2025"]["L"]["l4"]["lines"]["sum"])[:3] + sorted(EAT, key=lambda c: -E[c]["2026"]["L"]["l4"]["lines"]["sum"])[:3]
    for c in dict.fromkeys(best):
        for y in ("2025", "2026"):
            look(c, y, allm[y], "eat", rng, f"eat-{c}", write=True)
    say("== exit «the wall holds» (c5n + xx) ==")
    for c, H in HS.items():
        t = load(f"h{c}")
        for y in ("2025", "2026"):
            keys = [k for k in P if yr(k) == y and k in base]
            xl = line([t.get(k, base[k]) for k in keys])
            bl = line([base[k] for k in keys])
            ch = sum(1 for k in keys if k in t and (t[k]["exit"], round(t[k]["pnl"], 6)) != (base[k]["exit"], round(base[k]["pnl"], 6)))
            say(f"H {H} s {y}: rows {len([k for k in rows.get(c, ()) if yr(k) == y])} changed trades {ch} | {ldesc(xl)} | base {ldesc(bl)}")
            out["exit"].append(dict(H=H, y=y, changed=ch, x=xl["lines"], base=bl["lines"], hi=xl["highs"], gap=xl["gap"], dd=xl["dd"],
                                    bhi=bl["highs"], bgap=bl["gap"], bdd=bl["dd"]))
            if H in (5, 10):
                with open(f"{outdir}/months-exit-H{H}-{y}.md", "w") as fo:
                    fo.write("\n".join(M.table(bl["tr"], xl["tr"], "base", f"exit H{H}")) + "\n")
    say("== engine fill vs TK-950 CHFT fill (bps, + = engine sells higher) ==")
    ch = {}
    for r in csv.DictReader(open(f"{root}/x/chft-fill.csv")):
        if r["chft_fill"]:
            ch[(int(r["cell"]), r["sym"], int(r["sig_ms"]))] = float(r["chft_fill"])
    for name, cs in (("touch", [2]), ("model", [3, 4]), ("eat", EAT)):
        d = []
        for c in cs:
            t = load(f"x{c}")
            for k, e in t.items():
                f = ch.get((c, k[0], k[1]))
                if f:
                    d.append(1e4 * (e["px"] / f - 1))
        if d:
            d = np.array(d)
            say(f"{name}: n {len(d)} median {np.median(d):+.1f} mean {d.mean():+.1f} p10 {np.percentile(d, 10):+.1f} p90 {np.percentile(d, 90):+.1f}")
    json.dump(out, open(f"{outdir}/results.json", "w"), indent=1, default=float)
    open(f"{outdir}/summary.txt", "w").write("\n".join(rep) + "\n")


if __name__ == "__main__":
    main(*sys.argv[1:5])
