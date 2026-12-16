"""TK-1116 part K: the numpy reader of the cube on a cube built here in Python in the layout of `src/breakout/xgrid/cube.rs` (the Rust writer is proved on the real windows by `cube_proof.py`).

The fill of `Cube.fills` is compared with the engine's rule written out on the raw ticks (`xcols::Ctx::fire`): trigger = first print not earlier than the moment (after the entry), order `latx` later, fill = first
exit-side print not earlier than that, within the horizon.
"""
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cube_lib as cl  # noqa: E402

LATX = 4
HORIZON = 72 * 3600 * 1000
REC = [("sig_ms", "<i8"), ("ent_ms", "<i8"), ("e8", "<i8"), ("p0", "<i8"), ("pre_end_ms", "<i8"), ("sym", "<u4"), ("n_bins", "<u4"), ("flags", "<u4"), ("rsv", "<u4"),
       ("tk_off", "<u8"), ("tk_n", "<u8"), ("xs_off", "<u8"), ("xs_n", "<u8")]


def ticks(seed, ent):
    r = np.random.default_rng(seed)
    gap = np.where(r.random(60000) < 0.25, 0, r.integers(0, 3000, 60000))
    t = ent + 1 + np.cumsum(gap)
    p = 10_000_000_000 + np.cumsum(r.integers(-1000, 1000, 60000))
    bm = r.random(60000) < 0.5
    return t.astype(np.int64), p.astype(np.int64), bm


def reference_fill(t, p, bm, ent, f):
    """The rule on the raw ticks (prints after the entry only, as the cube's span)."""
    jt = np.searchsorted(t, max(f, ent + 1), side="left")
    if jt >= len(t):
        return None
    want = t[jt] + LATX
    j = np.searchsorted(t, want, side="left")
    while j < len(t) and t[j] <= ent + HORIZON:
        if not bm[j]:
            return int(t[j]), int(p[j])
        j += 1
    return None


def build(tmp, rows):
    """rows: list of (ent, t, p, bm) → a cube directory `<tmp>/w1` with the index, empty planes (shape only)."""
    d = os.path.join(tmp, "w1")
    os.makedirs(d)
    tk, xs_t, xs_p, recs = [], [], [], []
    for i, (ent, t, p, bm) in enumerate(rows):
        dt = (t - ent).astype(np.uint32)
        u = np.unique(dt)
        ex = ~bm
        de = dt[ex]
        ue, first = np.unique(de, return_index=True)
        rec = np.zeros(1, dtype=np.dtype(REC))
        rec["sig_ms"], rec["ent_ms"], rec["pre_end_ms"] = ent - 4, ent, ent // 60000 * 60000
        rec["sym"], rec["n_bins"] = i % 2, 86400
        rec["flags"] = cl.F_LOT | (cl.F_PRE_AFTER_SIG if i == 1 else 0)
        rec["tk_off"], rec["tk_n"] = sum(len(x) for x in tk), len(u)
        rec["xs_off"], rec["xs_n"] = sum(len(x) for x in xs_t), len(ue)
        recs.append(rec)
        tk.append(u)
        xs_t.append(ue)
        xs_p.append(p[ex][first])
    np.concatenate(recs).tofile(os.path.join(d, "rows.bin"))
    np.concatenate(tk).astype("<u4").tofile(os.path.join(d, "tk_t.bin"))
    np.concatenate(xs_t).astype("<u4").tofile(os.path.join(d, "xs_t.bin"))
    np.concatenate(xs_p).astype("<i8").tofile(os.path.join(d, "xs_p.bin"))
    n = len(rows)
    arrays = [
        {"name": "rows", "file": "rows.bin", "dtype": "rec", "shape": [n]},
        {"name": "tk_t", "file": "tk_t.bin", "dtype": "<u4", "shape": [sum(len(x) for x in tk)]},
        {"name": "xs_t", "file": "xs_t.bin", "dtype": "<u4", "shape": [sum(len(x) for x in xs_t)]},
        {"name": "xs_p", "file": "xs_p.bin", "dtype": "<i8", "shape": [sum(len(x) for x in xs_t)]},
    ]
    meta = {"format": "xcube v1", "window": "w1", "rows": n, "rows_key": "k", "syms": ["AAAUSDT", "BBBUSDT"], "t0_epoch_ms": 1_000_000, "latx_ms": LATX, "x_side": True,
            "horizon_ms": HORIZON, "rec_fields": REC, "arrays": arrays}
    with open(os.path.join(d, "cube.json"), "w", encoding="utf-8") as f:
        json.dump(meta, f)
    return d


def test_fills_equal_the_rule_on_the_ticks(tmp_path):
    ent0, ent1 = 1_700_000_000_123, 1_700_000_500_000
    rows = []
    for k, ent in enumerate((ent0, ent1)):
        t, p, bm = ticks(k, ent)
        rows.append((ent, t, p, bm))
    cb = cl.Cube(build(str(tmp_path), rows))
    assert cb.n == 2 and cb.has_lot().all()
    r = np.random.default_rng(3)
    for i, (ent, t, p, bm) in enumerate(rows):
        f = np.concatenate([
            ent + r.integers(-5000, 60_000_000, 400),  # before the entry, inside the gaps, deep in the path
            t[r.integers(0, len(t), 100)],  # on a print's own ms
            t[-5:] + np.arange(-2, 3),  # the end of the tape
            np.array([t[-1] + 1, t[-1] + 10_000]),
        ])
        gm, gp = cb.fills(i, f)
        n_fill = 0
        for k, x in enumerate(f):
            want = reference_fill(t, p, bm, ent, int(x))
            got = None if gm[k] == cl.MISSING else (int(gm[k]), int(gp[k]))
            assert got == want, (i, int(x), got, want)
            n_fill += want is not None
        assert 300 < n_fill < len(f)


def test_the_pre_known_count_and_the_keys(tmp_path):
    rows = []
    for k, ent in enumerate((1_700_000_000_123, 1_700_000_500_000)):
        t, p, bm = ticks(k, ent)
        rows.append((ent, t, p, bm))
    cb = cl.Cube(build(str(tmp_path), rows))
    assert list(cb.pre_known()) == [1439, 1438]
    keys = cb.keys()
    assert keys[("AAAUSDT", 1_700_000_000_123 - 4 - 1_000_000)] == 0
    assert keys[("BBBUSDT", 1_700_000_500_000 - 4 - 1_000_000)] == 1


def test_btc_close_of_epoch_minutes(tmp_path):
    root = str(tmp_path)
    os.makedirs(os.path.join(root, "btc"))
    cl_ = (np.arange(3 * 1440, dtype="<i8") + 1000).reshape(3, 1440)
    cl_[1] = 0
    cl_.tofile(os.path.join(root, "btc", "btc_close.bin"))
    np.array([1, 0, 1], dtype=np.uint8).tofile(os.path.join(root, "btc", "btc_have.bin"))
    with open(os.path.join(root, "btc", "btc.json"), "w", encoding="utf-8") as f:
        json.dump({"format": "xcube v1", "day0": 20_000, "ndays": 3, "days_have": 2, "conflicts": 0}, f)
    cs = cl.CubeSet(root, windows=[])
    m = np.array([20_000 * 1440 + 5, 20_001 * 1440 + 7, 20_002 * 1440 + 1439, 19_999 * 1440, 20_003 * 1440])
    assert list(cs.btc_close(m)) == [1005, 0, 1000 + 2 * 1440 + 1439, 0, 0]
