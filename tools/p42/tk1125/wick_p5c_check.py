#!/usr/bin/env python3
"""TK-1125 P5c: two checks on the runs of `run_wick_p5c.sh` against the runs of P5b (numpy + pandas; seconds on srv).
Owner (brief): «забыл добавить выход по центру, выход по прибыль(какой то), выход по риск реварду, выход по натру» · «Тейк от рискоревард?» · «все нужно в ПРОЦЕНТАХ!»
  1. UNCHANGED: every cell that was active in P5b (the 76 cells that read neither the NATR nor the centre memory) + `ctrl-live` has the SAME fills rows in the new run: every column of P5b's `fcols` (27) equal, nan equal to nan, rows matched by (coin, window, entry time, rung, side, ie) and
     the same per-coin MTM rows (`M`) -> «equal N of N» per base-phase and cell.
  2. ACTIVE: the 13 cells that equalled `ctrl-live` in P5b (`stk-stopnat*`, `stk-takenat*`, `stk-rr-nat*`, `stk-mem*`) now differ from it: fills with another exit time or another net, exits by NATR (how 17), by the take (7), the share of fills with a NATR (natf finite).
     `stk-mem20` is the control by construction (gain 1 / 20 = the base's own 0.05); it is reported, not expected to differ.
Usage: python wick_p5c_check.py <P5b run dir> <P5c run dir> <out dir>      (files run-r2-ph<P>.npz, run-r3-ph<P>.npz)"""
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
            assert set(zo["names"]) == set(zn["names"]), "cell sets differ"
            cn, co = set(zn["M"][:, zn["mc"].index("coin")]), set(zo["M"][:, zo["mc"].index("coin")])
            if os.environ.get("P5C_SMOKE") == "1":                    # a smoke run of a few coins: compare on those coins only
                zo["F"] = zo["F"][np.isin(zo["F"][:, zo["fc"].index("coin")], list(cn))]
                zo["M"] = zo["M"][np.isin(zo["M"][:, zo["mc"].index("coin")], list(cn))]
            else:
                assert cn == co, f"coin sets differ: {len(cn)} vs {len(co)}"
            cols = zo["fc"]                                          # P5b's 27 columns
            assert all(c in zn["fc"] for c in cols)
            ctrl_new = rows_of(zn, "ctrl-live", cols + ["natf"])
            ci_t, ci_n = cols.index("t_out"), cols.index("net")
            for nm in zo["names"]:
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
    print(f"active cells checked: {len(cells)} + ctrl-live; base-phases: {EQ.groupby(['engine', 'phase_ms']).ngroups}")
    g = EQ.groupby("cell").equal.sum()
    print(f"cells equal at all {EQ.groupby(['engine', 'phase_ms']).ngroups} base-phases: {int((g == EQ.groupby(['engine', 'phase_ms']).ngroups).sum())} of {len(g)} (with ctrl-live)")
    print(f"cell-phases equal: {int(EQ.equal.sum())} of {len(EQ)}; fills compared: {int(EQ.fills.sum())}")
    bad = EQ[~EQ.equal]
    if len(bad):
        print("NOT EQUAL:")
        print(bad.to_string())
    print(f"inert cells now (13 x base-phases = {len(ACT)} cell-phases): differ from ctrl-live in {int((ACT.fills_differ_from_ctrl > 0).sum())} of {len(ACT)}; old equalled ctrl in {int(ACT.old_equalled_ctrl.sum())} of {len(ACT)}")
    print(ACT.groupby("cell")[["fills", "fills_differ_from_ctrl", "n_stop_nat_how17", "n_take_how7"]].sum().to_string())


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3])
