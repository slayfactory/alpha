"""TK-1125 setups.py: the wick definition on synthetic bars and the tape columns on a synthetic tape (run: PYTHONPATH=tools/p42/tk1125 python -m pytest tools/p42/tk1125/test_setups.py -q)."""
import sys
import types

import numpy as np

import setups as st


def flat_bars(n=3 * st.D, price=100.0, step=0.1):
    """A quiet saw-tooth: a candle range of 2 steps, so NATR is about 0.002."""
    o = np.full(n, price)
    c = np.full(n, price)
    h = np.full(n, price + step)
    l = np.full(n, price - step)
    q = np.full(n, 1000.0)
    return o, h, l, c, q


def test_down_wick_is_found_and_the_up_wick_is_its_mirror():
    o, h, l, c, q = flat_bars()
    m = 2 * st.D + 100
    l[m] = 96.0                                   # a 4 % lower wick on a flat body
    natr, out = st.bar_events(o, h, l, c, q)
    assert list(out) == [1] and list(out[1]["i"]) == [m]
    assert abs(out[1]["depth"][0] - 0.04) < 1e-9
    assert out[1]["z"][0] > 5                     # 4 price units against a NATR of about 0.002 -> far above 5 candle ranges
    o2, h2, l2, c2, q2 = flat_bars()
    h2[m] = 104.0
    _, out2 = st.bar_events(o2, h2, l2, c2, q2)
    assert list(out2) == [-1] and list(out2[-1]["i"]) == [m]


def test_a_wick_under_twice_the_body_is_not_an_event_and_the_lookback_day_is_never_one():
    o, h, l, c, q = flat_bars()
    m = 2 * st.D + 100
    c[m], h[m], l[m] = 101.5, 101.5, 97.5          # body 1.5 (100 -> 101.5), lower wick 2.5, share 2.5 / 4.0 = 0.625: the wick is under 2 x body (3.0), so no event
    _, out = st.bar_events(o, h, l, c, q)
    assert out == {}
    o, h, l, c, q = flat_bars()
    l[st.D // 2] = 90.0                            # inside the first day: lookback only
    _, out = st.bar_events(o, h, l, c, q)
    assert out == {}


def test_natr_uses_only_candles_before():
    o, h, l, c, q = flat_bars()
    m = 2 * st.D + 100
    h[m] = 150.0
    natr, _ = st.bar_events(o, h, l, c, q)
    assert abs(natr[m] - 0.002) < 1e-9             # the spike candle itself is not in its own NATR
    assert natr[m + 1] > natr[m]


def test_event_rows_return_and_tape_columns(monkeypatch):
    """One down wick on a synthetic tape: centre 100, extreme 96 at t0 + 5 s, back above half (98) 0.5 s later and to the centre 3 s later."""
    day = 20_000
    t0 = day * 86_400_000
    rows = []
    for s in range(0, 1200):                     # a print each second at 100 for 20 min, notional 1000
        rows.append((t0 + s * 1000, 100.0, 1000.0, True))
    T = t0 + 700_000
    rows = [r for r in rows if not (T - 3000 < r[0] < T + 5000)]
    rows += [(T - 900, 99.0, 500.0, False), (T - 200, 98.0, 800.0, False), (T, 96.0, 3000.0, False), (T + 500, 98.5, 1500.0, True), (T + 1200, 99.5, 900.0, True), (T + 3000, 100.0, 700.0, True)]
    rows.sort()
    arr = np.array(rows, dtype=float)
    t = arr[:, 0].astype(np.int64)
    pe8 = np.round(arr[:, 1] * 1e8).astype(np.int64)
    stub = types.ModuleType("ev_tape")
    stub.read_day_file = lambda path, d: (t, pe8, arr[:, 2], arr[:, 3] > 0)
    monkeypatch.setitem(sys.modules, "ev_tape", stub)
    minute = T // 60_000
    ev = dict(coin=np.array([0]), side=np.array([1]), minute=np.array([minute]), z=np.array([9.0]), rank=np.array([0.95]), natr=np.array([0.003]), q=np.array([1.0]), q60=np.array([1.0]),
              depth=np.array([0.04]), ret=np.array([0.0]), lo=np.array([96.0]), hi=np.array([100.0]), px=np.array([100.0]))
    out, status = st.event_rows(("TESTUSDT", "2024-10-04", day, ev))
    assert status == "ok" and out.shape[0] == 1
    r = {c: out[0, i] for i, c in enumerate(st.COLS)}
    assert r["recon"] == 1.0 and r["px"] == 96.0 and r["tx_ms"] == T
    assert abs(r["depth_c"] - 0.04) < 5e-3        # the EMA centre is 100 up to the 3 s of lower prints
    assert abs(r["half_s"] - 0.5) < 1e-9          # 98.5 >= 96 + 0.5 x (centre - 96) at T + 500 ms
    assert abs(r["cen_s"] - 3.0) < 1e-9
    assert r["N_m05"] == 3800.0 and r["N_p05"] == 1500.0 and abs(r["repeat"] - 1500.0 / 3800.0) < 1e-9     # (T - 500, T] holds the prints at T - 200 and T
    assert r["with_p1"] == 1.0                     # the only taker prints in (T, T + 1 s] are buys (the side +1 is a buy of the return)
    assert r["fall_s"] >= 0 and r["width_s"] >= 0.5
