#!/usr/bin/env python3
"""TK-951 (prereg PS-…): the external entry / exit times for the engine keys `xe` / `xx` — one file `P42_XE` (cell,sym,sig_ms,t_ms; epoch ms; t = the decision
moment, the engine adds its `lat`). Setups = TK-943 join.csv (K5N), frames / eat times = TK-950 (`/data/tk950/out/f3*`), fires = TK-950 `m3/fires.pkl`.

Cells:   1 base entry (b_entry − 4: the base first-lot moment, engine-equality gate)       2 touch (the k5n2 touch part's trigger = t_entry − 4)
         3 model a·w2 (eat within 2 s), 4 model a·pt2 (trader point label) — q 2 %, walk-forward W (TK-950 fires, unchanged)
         11…61 eat triggers (TK-950 amendment 1, 51 cells, thresholds from 2025, same order as rules3.cells())
         101…120 causal null for the model family: b_entry + d_k, d_k = the 20 quantiles (2,5 … 97,5 %) of the model fires' waits (b_entry → fire), every setup
         121…140 the same for the eat family (waits of all 51 cells' fires)
         201…205 exit «the wall holds»: arrival at L + H s, H = 1 / 2 / 5 / 10 / 30, when the density at L is not eaten (≤ 10 % of peak, TK-950 a) by then
Also writes cells.json (cell → name, family) and chft-fill.csv (TK-950 replay fill at τ + 4 ms for the model / eat / touch rows — price diagnostics).

  python3 export.py <frames prefix> <join.csv> <fires.pkl> <outdir> [jobs]
"""
import csv
import json
import os
import sys
from multiprocessing import Pool

import numpy as np

sys.path.insert(0, "/data/tk950/code")
import model3 as M3  # noqa: E402
import rules3 as R3  # noqa: E402

G = M3.G
LAT = 4
HS = (1, 2, 5, 10, 30)


def main(prefix, join, fires_pkl, outdir, jobs=6):
    import pickle
    os.makedirs(outdir, exist_ok=True)
    M3.load(prefix, join)
    S, info, tau = G["S"], G["info"], G["tau"]
    J = list(csv.DictReader(open(join)))
    assert len(J) == len(S)
    sig = [int(r["t"]) for r in J]
    rows, names, chft = [], {}, []

    def add(cell, si, t, name, fam, j=None):
        rows.append((cell, S[si]["sym"], sig[si], int(t)))
        names.setdefault(cell, dict(name=name, fam=fam))
        if j is not None:
            f = G["fill"](j, int(t) + LAT)
            chft.append((cell, S[si]["sym"], sig[si], int(t), "" if f is None else f"{f:.10g}"))

    for si, s in enumerate(S):
        add(1, si, s["b_entry"] - LAT, "base entry", "gate")
        if s["tf"]:
            add(2, si, s["p_entry"] - LAT, "touch", "touch", s["jf"])
    # model fires (TK-950 m3, W, q 2 %)
    F = dict(pickle.load(open(fires_pkl, "rb")))
    waits_m = []
    for cell, lab in ((3, "w2"), (4, "pt2")):
        fq = F[("a", lab)]["W"][2]
        for si, r in fq.items():
            add(cell, si, tau[r], f"model a {lab} W q2", "model", int(G["ev"][r]))
            waits_m.append(tau[r] - S[si]["b_entry"])
    # eat triggers — rules3 logic (thresholds from 2025)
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
        SE = dict(p.map(R3.series, need, chunksize=8))
    FT = {j: R3.feats(SE[j], info[j]["normL"]) for j in need}
    mx = {f"{m}{w}": [] for m in ("rp", "ru") for w in R3.WS}
    for si, sg in segs.items():
        if S[si]["yr"] != "2025":
            continue
        for k in mx:
            v = 0.0
            for j, lo, hi in sg:
                d = FT[j]
                sel = (d["t"] >= lo) & (d["t"] <= hi) & d["big"]
                if sel.any():
                    v = max(v, float(d[k][sel].max()))
            mx[k].append(v)
    TH = {k: {p: float(np.percentile(v, p)) for p in R3.PS} for k, v in mx.items()}
    g = TH["rp0.5"][50]

    def trigger(kind, c, d):
        base = d["big"]
        if kind == "partial":
            return base & d["v10"] & (d["eat"] >= c["x"] / 100)
        if kind == "speed":
            return base & (d[f"{c['m']}{c['w']}"] >= max(TH[f"{c['m']}{c['w']}"][c["p"]], 1e-12))
        r = base & (d["ra"] >= max(g, 1e-12)) & (d["ra"] >= c["k"] * np.maximum(d["rb"], R3.FLOOR))
        if c["x"]:
            r &= d["eat"] >= c["x"] / 100
        return r
    waits_e = []
    for ci, (fam, name, c) in enumerate(R3.cells()):
        cell = 11 + ci
        for si, sg in segs.items():
            for j, lo, hi in sg:
                d = FT[j]
                ok = trigger(fam, c, d) & (d["t"] >= lo) & (d["t"] <= hi)
                if ok.any():
                    t0 = int(d["t"][np.argmax(ok)])
                    add(cell, si, t0, f"{fam} {name}", "eat", j)
                    waits_e.append(t0 - S[si]["b_entry"])
                    break
    # causal nulls: a delay from the family's wait quantiles, the same for every setup (no look at the setup's future)
    qs = np.arange(2.5, 100, 5.0)
    grids = {}
    for base_cell, fam, w in ((101, "null-model", waits_m), (121, "null-eat", waits_e)):
        dk = np.percentile(np.array(w, float), qs).round().astype(np.int64)
        grids[fam] = dk.tolist()
        for k, d in enumerate(dk):
            for si, s in enumerate(S):
                add(base_cell + k, si, s["b_entry"] + int(d), f"{fam} q{qs[k]:.1f} d {d / 1000:.1f} s", fam)
    # exits: the wall holds H s after arrival (touched setups with a touch window)
    for hk, H in enumerate(HS):
        for si, s in enumerate(S):
            j = s["jf"]
            if not s["tf"] or j is None or info[j].get("arr") is None:
                continue
            arr, te = info[j]["arr"], info[j]["t_eat10"]
            due = arr + H * 1000
            if te is None or te > due:
                add(201 + hk, si, due, f"exit wall holds {H} s", "exit")
    with open(f"{outdir}/xe.csv", "w") as fo:
        fo.write("cell,sym,sig_ms,t_ms\n")
        for r in rows:
            fo.write("%d,%s,%d,%d\n" % r)
    with open(f"{outdir}/chft-fill.csv", "w") as fo:
        fo.write("cell,sym,sig_ms,t_ms,chft_fill\n")
        for r in chft:
            fo.write("%d,%s,%d,%d,%s\n" % r)
    json.dump(dict(cells={str(k): v for k, v in sorted(names.items())}, thresholds=TH, accel_g=g, null_grids_ms=grids), open(f"{outdir}/cells.json", "w"), indent=1)
    cnt = {}
    for r in rows:
        cnt[r[0]] = cnt.get(r[0], 0) + 1
    print(f"rows {len(rows)} · cells {len(cnt)} · model w2 {cnt.get(3)} pt2 {cnt.get(4)} · touch {cnt.get(2)} · eat cells with fires {sum(1 for c in cnt if 11 <= c <= 61)} · "
          f"exit rows {[cnt.get(201 + k, 0) for k in range(len(HS))]} · null grid model s {[round(x / 1000, 1) for x in grids['null-model']]} · "
          f"eat s {[round(x / 1000, 1) for x in grids['null-eat']]}")


if __name__ == "__main__":
    main(*sys.argv[1:5], int(sys.argv[5]) if len(sys.argv) > 5 else 6)
