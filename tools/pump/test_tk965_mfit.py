"""TK-965 market-model fit tests (srv: cd tools/pump && /data/tk965/venv/bin/python -m unittest test_tk965_mfit.py)."""
import os
import struct
import tempfile
import unittest

import numpy as np

import tk965_mfit as M

NS = 10**9


def write_mlb(path, close, val, flags):
    nl, n = close.shape
    with open(path, "wb") as f:
        f.write(b"MLB1" + struct.pack("<I", 0) + struct.pack("<QQ", n, nl))
        f.write(close.astype("<i8").tobytes())
        f.write(val.astype("<f4").tobytes())
        f.write(flags.astype("u1").tobytes())


class Reader(unittest.TestCase):
    def test_roundtrip(self):
        rng = np.random.default_rng(0)
        n = 7
        close = rng.integers(1, 10**12, (11, n)).astype(np.int64)
        val = rng.normal(size=(11, n)).astype(np.float32)
        close[3, 2] = M.I64MAX
        val[3, 2] = np.nan
        fl = np.arange(n, dtype=np.uint8)
        with tempfile.TemporaryDirectory() as d:
            write_mlb(os.path.join(d, "mlabels.bin"), close, val, fl)
            n2, c2, v2, f2 = M.read_mlab(d)
        self.assertEqual(n2, n)
        self.assertTrue(np.array_equal(c2, close) and np.array_equal(v2, val, equal_nan=True) and np.array_equal(f2, fl))

    def test_models(self):
        self.assertEqual(M.NM, 19)
        self.assertEqual(M.NAMES[0], "U_5m_q10")
        self.assertEqual(M.NAMES[11], "D_60m_q90")
        self.assertEqual(M.NAMES[12:16], ["U_nd_q50", "U_nd_q90", "D_nd_q50", "D_nd_q90"])
        self.assertEqual(M.NAMES[16:], ["S_1_q50", "S_2_q50", "S_4_q50"])


class Schedule(unittest.TestCase):
    def test_first_fit_at_200_and_refit_gap(self):
        close = np.sort(np.random.default_rng(2).integers(0, 20 * 3600 * NS, 5000)).astype(np.int64)
        s = M.schedule(close)
        self.assertGreater(len(s), 5)
        T0, m0 = s[0]
        self.assertEqual(T0, int(close[199]) + 1)
        self.assertGreaterEqual(m0, 200)
        for (Ta, ma), (Tb, mb) in zip(s, s[1:]):
            self.assertGreaterEqual(Tb - Ta, M.GAP_NS)  # >= 30 min of clock
            self.assertGreaterEqual(mb - ma, 200)  # >= 200 newly closed
            self.assertEqual(mb, int(np.searchsorted(close, Tb, "left")))
        # fewer than 200 closed labels: no fit
        self.assertEqual(M.schedule(close[:199]), [])

    def test_every_fit_set_is_closed_before_T(self):
        close = np.sort(np.random.default_rng(3).integers(0, 10 * 3600 * NS, 3000)).astype(np.int64)
        for T, m in M.schedule(close):
            self.assertTrue((close[:m] < T).all())
            self.assertTrue(m == len(close) or close[m] >= T)


class Fit(unittest.TestCase):
    def test_selftest(self):
        M.selftest()

    def test_censored_rows_are_never_fit(self):
        rng = np.random.default_rng(5)
        n = 1500
        t = np.cumsum(rng.integers(1, 3 * NS, n)).astype(np.int64)
        X = rng.normal(size=(n, 6)).astype(np.float32)
        y = rng.normal(size=n).astype(np.float32)
        close = t + 100 * NS
        y[-200:], close[-200:] = np.nan, M.I64MAX
        p, fits = M.fit_arrays(t, X, y, close, 0.5, 0, False, k0=100)
        self.assertTrue(all(f["rows"] <= n - 200 for f in fits))
        # a label closing after T is not used by that fit: huge poison on rows closing late changes nothing before they close
        y2 = y.copy()
        late = close > t[n // 2] + 3600 * NS
        y2[late & np.isfinite(y2)] = 1e6
        p2, _ = M.fit_arrays(t, X, y2, close, 0.5, 0, False, k0=100)
        cutoff = t[n // 2] + 3600 * NS
        m = t <= cutoff
        self.assertTrue(np.array_equal(p[m], p2[m], equal_nan=True))


class Placebo(unittest.TestCase):
    def test_permutation_of_own_labels_passes(self):
        y = np.random.default_rng(0).normal(size=500).astype(np.float32)
        rows = np.arange(500)
        yp = M.placebo_labels(y, 3, 7, rows, rows.copy())
        self.assertTrue(np.array_equal(np.sort(yp), np.sort(y)))
        self.assertFalse(np.array_equal(yp, y))

    def test_wrong_placebos_fire_the_assert(self):
        y = np.random.default_rng(1).normal(size=500).astype(np.float32)
        rows = np.arange(500)
        yp = np.random.default_rng(2).permutation(y)
        M.check_placebo(y, yp, rows, rows)  # the right one passes
        wrong = {
            "one label from outside the fit set": np.concatenate([yp[:-1], np.float32([9.0])]),
            "a label of the next rows (shifted fit set)": np.random.default_rng(2).permutation(np.concatenate([y[1:], np.float32([0.5])])),
            "different length": yp[:-1],
            "identity": y.copy(),
            "duplicate instead of a permutation": np.concatenate([yp[:-1], yp[:1]]),
        }
        for name, bad in wrong.items():
            with self.assertRaises(AssertionError, msg=name):
                M.check_placebo(y, bad, None, None)
        with self.assertRaises(AssertionError, msg="other rows"):
            M.check_placebo(y, yp, rows, rows + 1)

    def test_fit_arrays_placebo_goes_through_the_check(self):
        rng = np.random.default_rng(6)
        n = 900
        t = np.cumsum(rng.integers(1, 120 * NS, n)).astype(np.int64)
        X = rng.normal(size=(n, 5)).astype(np.float32)
        y = X[:, 0] + rng.normal(size=n).astype(np.float32)
        close = t + 50 * NS
        calls = []
        orig = M.check_placebo
        M.check_placebo = lambda *a, **k: (calls.append(1), orig(*a, **k))[1]
        try:
            M.fit_arrays(t, X, y.astype(np.float32), close, 0.5, 2, True, k0=100)
        finally:
            M.check_placebo = orig
        self.assertGreater(len(calls), 3)


if __name__ == "__main__":
    unittest.main()
