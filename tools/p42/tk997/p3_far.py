#!/usr/bin/env python3
"""TK-997 count 3 (PS-1365 § 3): far take (stop 2,5 %, take x 2) only on «busy coin» setups, on the STORED cells of TK-985 part 3. No run.

  python3 p3_far.py /data/tk985/out/p3 /data/tk990/out /data/tk997/p3.json      (srv, system python3)

Mark = TK-990 E3: nc24 (`e_nc24` of paths-*.jsonl) >= the pooled median of block T, taken as stored; rows joined by (coin, entry ± 60 s). Cells: base x_e25_cn / k5n_e25, far cn_s2p5_m2 / k5_s2p5_m2; first-come rows (fc = 1).
Money: engine pnl / 25 = % of the deposit (position = deposit); pp a month = Σ % / months of the period (2025 = Aug–Dec 153 d, 2026 = Jan–Nov 317 d, 30,44 d a month).
Twin: the mark labels permuted across setups (same number of marked setups), 1 000 draws, seed 11.
"""
import csv
import json
import sys
from collections import Counter, defaultdict

import numpy as np

CELLS = {"K0N": ("x_e25_cn", "cn_s2p5_m2"), "K5N": ("k5n_e25", "k5_s2p5_m2")}
STORED = {("K0N", "2025"): (3.05, 4.43), ("K0N", "2026"): (3.25, 3.41), ("K5N", "2025"): (3.85, 4.49), ("K5N", "2026"): (3.90, 4.29)}
DAYS = {"2025": 153.0, "2026": 317.0}
MON = 30.44
CLS = ("stop", "small", "win")


def yr(day):
    return "2025" if day < "2026" else "2026"


def main(rows_dir, k_dir, outp):
    P = [json.loads(ln) for f in ("paths-0.jsonl", "paths-1.jsonl") for ln in open(f"{k_dir}/{f}")]
    T = [r for r in P if r["block"] == "T" and r.get("e_nc24") is not None]
    med = float(np.median([r["e_nc24"] for r in T]))
    print(f"E3 cut: pooled median of block T nc24 = {med:.0f} over {len(T)} rows with the feature (of {sum(1 for r in P if r['block'] == 'T')} block T rows)")
    bysym = defaultdict(list)
    for r in P:
        bysym[r["sym"]].append(r)
    cache = {}

    def mark(sym, ent):
        best, bd = None, 61000
        for r in bysym.get(sym, []):
            d = abs(r["te"] - ent)
            if d < bd:
                best, bd = r, d
        if best is None or best["block"] != "T" or best.get("e_nc24") is None:
            return "nomark"
        return "marked" if best["e_nc24"] >= med else "unmarked"

    out = {}
    for line, (bc, fc_) in CELLS.items():
        rows = {}
        for tag, c in (("base", bc), ("far", fc_)):
            rr = []
            for r in csv.DictReader(open(f"{rows_dir}/rows-{c}.csv", encoding="utf-8")):
                rr.append(dict(sym=r["sym"], ent=int(r["ent"]), day=r["day"], pnl=float(r["pnl"]), cl=r["cl"], fc=r["fc"] == "1"))
            rows[tag] = rr
        # setup ids: single link within 60 s per coin across both cells
        allr = [(r["sym"], r["ent"], tag, i) for tag in rows for i, r in enumerate(rows[tag])]
        allr.sort()
        sid, cur, last = {}, -1, None
        for sym, ent, tag, i in allr:
            if last is None or sym != last[0] or ent - last[1] > 60000:
                cur += 1
            sid[(tag, i)] = cur
            last = (sym, ent)
        mk = {}
        for tag in rows:
            for i, r in enumerate(rows[tag]):
                r["sid"] = sid[(tag, i)]
                if r["sid"] not in mk:
                    mk[r["sid"]] = mark(r["sym"], r["ent"])
        sids = sorted(mk)
        lab = np.array([mk[s] for s in sids])
        print(f"{line}: setups {len(sids)} · marked {int((lab == 'marked').sum())} · unmarked {int((lab == 'unmarked').sum())} · no mark {int((lab == 'nomark').sum())}")
        for y in ("2025", "2026"):
            mo = DAYS[y] / MON
            res = {}
            for tag in rows:
                R = [r for r in rows[tag] if r["fc"] and yr(r["day"]) == y]
                res[tag] = R
            gate = {t: sum(r["pnl"] for r in res[t]) / 25.0 / mo for t in res}
            st = STORED[(line, y)]
            print(f" {line} {y}: gate base {gate['base']:+.2f} (stored {st[0]:+.2f}) far {gate['far']:+.2f} (stored {st[1]:+.2f}); Δ_all {gate['far'] - gate['base']:+.2f} (stored {st[1] - st[0]:+.2f}); fc rows base {len(res['base'])} far {len(res['far'])}")
            d = {}
            for g in ("marked", "unmarked", "nomark"):
                cells = {}
                for t in res:
                    S = [r for r in res[t] if mk[r["sid"]] == g]
                    cells[t] = dict(n=len(S), pp=sum(r["pnl"] for r in S) / 25.0 / mo, lines={c: (sum(1 for r in S if r["cl"] == c), sum(r["pnl"] for r in S if r["cl"] == c) / 25.0) for c in CLS})
                d[g] = cells
                print(f"   {g:8s}: base n {cells['base']['n']} {cells['base']['pp']:+.2f} pp | far n {cells['far']['n']} {cells['far']['pp']:+.2f} pp | Δ {cells['far']['pp'] - cells['base']['pp']:+.2f} pp | "
                      + " ; ".join(f"{c}: base {cells['base']['lines'][c][0]} {cells['base']['lines'][c][1]:+.2f} % far {cells['far']['lines'][c][0]} {cells['far']['lines'][c][1]:+.2f} %" for c in CLS))
            # twin: permute the labels across setups, keep the number of marked
            rng = np.random.default_rng(11)
            idx = {s: i for i, s in enumerate(sids)}
            nm = int((lab == "marked").sum())
            sb = np.array([idx[r["sid"]] for r in res["base"]])
            sf = np.array([idx[r["sid"]] for r in res["far"]])
            pb = np.array([r["pnl"] for r in res["base"]]) / 25.0 / mo
            pf = np.array([r["pnl"] for r in res["far"]]) / 25.0 / mo
            real = (pf[lab[sf] == "marked"].sum() - pb[lab[sb] == "marked"].sum())
            tw = []
            elig = np.flatnonzero(lab != "nomark")
            for _ in range(1000):
                flag = np.zeros(len(sids), bool)
                flag[rng.choice(elig, size=nm, replace=False)] = True
                tw.append(pf[flag[sf]].sum() - pb[flag[sb]].sum())
            tw = np.array(tw)
            print(f"   twin (labels permuted, {nm} marked setups of {len(elig)}): real Δ_marked {real:+.2f} pp | twin mean {tw.mean():+.2f} sd {tw.std():.2f} | share twin ≥ real {np.mean(tw >= real) * 100:.1f} %")
            out[f"{line}|{y}"] = dict(gate=gate, groups=d, real=float(real), twin_mean=float(tw.mean()), twin_ge=float(np.mean(tw >= real)))
    json.dump(out, open(outp, "w"))


if __name__ == "__main__":
    main(*sys.argv[1:4])
