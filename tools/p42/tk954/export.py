#!/usr/bin/env python3
"""TK-954: the rows of the one engine batch (file `P42_XE`: cell,sym,sig_ms,t_ms; epoch ms; t = the decision moment, the engine adds `lat`) and its
variants file. Setups = TK-943 join.csv (K5N, 571); scores / fires = `models.py` outputs (walk-forward, out-of-sample only).

Cells (all on the base c5n = K5N two lots, unless said):
  301…306  xk  skip the base trade: trade model at the base entry, label stop / loss × top q 5 / 10 / 20 % (θ_q of the month's model)      t = b_entry − 4
  311…316  x2c cut lot 2: trade model at the TOUCH (label stop / loss × q 5 / 10 / 20)                                                    t = touch trigger − 4
  317…322  x2c cut lot 2: trade model at the base entry (stop / loss × q)                                                                  t = b_entry − 4
  331…333  xx  exit all lots: «stop coming» frame model, first fire q 2 / 5 / 10 %                                                         t = fire τ
  334…336  x2c cut lot 2 at the same fire                                                                                                   t = fire τ
  341, 342 xe  whole stake at the park eat-model fire (a·w2, a·pt2; q 2 %, features TK-950 + park)  (K1 = one lot, as TK-951)               t = fire τ
  343, 344 x2f lot 2 at the park eat-model fire (w2, pt2)                                                                                   t = fire τ
  345, 346 x2f lot 2 at the TK-950-features eat-model fire (w2, pt2) — the same models without the park (the park's increment)
  350      x2c cut lot 2 in every setup (lot-1-only world; per-setup lot-2 contribution for the random-subset null)
  401…420  x2f null: lot 2 at b_entry + d_k in every setup, d_k = the 20 quantiles (2,5 … 97,5 %) of the park fires' waits (b_entry → fire)
  421…440  xe  null: the whole stake at b_entry + d_k (same grid)
  441…460  xx  null: exit at b_entry + e_k in every setup, e_k = the 20 quantiles of the stop-model fires' delays (q 5 %)
  461…480  x2c null: lot 2 cut at b_entry + e_k (same grid)

  python3 export.py <join.csv> <models outdir> <outdir>
"""
import csv
import json
import os
import pickle
import sys

import numpy as np

C5N = "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5 fa=h3n fo=hi fv=0.5 fu=1"
K1 = C5N.replace("e2=0.05", "e2=0")
LAT = 4
QB = (5, 10, 20)


def main(join, mdir, outdir):
    os.makedirs(outdir, exist_ok=True)
    J = list(csv.DictReader(open(join)))
    sig = [int(r["t"]) for r in J]
    sym = [r["sym"] for r in J]
    bent = [int(r["b_entry"]) for r in J]
    mo = [r["day"][:7] for r in J]
    rows, names = [], {}

    def add(cell, si, t, name, fam, key):
        rows.append((cell, sym[si], sig[si], int(t)))
        names.setdefault(cell, dict(name=name, fam=fam, key=key))

    T = pickle.load(open(f"{mdir}/trade-scores.pkl", "rb"))["res"]
    for (moment, lab), r in T.items():
        p, th = r["p"], r["th"]
        for qi, q in enumerate(QB):
            for si in range(len(J)):
                m = mo[si]
                if m not in th or not np.isfinite(p[si]) or p[si] < th[m][q]:
                    continue
                if moment == "entry":
                    add(301 + 3 * ("stop", "loss").index(lab) + qi, si, bent[si] - LAT, f"skip · trade model at entry · {lab} · top {q} %", "skip", "xk")
                    add(317 + 3 * ("stop", "loss").index(lab) + qi, si, bent[si] - LAT, f"cut lot 2 · trade model at entry · {lab} · top {q} %", "cut", "x2c")
                elif J[si]["t_fill"] == "1":
                    add(311 + 3 * ("stop", "loss").index(lab) + qi, si, int(J[si]["t_entry"]) - LAT, f"cut lot 2 · trade model at the touch · {lab} · top {q} %", "cut", "x2c")
    SF = pickle.load(open(f"{mdir}/stop-fires.pkl", "rb"))
    delays = []
    for qi, q in enumerate((2, 5, 10)):
        for si, t in SF[q].items():
            add(331 + qi, si, t, f"exit · stop-coming model · q {q} %", "exit", "xx")
            add(334 + qi, si, t, f"cut lot 2 · stop-coming model · q {q} %", "cut", "x2c")
            if q == 5:
                delays.append(t - bent[si])
    EF = pickle.load(open(f"{mdir}/eat-fires.pkl", "rb"))
    waits = []
    for fs, lab, cx, cf in (("park", "w2", 341, 343), ("park", "pt2", 342, 344), ("tk950", "w2", None, 345), ("tk950", "pt2", None, 346)):
        for si, t in EF[(fs, lab)][2].items():
            if cx:
                add(cx, si, t, f"entry (whole stake) · eat model {fs} · a {lab} · q 2 %", "eat-entry", "xe")
                waits.append(t - bent[si])
            add(cf, si, t, f"lot 2 at fire · eat model {fs} · a {lab} · q 2 %", "eat-lot2", "x2f")
    for si in range(len(J)):
        add(350, si, bent[si] - LAT, "cut lot 2 · every setup", "cut-all", "x2c")
    qs = np.arange(2.5, 100, 5.0)
    dk = np.percentile(np.array(waits, float), qs).round().astype(np.int64)
    ek = np.percentile(np.array(delays, float), qs).round().astype(np.int64)
    for k in range(20):
        for si in range(len(J)):
            add(401 + k, si, bent[si] + int(dk[k]), f"null lot 2 at b_entry + {dk[k] / 1000:.1f} s", "null-eat-lot2", "x2f")
            add(421 + k, si, bent[si] + int(dk[k]), f"null entry at b_entry + {dk[k] / 1000:.1f} s", "null-eat-entry", "xe")
            add(441 + k, si, bent[si] + int(ek[k]), f"null exit at b_entry + {ek[k] / 1000:.1f} s", "null-exit", "xx")
            add(461 + k, si, bent[si] + int(ek[k]), f"null cut lot 2 at b_entry + {ek[k] / 1000:.1f} s", "null-cut", "x2c")
    with open(f"{outdir}/xe.csv", "w") as fo:
        fo.write("cell,sym,sig_ms,t_ms\n")
        for r in rows:
            fo.write("%d,%s,%d,%d\n" % r)
    var = [f"c5n {C5N}", f"k5n1 {K1}"]
    for c, v in sorted(names.items()):
        base = K1 if v["key"] == "xe" else C5N
        var.append(f"x{c} {base} {v['key']}={c}")
        if c in (341, 342, 343, 344):
            for lat in (0, 200):
                var.append(f"x{c}l{lat} {base} {v['key']}={c} lat={lat}")
    open(f"{outdir}/cells.txt", "w").write("\n".join(var) + "\n")
    json.dump(dict(cells={str(k): v for k, v in sorted(names.items())}, null_wait_ms=dk.tolist(), null_exit_ms=ek.tolist()), open(f"{outdir}/cells.json", "w"), indent=1)
    cnt = {}
    for r in rows:
        cnt[r[0]] = cnt.get(r[0], 0) + 1
    print(f"rows {len(rows)} · cells {len(cnt)} · variants {len(var)}")
    for c in sorted(cnt):
        if c < 400:
            print(f"  {c} {names[c]['name']}: {cnt[c]}")
    print(f"  null waits s {[round(x / 1000, 1) for x in dk]} · exit delays s {[round(x / 1000, 1) for x in ek]}")


if __name__ == "__main__":
    main(*sys.argv[1:4])
