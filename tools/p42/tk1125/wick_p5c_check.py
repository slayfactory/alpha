#!/usr/bin/env python3
"""TK-1125 P5c: two checks on the runs of `run_wick_p5c.sh` against the runs of P5b (numpy + pandas; seconds on srv).
Owner (brief): «забыл добавить выход по центру, выход по прибыль(какой то), выход по риск реварду, выход по натру» · «Тейк от рискоревард?» · «все нужно в ПРОЦЕНТАХ!»
  1. UNCHANGED: every check cell of the new run that was active in P5b (of the 76 cells that read neither the NATR nor the centre memory; the new run carries `ctrl-live` + 25 of them) has the SAME fills rows in the new run: every column of P5b's `fcols` (26 of the 27; `cfg` is the cell's index in the run's list) equal, nan equal to nan, rows matched by (coin, window, entry time, rung, side, ie) and
     the same per-coin MTM rows (`M`) -> «equal N of N» per base-phase and cell.
  2. ACTIVE: the 13 cells that equalled `ctrl-live` in P5b (`stk-stopnat*`, `stk-takenat*`, `stk-rr-nat*`, `stk-mem*`) now differ from it: fills with another exit time or another net, exits by NATR (how 17), by the take (7), the share of fills with a NATR (natf finite).
     `stk-mem20` is the control by construction (gain 1 / 20 = the base's own 0.05); it is reported, not expected to differ.
  3. BLIND (`blind <run file> [fills per coin] [coins]`): the NATR stored with the fills (`natf`) is recomputed from the raw minute store (`bars42`), without `setups.py`: the true ranges of the 180 candles of the epoch minutes m-180 .. m-1, m = the minute of the decision second
     (the window's grid origin + `sec` seconds), as a fraction of the previous close; equal within 1e-6 relative (the stored value is float32) and every candle used ends before the decision minute.
Usage: python wick_p5c_check.py <P5b run dir> <P5c run dir> <out dir>      (files run-r2-ph<P>.npz, run-r3-ph<P>.npz)
       python wick_p5c_check.py blind <run npz> [fills per coin, default 40] [coins, default 8]"""
import os
import sys

import numpy as np
import pandas as pd

PH = (0, 250, 500, 750)
ENG = ("r2", "r3")
INERT_PREFIX = ("stk-stopnat", "stk-takenat", "stk-rr-nat", "stk-mem")
KEY = ("coin", "D", "t_in", "rung", "sd", "ie")


def is_inert(name):
    return name.startswith(INERT_PREFIX)


def load(path):
    z = np.load(path, allow_pickle=True)
    fc = [str(c) for c in z["fcols"]]
    mc = [str(c) for c in z["mcols"]]
    return dict(F=z["F"], fc=fc, M=z["M"], mc=mc, names=[str(x) for x in z["cfgs"]], W=z["W"], wc=[str(c) for c in z["wcols"]])


def rows_of(z, name, cols):
    """The fills of one cell as a float matrix over `cols`, sorted by the fill key."""
    k = z["names"].index(name)
    F = z["F"][z["F"][:, 0] == k]
    ix = [z["fc"].index(c) for c in cols]
    key = [z["fc"].index(c) for c in KEY]
    o = np.lexsort([F[:, i] for i in reversed(key)])
    return F[o][:, ix]


def m_of(z, name):
    k = z["names"].index(name)
    M = z["M"][z["M"][:, 0] == k]
    ix = [z["mc"].index(c) for c in z["mc"] if c != "cfg"]
    return M[np.argsort(M[:, z["mc"].index("coin")], kind="stable")][:, ix]


def main(old_d, new_d, out_d):
    os.makedirs(out_d, exist_ok=True)
    EQ, ACT = [], []
    for eng in ENG:
        for ph in PH:
            po, pn = f"{old_d}/run-{eng}-ph{ph}.npz", f"{new_d}/run-{eng}-ph{ph}.npz"
            if not (os.path.exists(po) and os.path.exists(pn)):
                print("missing", eng, ph, os.path.exists(po), os.path.exists(pn))
                continue
            zo, zn = load(po), load(pn)
            assert set(zn["names"]) <= set(zo["names"]), "a new cell is not in P5b's run"
            cn, co = set(zn["M"][:, zn["mc"].index("coin")]), set(zo["M"][:, zo["mc"].index("coin")])
            if os.environ.get("P5C_SMOKE") == "1":                    # a smoke run of a few coins: compare on those coins only
                zo["F"] = zo["F"][np.isin(zo["F"][:, zo["fc"].index("coin")], list(cn))]
                zo["M"] = zo["M"][np.isin(zo["M"][:, zo["mc"].index("coin")], list(cn))]
            else:
                assert cn == co, f"coin sets differ: {len(cn)} vs {len(co)}"
            cols = [c for c in zo["fc"] if c != "cfg"]               # P5b's 27 columns but `cfg` (the cell's position in the run's list: 39 cells here, 89 there; the name is the identity)
            assert all(c in zn["fc"] for c in cols)
            ctrl_new = rows_of(zn, "ctrl-live", cols + ["natf"])
            ci_t, ci_n = cols.index("t_out"), cols.index("net")
            for nm in zn["names"]:
                ro = rows_of(zo, nm, cols)
                rn = rows_of(zn, nm, cols + ["natf"])
                same_rows = ro.shape == rn[:, :len(cols)].shape
                eq_f = bool(same_rows and np.array_equal(ro, rn[:, :len(cols)], equal_nan=True))
                eq_m = bool(np.array_equal(m_of(zo, nm), m_of(zn, nm), equal_nan=True))
                if not is_inert(nm):
                    EQ.append(dict(engine=eng, phase_ms=ph, cell=nm, fills=len(ro), fills_equal=eq_f, mtm_rows_equal=eq_m, equal=eq_f and eq_m))
                else:
                    how = rn[:, cols.index("how")]
                    diff = (rn[:, ci_t] != ctrl_new[:, ci_t]) | (np.abs(rn[:, ci_n] - ctrl_new[:, ci_n]) > 1e-9)
                    old_is_ctrl = bool(np.array_equal(ro[:, [ci_t, ci_n]], rows_of(zo, "ctrl-live", cols)[:, [ci_t, ci_n]], equal_nan=True))
                    ACT.append(dict(engine=eng, phase_ms=ph, cell=nm, fills=len(rn), fills_differ_from_ctrl=int(diff.sum()), share_differ=float(diff.mean()) if len(diff) else np.nan, old_equalled_ctrl=old_is_ctrl,
                                    natf_finite=float(np.isfinite(rn[:, -1]).mean()) if len(rn) else np.nan, n_stop_nat_how17=int((how == 17).sum()), n_take_how7=int((how == 7).sum()), n_stop_how8_9=int(((how == 8) | (how == 9)).sum())))
    EQ, ACT = pd.DataFrame(EQ), pd.DataFrame(ACT)
    EQ.to_csv(f"{out_d}/unchanged-76-cells.csv", index=False)
    ACT.to_csv(f"{out_d}/inert-13-cells-now.csv", index=False, float_format="%.4f")
    cells = sorted(set(EQ.cell) - {"ctrl-live"})
    nbp = EQ.groupby(['engine', 'phase_ms']).ngroups
    print(f"active cells checked: {len(cells)} + ctrl-live; base-phases: {nbp}")
    g = EQ.groupby("cell").equal.sum()
    print(f"cells equal at all {nbp} base-phases: {int((g == nbp).sum())} of {len(g)} (with ctrl-live)")
    print(f"cell-phases equal: {int(EQ.equal.sum())} of {len(EQ)}; fills compared: {int(EQ.fills.sum())}")
    bad = EQ[~EQ.equal]
    if len(bad):
        print("NOT EQUAL:")
        print(bad.to_string())
    print(f"inert cells now (13 x base-phases = {len(ACT)} cell-phases): differ from ctrl-live in {int((ACT.fills_differ_from_ctrl > 0).sum())} of {len(ACT)}; old equalled ctrl in {int(ACT.old_equalled_ctrl.sum())} of {len(ACT)}")
    print(ACT.groupby("cell")[["fills", "fills_differ_from_ctrl", "n_stop_nat_how17", "n_take_how7"]].sum().to_string())


def blind(path, per_coin=40, ncoin=8):
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    from bars42 import decode_day, read_store
    from coin_fit import STEP, WARM
    z = load(path)
    zz = np.load(path, allow_pickle=True)
    syms = [str(x) for x in zz["syms"]]
    phase = int(zz["phase"][0])
    fc = z["fc"]
    F = z["F"][z["F"][:, 0] == z["names"].index("ctrl-live")]
    ci = lambda n: fc.index(n)
    coins, cnt = np.unique(F[:, ci("coin")], return_counts=True)
    rng = np.random.default_rng(5)
    pick = coins[np.argsort(-cnt)[:ncoin]]
    n_ok = n_bad = n_nan = 0
    worst = 0.0
    for cn in pick:
        sym = syms[int(cn)]
        b, days, _ = read_store(f"/data/bars/m42/{sym}.m42")
        dd = {d: decode_day(b[off:off + ln]).astype(np.float64) for d, off, ln in days}

        def candle(m):
            d, k = divmod(int(m), 1440)
            if d not in dd:
                return None
            return dd[d][:4, k] / 1e8

        R = F[F[:, ci("coin")] == cn]
        for r in R[rng.choice(len(R), min(per_coin, len(R)), replace=False)]:
            w0 = ((int(r[ci("D")] - WARM)) // STEP) * STEP + phase
            usd = w0 + int(r[ci("sec")]) * STEP
            m = usd // 60_000
            tr = []
            for j in range(m - 180, m):
                cur, prev = candle(j), candle(j - 1)
                if cur is None or prev is None or not np.isfinite(cur).all() or not np.isfinite(prev).all() or prev[3] <= 0:
                    tr = None
                    break
                o_, h_, l_, c_ = cur
                tr.append(max(h_ - l_, abs(h_ - prev[3]), abs(l_ - prev[3])) / prev[3])
            nat = r[ci("natf")]
            if tr is None:
                n_nan += 1
                n_bad += int(np.isfinite(nat))
                continue
            want = float(np.mean(tr))
            rel = abs(nat - want) / want if want > 0 else abs(nat - want)
            worst = max(worst, rel)
            if rel < 1e-6:
                n_ok += 1
            else:
                n_bad += 1
    print(f"blind NATR {os.path.basename(path)}: coins {len(pick)}, fills equal {n_ok}, unequal {n_bad}, no 180 clean candles {n_nan}, worst relative difference {worst:.2e}")
    return n_bad


if __name__ == "__main__":
    if sys.argv[1] == "blind":
        raise SystemExit(1 if blind(sys.argv[2], *(int(x) for x in sys.argv[3:5])) else 0)
    main(sys.argv[1], sys.argv[2], sys.argv[3])
