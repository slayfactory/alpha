#!/usr/bin/env python3
"""TK-1125 R6 tests (numba; the data tests run on srv and skip on the PC):
 1. `list_windows`: the stretches of a coin on the list (rank 1..N) are cut into pieces of at most 2 h from the stretch start; only windows that overlap the month stay; N is a hard cut on the rank;
 2. `parse_cells` / `cell_name`;
 3. the control run (R6_MODE=old, the old selector on the stored windows) is the E1 base fill by fill (key coin, entry ms, rung, side; net equal to 0.01 bps);
 4. every fill of a list run was entered while its coin was on the list (rank 1..N at the entry hour), and every window carries its known-wick count and its floor source (own floor only with >= 2 depths)."""
import os
import sys

import numpy as np
import pytest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_r6 as r6                                         # noqa: E402  (needs numba, as levers)
import levers as lv                                          # noqa: E402

H = 3_600_000


def _hour(ms):
    return int((ms - lv.T0_MS) // H)


def test_list_windows_cut_and_month():
    rank = np.zeros(lv.NH, np.int16)
    h0 = _hour(r6.MS0) + 10
    rank[h0:h0 + 5] = 7                                      # five consecutive hours on the list
    rank[h0 + 8] = 25                                        # on the list only for N >= 25
    w = r6.list_windows(rank, 20, lv.T_END)
    assert [round((e - d) / H, 3) for d, e in w] == [2.0, 2.0, 1.0]
    assert w[0][0] == lv.T0_MS + h0 * H and w[1][0] == w[0][1] and w[2][0] == w[1][1]
    w40 = r6.list_windows(rank, 40, lv.T_END)
    assert len(w40) == 4 and round((w40[-1][1] - w40[-1][0]) / H, 3) == 1.0
    r2 = np.zeros(lv.NH, np.int16)
    r2[:10] = 3                                              # a stretch long before the month: no window
    assert r6.list_windows(r2, 20, lv.T_END) == []
    r3 = np.zeros(lv.NH, np.int16)
    r3[_hour(r6.MS0) - 1:_hour(r6.MS0) + 1] = 3             # starts one hour before the month and runs into it: kept
    w3 = r6.list_windows(r3, 20, lv.T_END)
    assert len(w3) == 1 and w3[0][0] < r6.MS0 < w3[0][1]
    r4 = np.zeros(lv.NH, np.int16)
    r4[_hour(r6.MS1) - 3:_hour(r6.MS1)] = 3                  # the last three hours of the month: the windows end by the end of the month
    w4 = r6.list_windows(r4, 20, lv.T_END)
    assert w4 and all(d < r6.MS1 and e <= r6.MS1 for d, e in w4)


def test_cells():
    assert r6.parse_cells("20:3,10:3,40:3,20:1,20:6") == [(20, 3), (10, 3), (40, 3), (20, 1), (20, 6)]
    assert r6.cell_name((20, 3)) == "top20-natr3h"
    assert r6.parse_cells("") == [(20, 3)]


CTRL = os.environ.get("R6_TEST_CTRL", "/data/tk1125/wick-r6/run-ctrl.npz")
REF = os.environ.get("R6_TEST_REF", "/data/tk1125/wick-r6/ref/fills-base.csv.gz")
RUN = os.environ.get("R6_TEST_RUN", "/data/tk1125/wick-r6/run-c1.npz")
WATCH = "/data/tk1125/levers/watch/watch.npz"
have = os.path.exists(CTRL) and os.path.exists(REF)


@pytest.mark.skipif(not have, reason="srv data files absent")
def test_control_is_the_e1_base():
    import pandas as pd
    z = np.load(CTRL, allow_pickle=True)
    F = pd.DataFrame(z["F"], columns=[str(c) for c in z["fcols"]])
    F["sym"] = [str(z["syms"][int(c)]) for c in F.coin]
    F = F[(F.t_in >= r6.MS0) & (F.t_in < r6.MS1)]
    bf = pd.read_csv(REF)
    a = {(r.sym, int(r.t_in), int(r.rung), int(r.sd)): r.net for r in F.itertuples()}
    b = {(r.coin, int(r.t_in), int(r.rung), int(r.side)): r.net_bps for r in bf.itertuples()}
    assert set(a) == set(b)
    assert max(abs(a[k] - b[k]) for k in a) < 1e-2


@pytest.mark.skipif(not (os.path.exists(RUN) and os.path.exists(WATCH)), reason="srv data files absent")
def test_list_run_fills_were_on_the_list():
    import pandas as pd
    z = np.load(RUN, allow_pickle=True)
    F = pd.DataFrame(z["F"], columns=[str(c) for c in z["fcols"]])
    W = pd.DataFrame(z["W"], columns=[str(c) for c in z["wcols"]])
    w = np.load(WATCH, allow_pickle=True)
    widx = {str(s): i for i, s in enumerate(w["syms"])}
    cells = [(int(n), int(h)) for n, h in z["cells"]]
    ranks = {3: w["rank"]}
    for H_ in set(h for _, h in cells) - {3}:
        ranks[H_] = np.load(os.path.join(os.path.dirname(RUN), f"rank-natr{H_}h.npz"))["rank"]
    rng = np.random.default_rng(0)
    take = F.iloc[rng.choice(len(F), size=min(2000, len(F)), replace=False)]
    for r in take.itertuples():
        sym = str(z["syms"][int(r.coin)])
        n, h = cells[int(r.cfg)]
        hh = int((r.t_in - lv.T0_MS) // H)
        rk = ranks[h][hh, widx[sym]]
        # the fill is entered 4 ms after its decision second: the list hour of the second can be the hour before the entry
        rk_prev = ranks[h][max(hh - 1, 0), widx[sym]]
        assert (1 <= rk <= n) or (1 <= rk_prev <= n), (sym, r.t_in, rk, rk_prev)
    assert set(np.unique(W.fl_src)) <= {0.0, 1.0}
    own = W[(W.status == 0) & (W.fl_src == 1)]
    assert (own.nk >= 2).all()                               # an own floor needs >= 2 known wicks (>= 2 finite depths implies nk >= 2)
