"""TK-985 stage 1b (PS-1353 / PS-1354, critic round 16 notes a–d): tests of `tools/p42/tk985/s1b.py` on SYNTHETIC data only.

  PYTHONUTF8=1 python -m pytest tools/p42/tests/test_tk985_s1b.py -q

Covered: the cluster detector fires at the defined second and is causal (truncating the future never changes a past answer); the episode start / end (end >= t1 + 30 s, the 5-min wait counts
from the previous END and a run of the condition that began inside the wait is not an episode, truncated / undetectable episodes are dropped); the quasi-mid and the last-trade price
(5-s carry, NaN = no data, never 0); forward / prior returns and volatility; the matched-moment rules (other day, same sign, ±25 % / ±2 bps, same hour first, 5 at most); the control grid
(never inside ±15 min of an episode, never within ±5 min of a print, always readable, no NaN); exact statistics (sign test, Holm, Poisson-binomial); the BTC 3-sd minute detector (set on
the last second of the minute, causal, readable only where evaluable); the (a) windows / adverse excursion / matched pairs; the liquidation table (empty hour = not readable, side map,
dedupe, 7-day 95th percentile); `coin_month` end to end; the read writes its decision.
"""
import json
import math
import os
import sys
import tempfile

import numpy as np
import pytest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk985"))
import s1b as S  # noqa: E402

NAN = float("nan")


@pytest.fixture(autouse=True, scope="module")
def _pandas_shim():
    """a broken pandas / numpy pair (binary mismatch) raises ValueError ONCE inside pyarrow's optional pandas import and is treated as «no pandas» afterwards: take that hit here."""
    import pyarrow as pa
    try:
        pa.array([1])
    except Exception:
        pass


def prints_at(n, secs, notional=1.0):
    cnt = np.zeros(n)
    notl = np.zeros(n)
    for s in secs:
        cnt[s] += 1
        notl[s] += notional
    return cnt, notl


# ───────────────────────────── primitives ─────────────────────────────

def test_rsum_partial_window_and_values():
    x = np.arange(1.0, 8.0)
    r = S.rsum(x, 3)
    assert list(r) == [1, 3, 6, 9, 12, 15, 18]


def test_all_ok_range_and_bounds():
    ok = np.ones(100, bool)
    ok[40] = False
    pre = S.prefix_bad(ok)
    assert S.all_ok(pre, 0, 40) and not S.all_ok(pre, 0, 41) and S.all_ok(pre, 41, 100)
    assert not S.all_ok(pre, -1, 10) and not S.all_ok(pre, 50, 101) and not S.all_ok(pre, 50, 50)


# ───────────────────────────── cluster detector ─────────────────────────────

def test_cluster_fires_at_third_print_second_and_expires():
    cnt, notl = prints_at(400, [100, 110, 120])
    c = S.cluster_cond(cnt, notl, None)
    assert not c[119] and c[120] and c[159] and not c[160]
    assert list(np.flatnonzero(c)) == list(range(120, 160))


def test_cluster_first_59_seconds_never_fire():
    cnt, notl = prints_at(200, [0, 1, 2, 3])
    assert not S.cluster_cond(cnt, notl, None)[:59].any()


def test_cluster_notional_clause():
    cnt, notl = prints_at(300, [100], notional=1000.0)
    assert S.cluster_cond(cnt, notl, 500.0)[100:160].all() and not S.cluster_cond(cnt, notl, 500.0)[160]
    assert not S.cluster_cond(cnt, notl, 2000.0).any()
    assert not S.cluster_cond(cnt, notl, None).any()
    assert not S.cluster_cond(cnt, notl, np.inf).any()                      # no history day = the print clause alone
    assert not S.cluster_cond(cnt, np.zeros(300), 0.0).any()                 # zero notional never counts (n60 > 0)
    thr = np.full(300, np.inf)
    thr[130:] = 500.0                                                        # a per-second threshold array (day change)
    c = S.cluster_cond(cnt, notl, thr)
    assert not c[100:130].any() and c[130:160].all()


def test_cluster_is_causal():
    rng = np.random.default_rng(1)
    cnt = (rng.random(1500) < 0.03).astype(float)
    notl = cnt * rng.random(1500) * 100
    full = S.cluster_cond(cnt, notl, 150.0)
    assert full.any()
    for k in (80, 300, 777, 1200, 1499):
        assert S.cluster_cond(cnt[:k + 1], notl[:k + 1], 150.0)[k] == full[k]


# ───────────────────────────── episodes ─────────────────────────────

def test_episode_start_t1_end():
    cnt, notl = prints_at(600, [100, 110, 120])
    assert S.episodes(cnt, notl, None) == [(120, 120, 150)]


def test_episode_chain_extends_and_end_after_t1_plus_30():
    cnt, notl = prints_at(800, [100, 110, 120, 145, 170, 199])
    (s, t1, e), = S.episodes(cnt, notl, None)
    assert (s, t1, e) == (120, 199, 229)
    rng = np.random.default_rng(3)
    cnt = (rng.random(20000) < 0.01).astype(float)
    notl = cnt.copy()
    eps = S.episodes(cnt, notl, None)
    assert len(eps) > 5
    for s, t1, e in eps:
        assert e == t1 + 30 and e >= s and t1 >= s - 59 and cnt[t1] > 0
        assert not cnt[t1 + 1:e + 1].any()                                      # the quiet 30 s are really quiet


def test_episode_wait_counts_from_end_and_stale_tail_is_not_an_episode():
    # first episode ends at 150; a cluster at 400-410 begins INSIDE the 5-min wait (< 450): its run of the condition [410, 469] reaches past 450 but is not an episode
    cnt, notl = prints_at(900, [100, 110, 120, 400, 405, 410])
    assert S.episodes(cnt, notl, None) == [(120, 120, 150)]
    # a cluster whose run starts at 460 >= 450 is a new episode
    cnt, notl = prints_at(900, [100, 110, 120, 450, 455, 460])
    assert S.episodes(cnt, notl, None) == [(120, 120, 150), (460, 460, 490)]


def test_episode_dropped_when_end_beyond_array_or_before_detection():
    cnt, notl = prints_at(140, [100, 110, 120])
    assert S.episodes(cnt, notl, None) == []                                    # end 150 >= n
    # detection by the notional clause at a threshold change AFTER the cluster is over (end 180 < detection 200): dropped
    cnt, notl = prints_at(900, [150], notional=1000.0)
    thr = np.full(900, np.inf)
    thr[200:] = 500.0
    assert S.episodes(cnt, notl, thr) == []


def test_episodes_are_causal():
    rng = np.random.default_rng(5)
    cnt = (rng.random(30000) < 0.012).astype(float)
    notl = cnt * rng.random(30000) * 50
    full = S.episodes(cnt, notl, 90.0)
    assert len(full) > 5
    for L in (3000, 9000, 14999, 22222, 29999):
        assert S.episodes(cnt[:L], notl[:L], 90.0) == [e for e in full if e[2] < L]


# ───────────────────────────── quasi-mid / prices ─────────────────────────────

def test_carry_five_seconds_then_nan():
    x = np.zeros(20)
    x[10] = 7.0
    c = S.carry(x, 5)
    assert np.isnan(c[:10]).all() and list(c[10:15]) == [7.0] * 5 and np.isnan(c[15:]).all()


def test_quasi_mid_needs_both_sides_within_5_s():
    lb, ls = np.zeros(40), np.zeros(40)
    lb[10], ls[12] = 100.0, 98.0
    qm = S.quasi_mid(lb, ls)
    assert np.isnan(qm[:12]).all() and qm[12] == 99.0 and qm[14] == 99.0 and np.isnan(qm[15])     # the buy is 5 s old at 15 -> no data
    lb[16] = 102.0
    assert S.quasi_mid(lb, ls)[16] == 100.0 and np.isnan(S.last_trade(np.zeros(10))).all()


def test_second_last_last_write_wins():
    T = np.array([1000, 1200, 1900, 3100], np.int64)
    P = np.array([5.0, 6.0, 7.0, 8.0])
    out = S.second_last(T, P, np.array([True, True, True, True]), 0, 5)
    assert list(out) == [0, 7.0, 0, 8.0, 0]
    out2 = S.second_last(T, P, np.array([True, False, True, False]), 0, 5)
    assert list(out2) == [0, 7.0, 0, 0, 0]


def test_fwd_and_prior_ret_signs_and_nan_never_zero():
    px = np.array([100.0, 100.0, 99.0, 0.0, 101.0])
    assert S.fwd_ret(px, 1, 1) == pytest.approx(100.0)                         # price down 1 % = +100 bps
    assert S.fwd_ret(px, 2, 2) == pytest.approx(-101.0 / 99.0 * 0 + (99.0 - 101.0) / 99.0 * 1e4)
    assert math.isnan(S.fwd_ret(px, 2, 1)) and math.isnan(S.fwd_ret(px, 3, 1)) and math.isnan(S.fwd_ret(px, 4, 1)) and math.isnan(S.fwd_ret(px, -1, 1))
    assert S.prior_ret(px, 2, 2) == pytest.approx(-100.0)
    assert math.isnan(S.prior_ret(px, 1, 3)) and math.isnan(S.prior_ret(np.array([NAN, 1.0, 1.0]), 2, 2))


def test_vol_series_nan_before_enough_returns_and_positive_after():
    rng = np.random.default_rng(2)
    px = 100.0 * np.exp(np.cumsum(rng.normal(0, 1e-4, 2000)))
    v = S.vol_series(px)
    assert np.isnan(v[:300]).all() and (v[400:] > 0).all()
    assert np.nanmax(np.abs(v[400:] - 1e-4)) < 5e-5
    assert (S.vol_series(np.full(2000, 100.0))[400:] == 0).all()               # a flat price has zero vol (not a valid control)


# ───────────────────────────── matching ─────────────────────────────

def test_ret_match_rules():
    assert S.ret_match(11.0, 10.0) and S.ret_match(12.5, 10.0) and not S.ret_match(12.6, 10.0)
    assert S.ret_match(2.5, 1.0) and not S.ret_match(3.5, 1.0)                 # ±2 bps floor
    assert not S.ret_match(-11.0, 10.0) and not S.ret_match(NAN, 10.0) and not S.ret_match(10.0, NAN)


def make_C(rows):
    return dict(day=np.array([r[0] for r in rows]), hour=np.array([r[1] for r in rows]), r1=np.array([r[2] for r in rows], float), r5=np.array([r[3] for r in rows], float),
                vol=np.array([r[4] for r in rows], float), sec=np.arange(len(rows)))


def test_match_primary_filters_and_order():
    ev = dict(day=5, hour=3, r1=10.0, r5=20.0, vol=1.0)
    C = make_C([(5, 3, 10, 20, 1.0),        # 0 same day -> out
                (6, 3, 11, 21, 1.20),       # 1 ok same hour, vol dist .2
                (7, 4, 11, 21, 1.01),       # 2 ok other hour (later), vol dist .01
                (8, 3, -10, 20, 1.0),       # 3 opposite sign r1 -> out
                (9, 3, 10, 20, 1.30),       # 4 vol out of ±25 % -> out
                (10, 3, 10, 40, 1.0),       # 5 r5 out
                (11, 3, 9, 19, 1.05)])      # 6 ok same hour, vol dist .05
    assert S.match_primary(ev, C) == [6, 1, 2]                                   # same hour first (by vol closeness), then other hours
    assert S.match_primary(dict(ev, r1=NAN), C) == [] and S.match_primary(dict(ev, vol=NAN), C) == []
    many = make_C([(6 + i, 3, 10, 20, 1.0 + 0.01 * i) for i in range(9)])
    assert S.match_primary(ev, many) == [0, 1, 2, 3, 4]


def test_match_vol_line_same_hour_other_day():
    ev = dict(day=5, hour=3, r1=10.0, r5=20.0, vol=1.0)
    C = make_C([(5, 3, 0, 0, 1.0), (6, 3, -5, 99, 1.2), (7, 4, 10, 20, 1.0), (8, 3, 0, 0, 1.05), (9, 3, 0, 0, 2.0)])
    assert S.match_vol(ev, C) == [3, 1]


# ───────────────────────────── control grid ─────────────────────────────

def walk(n, seed=7, sd=2e-5):
    rng = np.random.default_rng(seed)
    return 100.0 * np.exp(np.cumsum(rng.normal(0, sd, n)))


def test_control_grid_never_near_episode_or_print_and_always_readable():
    n = 30000
    px = walk(n)
    ok = np.ones(n, bool)
    ok[20000:20010] = False
    cnt, _ = prints_at(n, [8000, 8010, 8020, 15000, 15500])
    eps = [(8020, 8020, 8050)]
    g = S.control_grid(0, px, ok, cnt, eps)
    assert len(g["sec"]) > 100
    pr = np.flatnonzero(cnt > 0)
    for c in g["sec"]:
        c = int(c)
        assert not (c - 900 <= 8050 + 900 and c + 900 >= 8020 - 900)            # the episode ± 15 min never overlaps ± 15 min of the candidate
        assert (np.abs(pr - c) > 300).all()                                     # no print within ± 5 min
        assert ok[c - 900:c + 901].all()                                        # readable ± 15 min
    for k in ("r1", "r5", "vol"):
        assert not np.isnan(g[k]).any()
    assert g["sec"].min() >= 900 and g["sec"].max() <= n - 901
    assert (g["day"] == 0).all() and g["hour"].max() < 24


def test_control_grid_empty_when_unreadable():
    n = 5000
    g = S.control_grid(0, walk(n), np.zeros(n, bool), np.zeros(n), [])
    assert len(g["sec"]) == 0


# ───────────────────────────── statistics ─────────────────────────────

def test_sign_p_exact():
    assert S.sign_p(0, 5) == pytest.approx(2 / 32) and S.sign_p(5, 5) == pytest.approx(2 / 32)
    assert S.sign_p(5, 10) == 1.0 and S.sign_p(4, 10) == pytest.approx(2 * (1 + 10 + 45 + 120 + 210) / 1024)
    assert math.isnan(S.sign_p(0, 0))


def test_holm_known_values_and_monotone():
    assert S.holm([0.01, 0.04, 0.03]) == pytest.approx([0.03, 0.06, 0.06])
    assert S.holm([0.4, 0.5]) == pytest.approx([0.8, 0.8]) and S.holm([0.9])[0] == 0.9
    assert max(S.holm([0.2, 0.3, 0.6, 0.9])) <= 1.0


def test_poisson_binomial_known_values():
    assert S.poisson_binomial_ge([0.5, 0.5], 2) == pytest.approx(0.25) and S.poisson_binomial_ge([0.5, 0.5], 1) == pytest.approx(0.75)
    assert S.poisson_binomial_ge([0.5, 0.5], 0) == pytest.approx(1.0) and S.poisson_binomial_ge([0.5, 0.5], 3) == 0.0
    ms = [0.2] * 5                                                              # = Binomial(5, 0.2)
    for obs in range(6):
        want = sum(math.comb(5, i) * 0.2 ** i * 0.8 ** (5 - i) for i in range(obs, 6))
        assert S.poisson_binomial_ge(ms, obs) == pytest.approx(want)
    assert S.poisson_binomial_ge([0.1, 0.9, 0.5], 3) == pytest.approx(0.1 * 0.9 * 0.5)


def test_one_sided_p_exact_vs_normal_switch():
    p, kind = S.one_sided_p([1, 1, 1], [0.2, 0.2, 0.2])
    assert kind == "exact" and p == pytest.approx(0.008)
    p, kind = S.one_sided_p([1] * 40 + [0] * 60, [0.3] * 100)
    assert kind == "normal" and p == pytest.approx(0.5 * math.erfc(((40 - 30) / math.sqrt(21)) / math.sqrt(2)))
    assert S.one_sided_p([0, 0], [0.3, 0.3])[0] == pytest.approx(1.0)


# ───────────────────────────── BTC minute detector ─────────────────────────────

def btc_series(nm=100, seed=11):
    rng = np.random.default_rng(seed)
    c = 100.0 * np.exp(np.cumsum(rng.normal(0, 1e-4, nm)))
    return c


def test_btc_event_on_last_second_of_the_minute_and_readable_mask():
    nm = 100
    c = btc_series(nm)
    c[70:] *= 1.01                                                              # +1 % at minute 70 (≈ 100 sd)
    m0, b0 = 5000, 5000 * 60 - 100
    n = nm * 60 + 300
    ev, okb = S.btc_events(n, b0, m0, c, np.ones(nm, bool))
    assert list(np.flatnonzero(ev)) == [(m0 + 71) * 60 - b0 - 1]            # c[70] is the close of minute m0 + 70: its last second
    assert not okb[:100 + 31 * 60].any() and okb[100 + 31 * 60:100 + 99 * 60 + 60].all()   # no sd before 30 valid returns -> not evaluable (not «no event»)
    d = c.copy()
    d[70:] = c[69] * 0.99
    assert not S.btc_events(n, b0, m0, d, np.ones(nm, bool))[0].any()          # a 3-sd FALL is not the event


def test_btc_event_causal_and_gap_not_readable():
    nm = 100
    c = btc_series(nm)
    c[70:] *= 1.01
    m0, b0 = 5000, 5000 * 60
    n = nm * 60
    ev, okb = S.btc_events(n, b0, m0, c, np.ones(nm, bool))
    c2 = c.copy()
    c2[80:] *= 1.5                                                              # change the future after the event
    ev2, okb2 = S.btc_events(n, b0, m0, c2, np.ones(nm, bool))
    assert (ev2[:(m0 + 80) * 60 - b0 - 1] == ev[:(m0 + 80) * 60 - b0 - 1]).all()
    ok = np.ones(nm, bool)
    ok[69] = False                                                              # the minute before is missing -> the return of minute 70 does not exist
    ev3, okb3 = S.btc_events(n, b0, m0, c, ok)
    assert not ev3.any() and not okb3[70 * 60:71 * 60].any()


# ───────────────────────────── (a): our trades ─────────────────────────────

def make_trade(i, per="2025", cl="open", ent=2_000_000, ext=2_900_000, trig=0, n=1000, b0=1000, events=(), last=None, notok=(), ent_px=1000.0):
    ev = {e: np.zeros(n, bool) for e in S.EVENTS}
    ok = {e: np.ones(n, bool) for e in S.EVENTS}
    for e, ks in events:
        for k in ks:
            ev[e][k] = True
    for e, a, b in notok:
        ok[e][a:b] = False
    return S.Trade(dict(id=i, line="x", period=per, mo="m", day=1, cl=cl, sig=ent - 1000, ent=ent, ext=ext, trig=trig, b0=b0, n=n, ent_px=ent_px,
                        last=np.full(n, ent_px) if last is None else last, hist_ok=True, ev=ev, ok=ok))


def test_trade_window_excludes_last_10_s_and_not_evaluable_is_none():
    t = make_trade("a", events=[("L", [400])])
    assert t.window(500, "L") == (1, 400)
    assert t.window(410, "L") == (0, None) and t.window(411, "L") == (1, 400)   # the last 10 s [k-10, k) are left out
    assert t.window(200, "L") == (None, None)                                   # window [-100, 190): starts before the array -> not evaluable
    assert t.window(310, "L") == (0, None)                                      # window [10, 300): readable, no event
    t2 = make_trade("b", events=[("L", [400])], notok=[("L", 300, 301)])
    assert t2.window(500, "L") == (None, None)                                  # one unreadable second in the window = not evaluable, never «0»
    assert t.window(500, "L", S.W_LATE) == (1, 400) and t.window(450, "L", S.W_LATE) == (0, None)


def test_trade_exc_adverse_excursion_zero_before_entry():
    last = np.full(1000, 1000.0)
    last[300:] = 1010.0
    t = make_trade("a", last=last, ent=1_000_000 + 250_000)                      # ent at second 1250 -> bar 250
    assert t.exc(700) == pytest.approx(100.0)                                    # window start 400: price 1010 vs entry 1000 -> +100 bps
    assert t.exc(700, back=300) == pytest.approx((last[400] - 1000.0) / 1000.0 * 1e4)
    assert t.exc(500, back=300) == 0.0                                           # window start 200 < entry bar 250 -> 0
    assert t.exc(100) == 0.0                                                     # window start before the array


def test_run_a_hit_rate_and_matched_pairs():
    # the stop (age 700 s -> trig bar 700): an L event inside its window [400, 690); the controls: c1, c2 none, c4 one, c3 is closed before that age
    stop = make_trade("s", cl="stop", ent=1_000_000, ext=1_705_000, trig=1_700_000, events=[("L", [500])], n=1000, b0=1000)
    c1 = make_trade("c1", ent=1_000_000, ext=2_000_000)
    c2 = make_trade("c2", ent=1_000_000, ext=2_000_000)
    c3 = make_trade("c3", ent=1_000_000, ext=1_200_000)                          # closed at age 200 s < 400 s -> not a control
    c4 = make_trade("c4", ent=1_000_000, ext=2_000_000, events=[("L", [550])])   # event inside its window at the same age -> hit
    rows = S.run_a([stop, c1, c2, c3, c4])
    r = [x for x in rows if x["event"] == "L" and x["w"] == 10 and x["set"] == 1]
    assert len(r) == 1 and r[0]["x"] == 1 and r[0]["m_n"] == 3 and r[0]["m_hit"] == 1 and r[0]["m_nd"] == 0 and r[0]["lead"] == 700 - 500 and r[0]["age_s"] == 700.0
    rb = [x for x in rows if x["event"] == "B" and x["w"] == 10 and x["set"] == 1]
    assert rb[0]["x"] == 0 and rb[0]["m"] == 0.0
    assert all(x["id"] == "s" for x in rows) and len(rows) == 3 * 2 * 2           # 3 events x 2 windows x 2 sets, stops only
    # set 2: controls whose adverse excursion at the window start differs by > 25 bps drop out
    last = np.full(1000, 1000.0)
    last[:] = 1010.0                                                             # +100 bps above the entry price 1000 everywhere
    far = make_trade("far", ent=1_000_000, ext=2_000_000, last=last)
    r2 = [x for x in S.run_a([stop, c1, far]) if x["event"] == "L" and x["w"] == 10 and x["set"] == 2][0]
    assert r2["m_n"] == 1                                                        # only c1 (excursion 0 = the stop's 0)


def test_run_a_not_evaluable_control_is_counted_apart_never_a_zero():
    stop = make_trade("s", cl="stop", ent=1_000_000, ext=1_705_000, trig=1_700_000)
    bad = make_trade("bad", ent=1_000_000, ext=2_000_000, notok=[("L", 450, 460)])
    good = make_trade("good", ent=1_000_000, ext=2_000_000)
    r = [x for x in S.run_a([stop, bad, good]) if x["event"] == "L" and x["w"] == 10 and x["set"] == 1][0]
    assert r["m_n"] == 1 and r["m_nd"] == 1 and r["m"] == 0.0


def test_a_stats_exact_p_and_ratio():
    rows = [dict(period="2025", id=i, line="x", month="m", day=i, btcmin=i, event="L", w=10, set=1, age_s=100.0, x=1, lead=100, m_n=10, m_hit=1, m_nd=0, m=0.1) for i in range(6)]
    s = S.a_stats(rows, "L", "2025", 1, 10)
    assert s["n"] == 6 and s["kind"] == "exact" and s["p"] == pytest.approx(0.1 ** 6) and s["ratio"] == pytest.approx(10.0) and s["x"] == pytest.approx(100.0)
    assert S.a_stats(rows, "L", "2026", 1, 10) == dict(n=0, all=0)
    rows2 = [dict(r, x=None) for r in rows]
    assert S.a_stats(rows2, "L", "2025", 1, 10)["n"] == 0                          # a stop whose window is not evaluable is dropped, never a «0»


# ───────────────────────────── liquidation table ─────────────────────────────

def write_hour(d, stamp, rows):
    import pyarrow as pa
    import pyarrow.parquet as pq
    os.makedirs(d, exist_ok=True)
    lag = lambda r: r[4] if len(r) > 4 else 0                                  # noqa: E731  event_time - trade_time, ms
    cols = dict(sym=[r[0] for r in rows], side=[r[1] for r in rows], trade_time=[r[2] for r in rows], event_time=[r[2] + lag(r) for r in rows], notional=[r[3] for r in rows])
    pq.write_table(pa.table(cols, schema=pa.schema([("sym", pa.string()), ("side", pa.string()), ("trade_time", pa.int64()), ("event_time", pa.int64()), ("notional", pa.float64())])), f"{d}/{stamp}.parquet")


def test_liq_table_sides_empty_hour_dedupe_and_series():
    with tempfile.TemporaryDirectory() as d1, tempfile.TemporaryDirectory() as d2:
        h0 = 1_800_000_000 // 3600 * 3600                                         # an epoch hour boundary
        import datetime as dt
        stamp = lambda h: dt.datetime.fromtimestamp(h, S.UTC).strftime("%Y-%m-%d_%H")
        write_hour(d1, stamp(h0), [("AUSDT", "SELL", (h0 + 5) * 1000 + 500, 100.0), ("AUSDT", "BUY", (h0 + 5) * 1000 + 900, 7.0), ("AUSDT", "SELL", (h0 + 5) * 1000 + 999, 50.0)])
        write_hour(d1, stamp(h0 + 3600), [])                                       # a file with no row = a dead stream = not readable
        write_hour(d2, stamp(h0), [("AUSDT", "SELL", (h0 + 9) * 1000, 999.0)])    # the same hour in the second dir is ignored
        write_hour(d2, stamp(h0 + 7200), [("AUSDT", "SELL", (h0 + 7200 + 1) * 1000, 11.0)])
        t = S.LiqTable([d1, d2])
        assert list(t.hours) == [h0 // 3600, h0 // 3600 + 2]
        ok = t.ok_seconds(h0, 3 * 3600)
        assert ok[:3600].all() and not ok[3600:7200].any() and ok[7200:].all()
        cnt, notl = t.series("AUSDT", S.SIDE_LONG, h0, 20)
        assert cnt[5] == 2 and notl[5] == 150.0 and cnt.sum() == 2                  # two SELL prints in second 5; the d2 duplicate hour is not read
        cb, nb = t.series("AUSDT", S.SIDE_SHORT, h0, 20)
        assert cb[5] == 1 and nb[5] == 7.0
        assert t.series("ZZZ", S.SIDE_LONG, h0, 20)[0].sum() == 0
        assert t.series("AUSDT", S.SIDE_LONG, h0 + 7200, 10)[1][1] == 11.0
        assert S.LiqTable([d1, d2], lo_hour=h0 // 3600 + 1).hours.tolist() == [h0 // 3600 + 2]


def test_hist95_needs_5_days_20_minutes_and_ends_at_the_cut():
    import datetime as dt
    with tempfile.TemporaryDirectory() as d:
        base = (1_800_000_000 // 86400 + 1) * 86400                                # a UTC day boundary
        stamp = lambda h: dt.datetime.fromtimestamp(h, S.UTC).strftime("%Y-%m-%d_%H")
        rng = np.random.default_rng(4)
        per_min = {}
        for day in range(7):
            rows = []
            for m in range(30):
                v = float(rng.integers(10, 1000))
                rows.append(("AUSDT", "SELL", (base + day * 86400 + m * 60 + 3) * 1000, v))
                per_min[(day, m)] = v
            write_hour(d, stamp(base + day * 86400), rows)
        cut = base + 7 * 86400
        write_hour(d, stamp(cut), [("AUSDT", "SELL", (cut + 3) * 1000, 1e9)])       # at the cut: must NOT enter the history
        t = S.LiqTable([d])
        assert t.hist95("AUSDT", S.SIDE_LONG, cut) == pytest.approx(float(np.percentile(list(per_min.values()), 95)))
        assert t.hist95("AUSDT", S.SIDE_SHORT, cut) is None                         # no short prints at all
        assert t.hist95("ZZZ", S.SIDE_LONG, cut) is None
        assert t.hist95("AUSDT", S.SIDE_LONG, base + 3 * 86400) is None             # only 3 readable days before the cut (< 5)
    with tempfile.TemporaryDirectory() as d:
        for day in range(7):
            write_hour(d, dt.datetime.fromtimestamp(base + day * 86400, S.UTC).strftime("%Y-%m-%d_%H"), [("AUSDT", "SELL", (base + day * 86400 + 3) * 1000, 5.0)])
        assert S.LiqTable([d]).hist95("AUSDT", S.SIDE_LONG, base + 7 * 86400) is None   # 7 days but only 7 non-zero minutes (< 20) -> the print clause alone


# ───────────────────────────── coin_month ─────────────────────────────

def test_coin_month_two_anchors_matched_to_other_day_and_no_data_is_nan():
    sec0 = 86400 * 20000 - 12000                                                    # the event is on day 20000, the controls of the previous day are in the first 12000 s
    n = 30000
    rng = np.random.default_rng(9)
    qm = 100.0 + np.cumsum(rng.normal(0, 0.002, n))
    lt = qm.copy()
    cnt, notl = prints_at(n, [20000, 20010, 20020], notional=1000.0)
    ok = np.ones(n, bool)
    rows, stat = S.coin_month("AUSDT", sec0, qm, lt, ok, cnt, notl, ok, None)
    assert stat["episodes_all"] == 1 and stat["episodes_readable"] == 1 and len(rows) == 2
    st, en = rows[0], rows[1]
    assert st["tag"] == "start" and st["k"] == 20020 and en["tag"] == "end" and en["k"] == 20050 and en["k"] >= 20020 + 30
    assert stat["grid"] > 50 and st["n_primary"] >= 1
    assert st["prints"] == 3 and st["dur"] == 0
    for r in rows:
        for h in S.HS:
            for key in (f"ep{h}", f"ev{h}", f"lt{h}", f"raw{h}"):
                assert key in r
        assert not math.isnan(r["ep300"]) and abs(r["raw300"]) < 1e4
    # the unreadable tape around the event: the episode is not read (not zero)
    ok2 = ok.copy()
    ok2[19980:19990] = False
    rows2, stat2 = S.coin_month("AUSDT", sec0, qm, lt, ok2, cnt, notl, ok, None)
    assert stat2["episodes_all"] == 1 and stat2["episodes_readable"] == 0 and rows2 == []


def test_coin_month_flat_quasi_mid_anchor_is_dropped_flagged_and_effects_nan():
    sec0 = 86400 * 20000 - 12000
    n = 30000
    rng = np.random.default_rng(10)
    qm = 100.0 + np.cumsum(rng.normal(0, 0.002, n))
    qm[20015:20060] = np.nan                                                        # no two-sided price at the start anchor
    cnt, notl = prints_at(n, [20000, 20010, 20020], notional=1000.0)
    ok = np.ones(n, bool)
    rows, _ = S.coin_month("AUSDT", sec0, qm, qm.copy(), ok, cnt, notl, ok, None)
    st = rows[0]
    assert st["qm_drop"] is True and math.isnan(st["ep300"]) and math.isnan(st["raw5"])


# ───────────────────────────── b_tests / read ─────────────────────────────

def fake_rows(effect, ncoins=40, eps=4, days=6, seed=0):
    rng = np.random.default_rng(seed)
    rows = []
    for c in range(ncoins):
        for e in range(eps):
            for tag in ("start", "end"):
                r = dict(sym=f"C{c}", tag=tag, k=1000 + e, day=f"2025-11-{1 + (c + e) % days:02d}", minute=(c * 7 + e) % 50, prints=3, dur=10, r1=1.0, r5=2.0, qm_drop=False, n_primary=3, n_vol=3)
                for h in S.HS:
                    v = effect + rng.normal(0, 3)
                    r[f"ep{h}"] = r[f"ev{h}"] = r[f"lt{h}"] = v
                    r[f"raw{h}"] = v
                    r[f"ep{h}d1"] = v + 0.5
                rows.append(r)
    return rows


def test_b_tests_positive_when_every_coin_moves_and_not_when_noise():
    pos = S.b_tests(fake_rows(+12.0))
    assert len(pos) == 4 and all(t["pass"] for t in pos) and all(t["coins"] == 40 for t in pos)
    neg = S.b_tests(fake_rows(0.0, seed=1))
    assert not any(t["pass"] for t in neg)
    rev = S.b_tests(fake_rows(-12.0))
    assert all(t["pass"] for t in rev)                                              # either direction counts
    small = S.b_tests(fake_rows(+3.0, seed=2))
    assert not any(t["pass"] for t in small)                                        # below 5 bps median never passes
    nan_rows = fake_rows(+12.0)
    for r in nan_rows:
        r["ep60"] = r["ep300"] = NAN
    assert all(t["coins"] == 0 for t in S.b_tests(nan_rows)) and not any(t["pass"] for t in S.b_tests(nan_rows))


def test_read_writes_decision_and_both_parts():
    with tempfile.TemporaryDirectory() as d:
        a = []
        for i in range(8):
            for per in ("2025", "2026"):
                for w in (10, 60):
                    for setno in (1, 2):
                        for e in S.EVENTS:
                            a.append(dict(period=per, id=f"{per}{i}", line="x", month="m", day=i, btcmin=i, event=e, w=w, set=setno, age_s=100.0, x=1, lead=120, m_n=10, m_hit=1, m_nd=0, m=0.1))
        json.dump(a, open(f"{d}/a-rows.json", "w"))
        json.dump(dict(trades=dict(**{"2025": 40, "2026": 40}), stops={"2025": 8, "2026": 8}, stops_trig={"2025": 8, "2026": 8}, hist_ok={"2025": [30, 40], "2026": [30, 40]}), open(f"{d}/a-counts.json", "w"))
        json.dump(fake_rows(+12.0), open(f"{d}/b-rows-0.json", "w"))
        json.dump(dict(coins=[dict(sym=f"C{c}", days_ok=30, prints=100, hist_days=20, episodes_all=8, episodes_readable=8, grid=500) for c in range(40)], liq_hours_ok=700, hours=720), open(f"{d}/b-cov-0.json", "w"))
        md = f"{d}/out.md"
        S.read(d, md)
        txt = open(md, encoding="utf-8").read()
        assert "## (a)" in txt and "## (b)" in txt and "## Decision" in txt
        assert "(a) positive" in txt and "(b) не ясно — the rule fired" in txt and "priority for stages 2–4" in txt
        assert "(b) primary: the pre-registered rule fired — " in txt and "start 60 s" in txt
        assert "Forward clock" in txt and "detection + 1 s" in txt
    with tempfile.TemporaryDirectory() as d:
        json.dump(fake_rows(0.0, seed=5), open(f"{d}/b-rows-0.json", "w"))
        json.dump(dict(coins=[], liq_hours_ok=0, hours=720), open(f"{d}/b-cov-0.json", "w"))
        S.read(d, f"{d}/out.md")
        txt = open(f"{d}/out.md", encoding="utf-8").read()
        assert "(a) not run; (b) not shown as defined" in txt and "(b) primary: not shown" in txt and "no verdict until both parts have run" in txt


def test_control_hist_counts_moments_by_rise_and_cluster_and_excludes_our_trades_and_missing_hours():
    n = 1500
    px = np.full(n, 100.0)
    px[700:] = 101.0                                                             # +1 % step at second 700: a window [t - 300, t - 10) holds it for t in 710 .. 1000
    cs, ns = np.zeros(n), np.zeros(n)
    cs[800:803] = 1.0                                                            # 3 short-liquidation prints at 800 .. 802: print clause holds from 802
    ok, lok = np.ones(n, bool), np.ones(n, bool)
    life = np.zeros(n, np.int8)
    h = S.control_hist(px, ok, lok, cs, ns, None, life)
    nb = len(S.RISE_EDGES) - 1
    b0 = int(np.searchsorted(S.RISE_EDGES, 0.0, side="right") - 1)
    b100 = int(np.searchsorted(S.RISE_EDGES, 100.0, side="right") - 1)
    assert sum(h["n"]) + h["n_out"] == len(range(360, n, 5)) and len(h["n"]) == nb
    assert h["n"][b100] > 0 and h["L"][b100] > 0 and h["P"][b100] == h["L"][b100] and h["c3"][b100] == h["L"][b100]
    assert h["c1"][b100] >= h["c2"][b100] >= h["c3"][b100] and h["L"][b0] > 0                    # moments before the step also see the cluster (it is later than the step only for t > 802)
    assert sum(h["L"]) < sum(h["n"])
    life[600:1000] = 1                                                           # one of our trades covers the step: those moments are not controls
    h2 = S.control_hist(px, ok, lok, cs, ns, None, life)
    assert sum(h2["n"]) < sum(h["n"]) and h2["n"][b100] == 0
    lok2 = lok.copy()
    lok2[400:1100] = False                                                       # no liquidation hour there: NO DATA, not zero prints
    h3 = S.control_hist(px, ok, lok2, cs, ns, None, np.zeros(n, np.int8))
    assert sum(h3["n"]) < sum(h["n"]) and h3["n"][b100] == 0 and sum(h3["L"]) <= sum(h["L"])


def test_liq_table_buckets_prints_by_event_time_not_trade_time():
    """critic round 18 A1: T in second s, E = T + 1007 ms (feed regime from 14.04.2026) -> the print counts in second s + 1."""
    with tempfile.TemporaryDirectory() as d:
        h0 = 1_800_000_000 // 3600 * 3600
        import datetime as dt
        stamp = dt.datetime.fromtimestamp(h0, dt.timezone.utc).strftime("%Y-%m-%d_%H")
        write_hour(d, stamp, [("AAAUSDT", "BUY", (h0 + 100) * 1000 + 900, 7.0, 1007)])
        t = S.LiqTable([d])
        cnt, _ = t.series("AAAUSDT", S.SIDE_SHORT, h0 + 100, 3)
        assert list(cnt) == [0.0, 1.0, 0.0]
