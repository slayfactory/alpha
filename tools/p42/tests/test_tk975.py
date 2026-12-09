"""TK-975 kernels on synthetic paths: take through the tick-rounded limit, stop fill at the exit-side aggressor, time stop,
no-trade when the take is behind the entry, rolling extreme index, zone-entry events."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tk975"))
import tk975 as T  # noqa: E402

E8 = 10**8


def run(tt, p, ag, qe, d=1, takes=(110,), S=(0.0,), taus=(60,), tick=1, usd=None):
    tt = np.array(tt, np.int64)
    q = np.array(p, np.int64) * d
    ag = np.array(ag, np.int8)
    usd = np.ones(len(tt)) if usd is None else np.array(usd, float)
    nc = len(takes) * len(S) * len(taus)
    kind = np.zeros(nc, np.int8)
    g = np.zeros(nc)
    g2 = np.zeros(nc)
    off = np.zeros(nc, np.int64)
    cap = np.zeros(len(takes))
    T.trade_kernel(tt, q, ag, usd, 0, 0, 0, qe * d, float(qe), tick, np.array(takes, np.int64) * d if d == 1 else np.array(takes, np.int64),
                   np.array(S, float), np.array(taus, np.int64), kind, g, g2, off, cap)
    return kind, g, g2, off, cap


def test_take_needs_print_through():
    # long from 100, limit 110, tick 1: a print AT 110 does not fill, 111 does
    k, g, _, off, cap = run([10, 20, 30, 61_000], [110, 105, 111, 100], [1, 1, 1, -1], 100, usd=[5, 5, 7, 1])
    assert k[0] == 1 and abs(g[0] - 1000.0) < 1e-9 and off[0] == 30 and cap[0] == 7


def test_take_at_touch_only_is_time_exit():
    k, g, _, _, _ = run([10, 20, 61_000, 61_010], [110, 110, 104, 103], [1, 1, 1, -1], 100)
    assert k[0] == 3 and abs(g[0] - 300.0) < 1e-9          # first exit-side aggressor print after τ = 103


def test_stop_fill_at_exit_side_aggressor_and_250():
    # stop 20 bps of 10 000 → 9 980; trigger print 9 979 (buyer aggressor) then seller prints 9 978, 9 970 (within 250 ms)
    k, g, g2, _, _ = run([10, 20, 30, 200, 400], [10_010, 9_979, 9_978, 9_970, 9_990], [1, 1, -1, -1, -1], 10_000,
                         takes=(10_100,), S=(20.0,), taus=(60,))
    assert k[0] == 2 and abs(g[0] - (-22.0)) < 1e-9 and abs(g2[0] - (-30.0)) < 1e-9


def test_take_behind_entry_is_no_trade():
    k, _, _, _, _ = run([10, 61_000], [101, 101], [1, -1], 100, takes=(100,))
    assert k[0] == 0


def test_short_side_q_space():
    # short from 100: favourable = lower price; limit 90 → q −90; through print 89
    tt = np.array([10, 20, 61_000], np.int64)
    p = np.array([91, 89, 95], np.int64)
    q = -p
    ag = np.array([-1, -1, 1], np.int8) * -1
    kind = np.zeros(1, np.int8)
    g = np.zeros(1)
    T.trade_kernel(tt, q, ag, np.ones(3), 0, 0, 0, -100, 100.0, 1, np.array([-90], np.int64), np.array([0.0]), np.array([60], np.int64),
                   kind, g, np.zeros(1), np.zeros(1, np.int64), np.zeros(1))
    assert kind[0] == 1 and abs(g[0] - 1000.0) < 1e-9


def test_roll_ext_idx_latest_max_and_age():
    x = np.array([1, 5, 3, 5, 2, 1, 0], float)
    ok = np.ones(len(x), bool)
    idx = T.roll_ext_idx(x, ok, 3, 1)
    # window for m=4 is [1, 3] → latest max at 3; for m=6 window [3, 5] → 3
    assert idx[0] == -1 and idx[4] == 3 and idx[5] == 3 and idx[6] == 3 and idx[2] == 1


def test_x_events_first_zone_entry_once():
    n = 400
    h = np.full(n, 100 * E8, np.int64)
    h[10] = 110 * E8                       # ceiling at minute 10
    o = np.full(n, 100 * E8, np.int64)
    l = o.copy()
    ok = np.ones(n, bool)
    # minute 300: open 100, high 109,8 → within 30 bps of 110 (dist 18 bps), again at 310
    h[300] = int(109.8 * E8)
    h[310] = int(109.8 * E8)
    res = T.x_events(o, h, l, ok, 0, n, 300, 240)
    ev = [e for e in res[30] if e[1] == 1]
    assert len(ev) == 1 and ev[0][0] == 300 and ev[0][2] == 110 * E8 and ev[0][3] == 10
    assert not [e for e in res[10] if e[1] == 1]      # 18 bps away: not inside the 10-bps zone
