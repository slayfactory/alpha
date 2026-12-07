#!/usr/bin/env python3
"""TK-953 (prereg PS-1229): the one engine batch read by the prereg rules — lot 2 at the fire (m0 only at the row, m2 first of limit / row, m1 look-ahead
diagnostic), the add-on lot at the fire (a50, a100), 12 looks (model 3, 4; TK-951 top-5 eat cells of each year); causal random-time null N1 (cells 101…140,
same setups, same mode); pick on one year → check the other, both directions, per family; cost-cutter line; lot-level microscope (lot 2 / add-on lot by its own
exit); stale-fill effect (x2q 1 vs 0); lat 200 beside. Money = net × 5 (500 $ margin, lev 5, 2 500 $ position; add-on margin 625 / 750 $).

  python3 analyze.py <batch root /data/tk953> <join.csv> <xe dir /data/tk951/x> <outdir>
"""
import csv
import datetime as dt
import json
import os
import sys

import numpy as np

sys.path.insert(0, "/data/tk951/code")
import metrics as M  # noqa: E402

T0 = {"y07": "2025-06-11", "y08": "2025-07-12", "y09": "2025-08-12", "y10": "2025-09-11", "y11": "2025-10-12", "y12": "2025-11-11",
      "m01": "2025-12-12", "m02": "2026-01-12", "m03": "2026-02-09", "m04": "2026-03-12", "m05": "2026-04-11", "m06": "2026-05-12",
      "wa": "2026-06-17", "wb": "2026-07-25", "wc": "2026-09-01", "n1": "2026-10-25", "fwd": "2026-11-05"}
X = 5.0
REPS = 200
MODEL = [3, 4]
EAT = [27, 46, 47, 50, 51, 23, 25, 24, 48, 36]
LOOKS = MODEL + EAT
NULL = {"model": list(range(101, 121)), "eat": list(range(121, 141))}
MARGIN = {"m0": 500, "m1": 500, "m2": 500, "a50": 625, "a100": 750}
SCALE = {"a50": 1.25, "a100": 1.5}
YEARS = ("2025", "2026")
FAM = {"A": [(c, m) for c in MODEL for m in ("m0", "m2")], "B": [(c, m) for c in EAT for m in ("m0", "m2")],
       "C": [(c, m) for c in LOOKS for m in ("a50", "a100")]}


def ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def utc(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).strftime("%Y-%m-%d %H:%M:%S")


def okind(kind, pnl):
    return "stop" if kind == "stop" else ("win" if pnl > 0 else "loss")


def main(root, join, xdir, outdir):
    os.makedirs(outdir, exist_ok=True)
    J = list(csv.DictReader(open(join)))
    P = {(r["sym"], int(r["t"])): r for r in J}
    by_w = {}
    for k, r in P.items():
        by_w.setdefault(r["w"], set()).add(k)
    yr = lambda k: P[k]["day"][:4]  # noqa: E731
    mo = lambda k: P[k]["day"][:7]  # noqa: E731
    inm = lambda k, y: yr(k) == y and (y == "2026" or mo(k) >= "2025-08")  # noqa: E731
    cache = {}

    def load(v):
        """variant -> {setup: trade dict} over the population (each setup from its own base window); lot 2 / lot 3 from short-x2.csv or short-lots.csv."""
        if v in cache:
            return cache[v]
        out = {}
        for w, keys in by_w.items():
            b0 = ms(T0[w])
            d = f"{root}/{'y25' if w.startswith('y') else 'y26'}/{w}/{v}"
            lots = {}
            fx = f"{d}/short-x2.csv"
            if os.path.exists(fx):
                for r in csv.DictReader(open(fx)):
                    lots[(r["sym"], b0 + int(r["sig_ms"]))] = dict(n1=X * float(r["net1"]), l2=r["lot2"] == "1", k2=r["kind2"], n2=X * float(r["net2"]),
                                                                    t2=b0 + int(r["entry2_ms"]), p2=int(r["entry2_px_e8"]) / 1e8,
                                                                    l3=r["lot3"] == "1", k3=r["kind3"], n3=X * float(r["net3"]),
                                                                    t3=b0 + int(r["entry3_ms"]), p3=int(r["entry3_px_e8"]) / 1e8)
            elif os.path.exists(f"{d}/short-lots.csv"):
                for r in csv.DictReader(open(f"{d}/short-lots.csv")):
                    lots[(r["sym"], b0 + int(r["sig_ms"]))] = dict(n1=X * float(r["net1"]), l2=r["lot2"] == "1", k2=r["kind2"], n2=X * float(r["net2"]),
                                                                    t2=b0 + int(r["entry2_ms"]), p2=int(r["entry2_px_e8"]) / 1e8,
                                                                    l3=False, k3="", n3=0.0, t3=0, p3=0.0)
            for r in csv.DictReader(open(f"{d}/short-trades.csv")):
                k = (r["sym"], b0 + int(r["sig_ms"]))
                if k in keys:
                    net = X * float(r["net"])
                    e = dict(t=b0 + int(r["entry_ms"]), pnl=net, out=okind(r["kind"], net), exit=b0 + int(r["exit_ms"]),
                             px=int(r["entry_px_e8"]) / 1e8, kind=r["kind"], sym=r["sym"], key=k)
                    e.update(lots.get(k, {}))
                    out[k] = e
        cache[v] = out
        return out

    rows = {}
    for r in csv.DictReader(open(f"{xdir}/xe.csv")):
        rows.setdefault(int(r["cell"]), set()).add((r["sym"], int(r["sig_ms"])))
    names = {int(k): v["name"] for k, v in json.load(open(f"{xdir}/cells.json"))["cells"].items()}
    rep = []
    say = lambda s: (print(s), rep.append(s))  # noqa: E731
    fmt = lambda d: (f"st {d['stop'][0]} ({d['stop'][1]:+.0f}) · sm {d['small'][0]} ({d['small'][1]:+.0f}) · "  # noqa: E731
                     f"w {d['win'][0]} ({d['win'][1]:+.0f}) · Σ {d['sum']:+.0f}")

    def line(tr, margin=500):
        tr = sorted(tr, key=lambda e: e["t"])
        c = M.curve(tr)
        return dict(lines=M.lines(tr), highs=c[0], gap=c[1], dd=c[2], ddp=100 * c[2] / margin, tr=tr)

    def ldesc(L):
        return f"{fmt(L['lines'])} · hi {L['highs']} · gap {L['gap']:.0f} d · dd {L['dd']:.0f} $ ({L['ddp']:.0f} %)"

    def lotline(es, lot):
        """lot-level lines of lot 2 or lot 3 (the add-on) by its own exit kind."""
        d = {"stop": [0, 0.0], "small": [0, 0.0], "win": [0, 0.0]}
        for e in es:
            if not e.get(f"l{lot}"):
                continue
            n, k = e[f"n{lot}"], e[f"k{lot}"]
            c = "stop" if k == "stop" else ("win" if n > 0 else "small")
            d[c][0] += 1
            d[c][1] += n
        return d

    def lfmt(d):
        return f"st {d['stop'][0]} ({d['stop'][1]:+.0f}) · sm {d['small'][0]} ({d['small'][1]:+.0f}) · w {d['win'][0]} ({d['win'][1]:+.0f}) · Σ {sum(v[1] for v in d.values()):+.0f}"

    base = load("c5n")
    # gates (also in run.sh): g1 / g3 equal to c5n on the population
    for g in ("g1", "g3"):
        t = load(g)
        same = sum(1 for k in base if k in t and (t[k]["t"], t[k]["exit"], round(t[k]["pnl"], 6)) == (base[k]["t"], base[k]["exit"], round(base[k]["pnl"], 6)))
        say(f"GATE {g} vs c5n: identical {same} of {len(base)} (g {len(t)})")
    B = {y: line([e for k, e in base.items() if inm(k, y)]) for y in YEARS}
    for y in YEARS:
        say(f"base c5n {y}: n {B[y]['lines']['n']} · {ldesc(B[y])} | lot 2 {lfmt(lotline(B[y]['tr'], 2))}")

    def vline(v, y, margin):
        t = load(v)
        return line([e for k, e in t.items() if inm(k, y)], margin)

    def null(c, m, y, look_tr, rng):
        fam = "model" if c in MODEL else "eat"
        mm = "a100" if m == "a50" else m
        tabs = [load(f"{mm}c{n}") for n in NULL[fam]]
        R = [k for k in rows.get(c, ()) if k in P and inm(k, y)]
        rest = sum(e["pnl"] for k, e in look_tr.items() if inm(k, y) and k not in set(R))
        vals = np.empty(REPS)
        for i in range(REPS):
            s = rest
            for k in R:
                e = tabs[rng.integers(len(tabs))].get(k)
                if e is None:
                    continue
                s += e["pnl"] - (0.5 * e.get("n3", 0.0) if m == "a50" else 0.0)
            vals[i] = s
        return vals

    rng = np.random.default_rng(953)
    res = {}
    for c in LOOKS:
        for m in ("m0", "m1", "m2", "a50", "a100"):
            v = f"{m}c{c}"
            t = load(v)
            for y in YEARS:
                L = vline(v, y, MARGIN[m])
                r = dict(cell=c, name=names.get(c, str(c)), mode=m, y=y, L=L, rows=len([k for k in rows.get(c, ()) if k in P and inm(k, y)]))
                if m != "m1":
                    nv = null(c, m, y, t, rng)
                    S = L["lines"]["sum"]
                    r["n1"] = (float(nv.mean()), float(np.percentile(nv, 95)), 100 * float((nv < S).mean()))
                    r["ok"] = S > B[y]["lines"]["sum"] and r["n1"][2] >= 95
                bs, bl = B[y]["lines"], L["lines"]
                r["cost_cut"] = bl["stop"][1] > bs["stop"][1] and bl["small"][1] > bs["small"][1]
                r["l2"] = lotline(L["tr"], 2)
                r["l3"] = lotline(L["tr"], 3)
                for extra in ("q1", "l200"):
                    if m in ("m0", "a100"):
                        r[extra] = vline(f"{v}{extra}", y, MARGIN[m])["lines"]["sum"]
                res[(c, m, y)] = r

    def show(r):
        L = r["L"]
        s = f"{r['name']} [{r['cell']}] {r['mode']} {r['y']}: rows {r['rows']} · n {L['lines']['n']} · {ldesc(L)} | Δ base {L['lines']['sum'] - B[r['y']]['lines']['sum']:+.0f}"
        if r["mode"] in SCALE:
            s += f" (same-margin base ×{SCALE[r['mode']]} {SCALE[r['mode']] * B[r['y']]['lines']['sum']:+.0f})"
        if "n1" in r:
            s += f" | N1 mean {r['n1'][0]:+.0f} p95 {r['n1'][1]:+.0f} pct {r['n1'][2]:.0f} | pass {r['ok']}"
        s += f" | lot2 {lfmt(r['l2'])}"
        if r["mode"] in SCALE:
            s += f" | add-on lot {lfmt(r['l3'])}"
        if "q1" in r:
            s += f" | x2q1 Σ {r['q1']:+.0f} · 200 ms Σ {r['l200']:+.0f}"
        say(s)

    say("== all looks (2025 = Aug–Dec, 2026 = Jan–Dec 4) ==")
    for c in LOOKS:
        for m in ("m0", "m1", "m2", "a50", "a100"):
            for y in YEARS:
                show(res[(c, m, y)])
    verdict = {}
    for f, vs in FAM.items():
        say(f"== family {f} ({len(vs)} variants): pick → check ==")
        verdict[f] = []
        for pick, chk in (("2025", "2026"), ("2026", "2025")):
            rk = sorted(vs, key=lambda cm: -(res[(cm[0], cm[1], pick)]["L"]["lines"]["sum"]))
            for i, (c, m) in enumerate(rk[:3]):
                a, b = res[(c, m, pick)], res[(c, m, chk)]
                rank_chk = sorted(vs, key=lambda cm: -(res[(cm[0], cm[1], chk)]["L"]["lines"]["sum"])).index((c, m)) + 1
                say(f"  pick {pick} #{i + 1}: {names.get(c)} [{c}] {m} — {pick} Σ {a['L']['lines']['sum']:+.0f} (base {B[pick]['lines']['sum']:+.0f}, N1 pct {a['n1'][2]:.0f}, pass {a['ok']}) → "
                    f"{chk} Σ {b['L']['lines']['sum']:+.0f} (base {B[chk]['lines']['sum']:+.0f}, N1 pct {b['n1'][2]:.0f}, pass {b['ok']}, rank there {rank_chk})")
                if i == 0:
                    verdict[f].append(dict(pick=pick, cell=c, mode=m, pick_ok=a["ok"], chk_ok=b["ok"]))
        both = [(c, m) for c, m in vs if all(res[(c, m, y)]["ok"] for y in YEARS)]
        anyy = {y: [(c, m) for c, m in vs if res[(c, m, y)]["ok"]] for y in YEARS}
        say(f"  pass both years: {[(names.get(c), m) for c, m in both]} · pass 2025: {len(anyy['2025'])} · pass 2026: {len(anyy['2026'])}")
        cut = [(c, m) for c, m in vs if all(res[(c, m, y)]["cost_cut"] and res[(c, m, y)]["L"]["lines"]["sum"] >= B[y]["lines"]["sum"] - 0.05 * abs(B[y]["lines"]["sum"])
                                             for y in YEARS)]
        say(f"  cost cutters (stops $ and small $ both cut, Σ ≥ base − 5 %, both years): {[(names.get(c), m) for c, m in cut]}")
        verdict[f].append(dict(both=both, cut=cut))
    # lot-level: lot 2 at the fire vs the base limit lot 2 in the setups with a row (m0 only)
    say("== lot 2 at the fire (m0) vs the base limit lot 2, setups with a row (lot level, own exit) ==")
    for c in LOOKS:
        for y in YEARS:
            R = {k for k in rows.get(c, ()) if k in P and inm(k, y)}
            t = load(f"m0c{c}")
            say(f"{names.get(c)} [{c}] {y}: rows {len(R)} | base lot 2 {lfmt(lotline([base[k] for k in R if k in base], 2))} | fire lot 2 {lfmt(lotline([t[k] for k in R if k in t], 2))}"
                f" | lot 1 same setups base Σ {sum(base[k]['n1'] for k in R if k in base):+.0f}")
    # stale fill: x2q 1 vs 0
    say("== stale last-print fill (x2q 1, TK-951 rule) vs first-print-after (x2q 0) ==")
    for m, lot in (("m0", 2), ("a100", 3)):
        for c in LOOKS:
            a, b = load(f"{m}c{c}"), load(f"{m}c{c}q1")
            ks = [k for k in a if k in b and a[k].get(f"l{lot}") and b[k].get(f"l{lot}")]
            dp = [1e4 * (b[k][f"p{lot}"] / a[k][f"p{lot}"] - 1) for k in ks]
            ds = {y: sum(b[k]["pnl"] for k in b if inm(k, y)) - sum(a[k]["pnl"] for k in a if inm(k, y)) for y in YEARS}
            say(f"{m} {names.get(c)} [{c}]: lots {len(ks)} · price differs {sum(1 for x in dp if abs(x) > 1e-9)} · x2q1 sells higher by median {np.median(dp) if dp else 0:+.1f} bps, "
                f"p90 {np.percentile(dp, 90) if dp else 0:+.1f} · ΔΣ (q1 − q0) 2025 {ds['2025']:+.0f} 2026 {ds['2026']:+.0f}")
    for k in [k for k in P if k[0] == "TRADOORUSDT" and P[k]["day"] == "2025-11-29"]:
        for v in ("c5n", "m0c3", "m0c3q1", "a100c3", "a100c3q1"):
            e = load(v).get(k)
            if e:
                say(f"TRADOOR 2025-11-29 {v}: Σ {e['pnl']:+.2f} · lot 2 {e.get('k2')} {e.get('p2')} {e.get('n2', 0):+.2f} · lot 3 {e.get('k3')} {e.get('p3')} {e.get('n3', 0):+.2f}")
    # month tables and trade lists: picks of every family + the best of each family per year
    best = set()
    for f, vs in FAM.items():
        for y in YEARS:
            best.add(max(vs, key=lambda cm: res[(cm[0], cm[1], y)]["L"]["lines"]["sum"]))
    for c, m in sorted(best):
        for y in YEARS:
            L = res[(c, m, y)]["L"]
            with open(f"{outdir}/months-{m}-c{c}-{y}.md", "w") as fo:
                fo.write("\n".join(M.table(B[y]["tr"], L["tr"], "base", f"{m} c{c}")) + "\n")
            with open(f"{outdir}/trades-{m}-c{c}-{y}.csv", "w") as fo:
                fo.write("entry_utc,sym,pnl,out,kind,base_pnl,lot1,lot2,lot2_entry_utc,lot2_px,lot2_kind,lot2_pnl,lot3,lot3_entry_utc,lot3_px,lot3_kind,lot3_pnl\n")
                for e in L["tr"]:
                    b = base.get(e["key"], {})
                    fo.write(f"{utc(e['t'])},{e['sym']},{e['pnl']:.2f},{e['out']},{e['kind']},{b.get('pnl', 0):.2f},{e.get('n1', 0):.2f},{int(e.get('l2', 0))},"
                             f"{utc(e['t2']) if e.get('l2') else ''},{e.get('p2', '')},{e.get('k2', '')},{e.get('n2', 0):.2f},{int(e.get('l3', 0))},"
                             f"{utc(e['t3']) if e.get('l3') else ''},{e.get('p3', '')},{e.get('k3', '')},{e.get('n3', 0):.2f}\n")
    with open(f"{outdir}/months-base-2025.md", "w") as fo:
        fo.write("\n".join(M.table(B["2025"]["tr"], B["2025"]["tr"], "base", "base")) + "\n")
    js = {f"{c}|{m}|{y}": dict(name=r["name"], n=r["L"]["lines"]["n"], lines=r["L"]["lines"], highs=r["L"]["highs"], gap=r["L"]["gap"], dd=r["L"]["dd"],
                               ddp=r["L"]["ddp"], n1=r.get("n1"), ok=r.get("ok"), cost_cut=r["cost_cut"], l2=r["l2"], l3=r["l3"], q1=r.get("q1"), l200=r.get("l200"))
          for (c, m, y), r in res.items()}
    js["base"] = {y: dict(lines=B[y]["lines"], highs=B[y]["highs"], gap=B[y]["gap"], dd=B[y]["dd"]) for y in YEARS}
    js["verdict"] = verdict
    json.dump(js, open(f"{outdir}/results.json", "w"), indent=1, default=str)
    open(f"{outdir}/summary.txt", "w").write("\n".join(rep) + "\n")


if __name__ == "__main__":
    main(*sys.argv[1:5])
