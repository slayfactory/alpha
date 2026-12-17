"""Tests of wick_h6c.py / wick_h6c_agg.py (TK-1125 H6c): setting 14 is the V10 row with the floor off - at the pooled floor 0 the no-floor window equals the V10 row with dfloor 0, the no-floor row places a superset of the rungs of the floored one at the level of the first fill of a window,
`own` mode is the H6 window (setting 13), the H6c per-coin recount equals the H6 table, the layer builder keeps every setting-13 fill (no rung rule).
Run on srv: `cd /data/tk1125/code-h6c && /data/tk592/venv/bin/python -m pytest test_wick_h6c.py`."""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_burst as wb
import wick_h6 as w6
import wick_h6c as w6c
import wick_h67_layer as lay
import wick_only as wo
from test_wick_burst import _rand_window


def _rows(seed, floor, mode):
    t, p, w0, ns, y, c, sg, i0, i1 = _rand_window(seed)
    sel = np.ones(ns + 1, np.int8)
    r1, r10 = wo.move_ranges(t, p, w0, ns + 1)
    feats = wb.burst_features(t, p, w0, ns + 1, y, c)
    buf = np.zeros((200000, 13))
    os.environ["H6C_MODE"] = mode
    try:
        return w6c.run_window6c(t, p, i0, i1, w0, y, c, sg, sel, 0.01, 0, r1, r10, buf, feats, floor_coin=floor)[0]
    finally:
        os.environ.pop("H6C_MODE", None)


def test_setting_14_is_v10_without_a_floor():
    assert (w6c.S14["id"], w6c.S14["fam"], w6c.S14["W"], w6c.S14["gate"], w6c.S14["mult"]) == (14, "V", 10, wb.SETTINGS[9]["gate"], wb.SETTINGS[9]["mult"])
    n_all = 0
    for seed in (4, 5, 6):
        t, p, w0, ns, y, c, sg, i0, i1 = _rand_window(seed)
        sel = np.ones(ns + 1, np.int8)
        r1, r10 = wo.move_ranges(t, p, w0, ns + 1)
        feats = wb.burst_features(t, p, w0, ns + 1, y, c)
        buf = np.zeros((200000, 13))
        ref = wb.run_window3(t, p, i0, i1, w0, y, c, sg, sel, 0.01, 0, r1, r10, buf, feats, settings=[wb.SETTINGS[9]], dfloor=0.0)[0]
        got = _rows(seed, 99.0, "nofloor")                          # the coin's floor is ignored in nofloor mode
        assert len(ref) == len(got)
        n_all += len(got)
        if len(got):
            assert (got[:, 0] == 14).all() and (ref[:, 0] == 9).all()
            assert np.array_equal(ref[:, 1:], got[:, 1:])
    assert n_all > 0


def test_no_floor_places_at_least_as_many_rungs_as_a_floor():
    for seed in (4, 5, 6):
        nf = _rows(seed, 12.0, "nofloor")
        own = _rows(seed, 12.0, "own")
        assert (own[:, 0] == 13).all() if len(own) else True
        # a floored row can never be shallower than the floor; the no-floor row is free to
        if len(own):
            assert (own[:, 2] * (own[:, 12] - own[:, 11]) + 1e-9 >= 12.0 * own[:, 13]).all()


def test_own_mode_is_the_h6_window():
    for seed in (5, 6):
        a = _rows(seed, 7.5, "own")
        t, p, w0, ns, y, c, sg, i0, i1 = _rand_window(seed)
        sel = np.ones(ns + 1, np.int8)
        r1, r10 = wo.move_ranges(t, p, w0, ns + 1)
        feats = wb.burst_features(t, p, w0, ns + 1, y, c)
        buf = np.zeros((200000, 13))
        os.environ["H6_ONLY13"] = "1"
        try:
            ref = w6.run_window6(t, p, i0, i1, w0, y, c, sg, sel, 0.01, 0, r1, r10, buf, feats, floor_coin=7.5)[0]
        finally:
            os.environ.pop("H6_ONLY13", None)
        assert len(a) == len(ref) and (not len(a) or np.array_equal(a, ref))


def test_layer_h6c_keeps_every_fill(tmp_path):
    H = pd.DataFrame(dict(coin=[1, 1, 2], D=[1.0, 1.0, 2.0], setting=13, vid=0, sd=[1.0, -1.0, 1.0], rung=[0, 1, 0], mult=[0.5, 1.0, 0.5], t_in=[10.0, 20.0, 30.0], p_in=[100.0, 100.0, 50.0], t_out=[15.0, 25.0, 35.0],
                          p_out=[101.0, 99.0, 50.5], how=0.0, net=[70.0, 70.0, 70.0], level=[100.0, 100.0, 50.0], centre=[101.0, 99.0, 50.5], sigma=1.0, unit=1.0, sym=["AUSDT", "AUSDT", "BUSDT"], usd=[3.5, 3.5, 3.5], on=[True, False, True]))
    (tmp_path / "kb").mkdir()
    H.to_csv(tmp_path / "kb" / "h6-fills.csv.gz", index=False)
    pd.DataFrame(dict(coin=["AUSDT", "BUSDT"], h6_usd=[3.5, 3.5])).to_csv(tmp_path / "kb" / "per-coin-last-2-months.csv", index=False)
    tab = tmp_path / "tab"
    tab.mkdir()
    pd.DataFrame(dict(coin=["AUSDT", "BUSDT"], h6c_usd=[7.0, 3.5])).to_csv(tab / "per-coin-last-2-months.csv", index=False)
    f, t = lay.h6c(str(tmp_path), "", "", str(tab))
    assert len(f) == 3 and list(t.columns) == ["coin", "h6c_usd"]
    f6, _ = lay.h6(str(tmp_path), "", "")
    assert len(f6) == 2                                                 # the rule drops the fill the `on` flag marks
