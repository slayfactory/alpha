#!/usr/bin/env python3
"""TK-954 (prereg PS-1230 / L-830): the one engine batch read by the prereg rules. Families: skip (xk 301…306), cut lot 2 (x2c 311…322 trade model,
334…336 stop-coming fire), exit (xx 331…333), eat entry (xe 341, 342), eat lot 2 (x2f 343, 344; 345, 346 = same model without the park, comparator).
ALL trades of a variant count (each window's own days, as TK-943 join.py): a skip frees a slot, new trades are in. Base = c5n, all trades, same months.
Money = net × 5 (500 $ margin, lev 5). Per year: rank the family's cells by Σ on the pick year (model months) → the top cell checked on the other year
(Σ > base AND ≥ p95 of the family's null), both directions.

  python3 analyze.py <batch root /data/tk954> <join.csv> <models outdir> <outdir>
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
OWN = {"y07": ("2025-07-01", "2025-07-31"), "y08": ("2025-08-01", "2025-08-31"), "y09": ("2025-09-01", "2025-09-30"), "y10": ("2025-10-01", "2025-10-31"),
       "y11": ("2025-11-01", "2025-11-30"), "y12": ("2025-12-01", "2025-12-31"), "m01": ("2026-01-01", "2026-01-31"), "m02": ("2026-02-01", "2026-02-28"),
       "m03": ("2026-03-01", "2026-03-31"), "m04": ("2026-04-01", "2026-04-30"), "m05": ("2026-05-01", "2026-05-31"), "m06": ("2026-06-01", "2026-06-30"),
       "wa": ("2026-07-01", "2026-08-25"), "wb": ("2026-08-26", "2026-09-24"), "wc": ("2026-09-25", "2026-11-13"), "n1": ("2026-11-14", "2026-11-24"),
       "fwd": ("2026-11-25", "2026-12-04")}
X = 5.0
REPS = 200
YEARS = ("2025", "2026")
FAM = {"skip": [301, 302, 303, 304, 305, 306], "cut": list(range(311, 323)) + [334, 335, 336], "exit": [331, 332, 333], "eat-entry": [341, 342],
       "eat-lot2": [343, 344]}
NULLC = {"x2f": list(range(401, 421)), "xe": list(range(421, 441)), "xx": list(range(441, 461)), "x2c-fire": list(range(461, 481))}


def ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def day(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).date().isoformat()


def main(root, join, mdir, outdir):
    os.makedirs(outdir, exist_ok=True)
    J = list(csv.DictReader(open(join)))
    P = {(r["sym"], int(r["t"])): r for r in J}
    cache = {}

    def load(v):
        """variant -> {(sym, sig abs ms): trade} — every trade of the variant whose entry falls in its window's own days."""
        if v in cache:
            return cache[v]
        out = {}
        for w in T0:
            b0 = ms(T0[w])
            lo, hi = OWN[w]
            f = f"{root}/{'y25' if w.startswith('y') else 'y26'}/{w}/{v}/short-trades.csv"
            if not os.path.exists(f):
                continue
            for r in csv.DictReader(open(f)):
                e = b0 + int(r["entry_ms"])
                if not lo <= day(e) <= hi:
                    continue
                net = X * float(r["net"])
                k = (r["sym"], b0 + int(r["sig_ms"]))
                tr = dict(t=e, pnl=net, out="stop" if r["kind"] == "stop" else ("win" if net > 0 else "loss"), exit=b0 + int(r["exit_ms"]), kind=r["kind"],
                          sym=r["sym"], d=day(e))
                if k in out:  # two lots of one setup are one trade line (P&L summed; the trade is a stop if any lot stopped)
                    o = out[k]
                    o["pnl"] += net
                    o["out"] = "stop" if "stop" in (o["out"], tr["out"]) else ("win" if o["pnl"] > 0 else "loss")
                    o["exit"] = max(o["exit"], tr["exit"])
                else:
                    out[k] = tr
        cache[v] = out
        return out

    rows = {}
    for r in csv.DictReader(open(f"{root}/x/xe.csv")):
        rows.setdefault(int(r["cell"]), set()).add((r["sym"], int(r["sig_ms"])))
    cells = {int(k): v for k, v in json.load(open(f"{root}/x/cells.json"))["cells"].items()}
    for f in FAM:  # a cell without a model (e.g. 311…313: no stop among touched setups) has no rows and no variant
        FAM[f] = [c for c in FAM[f] if c in cells]
    T = pickle.load(open(f"{mdir}/trade-scores.pkl", "rb"))["res"]
    SF = pickle.load(open(f"{mdir}/stop-fires.pkl", "rb"))
    EF = pickle.load(open(f"{mdir}/eat-fires.pkl", "rb"))
    mm = {}
    for c in range(301, 307):
        mm[c] = set(T[("entry", ("stop", "loss")[(c - 301) // 3])]["th"])
    for c in range(311, 317):
        mm[c] = set(T[("touch", ("stop", "loss")[(c - 311) // 3])]["th"])
    for c in range(317, 323):
        mm[c] = set(T[("entry", ("stop", "loss")[(c - 317) // 3])]["th"])
    for c in (331, 332, 333, 334, 335, 336):
        mm[c] = set(SF["months"])
    for c, k in ((341, ("park", "w2")), (342, ("park", "pt2")), (343, ("park", "w2")), (344, ("park", "pt2")), (345, ("tk950", "w2")), (346, ("tk950", "pt2"))):
        mm[c] = set(EF[k]["months"])
    base = load("c5n")
    x350 = load("x350")
    rep = []
    say = lambda s: (print(s), rep.append(s))  # noqa: E731
    fmt = lambda d: f"st {d['stop'][0]} ({d['stop'][1]:+.0f}) · sm {d['small'][0]} ({d['small'][1]:+.0f}) · w {d['win'][0]} ({d['win'][1]:+.0f}) · Σ {d['sum']:+.0f}"  # noqa: E731
    say(f"base c5n own-day trades {len(base)} · of the 571 join setups {sum(1 for k in P if k in base)} · net != join b_net "
        f"{sum(1 for k, r in P.items() if k in base and abs(base[k]['pnl'] - float(r['b_net'])) > 1e-6)}")

    def line(tr):
        tr = sorted(tr, key=lambda e: e["t"])
        c = M.curve(tr)
        return dict(lines=M.lines(tr), highs=c[0], gap=c[1], dd=c[2], tr=tr)

    def ldesc(L):
        return f"{fmt(L['lines'])} · hi {L['highs']} · gap {L['gap']:.0f} d · dd {L['dd']:.0f} $ ({100 * L['dd'] / 500:.0f} %)"

    def inm(t, y, months):
        return t["d"][:4] == y and t["d"][:7] in months

    def null_vals(c, y, months, rng):
        """the family's null Σ (whole line, same months) — 200 draws."""
        key = cells[c]["key"]
        bkeys = [k for k, t in base.items() if inm(t, y, months)]
        bsum = sum(base[k]["pnl"] for k in bkeys)
        rk = [k for k in rows.get(c, ()) if k in base and inm(base[k], y, months)]
        vals = np.empty(REPS)
        if key in ("xk", "x2c") and c < 330:  # N2: n random setups skipped / cut (their c5n trade removed / replaced by the lot-1-only trade)
            n = len(rk)
            for i in range(REPS):
                pick = [bkeys[j] for j in rng.choice(len(bkeys), min(n, len(bkeys)), replace=False)]
                if key == "xk":
                    vals[i] = bsum - sum(base[k]["pnl"] for k in pick)
                else:
                    vals[i] = bsum - sum(base[k]["pnl"] - x350.get(k, {}).get("pnl", 0.0) for k in pick)
            return vals
        fam = {"xx": "xx", "x2c": "x2c-fire", "x2f": "x2f", "xe": "xe"}[key]
        tabs = [load(f"x{n}") for n in NULLC[fam]]
        keys = [k for k in rows.get(c, ()) if P.get(k) and P[k]["day"][:4] == y and P[k]["day"][:7] in months]
        for i in range(REPS):
            if key == "xe":  # whole stake only in the rowed setups (no trade elsewhere)
                vals[i] = sum(tabs[rng.integers(len(tabs))].get(k, {}).get("pnl", 0.0) for k in keys)
            else:  # base line with the rowed setups replaced by a random-delay trade
                vals[i] = bsum + sum(tabs[rng.integers(len(tabs))].get(k, {}).get("pnl", 0.0) - base.get(k, {}).get("pnl", 0.0) for k in keys)
        return vals

    def look(c, y, rng, write=False):
        months = {m for m in mm[c] if m.startswith(y)}
        t = load(f"x{c}")
        L = line([e for e in t.values() if inm(e, y, months)])
        B = line([e for e in base.values() if inm(e, y, months)])
        nrows = len([k for k in rows.get(c, ()) if P.get(k) and P[k]["day"][:4] == y and P[k]["day"][:7] in months])
        v = null_vals(c, y, months, rng)
        s = L["lines"]["sum"]
        pct = 100 * float((v < s).mean())
        cost = L["lines"]["stop"][1] > B["lines"]["stop"][1] and L["lines"]["small"][1] > B["lines"]["small"][1]
        r = dict(cell=c, y=y, months=sorted(months), rows=nrows, L=L, B=B, null=(float(v.mean()), float(np.percentile(v, 95)), pct),
                 ok=bool(s > B["lines"]["sum"] and pct >= 95 and months), cost=bool(cost and s >= B["lines"]["sum"] - 0.05 * abs(B["lines"]["sum"])))
        lat = []
        for lt in ("l0", "l200"):
            if os.path.isdir(f"{root}/y25/y08/x{c}{lt}"):
                lat.append(line([e for e in load(f"x{c}{lt}").values() if inm(e, y, months)])["lines"]["sum"])
        r["lat"] = lat
        if write:
            tag = f"x{c}"
            with open(f"{outdir}/months-{tag}-{y}.md", "w") as fo:
                fo.write(f"{cells[c]['name']} · {y} · model months {sorted(months)}\n\n" + "\n".join(M.table(B["tr"], L["tr"], "base c5n", tag)) + "\n")
            with open(f"{outdir}/trades-{tag}-{y}.csv", "w") as fo:
                fo.write("entry_utc,sym,pnl_4ms,out,exit_kind,hold_s,in_base\n")
                for e in L["tr"]:
                    fo.write(f"{dt.datetime.fromtimestamp(e['t'] / 1000, dt.timezone.utc):%Y-%m-%d %H:%M:%S.%f},{e['sym']},{e['pnl']:.2f},{e['out']},{e['kind']},"
                             f"{(e['exit'] - e['t']) / 1000:.1f},{int(any(b['t'] == e['t'] and b['sym'] == e['sym'] for b in B['tr']))}\n")
        return r

    def show(r, tag):
        say(f"{tag} x{r['cell']} {cells[r['cell']]['name']} · {r['y']} months {len(r['months'])} rows {r['rows']} | {ldesc(r['L'])} | base {ldesc(r['B'])} | "
            f"Δ {r['L']['lines']['sum'] - r['B']['lines']['sum']:+.0f} | null mean {r['null'][0]:+.0f} p95 {r['null'][1]:+.0f} pct {r['null'][2]:.0f}"
            + (f" | 0/200 ms Σ {' / '.join(f'{x:+.0f}' for x in r['lat'])}" if r["lat"] else "") + f" | pass {r['ok']} | cost cutter {r['cost']}")

    rng = np.random.default_rng(954)
    R = {c: {y: look(c, y, rng) for y in YEARS} for f in FAM.values() for c in f}
    for c in (345, 346):
        R[c] = {y: look(c, y, rng) for y in YEARS}
    verdict = {}
    for fam, cs in FAM.items():
        say(f"== {fam} ==")
        for c in cs:
            for y in YEARS:
                show(R[c][y], "  ")
        res = []
        for pick, chk in (("2025", "2026"), ("2026", "2025")):
            top = max(cs, key=lambda c: R[c][pick]["L"]["lines"]["sum"])  # the prereg rule: rank by Σ
            alt = max(cs, key=lambda c: R[c][pick]["L"]["lines"]["sum"] - R[c][pick]["B"]["lines"]["sum"])  # beside: by Σ − base (months differ by model)
            res.append(R[top][chk]["ok"])
            say(f"  rank on {pick} by Σ → top x{top} → {chk}: pass {R[top][chk]['ok']} · beside: top by Σ − base x{alt} → {chk} pass {R[alt][chk]['ok']}")
            look(alt, pick, rng, write=True)
            look(alt, chk, rng, write=True)
            for y in YEARS:
                look(top, y, rng, write=True)
        cc = [c for c in cs if all(R[c][y]["cost"] for y in YEARS)]
        v = "работает" if all(res) else ("не ясно" if any(res) else "не работает")
        verdict[fam] = dict(v=v, dirs=res, cost_cutters=cc)
        say(f"  VERDICT {fam}: {v} (directions {res}) · cost cutters both years: {cc}")
    say("== park increment on the eat lot-2 timing (same model without the park) ==")
    for c in (343, 345, 344, 346):
        for y in YEARS:
            show(R[c][y], "  ")
    out = {str(c): {y: dict(rows=r["rows"], months=r["months"], lines=r["L"]["lines"], hi=r["L"]["highs"], gap=r["L"]["gap"], dd=r["L"]["dd"],
                            base=r["B"]["lines"], bhi=r["B"]["highs"], bgap=r["B"]["gap"], bdd=r["B"]["dd"], null=r["null"], ok=r["ok"], cost=r["cost"], lat=r["lat"])
                    for y, r in v.items()} for c, v in R.items()}
    json.dump(dict(cells=out, verdict=verdict), open(f"{outdir}/summary.json", "w"), indent=1, default=float)
    open(f"{outdir}/report.txt", "w").write("\n".join(rep) + "\n")


if __name__ == "__main__":
    main(*sys.argv[1:5])
