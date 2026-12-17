"""TK-1125 pass 4: tests of the twin kernel and the candidate prints (run on srv: /data/tk592/venv/bin/python -m pytest -q test_pass4.py, or plain python)."""
import numpy as np

import pass4 as p4
import wick_armed as wa


def _naive(t, p, i, target, side, tick, lat):
    """Pure-python replay of one armed exit: (cls, exit price, exit dt) per latency."""
    out = []
    n = len(t)
    for L in lat:
        res = None
        for j in range(i + 1, n):
            dt = t[j] - t[i]
            if (dt > L or L == 0) and side * (p[j] - target) > 0.5 * tick:
                res = (1.0, target, float(dt))
                break
            if dt > 600_000:
                res = (3.0, p[j], float(dt))
                break
        out.append(res if res is not None else (4.0, p[n - 1], float(t[n - 1] - t[i])))
    return out


def _tape(seed, n=4000):
    r = np.random.default_rng(seed)
    t = np.cumsum(r.integers(0, 400, size=n)).astype(np.int64)
    p = 100.0 + np.cumsum(r.integers(-3, 4, size=n)) * 0.01
    return t, np.round(p, 2)


def test_twin_exits_equal_a_naive_replay():
    for seed in (1, 2, 3):
        t, p = _tape(seed)
        r = np.random.default_rng(seed + 10)
        idx = r.integers(1, len(t) - 2, size=40).astype(np.int64)
        idx[3] = -1                                                    # a row with no candidate stays NaN
        side = np.where(r.random(40) < 0.7, 1.0, -1.0)
        dist = r.uniform(5, 60, size=40)
        out = np.full((40, p4.TWC), np.nan)
        p4.twin_exits(t, p, idx, side, dist, 0.01, wa.LATS, out)
        assert np.isnan(out[3]).all()
        for q in range(40):
            if idx[q] < 0:
                continue
            e = p[idx[q]]
            assert out[q, 0] == e
            ref = _naive(t, p, idx[q], e * (1.0 + side[q] * dist[q] / 1e4), side[q], 0.01, wa.LATS)
            for l, (c, xp, dt) in enumerate(ref):
                assert (out[q, 2 + 4 * l], out[q, 3 + 4 * l], out[q, 4 + 4 * l]) == (c, xp, dt), (seed, q, l)


def _day(n=3000, nb=400):
    t, p = _tape(7, n)
    t0 = 0
    nb = int(t[-1] // 100) + 2
    c = np.full(nb, 100.0)
    dev = np.full(nb, 0.5)
    rng = np.zeros(nb)
    rng[nb // 2:] = 12.0                                              # the second half of the day is in-state
    return dict(t=t, p=p, c=c, dev=dev, rng=rng, t0=t0, tick=0.01)


def test_candidates_state_and_depth():
    d = _day()
    cs = p4.cand_state(d)
    q = (d["t"][cs] - d["t0"]) // 100 - 1
    assert len(cs) and (d["rng"][q] >= 10).all() and cs.min() >= 1 and cs.max() <= len(d["t"]) - 3
    # rung k = 8, dev 0.5, centre 100: level 96 -> distance 4 / 96 = 4.17 % >= 4 % ; k = 4: level 98 -> 2.04 %
    assert len(p4.cand_depth(d, 1, 8)) > 0 and len(p4.cand_depth(d, 1, 4)) == 0
    d["dev"][:] = 0.4                                                  # k = 8: level 96.8 -> 3.3 %
    assert len(p4.cand_depth(d, 1, 8)) == 0
    d["dev"][:] = np.nan
    assert len(p4.cand_depth(d, 1, 8)) == 0


def test_extra4_twins_for_the_buy_rows_of_the_cells_only():
    d = _day()
    d["dev"][:] = 0.5
    n = 6
    ev = np.zeros((n, wa.NCOL))
    ev[:, 0] = [1, 1, 1, -1, 1, 1]                                     # side
    ev[:, 1] = [8, 4, 8, 8, 16, 4]                                     # k
    ev[:, 3] = [96.0, 98.0, 96.0, 104.0, 92.0, 96.0]                   # level
    ev[:, 6] = 100.0                                                   # centre
    ev[:, 2] = d["t"][[500, 600, 700, 800, 900, 1000]]
    x = p4.extra4(d, ev)
    assert x.shape == (n, p4.NX)
    have_s = ~np.isnan(x[:, p4.XS])
    have_d = ~np.isnan(x[:, p4.XD])
    # rows: 0 buy k 8 (level 4.17 % away) yes; 1 buy k 4 (2.04 %) no; 2 buy k 8 yes; 3 sell no; 4 buy k 16 (8.7 %) yes; 5 buy k 4 whose own level is 4.17 % away: in-state twin yes
    assert list(have_s) == [True, False, True, False, True, True]
    assert list(have_d) == [True, False, True, False, True, False]      # row 5: k 4 would put its level only 2 % away here -> no candidate print, no same-depth twin
    # the in-state twin enters on a print of the second half of the day, the same-depth twin on a print where the rung's level is >= 4 % away
    e = x[have_s, p4.XS]
    assert np.isin(e, d["p"][d["t"] // 100 - 1 >= len(d["rng"]) // 2]).all()
    again = p4.extra4(d, ev)
    assert np.array_equal(x, again, equal_nan=True)                    # seeded: the same twins on a second call


def test_a_coin_day_with_no_fills_keeps_the_width_of_X():
    d = _day()
    ev = np.zeros((0, wa.NCOL))
    x = p4.extra4(d, ev)
    assert x.shape == (0, p4.NX)
    assert wa.x_block(x, 0).shape == (0, p4.NX)                         # the pass-4 crash: reshape(0, -1) of an empty array
    full = np.arange(12.0).reshape(3, 4)
    assert np.array_equal(wa.x_block(full, 3), full) and wa.x_block(np.arange(3.0), 3).shape == (3, 1)


if __name__ == "__main__":
    test_a_coin_day_with_no_fills_keeps_the_width_of_X()
    test_twin_exits_equal_a_naive_replay()
    test_candidates_state_and_depth()
    test_extra4_twins_for_the_buy_rows_of_the_cells_only()
    print("ok")
