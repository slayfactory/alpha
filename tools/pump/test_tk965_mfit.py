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


H_NS = 3600 * NS
MIN_NS = 60 * NS


def synth_dec(seed=0, n=3000, hours=34.0, nf=47):
    """Decisions in bursts (many within seconds, gaps of minutes), a stepwise funding rate, a random-walk premium."""
    rng = np.random.default_rng(seed)
    gaps = np.where(rng.random(n) < 0.7, rng.integers(1, 3 * NS, n), rng.integers(30 * NS, 40 * 60 * NS, n))
    gaps = gaps * (hours * H_NS / gaps.sum())
    t = (1_700_000_000 * NS + np.cumsum(gaps).astype(np.int64))
    X = rng.normal(size=(n, nf)).astype(np.float32)
    X[:, 35] = (1e-4 * (1 + ((t - t[0]) // (8 * H_NS)))).astype(np.float32)
    X[:, 37] = np.cumsum(rng.normal(size=n)).astype(np.float32) * 0.05
    X[:, 38] = np.abs(X[:, 38]) * 100
    X[:, 39] = -np.abs(X[:, 39]) * 100
    X[:, 40] = np.abs(rng.normal(size=n) * 2000).astype(np.float32)
    X[:, 41] = np.abs(rng.normal(size=n) * 2000).astype(np.float32)
    X[:, 45] = np.abs(rng.normal(size=n) * 0.01).astype(np.float32) + 0.002
    return t, X


def naive_z(t, x, d):
    """Direct loop of the definition at decision d."""
    fin = np.where(np.isfinite(x))[0]
    if len(fin) == 0 or not np.isfinite(x[d]) or t[d] - t[fin[0]] < 2 * H_NS:
        return np.nan
    vals = []
    k = -((-(t[d] - 24 * H_NS)) // MIN_NS)  # first whole minute >= t_d - 24 h
    while k * MIN_NS < t[d]:
        m = k * MIN_NS
        j = [i for i in fin if t[i] <= m]
        if j:
            vals.append(float(x[j[-1]]))
        k += 1
    w = np.array(vals)
    if len(w) < 1 or w.std() < 1e-12:
        return np.nan
    return (float(x[d]) - w.mean()) / w.std()


class FeaturesV2(unittest.TestCase):
    def test_grid_z_matches_the_definition(self):
        t, X = synth_dec(1, n=1500, hours=30)
        x = X[:, 37].astype(np.float64)
        z = M.grid_z(t, X[:, 37])
        rng = np.random.default_rng(3)
        ds = list(rng.choice(len(t), 40, replace=False)) + [len(t) - 1, 700]
        n_fin = 0
        for d in ds:
            want = naive_z(t, X[:, 37], d)
            if np.isnan(want):
                self.assertTrue(np.isnan(z[d]), f"d {d}")
            else:
                n_fin += 1
                self.assertAlmostEqual(z[d], want, places=7, msg=f"d {d}")
        self.assertGreater(n_fin, 10)

    def test_bursts_do_not_weight_the_mean(self):
        # 3000 decisions in one minute at value 1, then one decision per minute at value 2 (and the current value 3)
        t0 = 1_700_000_000 * NS
        t = np.concatenate([t0 + np.arange(3000) * 10_000_000, t0 + 60 * NS + np.arange(1, 400) * MIN_NS]).astype(np.int64)
        x = np.concatenate([np.ones(3000), np.full(399, 2.0)])
        x[-1] = 3.0
        z = M.grid_z(t, x)
        want = naive_z(t, x, len(t) - 1)
        self.assertAlmostEqual(z[-1], want, places=9)
        # on the grid the value 1 holds for about one mark, so the mean is ~2, not the decision-weighted ~1.6
        before = x[:-1]
        weighted = (3.0 - before.mean()) / before.std()  # every decision counted once: ~5.9
        self.assertGreater(z[-1] - weighted, 2.0)

    def test_causality(self):
        t, X = synth_dec(2)
        base = M.transform_v2(t, X)
        d0 = 2000
        rng = np.random.default_rng(9)
        alt = X.copy()
        alt[d0 + 1:] = rng.normal(size=alt[d0 + 1:].shape).astype(np.float32) * 50  # every row after d0 replaced
        out = M.transform_v2(t, alt)
        self.assertTrue(np.array_equal(base[:d0 + 1], out[:d0 + 1], equal_nan=True), "a row <= d0 changed with the rows after it")
        # rows >= d altered but the own value of d kept: the statistics at d do not use d or later
        alt2 = X.copy()
        alt2[d0:, 35] = rng.normal(size=len(X) - d0).astype(np.float32)
        alt2[d0:, 37] = rng.normal(size=len(X) - d0).astype(np.float32)
        alt2[d0, 35], alt2[d0, 37] = X[d0, 35], X[d0, 37]
        out2 = M.transform_v2(t, alt2)
        self.assertTrue(np.array_equal(base[d0, [35, 37]], out2[d0, [35, 37]], equal_nan=True))
        # and the rows before d are not independent of the rows before them (the statistic really reads the past)
        alt3 = X.copy()
        alt3[:d0, 37] += 100.0
        self.assertNotEqual(float(M.transform_v2(t, alt3)[d0, 37]), float(base[d0, 37]))

    def test_nan_warmup_two_hours(self):
        t0 = 1_700_000_000 * NS
        t = np.concatenate([t0 + np.arange(0, 3 * 3600, 30) * NS, [t0 + 2 * H_NS - 1]])
        t = np.unique(t).astype(np.int64)
        x = np.sin(np.arange(len(t)) / 50.0)
        z = M.grid_z(t, x)
        before = t - t[0] < 2 * H_NS
        self.assertTrue(np.isnan(z[before]).all())
        self.assertTrue(np.isfinite(z[~before]).all())
        # the first finite value defines the history: leading NaNs do not count
        x2 = x.copy()
        x2[:50] = np.nan
        z2 = M.grid_z(t, x2)
        first = t[50]
        self.assertTrue(np.isnan(z2[t - first < 2 * H_NS]).all())
        self.assertTrue(np.isfinite(z2[(t - first >= 2 * H_NS)]).all())

    def test_constant_feature_is_nan(self):
        t0 = 1_700_000_000 * NS
        t = (t0 + np.arange(0, 6 * 3600, 20) * NS).astype(np.int64)
        self.assertTrue(np.isnan(M.grid_z(t, np.full(len(t), 1e-4))).all())
        self.assertTrue(np.isnan(M.grid_z(t, 1e-4 + 1e-14 * (np.arange(len(t)) % 2))).all())  # sd < 1e-12
        self.assertTrue(np.isfinite(M.grid_z(t, 1e-4 + 1e-9 * (np.arange(len(t)) % 7))[-1]))  # a real variation

    def test_sigma5_division_cap_and_untouched_columns(self):
        t, X = synth_dec(4, n=500, hours=3)
        X[5, 45] = np.nan
        X[6, 45] = 0.0
        X[7, 45] = -1.0
        o = M.transform_v2(t, X)
        for j in (38, 39):
            want = X[:, j].astype(np.float64) / (X[:, 45].astype(np.float64) * 1e4)
            good = np.isfinite(X[:, 45]) & (X[:, 45] > 0)
            self.assertTrue(np.allclose(o[good, j], want[good], rtol=1e-6))
            self.assertTrue(np.isnan(o[[5, 6, 7], j]).all())
        for j in (40, 41):
            self.assertTrue(np.array_equal(o[:, j], np.minimum(X[:, j], 1440.0)))
            self.assertEqual(float(o[:, j].max()), 1440.0)
        rest = [j for j in range(47) if j not in (35, 37, 38, 39, 40, 41)]
        self.assertTrue(np.array_equal(o[:, rest], X[:, rest], equal_nan=True))
        self.assertTrue(np.isnan(o[:, 35]).all())  # the funding rate is constant over these 3 h: sd = 0 -> NaN
        self.assertEqual(o.dtype, np.float32)

    def test_cli_v2_with_r60_on_synthetic_files(self):
        t, X = synth_dec(5, n=1200, hours=6)
        n, nf = len(t), 47
        rng = np.random.default_rng(7)
        d = tempfile.mkdtemp()
        with open(os.path.join(d, "decisions.bin"), "wb") as f:
            f.write(b"DEC1" + struct.pack("<QQ", n, nf))
            f.write(t.astype("<i8").tobytes())
            f.write(np.zeros(n, "u1").tobytes())
            f.write(X[:, 45].astype("<f4").tobytes())
            f.write(X.astype("<f4").tobytes())
        close = np.stack([t + (5 * 60 + 25 * k) * NS for k in range(11)]).astype(np.int64)
        val = (X[:, 0][None, :] + rng.normal(size=(11, n))).astype(np.float32)
        write_mlb(os.path.join(d, "mlabels.bin"), close, val, np.zeros(n, "u1"))
        out = os.path.join(d, "v2")
        M.main([d, "--features", "v2", "--with-r60", "--procs", "2", "--out", out])
        P = np.fromfile(os.path.join(out, "mpreds.bin"), "<f4")
        R = np.fromfile(os.path.join(out, "mpreds_r60.bin"), "<f4")
        self.assertEqual(len(P), n * 19)
        self.assertEqual(len(R), n)
        for fn in ("mpreds_placebo.bin", "mpreds_r60_placebo.bin", "mpreds.json", "mpreds_r60.json", "mfits.csv", "mfits_r60.csv"):
            self.assertTrue(os.path.exists(os.path.join(out, fn)), fn)
        import json
        self.assertEqual(json.load(open(os.path.join(out, "mpreds.json")))["features"], "v2")
        self.assertEqual(json.load(open(os.path.join(out, "mpreds_r60.json")))["names"], ["R_60m_q50"])
        self.assertTrue(np.isfinite(P.reshape(n, 19)[-1]).all() and np.isfinite(R[-1]))
        self.assertFalse(np.array_equal(M.transform_v2(t, X), X, equal_nan=True))



def write_pump(d, t, X, close, val):
    n, nf = X.shape
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, "decisions.bin"), "wb") as f:
        f.write(b"DEC1" + struct.pack("<QQ", n, nf))
        f.write(t.astype("<i8").tobytes())
        f.write(np.zeros(n, "u1").tobytes())
        f.write(X[:, 45].astype("<f4").tobytes())
        f.write(X.astype("<f4").tobytes())
    write_mlb(os.path.join(d, "mlabels.bin"), close, val, np.zeros(n, "u1"))


class Prior(unittest.TestCase):
    """Amendment 14 transfer: the prior pump's rows go before the own rows, the fits continue."""

    def test_skip_before_equals_the_full_run_on_own_rows(self):
        rng = np.random.default_rng(21)
        n_p, n_o = 900, 700
        tp = np.cumsum(rng.integers(1, 20 * NS, n_p)).astype(np.int64)
        to = tp[-1] + 30 * H_NS + np.cumsum(rng.integers(1, 20 * NS, n_o)).astype(np.int64)
        t = np.concatenate([tp, to])
        X = rng.normal(size=(n_p + n_o, 6)).astype(np.float32)
        y = (X[:, 0] + rng.normal(size=n_p + n_o)).astype(np.float32)
        close = t + 60 * NS
        full, f_full = M.fit_arrays(t, X, y, close, 0.5, 0, False, k0=100)
        sk, f_sk = M.fit_arrays(t, X, y, close, 0.5, 0, False, k0=100, skip_before=n_p)
        self.assertTrue(np.array_equal(full[n_p:], sk[n_p:], equal_nan=True))
        self.assertTrue(np.isfinite(sk[n_p:]).all(), "the prior pump's last fit predicts the own start")
        self.assertFalse(np.isfinite(sk[:n_p]).any())
        self.assertLess(sum(f["trained"] for f in f_sk), sum(f["trained"] for f in f_full))

    def test_cli_prior_on_synthetic_files(self):
        tp, Xp = synth_dec(8, n=900, hours=5)
        to, Xo = synth_dec(9, n=700, hours=4)
        to = to - to[0] + tp[-1] + 30 * H_NS
        rng = np.random.default_rng(3)
        d = tempfile.mkdtemp()
        mk = lambda t, X: (np.stack([t + (5 * 60 + 25 * k) * NS for k in range(11)]).astype(np.int64),  # noqa: E731
                           (X[:, 0][None, :] + rng.normal(size=(11, len(t)))).astype(np.float32))
        write_pump(os.path.join(d, "fight"), tp, Xp, *mk(tp, Xp))
        write_pump(os.path.join(d, "power"), to, Xo, *mk(to, Xo))
        out = os.path.join(d, "out")
        M.main([os.path.join(d, "power"), "--prior", os.path.join(d, "fight"), "--models", "1", "--tag", "x",
                "--procs", "1", "--out", out])
        P = np.fromfile(os.path.join(out, "mpreds_x.bin"), "<f4")
        self.assertEqual(len(P), len(to))
        self.assertTrue(np.isfinite(P).all(), "every own decision is predicted from the start")
        import json
        self.assertEqual(json.load(open(os.path.join(out, "mpreds_x.json")))["prior"]["n_prior"], len(tp))
        # a prior that overlaps the own pump in time is refused
        write_pump(os.path.join(d, "late"), to, Xo, *mk(to, Xo))
        with self.assertRaises(AssertionError):
            M.main([os.path.join(d, "power"), "--prior", os.path.join(d, "late"), "--models", "1", "--tag", "y",
                    "--procs", "1", "--out", out])

if __name__ == "__main__":
    unittest.main()
