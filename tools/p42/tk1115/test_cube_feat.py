"""TK-1116 part K -> TK-1115 part L: the cube feature step (`cube_feat.py`) on a cube built in Python in the layout of `cube.rs` (the fixture of `tk1116/test_cube_lib.py`): the window methods of a feature file,
the look-ahead mask of the straddling pre bar, the BTC minute check and the class guard. The engine's parts stay with `prove.sh`; the real windows with `tk1116/cube_proof.py`."""
import json
import os
import sys

import numpy as np
import pytest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk1116"))
import cube_feat as CF  # noqa: E402
import cube_lib as cl  # noqa: E402
import idea_lib as L  # noqa: E402
import test_cube_lib as T  # noqa: E402  (the fixture builder)

ENT = (1_700_000_000_123, 1_700_000_500_000)
T0 = 1_000_000


@pytest.fixture
def lane(tmp_path, monkeypatch):
    """A cube set (window w1, two rows, a BTC file) hung on `idea_lib` the way `cube_feat.main` does; the patched globals are restored after the test."""
    rows = []
    for k, ent in enumerate(ENT):
        t, p, bm = T.ticks(k, ent)
        rows.append((ent, t, p, bm))
    root = str(tmp_path)
    T.build(root, rows)
    os.makedirs(os.path.join(root, "btc"))
    day0 = ENT[0] // 86_400_000 - 1
    close = (np.arange(4 * 1440, dtype="<i8") + 1000).reshape(4, 1440)
    close.tofile(os.path.join(root, "btc", "btc_close.bin"))
    np.ones(4, dtype=np.uint8).tofile(os.path.join(root, "btc", "btc_have.bin"))
    with open(os.path.join(root, "btc", "btc.json"), "w", encoding="utf-8") as f:
        json.dump({"format": "xcube v1", "day0": int(day0), "ndays": 4, "days_have": 4, "conflicts": 0}, f)
    cs = cl.CubeSet(root)
    guard = {"post": False, "declared": "signal"}
    for name in ("load_window", "call_feature", "load_feature_module"):
        monkeypatch.setattr(L, name, getattr(L, name))
    monkeypatch.setattr(L.Win, "take", L.Win.take)
    for name in ("pre", "pre_raw", "pre1s", "path", "fills", "btc", "btc_close"):
        monkeypatch.setattr(L.Win, name, None, raising=False)
    CF.install(cs, guard)
    cb = cs["w1"]
    sig = cb.rows["sig_ms"].astype(np.int64)
    win = L.Win("w1", T0, np.array(["AAAUSDT", "BBBUSDT"], dtype=object), sig - T0, {})
    win.cube = CF.CubeWin(cb, np.arange(2), cs, guard)
    return win, guard, cs


def feature_file(tmp_path, body, known_at="signal"):
    p = tmp_path / "f.py"
    p.write_text(f'KNOWN_AT = "{known_at}"\nimport numpy as np\n\ndef feature(w):\n{body}\n', encoding="utf-8")
    return str(p)


def test_pre_of_the_window_is_masked_and_pre_raw_is_an_opt_in(lane):
    win, guard, _ = lane
    a = win.pre("c")
    assert np.isnan(a[1, -1]) and not np.isnan(a[1, :-1]).any() and not np.isnan(a[0]).any()  # row 1 has the straddling bar
    assert list(win.cube.pre_after_sig()) == [False, True]
    assert not guard["post"]  # the masked default is the signal class
    sub = win.take(np.array([1]))
    assert np.isnan(sub.pre("c", slice(-2, None))[0, -1]) and not np.isnan(sub.pre("c", slice(-2, None))[0, 0])
    raw = win.pre_raw("c", slice(-1, None))
    assert raw[1, 0] == 100 + cl.PRE_BARS - 1 and guard["post"]  # the opt-in shows the bar and marks the feature as reading past the signal


def test_a_feature_that_reads_the_path_must_declare_its_class(lane, tmp_path):
    win, guard, _ = lane
    body = '    return {"x": np.zeros(w.n)}\n'
    path_body = '    w.path("hi", slice(0, 3))\n    return {"x": np.zeros(w.n)}\n'
    m = L.load_feature_module(feature_file(tmp_path, body))
    assert list(L.call_feature(m.feature, win)["x"]) == [0.0, 0.0] and not guard["post"]  # a feature of the signal class passes
    m = L.load_feature_module(feature_file(tmp_path, path_body, "signal"))
    with pytest.raises(L.LaneError, match="KNOWN_AT"):
        L.call_feature(m.feature, win)
    m = L.load_feature_module(feature_file(tmp_path, path_body, "entry"))
    assert list(L.call_feature(m.feature, win)["x"]) == [0.0, 0.0]
    assert win.path("hi", slice(0, 3))[1, 0] == 5 + cl.N_BINS  # the path of row 1 (the fixture plane counts up)


def test_btc_minutes_are_row_aligned_and_closed_by_the_signal(lane):
    win, guard, cs = lane
    sig_min = win.cube.rec("sig_ms").astype(np.int64) // 60_000
    c = win.btc(sig_min - 1)  # the last whole minute before the signal: known
    assert c.dtype == np.float64 and (c > 0).all() and not guard["post"]
    assert win.btc(np.stack([sig_min - 61, sig_min - 1], axis=1)).shape == (2, 2)
    far = win.btc(sig_min - 100_000_000)
    assert np.isnan(far).all()  # a day not in the file is NaN, not a price
    assert not guard["post"]
    with pytest.raises(L.LaneError, match="row-aligned"):
        win.btc(np.arange(3))
    win.btc(sig_min)  # the minute that contains the signal closes after it
    assert guard["post"]


def test_the_cube_must_belong_to_the_tables_of_the_set(lane, tmp_path):
    _, _, cs = lane
    ok, other, none = tmp_path / "ok", tmp_path / "other", tmp_path / "none"
    for d, rk in ((ok, "k"), (other, "zzz")):
        d.mkdir()
        (d / "xcols.json").write_text(json.dumps({"rows_key": rk}), encoding="utf-8")
    none.mkdir()
    assert CF.check_supers(cs, f"w1={ok}") == []
    assert "rows_key zzz" in CF.check_supers(cs, f"w1={other}")[0]
    assert "not found" in CF.check_supers(cs, f"w1={none}")[0]
    assert "no window w9" in CF.check_supers(cs, f"w9={ok}")[0]


def test_a_row_field_known_after_the_entry_is_refused_under_the_signal_class(lane, tmp_path):
    """The verifier's return: `rec("e8")` (the fill price of lot 1), `p0`, `ent_ms`, `pre_end_ms` and the counts of the index are data of the entry or later; only `sig_ms`, `sym` and `flags` are the signal's."""
    win, guard, _ = lane
    names = list(win.cube._c.rec_dtype.names)
    assert {"e8", "p0", "ent_ms", "pre_end_ms", "n_bins", "tk_n", "xs_n"} <= set(names)
    for name in names:
        guard["post"] = False
        win.cube.rec(name)
        assert guard["post"] == (name not in ("sig_ms", "sym", "flags")), name
    for name in ("pre_ok", "pre1s_ok", "pre_after_sig"):  # the flag helpers are the signal class
        guard["post"] = False
        getattr(win.cube, name)()
        assert not guard["post"], name
    guard["post"] = False
    body = '    return {"x": w.cube.rec("e8").astype(np.float64)}\n'
    m = L.load_feature_module(feature_file(tmp_path, body, "signal"))
    with pytest.raises(L.LaneError, match="KNOWN_AT"):
        L.call_feature(m.feature, win)
    m = L.load_feature_module(feature_file(tmp_path, body, "entry"))
    assert L.call_feature(m.feature, win)["x"].shape == (2,)
