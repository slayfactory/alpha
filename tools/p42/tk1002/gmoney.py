#!/usr/bin/env python3
"""TK-1002 gate G-money (beside G-fire): the model's price of an exit at the 61st second against the engine's own `sb` rows, per trade, old windows, K0N, from the no-rule twin rows.
  python3 -I gmoney.py <tape dir> <out.txt>        (srv; model.py on the path). Twin pairs: S1 x_e25_cn_sk vs x_e25_cn; S2 cn_s10p0_m1_sk vs cn_s10p0_m1; S3 cn_s10p0_m2_sk vs cn_s10p0_m2. % of the deposit."""
import json
import sys

import numpy as np

sys.path.insert(0, "/data/tk1002/code")
import model as MD  # noqa: E402

R, K, Cn = MD.R, MD.K, MD.Cn
tape, outp = sys.argv[1:3]
metas = {m["id"]: m for m in (json.loads(ln) for ln in open(f"{tape}/meta.jsonl", encoding="utf-8"))}
ctxs = Cn.Ctxs(tape)
out = []
for sh, (rule, off) in {"S1": ("x_e25_cn_sk", "x_e25_cn"), "S2": ("cn_s10p0_m1_sk", "cn_s10p0_m1"), "S3": ("cn_s10p0_m2_sk", "cn_s10p0_m2")}.items():
    eng = {f"{r['sym']}-{r['sig']}": r for r in R.T.load_cell(R.ROOT_OLD, rule, R.OLD_W) if r["kind"] == "sb" and r["day"] <= "2026-11-24"}
    rows = [r for r in R.T.load_cell(R.ROOT_OLD, off, R.OLD_W) if r["day"] <= "2026-11-24"]
    d, n_miss = [], 0
    for r in rows:
        r.update(id=f"{r['sym']}-{r['sig']}")
        if r["id"] not in eng:
            continue
        tm = metas.get(r["id"])
        if tm is None or not tm.get("n"):
            n_miss += 1
            continue
        st = K.read_setups(R.ROOT_OLD, r["w"], off, R.T.ms_of(R.T.WINDOWS[r["w"]][0]))[(r["sym"], int(r["level"]), int(r["sig"]))]
        t = K.Trade(MD.meta_of(r, tm), st, tape)
        x = MD.reprice(t, ctxs, "S2")
        if x is None:
            n_miss += 1
            continue
        d.append((eng[r["id"]]["pnl"] / 25.0, x["base"] + x["no"], r["id"]))
    e, m = np.array([a for a, _, _ in d]), np.array([b for _, b, _ in d])
    big = sorted(d, key=lambda z: -abs(z[0] - z[1]))[:2]
    out.append(f"{sh}: engine sb exits {len(eng)}, compared {len(d)} (no tape / no counterfactual {n_miss}); Σ engine {e.sum():+.2f} % · Σ model {m.sum():+.2f} % · Σ diff {m.sum() - e.sum():+.3f} % · mean |diff| {np.abs(e - m).mean():.4f} % · max |diff| {np.abs(e - m).max():.3f} % · worst: " + "; ".join(f"{i} {a:+.3f} vs {b:+.3f}" for a, b, i in big))
open(outp, "w").write("\n".join(out) + "\n")
print("\n".join(out))
