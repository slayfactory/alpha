"""TK-965 tests (srv: cd /data/tk965 && venv/bin/python -m unittest test_tk965.py)."""
import unittest

import numpy as np

import tk965_prep as P
import tk965_run as R


def book(t, p, buy):
    t, p, buy = np.array(t, np.int64), np.array(p, float), np.array(buy, bool)
    sec0 = 0
    nsec = int(t[-1] // 1000) + 2
    first, hi, lo = P.second_index(t, p, sec0, nsec)
    return t, p, sec0, first, hi, lo, t[buy], p[buy], t[~buy], p[~buy]


class Labels(unittest.TestCase):
    def test_long_take(self):
        # entry buy at 100 (t=300), price rises to 102 at t=5000, sell-aggressor fill at 101.9 (t=5300)
        a = book([300, 400, 5000, 5300], [100, 100, 102, 101.9], [1, 0, 1, 0])
        net, ex, kind, te, pe, px = P.label_one(*a, 0, 1, 0.01, 0.01, 60_000)
        self.assertEqual(kind, 1)
        self.assertEqual(te, 300)
        self.assertEqual(ex, 5300)
        self.assertAlmostEqual(net, 101.9 * (1 - 2e-4) / (100 * (1 + 2e-4)) - 1 - 6.3e-4, 12)

    def test_long_stop_gap(self):
        a = book([300, 4000, 4100, 9000], [100, 97, 96, 99], [1, 1, 0, 0])
        net, ex, kind, *_ = P.label_one(*a, 0, 1, 0.01, 0.01, 60_000)
        self.assertEqual(kind, 2)
        self.assertEqual(ex, 4100)  # first taker-sell ≥ τ + 200 ms = 4200? no: τ = 4000 → ≥ 4200 → 9000
        # (assert below corrects: fill must be ≥ τ + 200)

    def test_stop_fill_after_latency(self):
        a = book([300, 4000, 4100, 9000], [100, 97, 96, 99], [1, 1, 0, 0])
        net, ex, kind, *_ = P.label_one(*a, 0, 1, 0.01, 0.01, 60_000)
        self.assertEqual(ex, 9000)

    def test_short_timeout(self):
        a = book([250, 1000, 61_000, 62_000], [100, 100.2, 100.1, 100.3], [0, 1, 0, 1])
        net, ex, kind, te, pe, px = P.label_one(*a, 0, -1, 0.05, 0.05, 60_000)
        self.assertEqual(kind, 3)
        self.assertEqual(ex, 62_000)  # first taker buy ≥ 250 + 60 000 + 200
        self.assertAlmostEqual(net, 1 - 100.3 * (1 + 2e-4) / (100 * (1 - 2e-4)) - 6.3e-4, 12)

    def test_second_skip_equals_tick_scan(self):
        rng = np.random.default_rng(1)
        t = np.sort(rng.integers(0, 600_000, 5000))
        p = 100 * np.exp(np.cumsum(rng.normal(0, 3e-4, 5000)))
        buy = rng.random(5000) < 0.5
        a = book(t, p, buy)
        for d in range(0, 500_000, 7_000):
            for side in (1, -1):
                r = P.label_one(*a, d, side, 0.004, 0.003, 60_000)
                # brute force
                tb, pb, ts_, ps_ = a[6], a[7], a[8], a[9]
                if side > 0:
                    k = np.searchsorted(tb, d + 200)
                    te, pe = tb[k], pb[k] * (1 + 2e-4)
                    up, dn = pe * 1.004, pe * 0.997
                else:
                    k = np.searchsorted(ts_, d + 200)
                    te, pe = ts_[k], ps_[k] * (1 - 2e-4)
                    up, dn = pe * 1.003, pe * 0.996
                m = (t > te) & (t <= te + 60_000) & ((p >= up) | (p <= dn))
                tau = t[m][0] if m.any() else None
                self.assertEqual(r[3], te)
                tx = (tau + 200) if tau is not None else te + 60_200
                if side > 0:
                    k2 = np.searchsorted(ts_, tx)
                    self.assertEqual(r[1], ts_[k2])
                else:
                    k2 = np.searchsorted(tb, tx)
                    self.assertEqual(r[1], tb[k2])


class Runs(unittest.TestCase):
    def test_death_and_jump(self):
        g0 = 0
        n = 100
        t_ms = np.arange(n) * 60_000
        act = np.ones(n, np.int8)
        net = np.full((2, n), -0.04)  # −$60 per trade → dies on the 2nd trade
        ex = np.tile(t_ms + 90_000, (2, 1))
        kind = np.full((2, n), 2, np.int8)
        tr, until, died = R.sim_run(0, n, act, net, ex, kind, t_ms, g0, 1)
        self.assertTrue(died)
        self.assertEqual([x[0] for x in tr], [0, 2])
        self.assertEqual(until, ex[0, 2])

    def test_no_trade_past_segment(self):
        t_ms = np.arange(30) * 60_000
        act = np.ones(30, np.int8)
        net = np.full((2, 30), 0.001)
        ex = np.tile(t_ms + 30_000, (2, 1))
        kind = np.ones((2, 30), np.int8)
        tr, _, _ = R.sim_run(0, 30, act, net, ex, kind, t_ms, 0, 15)
        self.assertTrue(all(t_ms[x[0]] + 16 * 60_000 <= 30 * 60_000 for x in tr))

    def test_train_rows_leak_guard(self):
        ex = np.array([50, 150, 90, -1, 400])
        net = np.array([0.1, 0.2, np.nan, 0.1, 0.3])
        u = R.train_rows(ex, net, 0, 5, 100, "all", 0)
        self.assertEqual(list(u), [0])

    def test_key_metrics(self):
        # trades: +30 TP, −50 stop, −5 timeout, −60 stop, +100 TP
        tr = [(0, 1, 0.02, 1, 1 * 3_600_000, 30.0), (1, 1, -0.03, 2, 2 * 3_600_000, -50.0), (2, -1, -0.003, 3, 3 * 3_600_000, -5.0),
              (3, 1, -0.04, 2, 4 * 3_600_000, -60.0), (4, 1, 0.07, 1, 6 * 3_600_000, 100.0)]
        km = R.key_metrics(tr, 0, 8 * 3_600_000)
        self.assertEqual((km["stops_n"], km["small_n"], km["wins_n"], km["minuses_n"]), (2, 1, 2, 3))
        self.assertAlmostEqual(km["stops_usd"], -110)
        self.assertAlmostEqual(km["small_usd"], -5)
        self.assertEqual(km["max_minus_row"], 3)
        self.assertEqual(km["max_stops_row"], 1)
        self.assertAlmostEqual(km["rr"], 65 / (115 / 3))
        self.assertAlmostEqual(km["perehigh_h"], 1.0 + 0 if False else max(1.0, 2.0))  # high at 1 h (30) → cum 15 at 6 h (no new high) → tail 7 h
        # cum: 30 (1h, high) → −20 → −25 → −85 → 15 (6 h, < 30) → tail to 8 h: 7 h
        self.assertAlmostEqual(km["perehigh_h"], 7.0)


if __name__ == "__main__":
    unittest.main()


class Data(unittest.TestCase):
    def test_e8_exact(self):
        import pyarrow as pa
        import tk965_data as D
        r = D.e8(pa.chunked_array([["0.0133440", "1418", None], ["27758667.62306988", "-0.00012"]]))
        self.assertEqual(list(r), [1334400, 141800000000, 0, 2775866762306988, -12000])

    def test_book_replay(self):
        import tk965_data as D
        run = D.book_check_factory()
        # snapshot u=10: bid 5 (q 1), ask 7 (q 1); update u=11 pu=10: ask 6 (q 2); update u=13 pu=12 (break): bid 6 → crossed with ask 6
        kind = np.array([0, 0, 1, 1], np.int8)
        side = np.array([1, -1, -1, 1], np.int8)
        px = np.array([5, 7, 6, 6], np.int64)
        qty = np.array([1, 1, 2, 3], np.int64)
        u = np.array([10, 10, 11, 13], np.int64)
        pu = np.array([-1, -1, 10, 12], np.int64)
        ex = np.array([100, 100, 200, 300], np.int64)
        # trades: buy at 7 at t=150 (top equal), buy at 5 at t=250 (impossible: below ask 6), sell at 4 at 250 (deeper than bid 5)
        tex = np.array([150, 250, 250], np.int64)
        tsd = np.array([1, 1, -1], np.int8)
        tpx = np.array([7, 5, 4], np.int64)
        first = np.ones(3, bool)
        bid, ask = np.zeros(20, np.int64), np.zeros(20, np.int64)
        st = np.array([-1, 20, 0], np.int64)
        ih, sh = np.zeros(7, np.int64), np.zeros(12, np.int64)
        msgs, snaps, breaks, crossed, chk, eq, imp, bet, last_u = run(kind, side, px, qty, u, pu, ex, tex, tsd, tpx, first, 0, 20, bid, ask, -1, st, ih, sh)
        self.assertEqual((msgs, snaps, breaks, crossed), (2, 1, 1, 1))
        self.assertEqual((chk, eq, imp, bet), (3, 1, 1, 1))
        self.assertEqual(ih[1], 1)
        self.assertEqual(last_u, 13)
