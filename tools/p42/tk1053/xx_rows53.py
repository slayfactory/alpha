#!/usr/bin/env python3
"""TK-1053 (protocol v2) producer: the `xx` rows (engine key, file `P42_XE`) and the cell lines of the 35 engine cells + gate cells, plus the timing-null draws N3t-S.

Cells (protocol section 5; FAR(s) = `fp=<s> fza=-1 fzf=-1 fzs=6 fzt=1440`):
  H0   h0_10 / h0_20 / h0_33         FAR(s) fz=0                      no take (the structure price at the share)
  S    s<fp>k<k>  k 4 5 6 8          FAR(s) fz=0 xx=31..34            market take at the +kR touch (R 2,5 % of the lot-0 fill: 10 / 12,5 / 15 / 20 %)
  K    k<fp>n<N>  N 20 25 30 40      FAR(s) fz=<N x 1000>             resting maker take at N NATR below the fill (filled strictly through)
  T    t10n<N>                       FAR(10) fz=0 xx=35..38           market at the first print <= fill x (1 - N x NATR %) (the twin of K, share 10)
  C    c1 (SMA20 hold, his rule) c2 (trail)   FAR(10) fz=0 xx=39,40   rows of the TK-1045 cells 18 (F1n) / 20 (F2n), k 6
  P    p10k6 / p10h0                 FAR(10) fz=0 xx=41,42            A-pre rows of `apre_rows53.py` (min(+6R touch, next first-come base entry) / next entry only)
  gates g0_empty (xx=900, no rows), g0_f3n (fp 50 fz=0 + the TK-1045 rows of cell 21: replay of the stored F3n)
Null N3t-S (headline H1 = s10k6): ids 1001..1400, share 10, each touched setup (pool row with a +6R touch inside 24 h of the fill) gets the time-since-fill of another touched setup (a permutation),
cut at the 14.11.2026 isolation line; the 6 % stop and the 24 h cap stay. Batches of 200 (xe_n3t_<i>.csv + cells_n3t_<i>.txt) and touched_keys.json (the touched setups for the per-touch statistic).

  srv: PYTHONPATH=/data/tk985/code-s1b-a3:/data/tk1045/code:/data/tk1053/code /data/tk592/venv/bin/python xx_rows53.py <out dir>
"""
import csv
import json
import os
import sys

import numpy as np

import apre_rows53 as AP
import btc_xx as B
import common45 as K
import mfe_mae53 as M

CAP = AP.CAP
SHARES = (10, 20, 33)
KS = (4, 5, 6, 8)
NS = (20, 25, 30, 40)
S_ID = {4: 31, 5: 32, 6: 33, 8: 34}
T_ID = {20: 35, 25: 36, 30: 37, 40: 38}
H383_XE = "/data/tk1045/out/h383/xe_h383.csv"


def far(s):
    return f"fp={s} fza=-1 fzf=-1 fzs=6 fzt=1440"


def cell_lines(bl):
    """name -> line, in the batch order of the run: a (gates, H0, S k4 k5), b (S k6 k8, P, C, T), c (K)."""
    a = [("g0_empty", f"{bl} xx=900"), ("g0_f3n", f"{bl} fp=50 fz=0 fza=-1 fzf=-1 fzs=6 fzt=1440 xx=21")]
    a += [(f"h0_{s}", f"{bl} {far(s)} fz=0") for s in SHARES]
    a += [(f"s{s}k{k}", f"{bl} {far(s)} fz=0 xx={S_ID[k]}") for k in (4, 5) for s in SHARES]
    b = [(f"s{s}k{k}", f"{bl} {far(s)} fz=0 xx={S_ID[k]}") for k in (6, 8) for s in SHARES]
    b += [("p10k6", f"{bl} {far(10)} fz=0 xx=41"), ("p10h0", f"{bl} {far(10)} fz=0 xx=42"), ("c1", f"{bl} {far(10)} fz=0 xx=39"), ("c2", f"{bl} {far(10)} fz=0 xx=40")]
    b += [(f"t10n{n}", f"{bl} {far(10)} fz=0 xx={T_ID[n]}") for n in NS]
    c = [(f"k{s}n{n}", f"{bl} {far(s)} fz={n * 1000}") for n in NS for s in SHARES]
    return dict(a=a, b=b, c=c)


def touch_ms(tt, pp, a, lo):
    """decision moment of a touch: the first print <= lo inside [a, a + 24 h] (as common45.post_touch); None when none."""
    i0 = int(np.searchsorted(tt, a, "left"))
    i1 = int(np.searchsorted(tt, a + CAP, "right"))
    if i1 <= i0:
        return None
    m = pp[i0:i1] <= lo
    return int(tt[i0 + int(np.argmax(m))]) if m.any() else None


def main(out):
    os.makedirs(out, exist_ok=True)
    pool = K.pool()
    nat = {}
    for w in K.WINS:
        nat[w] = M.natr_of_window(w)
    nxts = AP.next_entries(pool)
    touch = {k: [] for k in KS}                       # per pool index: touch ms by k
    tN = {n: [] for n in NS}
    for r in pool:
        a, e = r["ent"], r["ent_px"]
        tt, pp, _v, _b, _o = K.STORES[r["per"]].span(r["sym"], a, a + CAP)
        for k in KS:
            touch[k].append(touch_ms(tt, pp, a, e * (1 - k * K.R_PCT / 100.0)) if len(tt) else None)
        key = (r["sym"], str(r["level"]), str(int(r["sig"]) - K.T.ms_of(K.T.WINDOWS[r["w"]][0])))
        nt = nat[r["w"]].get(key)
        for n in NS:
            lv = n * nt / 100.0 if nt else None
            tN[n].append(touch_ms(tt, pp, a, e * (1 - lv)) if (len(tt) and lv is not None and lv < 0.95) else None)
    # P rows (A-pre): same producer as the pre-count
    t6 = {(r["sym"], r["sig"]): touch[6][i] for i, r in enumerate(pool) if touch[6][i] is not None}
    prow = AP.rows_for(pool, nxts, t6)
    # C rows and the replay rows: the TK-1045 cells 18 (F1n = SMA20 hold) / 20 (F2n trail) -> ids 39 / 40; cell 21 (F3n) as is for the replay gate
    old = list(csv.DictReader(open(H383_XE)))
    with open(f"{out}/xe53.csv", "w") as f:
        f.write("cell,sym,sig_ms,t_ms\n")
        for k in KS:
            for r, t in zip(pool, touch[k]):
                if t is not None:
                    f.write(f"{S_ID[k]},{r['sym']},{r['sig']},{t}\n")
        for n in NS:
            for r, t in zip(pool, tN[n]):
                if t is not None:
                    f.write(f"{T_ID[n]},{r['sym']},{r['sig']},{t}\n")
        for x in old:
            if x["cell"] in ("18", "20", "21"):
                cid = {"18": 39, "20": 40, "21": 21}[x["cell"]]
                f.write(f"{cid},{x['sym']},{x['sig_ms']},{x['t_ms']}\n")
        for c, sym, sig, t in prow:
            f.write(f"{c},{sym},{sig},{t}\n")
    bl = B.base_line()
    for batch, lst in cell_lines(bl).items():
        open(f"{out}/cells_{batch}.txt", "w").write(f"x_e25_cn {bl}\n" + "".join(f"{n} {ln}\n" for n, ln in lst))
    # null draws N3t-S for H1 (k 6, share 10)
    idx = [i for i in range(len(pool)) if touch[6][i] is not None]
    dt = np.array([touch[6][i] - pool[i]["ent"] for i in idx])
    json.dump([[pool[i]["sym"], pool[i]["sig"]] for i in idx], open(f"{out}/touched_keys.json", "w"))
    rng = np.random.default_rng(1053384)
    for part in range(2):
        rows, lines = [], [f"x_e25_cn {bl}"]
        for c in range(1001 + 200 * part, 1201 + 200 * part):
            perm = rng.permutation(len(idx))
            for j, i in enumerate(idx):
                t = pool[i]["ent"] + int(dt[perm[j]])
                if t < pool[i]["ent"] + CAP and t < K.T.LAST_MS:
                    rows.append(f"{c},{pool[i]['sym']},{pool[i]['sig']},{t}")
            lines.append(f"n3t_{c} {bl} {far(10)} fz=0 xx={c}")
        open(f"{out}/xe_n3t_{part}.csv", "w").write("cell,sym,sig_ms,t_ms\n" + "\n".join(rows) + "\n")
        open(f"{out}/cells_n3t_{part}.txt", "w").write("\n".join(lines) + "\n")
    info = dict(pool=len(pool), touched_k6=len(idx), fc_touched_k6=sum(1 for i in idx if pool[i]["fc"]),
                touches={f"k{k}": sum(1 for t in touch[k] if t is not None) for k in KS}, touches_N={f"N{n}": sum(1 for t in tN[n] if t is not None) for n in NS},
                fc_touches={f"k{k}": sum(1 for i, t in enumerate(touch[k]) if t is not None and pool[i]["fc"]) for k in KS},
                fc_touches_N={f"N{n}": sum(1 for i, t in enumerate(tN[n]) if t is not None and pool[i]["fc"]) for n in NS},
                p_rows={"41": sum(1 for x in prow if x[0] == 41), "42": sum(1 for x in prow if x[0] == 42)},
                dt_hours_p10_p50_p90=[round(float(v) / K.HOUR, 2) for v in np.percentile(dt, [10, 50, 90])],
                cells={b: len(v) for b, v in cell_lines(bl).items()})
    json.dump(info, open(f"{out}/producer_info.json", "w"), indent=1)
    print(json.dumps(info))
    # k 4 / k 6 touch moments against TK-1045 `paths_h383.json` (gate G0-d) and the k 6 rows against cell 21
    paths = json.load(open("/data/tk1045/out/h383/paths_h383.json"))
    bad = {4: 0, 6: 0}
    for k in (4, 6):
        for i, p in enumerate(paths):
            x = p[str(k)] if str(k) in p else p.get(k)
            t_old = None if x is None else x["touch"]
            bad[k] += int(t_old != touch[k][i])
    c21 = {(x["sym"], int(x["sig_ms"])): int(x["t_ms"]) for x in old if x["cell"] == "21"}
    c21_new = {(r["sym"], r["sig"]): touch[6][i] for i, r in enumerate(pool) if touch[6][i] is not None}
    print("G0-d: touch moments differing from paths_h383.json: k4", bad[4], "k6", bad[6], "| k6 rows vs xe_h383 cell 21:", "equal" if c21 == c21_new else f"DIFF {len(set(c21.items()) ^ set(c21_new.items()))}")


if __name__ == "__main__":
    main(sys.argv[1])
