"""TK-985 amendment 10: tests of the event-rule code (ev_tape / ev_rules / ev_cf / ev_twin / ev_read) on SYNTHETIC data only.

  PYTHONUTF8=1 python -m pytest tools/p42/tests/test_tk985_ev.py -q

Covered (amendment 10 §2): each rule fires / does not fire at the defined second; causality (changing bars after t_fire does not change t_fire); the counterfactual of a rule that
never fires = the base row exactly; the stop-move path (hit / no hit / base stop tighter); the other actions; the twin firing count = the rule's count; the tape bars; the store guard
(days >= 2026-11-14 are never opened); first-come / record merging; the read runs.

Amendment 13 (critic round 13, V1 – V7; section at the end of the file): the class dict and the event-family-first read; t_min and b_t on a toy set; the unconditional rate on toy tapes
(hand counts + brute force) and the reasons; the E3 comparator (equals the E3 action when the burst fires at the same trigger; holds every hard stop without a burst; base row for a trade
without a hard stop); E1 (no lower low, stop behind the window high), E4 (3 sigma, BTC short-liquidation burst), E5 (liquidation fuel after the break), E7 (stop behind the flip window's
high), E8 (cluster by prints / notional) fire / do not fire at the defined second; causality of the new clauses; the E11 no-read rule; liquidation coverage; `uncond.csv` from the driver.
"""
import csv
import json
import math
import os
import sys
import tempfile

import numpy as np
import pytest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk985"))
import ev_cf as C  # noqa: E402
import ev_read as RD  # noqa: E402
import ev_rules as R  # noqa: E402
import ev_tape as T  # noqa: E402
import ev_twin as W  # noqa: E402

SIG = 1_700_000_000_123
ENT = SIG + 4
EXT = ENT + 1_300_000
E = 10_000_000_000                      # 100.0 in e8
LEVEL = int(E / 1.0025)
E2PX = int(LEVEL * 1.0005)
B0 = SIG // 1000 - 1800
KS = 1800
NAFTER = 2400
N = KS + NAFTER
SZ = 250_000_000
XPX = int(E * 0.99)                     # base exit price (profit 1 %)


def mk(rule_orders="single", exit_px=XPX, exit_kind="rt", n=N, stop_fill=False, ext=EXT):
    """Flat synthetic tape + a one-lot (or two-lot) engine trade. Returns (meta, bars) with every array a plain numpy array the tests may edit."""
    p = np.full(n, float(E))
    bars = dict(b0=np.int64(B0), hi=p.copy(), lo=p.copy(), first=p.copy(), last=p.copy(), bv=np.ones(n), sv=np.ones(n), qty=np.full(n, 2.0 / (E / 1e8)),
                cnt=np.ones(n, np.int32), ok=np.ones(n, bool), xp=np.full(n + 1, E, np.int64), xt=(B0 + np.arange(n + 1)) * 1000 + 10,
                liq_long=np.zeros(n), liq_short=np.zeros(n), liq_ok=np.ones(n, bool), liq_long_n=np.zeros(n))
    bars["xp"][n] = 0
    bars["xt"][n] = 0
    m0 = (SIG - 3_600_000) // 60_000
    r = np.where(np.arange(130) % 2 == 0, 1e-4, -1e-4)
    r[0] = 0.0
    c = np.round(E * np.cumprod(1 + r)).astype(np.int64)
    bars.update(btc_m0=np.int64(m0), btc_c=c, btc_ok=np.ones(130, bool), btc_liq_short=np.zeros(130), btc_liq_ok=np.ones(130, bool))
    orders = [[0, "e1", "fill", ENT, E, SZ, "", 0], [1, "e2", "place", ENT, E2PX, SZ, "e2 at level - d", 0], [0, "stop", "place", ENT, int(E * 1.025), SZ, "entry", 0]]
    if rule_orders == "single":
        orders.append([1, "e2", "cancel", ext, E2PX, SZ, "lot 1 closed first", 0])
    else:                                                              # two lots: lot 2 fills 10 s after the entry
        orders += [[1, "e2", "fill", ENT + 10_000, E2PX, SZ, "later", 0], [1, "stop", "place", ENT + 10_000, int(E2PX * 1.025), SZ, "entry", 0],
                   [1, "rt", "fill", ext, exit_px, SZ, "rt", 0]]
    if stop_fill:
        orders.append([0, "stop", "fill", ext, exit_px, SZ, "stop", ext - 4])
    else:
        orders.append([0, "rt" if exit_kind == "rt" else "stop", "fill", ext, exit_px, SZ, exit_kind, 0])
    lots = R.parse_lots(orders)
    base = {k: v for k, v in lots.items() if k >= 0}
    pnl = 5.0 * C.book_pnl(base)
    last_kind = "stop" if stop_fill or exit_kind == "stop" else "rt"
    meta = dict(sym="TESTUSDT", w="y08", line="K0N", period="2025", mo="2025-11", sig=SIG, ent=ENT, ext=ext, level_e8=LEVEL, kind=last_kind, pnl=pnl, fund=0.0,
                cl="stop" if last_kind == "stop" else ("win" if pnl > 0 else "small"), orders=orders, cut=False, fc0=1, fc5=None, id="TESTUSDT-%d" % SIG, iso=False, n=n)
    return meta, bars


def ctx_of(meta, bars, book=None):
    return R.Ctx(meta, bars, book)


def t_of(k):
    return (B0 + k + 1) * 1000


# ───────────────────────────── ledger ─────────────────────────────

def test_ledger_reproduces_engine_rows():
    """the two real engine rows of /data/tk985/p3/run/y08/x_e25_cn (AUCTIONUSDT rt with one take, CUSDT hard stop): net to 1e-5."""
    a = dict(ent_ms=1, ent_px=1092590730, size=250_000_000, outs=[(2, 1074422214, 15_625_000, True, "take"), (3, 1091309120, 234_375_000, False, "rt")])
    b = dict(ent_ms=1, ent_px=36178382, size=250_000_000, outs=[(3, 39230922, 250_000_000, False, "stop")])
    assert C.lot_pnl(a) == pytest.approx(0.380320, abs=1e-5)
    assert C.lot_pnl(b) == pytest.approx(-21.257819, abs=1e-5)


def test_recon_error_zero_on_synthetic():
    meta, bars = mk()
    assert C.recon_error(ctx_of(meta, bars)) < 1e-9


# ───────────────────────────── rules: fire / not fire ─────────────────────────────

def test_E1_fires_at_the_defined_second_and_not_when_price_moves():
    meta, bars = mk()
    bars["sv"][1900:1930] = 2.0                                   # 30 s of 2 x the median 30-s sum 30 -> the window ending at 1929 is exactly 60
    ctx = ctx_of(meta, bars)
    assert R.fire(ctx, "E1") == (t_of(1929), "P")
    bars["sv"][1900:1930] = 1.9
    assert R.fire(ctx_of(meta, bars), "E1") is None
    bars["sv"][1900:1930] = 2.0
    ramp = E * (1 - 5e-4 * np.clip((np.arange(N) - 1899) / 30.0, 0, 1))      # 5 bp move in the window
    for k in ("hi", "lo", "first", "last"):
        bars[k] = ramp.copy()
    assert R.fire(ctx_of(meta, bars), "E1") is None


def test_E1_calm_is_no_lower_low_not_the_endpoints():
    """amendment 13 / V5: calm = no bar low below the window's first-bar low by more than 1 bp. A dip-and-back is NOT calm; a rise is; a 0.5-bp dip is."""
    meta, bars = mk()
    bars["sv"][1900:1930] = 2.0                                   # only the window 1900 .. 1929 reaches 2 x the median
    bars["lo"][1910] = E * (1 - 5e-4)                             # a 5-bp dip inside the window and back at the end: the endpoints are equal (the old rule fired)
    assert R.fire(ctx_of(meta, bars), "E1") is None
    bars["lo"][1910] = E * (1 - 0.5e-4)                           # 0.5 bp: within the 1-bp tolerance
    assert R.fire(ctx_of(meta, bars), "E1") == (t_of(1929), "P")
    meta, bars = mk()
    bars["sv"][1900:1930] = 2.0
    for k in ("hi", "lo", "first", "last"):
        bars[k][1915:] = E * (1 + 5e-4)                           # price lifts 5 bp inside the window: no lower low
    assert R.fire(ctx_of(meta, bars), "E1") == (t_of(1929), "P")
    meta, bars = mk()
    bars["sv"][1900:1930] = 2.0
    bars["lo"][1899] = E * (1 - 5e-4)                             # a low BEFORE the window does not count (the window starts at the bar 1900)
    assert R.fire(ctx_of(meta, bars), "E1") == (t_of(1929), "P")


def test_E1_not_in_state_B_or_N():
    meta, bars = mk()
    bars["sv"][1900:1930] = 2.0
    bars["lo"][1850:] = LEVEL * 0.998                              # the break comes first -> state B
    assert R.fire(ctx_of(meta, bars), "E1") is None


def test_E2_exhaustion_after_30_quiet_seconds():
    meta, bars = mk()
    bars["sv"][KS + 1:] = 0.0
    assert R.fire(ctx_of(meta, bars), "E2") == (t_of(KS + 30), "P")
    meta, bars = mk()
    assert R.fire(ctx_of(meta, bars), "E2") is None               # sells go on: 30 >= 1/3 x 30


def test_E3_stop_hunt_burst_at_the_trigger_bar():
    meta, bars = mk(stop_fill=True, exit_px=int(E * 1.03))
    kt = (EXT - 4) // 1000 - B0
    bars["bv"][kt - 4:kt + 1] = [1, 1, 1, 1, 11]                   # 5-s taker-buy 15 = 3 x the median 5-s sum 5
    assert R.fire(ctx_of(meta, bars), "E3") == (t_of(kt), "P")
    bars["bv"][kt - 4:kt + 1] = [1, 1, 1, 1, 10]
    assert R.fire(ctx_of(meta, bars), "E3") is None
    meta, bars = mk(exit_kind="rt")                                # no hard-stop exit -> no E3
    bars["bv"][-10:] = 50
    assert R.fire(ctx_of(meta, bars), "E3") is None


def test_E4_leader_up_three_sigma():
    """amendment 13 / V5: the BTC minute return >= 3 sigma (was > 1 sigma)."""
    meta, bars = mk()
    c = bars["btc_c"].copy()
    i = 75
    c[i:] = np.round(c[i:] * (1 + 5e-4)).astype(np.int64)         # +5 bp in minute 75 on a -1 bp base = +4 bp; sigma of the alternating +-1 bp returns ~ 1.01 bp -> 3.96 sigma
    bars["btc_c"] = c
    m0 = int(bars["btc_m0"])
    assert R.fire(ctx_of(meta, bars), "E4") == ((m0 + i + 1) * 60_000, "P")
    meta, bars = mk()
    assert R.fire(ctx_of(meta, bars), "E4") is None               # +1 bp returns are not above their own sigma
    meta, bars = mk()
    c = bars["btc_c"].copy()
    c[i:] = np.round(c[i:] * (1 + 2.5e-4)).astype(np.int64)       # a +1.5 bp minute = 1.5 sigma: the old rule (> 1 sigma) fired, the new one does not
    bars["btc_c"] = c
    assert R.fire(ctx_of(meta, bars), "E4") is None


def _btc_noise(bars, upto=60):
    """BTC short-liquidation notional 1 .. 7 per minute over the minutes 0 .. upto - 1 (before the position: the minute ends of the minutes >= 60 are the first inside it), 0 after."""
    bars["btc_liq_short"] = np.zeros(130)
    bars["btc_liq_short"][:upto] = (np.arange(upto) % 7) + 1.0


def test_E4_btc_short_liquidation_burst():
    """amendment 13 / V5: a BTC short-liquidation burst = the minute's notional > 0 and >= the MAX of the previous <= 60 minutes (round 17 item 2); no price move needed."""
    meta, bars = mk()
    _btc_noise(bars)
    m0, i = int(bars["btc_m0"]), 75
    p95 = float(bars["btc_liq_short"][i - 60:i].max())
    assert p95 == 7.0
    bars["btc_liq_short"][i] = p95                                 # equal to the max: fires (>=)
    assert R.fire(ctx_of(meta, bars), "E4") == ((m0 + i + 1) * 60_000, "P")
    bars["btc_liq_short"][i] = p95 - 0.01
    assert R.fire(ctx_of(meta, bars), "E4") is None
    bars["btc_liq_short"][30] = 100.0                              # one earlier spike lifts the max to 100 (the 95th pct stays 7): a minute of 50 is no longer a burst
    bars["btc_liq_short"][i] = 50.0
    assert R.fire(ctx_of(meta, bars), "E4") is None
    bars["btc_liq_short"][i] = 100.0
    assert R.fire(ctx_of(meta, bars), "E4") == ((m0 + i + 1) * 60_000, "P")
    meta, bars = mk()                                             # nothing before: the 95th pct is 0, any positive notional is a burst; zero is not (> 0)
    bars["btc_liq_short"][i] = 1.0
    assert R.fire(ctx_of(meta, bars), "E4") == ((m0 + i + 1) * 60_000, "P")
    bars["btc_liq_short"][i] = 0.0
    assert R.fire(ctx_of(meta, bars), "E4") is None


def test_E4_liquidation_burst_needs_data():
    meta, bars = mk()
    _btc_noise(bars)
    bars["btc_liq_short"][75] = 50.0
    assert R.fire(ctx_of(meta, bars), "E4") is not None
    bars["btc_liq_ok"][75] = False                                 # the minute has no hour file: not evaluated
    assert R.fire(ctx_of(meta, bars), "E4") is None
    bars["btc_liq_ok"][75] = True
    bars["btc_liq_ok"][15:60] = False                              # fewer than 30 minutes with data among the previous 60 (15 left)
    assert R.fire(ctx_of(meta, bars), "E4") is None
    meta, bars = mk()
    bars.pop("btc_liq_short")
    bars.pop("btc_liq_ok")                                         # a tape without the BTC liquidation arrays: the price part only
    assert R.fire(ctx_of(meta, bars), "E4") is None
    assert C.row(ctx_of(meta, bars), "E4")["btc_liq"] == "none"


def test_E4_down_move_does_not_fire():
    meta, bars = mk()
    c = bars["btc_c"].copy()
    c[75:] = np.round(c[75:] * (1 - 5e-4)).astype(np.int64)
    bars["btc_c"] = c
    assert R.fire(ctx_of(meta, bars), "E4") is None


def _break(bars, kb=2000):
    bars["lo"][kb:] = LEVEL * 0.998
    bars["last"][kb:] = LEVEL * 0.998
    bars["hi"][kb:] = LEVEL * 0.998
    bars["first"][kb:] = LEVEL * 0.998
    bars["xp"][kb + 1:N] = int(LEVEL * 0.998)


def test_E5_break_with_liquidation_fuel():
    """amendment 13 / V5: fuel = long liquidations of the coin in the 30 s AFTER the break bar (> 0 and >= the 30-min median of the 30-s sums); the volume clause is gone."""
    meta, bars = mk()
    _break(bars)                                                   # break bar kb = 2000: the 30 s after it are the bars 2001 .. 2030
    bars["liq_long"][2001] = 1.0                                   # no liquidation before the signal: the median is 0, any positive fuel counts
    assert R.fire(ctx_of(meta, bars), "E5") == (t_of(2030), "B")
    bars["liq_long"][2001] = 0.0
    assert R.fire(ctx_of(meta, bars), "E5") is None                # no fuel at all (> 0 fails)
    bars["liq_long"][2031] = 5.0
    assert R.fire(ctx_of(meta, bars), "E5") is None                # the 31st second after the break is not in the window
    bars["liq_long"][1990:2000] = 50.0
    assert R.fire(ctx_of(meta, bars), "E5") is None                # liquidations BEFORE the break are not fuel
    meta, bars = mk()
    _break(bars)
    bars["sv"][2001:2031] = 2.0                                    # the old volume clause no longer fires
    assert R.fire(ctx_of(meta, bars), "E5") is None
    meta, bars = mk()
    bars["liq_long"][2001] = 1.0                                   # no break -> not B
    assert R.fire(ctx_of(meta, bars), "E5") is None


def test_E5_fuel_against_the_30_min_median_and_missing_files():
    meta, bars = mk()
    _break(bars)
    bars["liq_long"][0:1800:10] = 1.0                              # every 10th second of the pre-signal 30 min: each rolling 30-s sum is 3 -> median 3
    bars["liq_long"][2001:2031] = 0.0
    bars["liq_long"][2005] = 2.0
    assert R.fire(ctx_of(meta, bars), "E5") is None                # 2 < 3
    bars["liq_long"][2005] = 3.0
    assert R.fire(ctx_of(meta, bars), "E5") == (t_of(2030), "B")   # 3 >= 3
    bars["liq_ok"][100] = False
    assert R.fire(ctx_of(meta, bars), "E5") is None                # a hole in the reference window: not evaluable
    assert R.ref_status(ctx_of(meta, bars))["lq30"] is False
    bars["liq_ok"][100] = True
    bars["liq_ok"][2010] = False
    assert R.fire(ctx_of(meta, bars), "E5") is None                # a hole in the 30 s after the break


def test_E6_no_fuel_at_the_signal():
    meta, bars = mk()
    bars["sv"][KS - 60:KS] = 0.5                                   # last 60 s = 30 < the median 60
    assert R.fire(ctx_of(meta, bars), "E6") == (SIG, "S")
    meta, bars = mk()
    assert R.fire(ctx_of(meta, bars), "E6") is None               # 60 == median: strict <


def test_E7_flow_flip_after_profit():
    meta, bars = mk()
    for k in ("hi", "lo", "first", "last"):
        bars[k][1900:] = E * 0.994
    bars["bv"][1900:] = 100.0
    assert R.fire(ctx_of(meta, bars), "E7") == (t_of(1900), "B")      # 0.6 % in profit is already 0.35 % beyond the level: state B
    meta, bars = mk()
    for k in ("hi", "lo", "first", "last"):
        bars[k][1900:] = E * 0.996                                 # MFE 0.4 % < 0.5 %
    bars["bv"][1900:] = 100.0
    assert R.fire(ctx_of(meta, bars), "E7") is None


def test_E8_liquidation_flow_ends():
    meta, bars = mk("two", exit_px=int(E * 0.99))
    for k in ("hi", "lo", "first", "last"):
        bars[k][1850:] = E * 0.998                                 # in profit, still above the level (0.9975 E): state F
    bars["liq_long"][1850:1910] = 5.0
    bars["liq_long_n"][1850:1910] = 1.0                             # a print every second (round 17 item 1: the reference 95th pct is 0 here, so the count clause alone decides)
    assert R.fire(ctx_of(meta, bars), "E8") == (t_of(1939), "F")
    for k in ("hi", "lo", "first", "last"):
        bars[k][1850:] = E * 0.995                                 # beyond the level by more than 0.1 %: state B
    assert R.fire(ctx_of(meta, bars), "E8") == (t_of(1939), "B")
    bars["liq_ok"][:] = False                                      # no liquidation file: not evaluable
    assert R.fire(ctx_of(meta, bars), "E8") is None
    bars["liq_ok"][:] = True
    bars["liq_long"][1850:1910] = 0.0                              # no long liquidation before the quiet 30 s
    bars["liq_long_n"][1850:1910] = 0.0
    assert R.fire(ctx_of(meta, bars), "E8") is None


def test_E8_not_in_P():
    meta, bars = mk()                                              # single lot, no break: state P, never F or B
    for k in ("hi", "lo", "first", "last"):
        bars[k][1850:] = E * 0.998
    bars["liq_long"][1850:1910] = 5.0
    assert R.fire(ctx_of(meta, bars), "E8") is None


def _e8_scene():
    """state F, in profit; the pre-signal 30 min holds 1.0 of long liquidations every 20th second (each 60-s sum = 3 -> the 95th pct = 3)."""
    meta, bars = mk("two", exit_px=int(E * 0.99))
    for k in ("hi", "lo", "first", "last"):
        bars[k][1850:] = E * 0.998
    bars["liq_long"][0:1800:20] = 1.0
    return meta, bars


def test_E8_cluster_by_three_prints_or_by_notional():
    """amendment 13 / V5: start = a cluster in 60 s (>= 3 prints OR notional > 0 and >= the 95th pct of the 60-s notional of the 30 min before the signal), end = 30 s of zero."""
    meta, bars = _e8_scene()
    for k in (1850, 1860, 1870):                                   # three small prints (0.1 each: far below the 95th pct 3): the count clause alone
        bars["liq_long"][k], bars["liq_long_n"][k] = 0.1, 1
    assert R.fire(ctx_of(meta, bars), "E8") == (t_of(1900), "F")  # the last print at 1870, 30 quiet seconds 1871 .. 1900
    bars["liq_long"][1870], bars["liq_long_n"][1870] = 0.0, 0     # only two prints and 0.2 < 3: not a cluster
    assert R.fire(ctx_of(meta, bars), "E8") is None
    meta, bars = _e8_scene()
    bars["liq_long"][1870], bars["liq_long_n"][1870] = 3.0, 1      # one print of notional 3 >= the 95th pct 3: the notional clause alone
    assert R.fire(ctx_of(meta, bars), "E8") == (t_of(1900), "F")
    bars["liq_long"][1870] = 2.9
    assert R.fire(ctx_of(meta, bars), "E8") is None
    meta, bars = _e8_scene()
    bars["liq_ok"][5] = False                                      # a hole in the reference window: not evaluable
    bars["liq_long"][1870], bars["liq_long_n"][1870] = 30.0, 1
    assert R.fire(ctx_of(meta, bars), "E8") is None
    assert R.ref_status(ctx_of(meta, bars))["lq60"] is False


def test_E8_cluster_end_is_30_quiet_seconds_and_a_zero_reference_needs_a_positive_print():
    meta, bars = _e8_scene()
    for k in (1850, 1860, 1870):
        bars["liq_long"][k], bars["liq_long_n"][k] = 0.1, 1
    bars["liq_long"][1890], bars["liq_long_n"][1890] = 0.1, 1      # a fourth print inside the quiet window: the end moves to 1890 + 30; the cluster window ending then has 1 print only
    f = R.fire(ctx_of(meta, bars), "E8")
    assert f is None or f[0] > t_of(1900)                          # never at 1900: the 30-s window 1871 .. 1900 is not quiet
    meta, bars = mk("two", exit_px=int(E * 0.99))                 # no liquidation in the reference window: the 95th pct is 0
    for k in ("hi", "lo", "first", "last"):
        bars[k][1850:] = E * 0.998
    bars["liq_long"][1870], bars["liq_long_n"][1870] = 0.1, 1
    assert R.fire(ctx_of(meta, bars), "E8") is None                # round 17 item 1: p95 = 0 -> the notional clause is off, ONE print is not a cluster
    for k in (1850, 1860):
        bars["liq_long"][k], bars["liq_long_n"][k] = 0.1, 1
    assert R.fire(ctx_of(meta, bars), "E8") == (t_of(1900), "F")  # three prints: the count clause alone
    for k in (1850, 1860, 1870):
        bars["liq_long"][k], bars["liq_long_n"][k] = 0.0, 0
    assert R.fire(ctx_of(meta, bars), "E8") is None                # no print: not a cluster


def _book(wall_mult, wall_price_idx=10, n_lv=100):
    bp = E - np.arange(n_lv) * 1_000_000                          # 100.00, 99.99 ... (levels between the price and the level 99.75: first 26)
    bq = np.full(n_lv, 1000, np.int64)
    bq[wall_price_idx] = int(1000 * wall_mult)
    return dict(cap_t=np.array([ENT]), cap_off_b=np.array([0, n_lv]), bp=bp.astype(np.int64), bq=bq)


def test_E9_wall_between_price_and_level():
    meta, bars = mk()
    assert R.fire(ctx_of(meta, bars, _book(10)), "E9") == (SIG, "S")
    assert R.fire(ctx_of(meta, bars, _book(3)), "E9") is None
    assert R.fire(ctx_of(meta, bars, _book(10, wall_price_idx=60)), "E9") is None    # the big level lies BELOW the level
    assert R.fire(ctx_of(meta, bars, None), "E9") is None                             # no book: no firing


def test_E10_stall_in_P_only():
    meta, bars = mk()
    assert R.fire(ctx_of(meta, bars), "E10") == (t_of(KS + 530), "P")
    meta, bars = mk("two", exit_px=int(E * 0.99))                  # lot 2 filled after 10 s: state F at 530 s
    assert R.fire(ctx_of(meta, bars), "E10") is None


def test_E11_trap_after_break():
    meta, bars = mk()
    _break(bars)
    bars["sv"][1971:2001] = 3.0                                    # the 30 s that made the break: 90
    for k in ("hi", "lo", "first", "last"):
        bars[k][2050:] = E                                         # back above the level
    bars["bv"][2050:2120] = 10.0
    ctx = ctx_of(meta, bars)
    ref = 90.0
    exp = next(k for k in range(2050, N) if bars["bv"][k - 29:k + 1].sum() > ref)
    assert R.fire(ctx, "E11") == (t_of(exp), "B")
    meta, bars = mk()
    _break(bars)
    bars["sv"][1971:2001] = 3.0
    assert R.fire(ctx_of(meta, bars), "E11") is None               # never returned through the level


def test_E12_is_never_evaluated():
    meta, bars = mk()
    assert R.fire(ctx_of(meta, bars), "E12") is None


def test_zero_reference_median_means_not_evaluable():
    meta, bars = mk()
    bars["sv"][:KS] = 0.0
    bars["sv"][1900:1930] = 5.0
    assert R.fire(ctx_of(meta, bars), "E1") is None
    assert R.ref_status(ctx_of(meta, bars))["sv30"] is False


# ───────────────────────────── causality ─────────────────────────────

def _scenario(rule):
    book = None
    meta, bars = mk()
    if rule == "E1":
        bars["sv"][1900:1930] = 2.0
    elif rule == "E2":
        bars["sv"][KS + 1:] = 0.0
    elif rule == "E3":
        meta, bars = mk(stop_fill=True, exit_px=int(E * 1.03))
        kt = (EXT - 4) // 1000 - B0
        bars["bv"][kt - 4:kt + 1] = [1, 1, 1, 1, 11]
    elif rule == "E4":
        c = bars["btc_c"].copy()
        c[75:] = np.round(c[75:] * (1 + 5e-4)).astype(np.int64)
        bars["btc_c"] = c
    elif rule == "E5":
        _break(bars)
        bars["liq_long"][2001] = 1.0
    elif rule == "E6":
        bars["sv"][KS - 60:KS] = 0.5
    elif rule == "E7":
        for k in ("hi", "lo", "first", "last"):
            bars[k][1900:] = E * 0.994
        bars["bv"][1900:] = 100.0
    elif rule == "E8":
        meta, bars = mk("two", exit_px=int(E * 0.99))
        for k in ("hi", "lo", "first", "last"):
            bars[k][1850:] = E * 0.998
        bars["liq_long"][1850:1910] = 5.0
        bars["liq_long_n"][1850:1910] = 1.0
    elif rule == "E9":
        book = _book(10)
    elif rule == "E11":
        _break(bars)
        bars["sv"][1971:2001] = 3.0
        for k in ("hi", "lo", "first", "last"):
            bars[k][2050:] = E
        bars["bv"][2050:2120] = 10.0
    return meta, bars, book


@pytest.mark.parametrize("rule", ["E1", "E2", "E3", "E4", "E5", "E6", "E7", "E8", "E9", "E10", "E11"])
def test_causality_data_after_t_changes_nothing(rule):
    meta, bars, book = _scenario(rule)
    f = R.fire(ctx_of(meta, bars, book), rule)
    assert f is not None, rule
    t = f[0]
    k = (t // 1000 - B0 - 1) if rule not in ("E6", "E9") else KS
    rng = np.random.default_rng(1)
    b2 = {k_: (v.copy() if isinstance(v, np.ndarray) else v) for k_, v in bars.items()}
    lo = k + 1 if rule not in ("E6", "E9") else KS
    for name in ("hi", "lo", "first", "last"):
        b2[name][lo:] = E * (1 + rng.normal(0, 0.01, N - lo))
    for name in ("bv", "sv", "liq_long", "liq_long_n"):
        b2[name][lo:] = rng.random(N - lo) * 100
    b2["xp"][lo + 1:] = E * 2
    t_btc = t // 60_000 - int(b2["btc_m0"])                       # minutes after the firing minute
    b2["btc_liq_short"][t_btc + 1:] = rng.random(len(b2["btc_liq_short"]) - t_btc - 1) * 100
    b2["btc_c"][t_btc + 1:] = np.round(E * (1 + rng.normal(0, 0.001, len(b2["btc_c"]) - t_btc - 1))).astype(np.int64)
    g = R.fire(ctx_of(meta, b2, book), rule)
    if rule == "E3":
        assert g is not None and g[0] == t
    else:
        assert g is not None and g[0] == t and g[1] == f[1], rule


# ───────────────────────────── counterfactual ─────────────────────────────

@pytest.mark.parametrize("rule", ["E1", "E2", "E3", "E4", "E5", "E6", "E7", "E8", "E9", "E10", "E11", "E12"])
def test_rule_that_never_fires_gives_the_base_row_exactly(rule):
    meta, bars = mk()
    bars["sv"][:] = 1.0                                           # calm tape: nothing fires (E10 is a timer: kill it with an early lot-2 fill)
    if rule == "E10":
        meta, bars = mk("two")
    ctx = ctx_of(meta, bars)
    r = C.row(ctx, rule)
    if r["fired"]:                                                # E2 / E6 fire on a flat tape: then the explicit None path is the base row
        r = dict(C.counterfactual(ctx, rule, None))
        assert r["cf_pnl"] == meta["pnl"] and r["cf_ext"] == EXT and r["cf_cl"] == meta["cl"] and r["changed"] == 0
        return
    assert r["cf_pnl"] == meta["pnl"] and r["cf_ext"] == meta["ext"] and r["cf_cl"] == meta["cl"] and r["changed"] == 0


def test_counterfactual_none_is_the_base_row_byte_for_byte():
    meta, bars = mk()
    ctx = ctx_of(meta, bars)
    for rule in R.RULES:
        c = C.counterfactual(ctx, rule, None)
        assert c["cf_pnl"] == meta["pnl"] and c["cf_cl"] == meta["cl"] and c["cf_ext"] == meta["ext"] and c["changed"] == 0


def _cap_exit_pnl(px_exit):
    lot = dict(ent_ms=ENT, ent_px=E, size=SZ, outs=[(0, px_exit, SZ, False, "capstop")])
    return 5.0 * C.lot_pnl(lot)


def test_stop_move_hit_exits_at_the_cap_plus_one_bp():
    """the path mechanics of `act_caps` on the E2 action (stop = lot entry x 1.01, applied at a chosen second)."""
    meta, bars = mk()
    bars["hi"][2200] = E * 1.0105                                 # 1.05 % above the entry: the 1 % stop is hit, the base 2.5 % stop is not
    ctx = ctx_of(meta, bars)
    r = C.counterfactual(ctx, "E2", t_of(1929))
    assert r["changed"] == 1 and r["cf_cl"] == "evstop"           # round 17 item 4: a stop placed by the rule is its own class, never a hard stop
    assert r["cf_ext"] == (B0 + 2200) * 1000
    assert r["cf_pnl"] == pytest.approx(_cap_exit_pnl(E * 1.01 * (1 + 1e-4)), abs=1e-9)
    assert r["cf_pnl"] < meta["pnl"]


def test_stop_move_no_hit_leaves_the_base():
    meta, bars = mk()
    bars["hi"][2200] = E * 1.0099                                 # just below the cap
    r = C.counterfactual(ctx_of(meta, bars), "E2", t_of(1929))
    assert r["changed"] == 0 and r["cf_pnl"] == meta["pnl"] and r["cf_ext"] == meta["ext"]
    bars["hi"][2200] = E * 1.01                                   # exactly the cap: hit (bar high >= stop)
    r = C.counterfactual(ctx_of(meta, bars), "E2", t_of(1929))
    assert r["changed"] == 1


def test_stop_move_before_t_is_ignored_and_tighter_base_stop_wins():
    meta, bars = mk()
    bars["hi"][1850] = E * 1.02                                   # before the decision second: not part of the path after t
    assert C.counterfactual(ctx_of(meta, bars), "E2", t_of(1929))["changed"] == 0
    meta, bars = mk()
    meta["orders"].append([0, "stop", "reprice", ENT + 100_000, int(E * 1.005), SZ, "trail", 0])   # the base stop is already tighter (0.5 %)
    bars["hi"][2200] = E * 1.02
    ctx = ctx_of(meta, bars)
    assert C.counterfactual(ctx, "E2", t_of(1929))["changed"] == 0


def test_stop_move_cancels_a_pending_lot2_when_lot1_is_stopped():
    meta, bars = mk("two", exit_px=int(E * 0.99))
    bars["hi"][2200] = E * 1.0105
    ctx = ctx_of(meta, bars)
    r = C.counterfactual(ctx, "E2", t_of(1929))
    assert r["changed"] == 1
    lots, _ = C.act_caps(ctx, C.base_lots(ctx), t_of(1929), lambda L: L["ent_px"] * 1.01)
    assert lots[0]["outs"][-1][4] == "capstop" and lots[1]["outs"][-1][4] == "capstop"      # both lots are stopped at their own entry x 1.01


def test_E1_action_is_the_stop_behind_the_absorption_window_high():
    """amendment 13 / V5: every lot's stop -> the highest bar high of the 30-s window x (1 + 1 bp), the 1-bp slippage on the fill as everywhere."""
    meta, bars = mk()
    bars["sv"][1900:1930] = 2.0                                   # E1 fires at 1929 in P; the window is the bars 1900 .. 1929
    bars["hi"][1899] = E * 1.01                                   # one bar before the window: not part of the window high
    bars["hi"][1915] = E * 1.0003                                 # the window high: 3 bp above the entry
    cap = E * 1.0003 * (1 + 1e-4)
    bars["hi"][2100] = E * 1.00029                                # below the cap: no hit
    bars["hi"][2200] = E * 1.0005                                 # above the cap (1.00040003 E): the stop is hit on this bar
    ctx = ctx_of(meta, bars)
    r = C.row(ctx, "E1")
    assert r["fired"] == 1 and r["t_fire"] == t_of(1929)
    assert r["changed"] == 1 and r["cf_cl"] == "evstop" and r["cf_ext"] == (B0 + 2200) * 1000
    assert r["cf_pnl"] == pytest.approx(_cap_exit_pnl(cap * (1 + 1e-4)), abs=1e-9)
    bars["hi"][2200] = E * 1.00029                                # never above the cap: the base row
    r2 = C.row(ctx_of(meta, bars), "E1")
    assert r2["fired"] == 1 and r2["changed"] == 0 and r2["cf_pnl"] == meta["pnl"] and r2["cf_ext"] == meta["ext"]
    meta, bars = mk()                                             # a tighter base stop wins
    meta["orders"].append([0, "stop", "reprice", ENT + 100_000, int(E * 1.0002), SZ, "trail", 0])
    bars["sv"][1900:1930] = 2.0
    bars["hi"][1915] = E * 1.0003
    bars["hi"][2200] = E * 1.0005
    assert C.row(ctx_of(meta, bars), "E1")["changed"] == 0


def test_E1_stops_both_lots_at_the_same_window_high():
    meta, bars = mk("two", exit_px=int(E * 0.99))
    bars["sv"][1900:1930] = 2.0                                   # fires at 1929 in state F (lot 2 filled at +10 s)
    bars["hi"][2200] = E * 1.0105
    ctx = ctx_of(meta, bars)
    r = C.row(ctx, "E1")
    assert r["state_at_t"] == "F" and r["changed"] == 1
    cap = float(bars["hi"][1900:1930].max()) * (1 + 1e-4)
    lots, _ = C.act_caps(ctx, C.base_lots(ctx), t_of(1929), lambda L: cap)
    assert lots[0]["outs"][-1][4] == "capstop" and lots[1]["outs"][-1][4] == "capstop"
    assert lots[0]["outs"][-1][1] == pytest.approx(cap * (1 + 1e-4)) and lots[1]["outs"][-1][1] == pytest.approx(cap * (1 + 1e-4))


def test_E7_action_is_the_stop_behind_the_flip_window_high():
    """amendment 13 / V5: the trigger is unchanged; the stop = the flip window's (last 30 s) high x (1 + 1 bp), only if tighter; exit kind `flipstop` (class by the pnl sign)."""
    meta, bars = mk()
    for k in ("hi", "lo", "first", "last"):
        bars[k][1850:] = E * 0.994
    bars["bv"][1900:] = 100.0
    bars["hi"][1895] = E * 0.9945                                 # inside the 30-s window of the firing bar 1900 (bars 1871 .. 1900): the window high
    bars["hi"][1870] = E * 1.02                                   # one bar before the window: ignored
    bars["hi"][2500] = E * 0.9946                                 # above the window high x (1 + 1 bp) = 0.99459: hit on this bar
    ctx = ctx_of(meta, bars)
    r = C.row(ctx, "E7")
    assert r["fired"] == 1 and r["t_fire"] == t_of(1900) and r["changed"] == 1 and r["cf_cl"] == "evstop"
    assert r["cf_ext"] == (B0 + 2500) * 1000
    wh = float(bars["hi"][1871:1901].max())
    assert wh == pytest.approx(E * 0.9945, rel=1e-12)
    assert r["cf_pnl"] == pytest.approx(_cap_exit_pnl(wh * (1 + 1e-4) * (1 + 1e-4)), abs=1e-9)
    bars["hi"][2500] = E * 0.9944                                 # below the window high: no hit, the base row
    r = C.row(ctx_of(meta, bars), "E7")
    assert r["fired"] == 1 and r["changed"] == 0 and r["cf_pnl"] == meta["pnl"]


def test_E10_exit_at_the_first_trade_after_t_plus_4ms():
    meta, bars = mk()
    k = KS + 530
    bars["xp"][k + 1] = int(E * 0.997)                             # the price of the first trade after the boundary t
    bars["xt"][k + 1] = t_of(k) + 7
    r = C.row(ctx_of(meta, bars), "E10")
    assert r["fired"] == 1 and r["changed"] == 1 and r["cf_ext"] == t_of(k) + 7
    lot = dict(ent_ms=ENT, ent_px=E, size=SZ, outs=[(0, int(E * 0.997), SZ, False, "mkt")])
    assert r["cf_pnl"] == pytest.approx(5.0 * C.lot_pnl(lot), abs=1e-9)
    assert r["cf_cl"] == "win"


def test_E4_half_close_then_the_rest_as_the_base():
    meta, bars = mk()
    c = bars["btc_c"].copy()
    c[75:] = np.round(c[75:] * (1 + 5e-4)).astype(np.int64)
    bars["btc_c"] = c
    ctx = ctx_of(meta, bars)
    r = C.row(ctx, "E4")
    assert r["fired"] == 1 and r["changed"] == 1
    half = dict(ent_ms=ENT, ent_px=E, size=SZ, outs=[(0, E, SZ // 2, False, "mkt"), (0, XPX, SZ // 2, False, "rt")])
    assert r["cf_pnl"] == pytest.approx(5.0 * C.lot_pnl(half), abs=1e-9)
    assert r["cf_ext"] == EXT


def test_E6_half_size_and_E9_skip():
    meta, bars = mk()
    bars["sv"][KS - 60:KS] = 0.5
    r = C.row(ctx_of(meta, bars), "E6")
    assert r["fired"] == 1 and r["cf_pnl"] == pytest.approx(0.5 * meta["pnl"], abs=1e-9) and r["cf_cl"] == meta["cl"]
    r9 = C.row(ctx_of(meta, bars, _book(10)), "E9")
    assert r9["fired"] == 1 and r9["cf_pnl"] == 0.0 and r9["cf_cl"] == "skip" and r9["book"] == "ok"


def test_E5_add_lot_exits_with_the_remainder_and_equal_exposure_variant():
    meta, bars = mk()
    _break(bars)
    bars["liq_long"][2001] = 1.0                                   # fuel after the break (amendment 13)
    ctx = ctx_of(meta, bars)
    r = C.row(ctx, "E5")
    assert r["fired"] == 1 and r["changed"] == 1
    px_add = int(bars["xp"][2031])
    add = dict(ent_ms=0, ent_px=px_add, size=SZ // 2, outs=[(0, XPX, SZ // 2, False, "rt")])
    assert r["cf_pnl"] == pytest.approx(meta["pnl"] + 5.0 * C.lot_pnl(add), abs=1e-9)
    assert r["cf_pnl_eq"] == pytest.approx(0.8 * r["cf_pnl"], abs=1e-9)
    assert r["cf_cl"] == meta["cl"]
    bars["hi"][2100] = LEVEL * 1.0026                              # the add's own stop (level + 0.25 %) is hit before the base exit
    r2 = C.row(ctx_of(meta, bars), "E5")
    stop_px = LEVEL * 1.0025 * (1 + 1e-4)
    add2 = dict(ent_ms=0, ent_px=px_add, size=SZ // 2, outs=[(0, stop_px, SZ // 2, False, "addstop")])
    assert r2["cf_pnl"] == pytest.approx(meta["pnl"] + 5.0 * C.lot_pnl(add2), abs=1e-9)
    assert r2["cf_ext"] == EXT                                     # the base final exit stays the last exit


def test_E3_hold_through_the_spike_horizon_and_vwap_exit():
    meta, bars = mk(stop_fill=True, exit_px=int(E * 1.03))
    kt = (EXT - 4) // 1000 - B0
    bars["bv"][kt - 4:kt + 1] = [1, 1, 1, 1, 11]
    bars["hi"][kt] = E * 1.026                                     # the spike reached the hard stop (2.5 %)
    bars["qty"][:] = (bars["bv"] + bars["sv"]) / (E / 1e8)         # consistent qty: the 5-s VWAP stays at the (flat) last price
    ctx = ctx_of(meta, bars)
    r = C.row(ctx, "E3")                                           # price falls back inside: held to the last bar of the tape, closed there (cut)
    assert r["fired"] == 1 and r["changed"] == 1 and r["cut"] == 1 and r["cf_cl"] != "stop"
    assert r["cf_ext"] == int(ctx.t_end[-1])
    assert r["cf_pnl"] > meta["pnl"]                               # base: stopped at -3 % ; hold: flat price
    for k in ("hi", "lo", "first", "last"):                        # price stays beyond the stop: the VWAP stop fires one bar later
        bars[k][kt:] = E * 1.03
    bars["qty"][:] = (bars["bv"] + bars["sv"]) / (E * 1.03 / 1e8)
    r2 = C.row(ctx_of(meta, bars), "E3")
    assert r2["cf_cl"] == "stop" and r2["cf_ext"] == int(bars["xt"][kt + 1])
    assert r2["cut"] == 0


# ───────────────────────────── twin ─────────────────────────────

def test_twin_threshold_gives_the_rule_count():
    rng = np.random.default_rng(3)
    mx = list(rng.normal(size=20))
    for n in (1, 3, 7, 20):
        th = W.twin_threshold(mx, n)
        assert sum(x > th for x in mx) == n
    assert W.twin_threshold(mx, 0) is None
    th, ch = W.twin_select([1.0, 1.0, 1.0, 0.5], 2)                  # a tie across the 2nd place: the choice is explicit, still 2 trades
    assert len(ch) == 2 and sum(x > th for x in [1.0, 1.0, 1.0, 0.5]) == 3
    th, ch = W.twin_select([3.0, 2.0, 1.0], 2)
    assert ch == {0, 1} and sum(x > th for x in [3.0, 2.0, 1.0]) == 2
    assert W.twin_threshold([float("-inf")] * 4, 2) is None


def test_twin_fires_n_trades_at_first_second_above_threshold():
    ctxs = []
    for j in range(8):
        meta, bars = mk()
        for k in ("hi", "lo", "first", "last"):
            bars[k][1900 + 10 * j:] = E * (1 + 0.0003 * (j + 1))      # trade j goes against us from second 1900 + 10 j
        ctxs.append(ctx_of(meta, bars))
    w = np.array([0.0, -1.0, 0.0, 0.0, 0.0, 0.0])                   # score = - excursion (our way +): the worse the adverse move, the higher
    mx = [float((W.features(c, W.eligible_ks(c, "E1")) @ w).max()) for c in ctxs]
    for n in (1, 3, 5):
        th = W.twin_threshold(mx, n)
        ks = [W.twin_k(c, "E1", w, th) for c in ctxs]
        assert sum(k is not None for k in ks) == n
        for c, k in zip(ctxs, ks):
            if k is not None:
                assert k >= c.ke and (W.features(c, np.array([k])) @ w)[0] > th and k == W.eligible_ks(c, "E1")[np.flatnonzero((W.features(c, W.eligible_ks(c, "E1")) @ w) > th)[0]]


def test_fit_logit_and_auc_on_separable_data():
    rng = np.random.default_rng(5)
    x = rng.normal(size=400)
    y = (x + rng.normal(scale=0.5, size=400) > 0).astype(float)
    X = np.column_stack([np.ones(400), x])
    w = W.fit_logit(X, y)
    assert w[1] > 0
    assert W.auc(X @ w, y) > 0.9
    assert W.fit_logit(X, np.zeros(400)) is None


# ───────────────────────────── tape ─────────────────────────────

def test_make_bars_from_synthetic_ticks():
    b0 = 1000
    t = np.array([b0 * 1000 + 3, b0 * 1000 + 100, b0 * 1000 + 600, (b0 + 2) * 1000 + 500], np.int64)     # three trades in second 0 (the first at +3 ms), one in second 2
    p = np.array([100, 101, 99, 105], np.int64) * 100_000_000
    v = np.array([10.0, 20.0, 30.0, 40.0])
    buy = np.array([True, False, True, False])
    bars = T.make_bars(t, p, v, buy, b0, 4, {b0 // 86_400: True})
    assert list(bars["cnt"]) == [3, 0, 1, 0]
    assert bars["hi"][0] == p[1] and bars["lo"][0] == p[2] and bars["first"][0] == p[0] and bars["last"][0] == p[2]
    assert bars["bv"][0] == pytest.approx(10.0 + 30.0) and bars["sv"][0] == pytest.approx(20.0)
    assert bars["last"][1] == p[2] and bars["hi"][1] == p[2] and bars["lo"][1] == p[2]       # an empty second carries the previous price
    assert bars["bv"][2] == 0.0 and bars["sv"][2] == pytest.approx(40.0) and bars["last"][2] == p[3]
    assert bars["last"][3] == p[3]
    assert bars["qty"][0] == pytest.approx(10 / 100 + 20 / 101 + 30 / 99)
    assert bars["ok"].all()
    # xp / xt at the boundary j: the first trade strictly after start_j + 4 ms (the trade at +3 ms of second 0 does not count)
    assert bars["xt"][0] == t[1] and bars["xp"][0] == p[1]
    assert bars["xt"][1] == t[3] and bars["xp"][1] == p[3]          # second 1 is empty: the next trade is the one of second 2
    assert bars["xt"][3] == 0 and bars["xp"][4] == 0                # nothing after the last trade


def test_make_bars_exec_boundary_and_missing_day():
    b0 = 2000
    base = b0 * 1000
    t = np.array([base + 1000 + 4, base + 1000 + 5, base + 3000], np.int64)
    p = np.array([100, 110, 120], np.int64)
    bars = T.make_bars(t, p, np.ones(3), np.ones(3, bool), b0, 4, {b0 // 86_400: False})
    assert bars["xt"][1] == base + 1000 + 5 and bars["xp"][1] == 110          # the trade AT +4 ms is not after +4 ms
    assert bars["xp"][3] == 0 and bars["xp"][2] == 120                        # boundary 2: the trade at +3000; boundary 3: none left
    assert not bars["ok"].any()                                               # the day was not readable


def test_store_never_opens_days_from_2026_11_14_and_falls_back_per_day():
    opened = []

    def reader(path, d):
        opened.append(path)
        return (np.array([d * T.DAY_MS + 5], np.int64), np.array([1], np.int64), np.array([1.0]), np.array([True]))
    with tempfile.TemporaryDirectory() as a, tempfile.TemporaryDirectory() as b:
        os.makedirs(f"{b}/XUSDT")
        open(f"{b}/XUSDT/XUSDT-2025-12-31.tk", "wb").close()           # only in the secondary root
        os.makedirs(f"{a}/XUSDT")
        st = T.Store(a, b, reader=reader)
        d = int(T.ms_of("2025-12-31") // T.DAY_MS)
        assert st.day("XUSDT", d) is not None and opened == [f"{b}/XUSDT/XUSDT-2025-12-31.tk"]
        assert st.day("XUSDT", d + 1) is None and st.status[("XUSDT", d + 1)] == "missing"
        d_iso = int(T.LAST_MS // T.DAY_MS)
        os.makedirs(f"{a}/XUSDT", exist_ok=True)
        open(f"{a}/XUSDT/XUSDT-2026-11-14.tk", "wb").close()
        n0 = len(opened)
        assert st.day("XUSDT", d_iso) is None and st.status[("XUSDT", d_iso)] == "iso" and len(opened) == n0
        T_, P_, V_, B_, okd = st.span("XUSDT", T.LAST_MS - 1000, T.LAST_MS + 5000)
        assert d_iso not in okd and len(opened) == n0                  # the span is clipped at the isolation line


def test_liquidation_seconds_and_missing_hours(tmp_path):
    b0 = 1_700_000_000 - 1800                                      # the window spans the hours 21:xx (no file), 22:xx (rows), 23:xx (a file with no row = dead stream)
    n = 7200
    t_hour22 = 1_699_999_200_000                                   # 2023-11-14 22:00:00 UTC
    (tmp_path / "2023-11-14_22.parquet").write_bytes(b"")
    (tmp_path / "2023-11-14_23.parquet").write_bytes(b"")
    data = {"2023-11-14_22.parquet": (4, dict(side=["SELL", "BUY", "SELL"], event_time=[t_hour22 + 1_000_500, t_hour22 + 2_000_000, t_hour22 + 1_000_900], notional=[7.0, 3.0, 2.0])),
            "2023-11-14_23.parquet": (0, None)}
    lng, sht, ok, cnt = T.liq_arrays("AAAUSDT", b0, n, root=str(tmp_path), reader=lambda path, sym: data[os.path.basename(path)])
    k_long = (t_hour22 + 1_000_500) // 1000 - b0
    k_short = (t_hour22 + 2_000_000) // 1000 - b0
    assert lng[k_long] == 9.0 and sht[k_short] == 3.0 and lng.sum() == 9.0 and sht.sum() == 3.0     # SELL = a long liquidated (two prints in the same second add up)
    assert cnt[k_long] == 2 and cnt.sum() == 2                                                       # the print count of long liquidations per second (amendment 13, E8)
    h22 = (t_hour22 // 1000 - b0, t_hour22 // 1000 - b0 + 3600)
    assert ok[h22[0]:h22[1]].all()                                 # the file of the hour exists and has rows
    assert not ok[:h22[0]].any()                                   # 21:xx: no file -> not ok (not «no liquidations»)
    assert not ok[h22[1]:].any()                                   # 23:xx: a file with no row at all = a dead stream -> not ok


def test_liquidation_print_lands_in_the_bar_of_its_event_time_not_its_trade_time(tmp_path):
    """critic round 18 A1: from 14.04.2026 E = T + 1.0 s; a print with T in bar k and E in bar k + 1 lands in k + 1 (a forward rule sees it only then)."""
    b0 = 1_700_000_000 - 1800
    t_hour22 = 1_699_999_200_000
    t_trade = t_hour22 + 1_000_900                                  # T in the second ...000
    t_event = t_trade + 1_007                                       # E one second later
    data = {"2023-11-14_22.parquet": (1, dict(side=["SELL"], trade_time=[t_trade], event_time=[t_event], notional=[5.0]))}
    (tmp_path / "2023-11-14_22.parquet").write_bytes(b"")
    lng, _s, _ok, cnt = T.liq_arrays("AAAUSDT", b0, 7200, root=str(tmp_path), reader=lambda path, sym: data[os.path.basename(path)])
    kt, ke = t_trade // 1000 - b0, t_event // 1000 - b0
    assert ke == kt + 1 and lng[ke] == 5.0 and lng[kt] == 0.0 and cnt[ke] == 1 and cnt[kt] == 0


# ───────────────────────────── trades, first-come, records ─────────────────────────────

def _write_cell(root, w, cell, trades):
    """trades: [(sym, level, sig_rel, ent_rel, ext_rel, kind, net)]; one e1 fill + one rt fill each."""
    p = f"{root}/{w}/{cell}"
    os.makedirs(p, exist_ok=True)
    with open(f"{p}/short-trades.csv", "w", newline="") as fh:
        wr = csv.writer(fh)
        wr.writerow("sym,level,sig_min,entry_min,exit_min,entry_px_e8,kind,takes,gross,fees,funding,net,entry_day,sig_ms,entry_ms,exit_ms".split(","))
        for s, lv, sg, en, ex, kind, net in trades:
            wr.writerow([s, lv, 0, 0, 0, 1000, kind, 0, net + 0.1, 0.1, 0, net, 0, sg, en, ex])
    with open(f"{p}/short-orders.csv", "w", newline="") as fh:
        wr = csv.writer(fh)
        wr.writerow("sym,level,sig_ms,lot,oid,role,type,event,ms,px_e8,size_u,share_pm,aux_ms,note".split(","))
        for s, lv, sg, en, ex, kind, net in trades:
            wr.writerow([s, lv, sg, 0, 1, "e1", "market", "fill", en, 1000, SZ, 500, 0, ""])
            wr.writerow([s, lv, sg, 0, 2, "rt", "cond", "fill", ex, 990, SZ, 500, 0, "rt"])
            wr.writerow([s, lv, sg, 0, 3, "take1", "limit", "place", en, 990, 1, 31, 0, ""])
    with open(f"{p}/short-setup.csv", "w", newline="") as fh:
        wr = csv.writer(fh)
        wr.writerow("sym,level,sig_ms,role,px_e8,from_ms,to_ms,reason".split(","))
        for s, lv, sg, en, ex, kind, net in trades:
            wr.writerow([s, lv, sg, "level", 997, 0, 0, ""])


def test_records_first_come_merge_and_isolation():
    t0 = T.ms_of(T.WINDOWS["y08"][0])
    d1 = (T.ms_of("2025-08-01") - t0)                              # relative ms of the first owned day
    with tempfile.TemporaryDirectory() as root:
        tr = [("AAAUSDT", 1, d1 + 1000, d1 + 1004, d1 + 5000, "rt", 1.0),
              ("BBBUSDT", 1, d1 + 2000, d1 + 2004, d1 + 9000, "stop", -2.0),      # enters while AAA is closed (5000 < 2004? no: 2004 < 5000 -> dropped)
              ("CCCUSDT", 1, d1 + 20000, d1 + 20004, d1 + 30000, "rt", 0.5)]
        _write_cell(root, "y08", "x_e25_cn", tr)
        _write_cell(root, "y08", "k5n_e25", tr[:1] + tr[2:])
        recs = T.records(root, ["y08"])
        by = {r["sym"]: r for r in recs}
        assert set(by) == {"AAAUSDT", "CCCUSDT"}                      # BBB: fc 0 in K0N and absent in K5N
        assert by["AAAUSDT"]["line"] == "both" and by["AAAUSDT"]["fc0"] == 1 and by["AAAUSDT"]["fc5"] == 1
        assert by["AAAUSDT"]["period"] == "2025" and by["AAAUSDT"]["cl"] == "small" or by["AAAUSDT"]["cl"] == "win"
        assert by["AAAUSDT"]["ent"] == t0 + d1 + 1004 and by["AAAUSDT"]["level_e8"] == 997
        assert by["AAAUSDT"]["orders"][0][1] == "e1" and not any(o[1] == "take" and o[2] == "place" for o in by["AAAUSDT"]["orders"])
        assert by["AAAUSDT"]["pnl"] == pytest.approx(5.0)


def test_isolated_trade_is_marked_not_read():
    rec = dict(id="X-1", sym="XUSDT", w="n1", line="K0N", sig=T.LAST_MS + 5000, ent=T.LAST_MS + 5004, ext=T.LAST_MS + 90_000, orders=[])
    meta = T.extract(rec, T.Store("/nonexistent", "/nonexistent"), tempfile.gettempdir(), {})
    assert meta["iso"] is True and meta["n"] == 0


def test_cut_flag_and_window_end():
    sig = T.LAST_MS - 600_000                                      # exits after the isolation line
    rec = dict(id="Y-1", sym="YUSDT", w="wc", line="K0N", sig=sig, ent=sig + 4, ext=T.LAST_MS + 3600_000, orders=[])
    called = {}

    class St(T.Store):
        def span(self, sym, a, b):
            called["ab"] = (a, b)
            return np.empty(0, np.int64), np.empty(0, np.int64), np.empty(0), np.empty(0, bool), {a // T.DAY_MS: True}
    with tempfile.TemporaryDirectory() as d:
        import ev_tape
        old = ev_tape.liq_arrays, ev_tape.btc_minutes
        ev_tape.liq_arrays = lambda sym, b0, n: (np.zeros(n), np.zeros(n), np.ones(n, bool), np.zeros(n))
        ev_tape.btc_minutes = lambda *a, **k: (0, np.zeros(1, np.int64), np.ones(1, bool))
        try:
            meta = T.extract(rec, St("/x", "/y"), d, {})
        finally:
            ev_tape.liq_arrays, ev_tape.btc_minutes = old
    assert meta["cut"] is True and called["ab"][1] == T.LAST_MS and meta["iso"] is False


# ───────────────────────────── read ─────────────────────────────

def _fake_rows(rule="E1"):
    rows = []
    for per, mos, nmo in (("2025", ("2025-08", "2025-09", "2025-10"), 3), ("2026", ("2026-01", "2026-02", "2026-03"), 3)):
        for ln in ("K0N", "K5N"):
            for i in range(60):
                mo = mos[i % nmo]
                ent = int(T.ms_of(f"{mo}-0{1 + i % 8}")) + 3_600_000 * (1 + i // 8)
                cl = "stop" if i % 10 == 0 else ("win" if i % 3 else "small")
                pnl = -30.0 if cl == "stop" else (6.0 if cl == "win" else -1.0)
                fired = int(i % 4 == 0)
                cf = pnl + (5.0 if (fired and cl == "stop") else 0.0)
                rows.append(dict(sym="S%d" % i, sig=ent - 4, ent=ent, ext=ent + 600_000, w="y08", line=ln, period=per, month=mo, rule=rule, cls=R.CLASS[rule], fired=fired, state_at_t="P",
                                 t_fire=ent + 1000 * fired, px_fire_e8=1, exc_bps=0.0, sec_in_trade=1.0, t_min_s=float(R.EARLIEST_S.get(rule, 0.0)), base_kind="stop" if cl == "stop" else "rt",
                                 base_cl=cl, base_pnl=pnl, book="ok" if i % 2 else "none", liq="ok" if i % 3 else "none", btc_liq="ok" if i % 4 else "part", tape_cut=0,
                                 cf_pnl=cf, cf_cl="small" if (fired and cl == "stop") else cl, cf_ext=ent + 500_000, cut=0, changed=fired, cf_pnl_eq=cf, twin_t=ent + 1000 * (i % 5 == 0),
                                 twin_cf_pnl=pnl, twin_cf_cl=cl, twin_cf_ext=ent + 600_000, elig=1, twin_kind="price", rec_line="both", recon_err=0.0,
                                 e3nb_pnl=(pnl - 1.0 if rule == "E3" else float("nan")), e3nb_cl=("stop" if rule == "E3" else ""), hz=0, e3nb_hz=(0 if rule == "E3" else float("nan"))))
    return rows


def test_read_tables_run_and_paired_stats():
    text = RD.read(_fake_rows("E1") + _fake_rows("E10"), None)
    assert "Verdict table" in text and "#### E1" in text and "MDE" in text
    p = RD.paired(np.array([1.0, 2.0, 3.0, 4.0]))
    assert p[0] == pytest.approx(2.5) and p[2] == pytest.approx(2 * p[1])
    h = RD.holm({"a": 0.01, "b": 0.04, "c": 0.5})
    assert h["a"] == pytest.approx(0.03) and h["b"] == pytest.approx(0.08) and h["c"] == pytest.approx(0.5)


def test_delta_auc_samples():
    rng = np.random.default_rng(11)
    rows = []
    for i in range(300):
        y = float(rng.random() < 0.3)
        flag = float(rng.random() < (0.8 if y else 0.1))
        for per in (0, 1):
            rows.append([i + 1000 * per, R.RULES.index("E1"), rng.random() * 10, rng.normal(), 0, flag, y, y, 0.0, per, 0])
    S = np.array(rows)
    d = RD.delta_auc(S, R.RULES.index("E1"), 0, 1, 6, draws=40)
    assert d is not None and d[2] > 0.1 and d[3] > 0.0              # the flag is informative: ΔAUC > 0 with a CI above 0


# ───────────────────────────── end to end: twin count = rule count ─────────────────────────────

def test_driver_twin_fires_exactly_as_often_as_the_rule(tmp_path):
    ev = tmp_path / "ev"
    ev.mkdir()
    metas = []
    rng = np.random.default_rng(9)
    for per in ("2025", "2026"):
        shift = 0 if per == "2025" else 10_000_000
        for i in range(24):
            stop = i % 6 == 0
            meta, bars = mk(stop_fill=stop, exit_px=int(E * 1.03) if stop else XPX)
            d = shift + 1000 * i
            meta.update(period=per, mo="2025-11" if per == "2025" else "2026-02", w="y08" if per == "2025" else "m02", sig=SIG + d, ent=ENT + d, id=f"T{per}{i}")
            if i % 3 == 0:                                         # E1 fires on every third trade
                bars["sv"][1900:1930] = 2.0
            if stop:                                               # stops drift against us before the exit
                for k in ("hi", "lo", "first", "last"):
                    bars[k][2000:] = E * (1 + 0.002 * rng.random() + 0.0005)
            bars["b0"] = np.int64(B0 + d // 1000)
            bars["xt"] = (int(bars["b0"]) + np.arange(N + 1)) * 1000 + 10
            meta["orders"] = [[o[0], o[1], o[2], o[3] + d, o[4], o[5], o[6], (o[7] + d) if o[7] else 0] for o in meta["orders"]]
            meta["ext"] = max(o[3] for o in meta["orders"])
            lots = R.parse_lots(meta["orders"])
            meta["pnl"] = 5.0 * C.book_pnl({k: v for k, v in lots.items() if k >= 0})
            meta["cl"] = "stop" if stop else ("win" if meta["pnl"] > 0 else "small")
            meta["kind"] = "stop" if stop else "rt"
            np.savez(ev / f"{meta['id']}.npz", **bars)
            metas.append(meta)
    mp = tmp_path / "meta.jsonl"
    mp.write_text("\n".join(json.dumps(m) for m in metas) + "\n", encoding="utf-8")
    rows = W.run(str(mp), str(ev), None, str(tmp_path / "out"), rules=("E1", "E10", "E6"))
    assert rows
    for rule in ("E1", "E10"):
        for per in ("2025", "2026"):
            g = [r for r in rows if r["rule"] == rule and r["period"] == per and r["line"] == "K0N"]
            assert len(g) == 24
            nf = sum(r["fired"] for r in g)
            nt = sum(1 for r in g if r["twin_t"] > 0)
            assert nf > 0 and nt == nf, (rule, per, nf, nt)
    assert os.path.exists(tmp_path / "out" / "rows.csv") and os.path.exists(tmp_path / "out" / "samples.npz")
    text = RD.read(RD.read_rows(str(tmp_path / "out" / "rows.csv")), np.load(tmp_path / "out" / "samples.npz")["S"])
    assert "#### E1" in text
    an = list(csv.DictReader(open(tmp_path / "out" / "anchor.csv", encoding="utf-8")))
    assert len(an) == 48
    assert all(float(r["mae_bps"]) >= 5 for r in an if r["base_cl"] == "stop")         # stops drift >= +0.05 % before the exit
    at = RD.read_anchor(an)
    assert "Price-alone anchor" in at and "| K0N · Aug–Dec 2025 | 0.2 | 24 | 4 |" in at


# ───────────────────────────── the anchor «exit at −x» (critic round 12 item 1) ─────────────────────────────

def test_anchor_hit_exits_at_entry_plus_x_plus_one_bp():
    meta, bars = mk()
    bars["hi"][2200] = E * 1.0031                                 # 0.31 % adverse: x 0.3 hit, x 0.5 not
    ctx = ctx_of(meta, bars)
    assert C.mae_bps(ctx) == pytest.approx(31.0, abs=1e-6)
    a3, a5 = C.anchor(ctx, 0.3), C.anchor(ctx, 0.5)
    assert a3["changed"] == 1 and a3["cf_cl"] == "evstop"
    assert a3["cf_pnl"] == pytest.approx(_cap_exit_pnl(E * 1.003 * (1 + 1e-4)), abs=1e-9)
    assert a5 == dict(cf_pnl=meta["pnl"], cf_cl=meta["cl"], changed=0)


def test_anchor_flat_path_is_the_base_and_entry_bar_is_excluded():
    meta, bars = mk()
    bars["hi"][KS] = E * 1.02                                     # the entry bar itself (pre-entry trades inside the second) is not on the path
    ctx = ctx_of(meta, bars)
    assert C.mae_bps(ctx) == 0.0
    r = C.anchor_row(ctx)
    assert all(r[f"a{x}_ch"] == 0 and r[f"a{x}_pnl"] == meta["pnl"] for x in C.ANCHOR_XS)


def test_anchor_ignores_the_bar_before_the_entry_even_when_its_last_price_is_far_above():
    """smoke 11.12 (real data): the bar that ends before the entry ms has a last price above entry x (1 + x %) (a pre-entry spike); it must not cancel the lots (all lots None -> max() crash)."""
    meta, bars = mk()
    bars["last"][KS - 1] = E * 1.02
    bars["hi"][KS - 1] = E * 1.02
    ctx = ctx_of(meta, bars)
    r = C.anchor_row(ctx)                                         # no crash
    assert all(r[f"a{x}_ch"] == 0 and r[f"a{x}_pnl"] == meta["pnl"] for x in C.ANCHOR_XS)
    bars["hi"][2200] = E * 1.0031                                 # a real adverse move after the entry still hits as before
    a3 = C.anchor(ctx_of(meta, bars), 0.3)
    assert a3["changed"] == 1 and a3["cf_pnl"] == pytest.approx(_cap_exit_pnl(E * 1.003 * (1 + 1e-4)), abs=1e-9)


def test_anchor_tighter_base_stop_wins():
    meta, bars = mk()
    meta["orders"].append([0, "stop", "reprice", ENT + 100_000, int(E * 1.002), SZ, "trail", 0])   # base stop 0.2 % from ENT + 100 s
    bars["hi"][2200] = E * 1.004
    ctx = ctx_of(meta, bars)
    assert C.anchor(ctx, 0.3)["changed"] == 0                     # the base 0.2 % stop is in force at 2200: the anchor 0.3 % is not tighter
    assert C.anchor(ctx, 0.2)["changed"] == 0                     # equal = not tighter


# ═════════════════════════════ amendment 13 (critic round 13, V1 – V7) ═════════════════════════════

# ───────────────────────────── V1: classes ─────────────────────────────

def test_V1_class_dict_and_cls_column():
    assert {r for r, c in R.CLASS.items() if c == "EVENT"} == {"E3", "E8", "E11", "E12"}
    assert {r for r, c in R.CLASS.items() if c == "INDICATOR"} == {"E1", "E4", "E5", "E7"}
    assert {r for r, c in R.CLASS.items() if c == "TIMER-FILTER"} == {"E2", "E6", "E9", "E10"}
    assert set(R.CLASS) == set(R.RULES) and R.EVENT_FAMILY == ("E3", "E8", "E11", "E12")
    meta, bars = mk()
    ctx = ctx_of(meta, bars)
    for rule in R.RULES:
        assert C.row(ctx, rule)["cls"] == R.CLASS[rule]


def test_V1_read_prints_the_event_family_first_and_event_driven_only_there():
    rows = sum((_fake_rows(r) for r in ("E1", "E3", "E8", "E10", "E11")), [])
    text = RD.read(rows, None)
    i_ev, i_rest = text.index("### Event family (E3, E8, E11; E12 no book)"), text.index("### Indicators and timers / filters (not events)")
    assert i_ev < i_rest
    assert text.index("#### E3") < text.index("#### E8") < text.index("#### E11") < i_rest < text.index("#### E1 ") < text.index("#### E10")
    assert "event-driven" in text[i_ev:i_rest] and "event-driven" not in text[i_rest:text.index("#### Verdict table")]
    verdict = text[text.index("#### Verdict table"):]
    assert "| rule | class |" in verdict
    assert "| E3 stop-hunt spike | EVENT |" in verdict and "| E1 absorption | INDICATOR |" in verdict and "| E10 stall | TIMER-FILTER |" in verdict
    for ln in verdict.splitlines():                                 # the claim «event-driven» only on an EVENT row
        if "event-driven" in ln and ln.startswith("| E"):
            assert "| EVENT |" in ln


# ───────────────────────────── V2: earliest firing second, b_t ─────────────────────────────

def test_V2_earliest_firing_second_per_rule():
    meta, bars = mk()
    ctx = ctx_of(meta, bars)
    const = dict(E1=0.0, E2=30.0, E5=30.0, E6=0.0, E7=0.0, E8=0.0, E9=0.0, E10=530.0, E11=1.0, E12=0.0)
    for rule, v in const.items():
        assert R.earliest_s(ctx, rule) == v and C.row(ctx, rule)["t_min_s"] == v
    assert R.earliest_s(ctx, "E4") == pytest.approx(39.873, abs=1e-6)   # the first BTC minute end after the entry: 1 700 000 040 000 - ENT
    assert np.isnan(R.earliest_s(ctx, "E3"))                             # no hard-stop exit: the rule cannot fire
    meta, bars = mk(stop_fill=True, exit_px=int(E * 1.03))
    assert R.earliest_s(ctx_of(meta, bars), "E3") == pytest.approx((EXT - 4 - ENT) / 1000.0)     # the trigger of the hard stop (aux ms)


def _toy_rows(n_stop=4, n_short=3, n_long=3, tmin=30.0):
    """eligible trades of one line-period: stops live 900 s; the other trades: n_short live 10 s (< t_min), n_long live 60 s; classes win / win / small in turn."""
    rows = []
    for i in range(n_stop + n_short + n_long):
        cl = "stop" if i < n_stop else ("win" if (i - n_stop) % 3 != 2 else "small")
        life = 900_000 if cl == "stop" else (10_000 if i < n_stop + n_short else 60_000)
        rows.append(dict(base_cl=cl, ent=1_000_000 + 7 * i, ext=1_000_000 + 7 * i + life, t_min_s=tmin))
    return rows


def test_V2_b_t_on_a_toy_set():
    rows = _toy_rows()                                              # classes: 4 stops, then win win small win win small
    al, bt, a_st, a_rest = RD.alive_stats(rows)
    alive = [r for r in rows if r["ext"] - r["ent"] > 30_000]
    assert len(al) == len(alive) == 4 + 3                           # the 4 stops and the 3 trades living 60 s
    n, s, minus, plus = bt
    wins = sum(r["base_cl"] == "win" for r in alive)                # the 60-s trades are small, win, win -> 2 wins
    assert n == 7 and wins == 2
    assert s == pytest.approx(100.0 * 4 / 7) and plus == pytest.approx(100.0 * 2 / 7) and minus == pytest.approx(100.0 * 5 / 7)
    assert a_st[0] == 4 and a_st[1] == pytest.approx(100.0)         # all 4 stops are alive at 30 s
    assert a_rest[0] == 3 and a_rest[1] == pytest.approx(100.0 * 3 / 6)     # 3 of the 6 other trades
    rows[0]["t_min_s"] = float("nan")                               # the rule cannot fire on this trade (E3: no hard stop): not alive
    assert len(RD.alive_stats(rows)[0]) == 6
    rows[0]["t_min_s"] = 900.0                                      # the base exit must be STRICTLY after entry + t_min
    assert len(RD.alive_stats(rows)[0]) == 6
    rows[0]["t_min_s"] = 899.999
    assert len(RD.alive_stats(rows)[0]) == 7


def test_V2_read_prints_b_t_beside_the_eligible_base_rate():
    text = RD.read(_fake_rows("E2"), None)
    e2 = text.split("#### E2")[1].split("####")[0]
    assert "b_t (eligible, still open at t_min)" in e2 and "alive at t_min: stops n" in e2 and "t_min = 30 s" in e2
    row = next(ln for ln in e2.splitlines() if ln.startswith("| K0N · Aug–Dec 2025 |")).split("|")
    assert row[6].strip() == "60 · " + row[5].strip()               # all 60 fake trades live 600 s: alive at 30 s, so b_t = the eligible base rate


# ───────────────────────────── V3: unconditional rate ─────────────────────────────

def test_V3_uncond_E7_flow_share_on_a_toy_tape():
    meta, bars = mk()
    bars["bv"][:100] = 3.0                                          # buy share 0.75 in the windows inside 0 .. 99, then it decays: holds while >= 8 of the 30 bars are in 0 .. 99
    assert R.uncond_counts(ctx_of(meta, bars), "E7") == (1771, 93)  # windows k = 29 .. 1799 evaluated; share >= 0.6 for k = 29 .. 121
    meta, bars = mk()
    assert R.uncond_counts(ctx_of(meta, bars), "E7") == (1771, 0)   # flat 50 % buys: never


def test_V3_uncond_E1_one_window_holds():
    meta, bars = mk()
    bars["sv"][100:130] = 2.0                                       # the median of the rolling 30-s sums is 30: only the window 100 .. 129 (= 60) reaches 2 x
    assert R.uncond_counts(ctx_of(meta, bars), "E1") == (1771, 1)
    bars["lo"][110] = E * (1 - 5e-4)                                # a lower low inside that window: not calm -> nothing holds
    assert R.uncond_counts(ctx_of(meta, bars), "E1") == (1771, 0)


def test_V3_uncond_E2_E7_against_brute_force():
    rng = np.random.default_rng(13)
    meta, bars = mk()
    regime = lambda: np.repeat(rng.choice([0.2, 4.0], N // 40 + 1), 40)[:N]       # noqa: E731  blocks of 40 s of a quiet / loud flow: the 30-s sums drop and jump by more than 3 x
    bars["sv"][:] = rng.random(N) * regime()
    bars["bv"][:] = rng.random(N) * regime()
    sv, bv = bars["sv"], bars["bv"]
    ev = hold = 0
    for k in range(59, KS):
        a, b = sv[k - 29:k + 1].sum(), sv[k - 59:k - 29].sum()
        ev += 1
        hold += int(b > 0 and a < b / 3.0)
    got = R.uncond_counts(ctx_of(meta, bars), "E2")
    assert got[0] == ev == KS - 59 and got[1] == hold and hold > 0
    ev = hold = 0
    for k in range(29, KS):
        rb, rs = bv[k - 29:k + 1].sum(), sv[k - 29:k + 1].sum()
        ev += 1
        hold += int(rb + rs > 0 and rb / (rb + rs) >= 0.6)
    got = R.uncond_counts(ctx_of(meta, bars), "E7")
    assert got[0] == ev and got[1] == hold and 0 < hold < ev


def test_V3_uncond_E5_E8_liquidation_conditions():
    meta, bars = mk()
    bars["liq_long"][0:1800:10] = 1.0                               # every 30-s window holds 3 = the median: «>= median» holds on every second
    assert R.uncond_counts(ctx_of(meta, bars), "E5") == (1771, 1771)
    meta, bars = mk()
    bars["liq_long"][500] = 1.0                                     # one print: the median is 0, the 30 windows containing it hold
    assert R.uncond_counts(ctx_of(meta, bars), "E5") == (1771, 30)
    bars["liq_ok"][700] = False                                     # a hole in the reference window: not evaluable at all
    assert R.uncond_counts(ctx_of(meta, bars), "E5") == (0, 0) and R.uncond_counts(ctx_of(meta, bars), "E8") == (0, 0)
    meta, bars = mk()
    for k in (500, 510, 520):                                       # a cluster of 3 prints (0.1); the 95th pct of the 60-s sums is 0 (80 of 1741 windows are positive): the print clause alone (round 17 item 1)
        bars["liq_long"][k], bars["liq_long_n"][k] = 0.1, 1
    assert R.uncond_counts(ctx_of(meta, bars), "E8") == (1711, 40)  # k = 550 .. 589: >= 3 prints in the 60 s ending at k - 30 (the notional clause is off: p95 = 0) and then 30 quiet seconds
    for k in (500, 510, 520):
        bars["liq_long"][k], bars["liq_long_n"][k] = 0.0, 0
    assert R.uncond_counts(ctx_of(meta, bars), "E8") == (1711, 0)


def test_V3_uncond_E4_counts_minute_ends_of_the_pre_signal_window():
    meta, bars = mk()
    c = bars["btc_c"].copy()
    c[45:] = np.round(c[45:] * (1 + 5e-4)).astype(np.int64)         # +5 bp on a -1 bp base at minute 45
    bars["btc_c"] = c
    assert R.uncond_counts(ctx_of(meta, bars), "E4") == (30, 1)     # minute ends of the minutes 30 .. 59 lie in [sig - 30 min, sig); the 95th-pct part is evaluable from minute 30
    bars["btc_liq_short"][50] = 5.0
    assert R.uncond_counts(ctx_of(meta, bars), "E4") == (30, 2)


def test_V3_no_state_free_condition_for_E3_E6_E9_E10_E11_E12():
    meta, bars = mk()
    ctx = ctx_of(meta, bars)
    for rule in ("E3", "E6", "E9", "E10", "E11", "E12"):
        assert R.uncond_counts(ctx, rule) is None and rule in R.UNCOND_REASON
    for rule in ("E1", "E2", "E4", "E5", "E7", "E8"):
        assert R.uncond_counts(ctx, rule) is not None and rule not in R.UNCOND_REASON


def _u_rows(rule, share_pct, n_trades=5, ev=1000):
    return [dict(sym="S%d" % i, sig=i, line=ln, period=per, month="m", rule=rule, n_eval=ev, n_hold=int(ev * share_pct / 100.0)) for i in range(n_trades) for ln in RD.LINES for per in ("2025", "2026")]


def test_V3_read_flags_not_an_event_above_10_percent_and_prints_the_reasons():
    rows = _fake_rows("E7") + _fake_rows("E3") + _fake_rows("E10")
    text = RD.read(rows, None, _u_rows("E7", 25.0))
    e7 = text.split("#### E7")[1].split("####")[0]
    assert "«not an event (holds on 25 % of seconds)»" in e7 and "25.0 % of seconds (1250 / 5000, 5 trades)" in e7
    text = RD.read(rows, None, _u_rows("E7", 5.0))
    assert "not an event" not in text.split("#### E7")[1].split("####")[0]
    assert "no state-free condition — needs our hard stop" in text.split("#### E3")[1].split("####")[0]
    assert "no state-free condition — timer, no market condition" in text.split("#### E10")[1].split("####")[0]
    text = RD.read(_fake_rows("E4"), None, _u_rows("E4", 40.0))
    assert "«not an event (holds on 40 % of BTC minutes)»" in text


# ───────────────────────────── V4: the E3 comparator ─────────────────────────────

def _e3_scene(burst=True):
    meta, bars = mk(stop_fill=True, exit_px=int(E * 1.03))
    kt = (EXT - 4) // 1000 - B0
    bars["bv"][kt - 4:kt + 1] = [1, 1, 1, 1, 11 if burst else 10]
    bars["hi"][kt] = E * 1.026
    bars["qty"][:] = (bars["bv"] + bars["sv"]) / (E / 1e8)
    return meta, bars


def test_V4_comparator_equals_the_E3_action_when_the_burst_fires_at_the_same_trigger():
    meta, bars = _e3_scene(burst=True)
    r = C.row(ctx_of(meta, bars), "E3")
    assert r["fired"] == 1 and r["changed"] == 1
    assert r["e3nb_pnl"] == r["cf_pnl"] and r["e3nb_cl"] == r["cf_cl"]
    assert r["cf_pnl"] > meta["pnl"]


def test_V4_comparator_holds_every_hard_stop_without_a_burst():
    meta, bars = _e3_scene(burst=False)
    ctx = ctx_of(meta, bars)
    r = C.row(ctx, "E3")
    assert r["fired"] == 0 and r["changed"] == 0 and r["cf_pnl"] == meta["pnl"]            # the burst clause does not hold: E3 does nothing
    meta2, bars2 = _e3_scene(burst=True)
    ref = C.row(ctx_of(meta2, bars2), "E3")
    assert r["e3nb_pnl"] == ref["cf_pnl"] and r["e3nb_cl"] == ref["cf_cl"] and r["e3nb_pnl"] != meta["pnl"]    # the comparator = the action applied at the trigger, flow ignored
    assert C.e3_comparator(ctx)["changed"] == 1


def test_V4_comparator_of_a_trade_without_a_hard_stop_is_the_base_row_and_other_rules_carry_nan():
    meta, bars = mk()
    ctx = ctx_of(meta, bars)
    r = C.row(ctx, "E3")
    assert r["e3nb_pnl"] == meta["pnl"] and r["e3nb_cl"] == meta["cl"] and r["cf_pnl"] == meta["pnl"]
    r1 = C.row(ctx, "E1")
    assert np.isnan(r1["e3nb_pnl"]) and r1["e3nb_cl"] == ""


def test_V4_read_E3_against_the_comparator_and_hit_rate_by_definition():
    text = RD.read(_fake_rows("E3"), None)
    e3 = text.split("#### E3")[1].split("#### Verdict")[0]
    assert "E3 hit rate is 100 % by definition" in e3 and "vs the comparator" in e3 and "same action, no event" in e3
    assert "Δ E3 vs comparator % / trade [SE · MDE]" in e3
    verdict = text[text.index("#### Verdict table"):]
    assert "E3 above the comparator" in verdict and "E3 vs comparator" in verdict


# ───────────────────────────── V5: tape arrays, causality of the new clauses ─────────────────────────────

def test_V5_btc_short_liquidations_per_minute(tmp_path):
    t_hour22 = 1_699_999_200_000                                   # 2023-11-14 22:00 UTC
    m22 = t_hour22 // 60_000
    (tmp_path / "2023-11-14_22.parquet").write_bytes(b"")
    (tmp_path / "2023-11-14_23.parquet").write_bytes(b"")
    data = {"2023-11-14_22.parquet": (9, dict(side=["SELL", "BUY", "BUY"], event_time=[t_hour22 + 58 * 60_000 + 10_000, t_hour22 + 59 * 60_000 + 30_000, t_hour22 + 59 * 60_000 + 40_000],
                                               notional=[9.0, 4.0, 1.5])),
            "2023-11-14_23.parquet": (5, dict(side=[], event_time=[], notional=[]))}
    rd = lambda path, sym: data[os.path.basename(path)]            # noqa: E731
    sht, ok = T.btc_liq_minutes(m22 + 58, 4, root=str(tmp_path), reader=rd)
    assert list(sht) == [0.0, 5.5, 0.0, 0.0] and ok.all()         # SELL (a long liquidated) is not counted; BUY = a short liquidated, summed per minute
    sht, ok = T.btc_liq_minutes(m22 + 58, 64, root=str(tmp_path), reader=rd)
    assert ok[:62].all() and not ok[62:].any()                     # the hour 00 file is missing: not data (not «no liquidations»)


def test_V5_extract_stores_the_new_arrays(tmp_path):
    sig = T.LAST_MS - 600_000
    rec = dict(id="Z-1", sym="ZUSDT", w="wc", line="K0N", sig=sig, ent=sig + 4, ext=sig + 100_000, orders=[])

    class St(T.Store):
        def span(self, sym, a, b):
            return np.empty(0, np.int64), np.empty(0, np.int64), np.empty(0), np.empty(0, bool), {a // T.DAY_MS: True}
    import ev_tape
    old = ev_tape.liq_arrays, ev_tape.btc_minutes
    ev_tape.liq_arrays = lambda sym, b0, n: (np.zeros(n), np.zeros(n) + (3.0 if sym == "BTCUSDT" else 0.0), np.ones(n, bool), np.full(n, 2.0))
    ev_tape.btc_minutes = lambda *a, **k: (28_000_000, np.full(3, 10 ** 10, np.int64), np.ones(3, bool))
    try:
        meta = T.extract(rec, St("/x", "/y"), str(tmp_path), {})
    finally:
        ev_tape.liq_arrays, ev_tape.btc_minutes = old
    z = np.load(tmp_path / "Z-1.npz")
    assert {"liq_long_n", "btc_liq_short", "btc_liq_ok"} <= set(z.files)
    assert list(z["btc_liq_short"]) == [180.0] * 3 and z["btc_liq_ok"].all() and z["liq_long_n"].shape == z["liq_long"].shape
    assert meta["btc_liq_missing"] == 0


def test_V5_causality_of_the_new_clauses():
    """E4 (liquidation burst), E8 (print count) and the E1 stop level use nothing after the decision second."""
    rng = np.random.default_rng(7)
    meta, bars = mk()                                               # E4 liquidation burst
    _btc_noise(bars)
    bars["btc_liq_short"][75] = 50.0
    f = R.fire(ctx_of(meta, bars), "E4")
    b2 = {k: (v.copy() if isinstance(v, np.ndarray) else v) for k, v in bars.items()}
    b2["btc_liq_short"][76:] = rng.random(len(b2["btc_liq_short"]) - 76) * 100
    b2["btc_c"][76:] = np.round(E * (1 + rng.normal(0, 0.001, len(b2["btc_c"]) - 76))).astype(np.int64)
    assert f is not None and R.fire(ctx_of(meta, b2), "E4") == f
    meta, bars = _e8_scene()                                        # E8 print count
    for k in (1850, 1860, 1870):
        bars["liq_long"][k], bars["liq_long_n"][k] = 0.1, 1
    f = R.fire(ctx_of(meta, bars), "E8")
    b2 = {k: (v.copy() if isinstance(v, np.ndarray) else v) for k, v in bars.items()}
    kf = f[0] // 1000 - B0 - 1
    b2["liq_long"][kf + 1:] = rng.random(N - kf - 1) * 10
    b2["liq_long_n"][kf + 1:] = rng.integers(0, 9, N - kf - 1)
    assert f is not None and R.fire(ctx_of(meta, b2), "E8") == f
    meta, bars = mk()                                               # the stop level of E1 is read from the bars <= the firing bar
    bars["sv"][1900:1930] = 2.0
    bars["hi"][1915] = E * 1.0003
    bars["hi"][2200] = E * 1.0005
    a = C.row(ctx_of(meta, bars), "E1")
    b2 = {k: (v.copy() if isinstance(v, np.ndarray) else v) for k, v in bars.items()}
    b2["hi"][1930:2199] = E * 1.0002                                # data after the firing bar below the cap: the stop level does not move
    assert C.row(ctx_of(meta, b2), "E1")["cf_pnl"] == a["cf_pnl"]


# ───────────────────────────── V6: E11 no read ─────────────────────────────

def _e11_rows(n_fire):
    rows = _fake_rows("E11")
    for ln in RD.LINES:
        for per in ("2025", "2026"):
            g = [r for r in rows if r["line"] == ln and r["period"] == per]
            for j, r in enumerate(g):
                r["fired"] = int(j < n_fire)
                r["changed"] = r["fired"]
    return rows


def test_V6_E11_fewer_than_20_firings_is_no_read():
    text = RD.read(_e11_rows(19), None)
    e11 = text.split("#### E11")[1].split("#### Verdict")[0]
    assert "Trades where E11 fires before the base exit (V6" in e11
    assert "K0N · Aug–Dec 2025: no read — E11 fires before the base exit on 19 trades (< 20)" in e11
    assert "| K0N · Aug–Dec 2025 | 60 | 19 |" not in e11.split("Action (per trade")[1]       # no Action row for a no-read line-period
    verdict = text[text.index("#### Verdict table"):]
    assert "| E11 trap after break | EVENT | no read |" in verdict
    text = RD.read(_e11_rows(20), None)
    e11 = text.split("#### E11")[1].split("#### Verdict")[0]
    assert "Aug–Dec 2025: no read" not in e11
    assert "| K0N · Aug–Dec 2025 | 60 | 20 |" in e11.split("Action (per trade")[1]            # the Action row is printed from 20 firings on


# ───────────────────────────── V7: liquidation coverage ─────────────────────────────

def test_V7_coverage_columns_in_the_row():
    meta, bars = mk()
    ctx = ctx_of(meta, bars)
    r = C.row(ctx, "E8")
    assert r["liq"] == "ok" and r["btc_liq"] == "ok"
    bars["liq_ok"][100] = False
    bars["btc_liq_ok"][3] = False
    r = C.row(ctx_of(meta, bars), "E8")
    assert r["liq"] == "part" and r["btc_liq"] == "part"
    bars["liq_ok"][:] = False
    bars["btc_liq_ok"][:] = False
    r = C.row(ctx_of(meta, bars), "E8")
    assert r["liq"] == "none" and r["btc_liq"] == "none"


def test_V7_read_prints_with_and_without_data_per_rule():
    text = RD.read(_fake_rows("E4") + _fake_rows("E5") + _fake_rows("E1"), None)
    e4 = text.split("#### E4")[1].split("####")[0]
    e5 = text.split("#### E5")[1].split("####")[0]
    e1 = text.split("#### E1 ")[1].split("####")[0]
    assert "| 45 / 15 · 0 / 15 |" in e4                                  # BTC liquidation files: 45 trades with data, 15 without; the 15 that fired are all without
    assert "| 40 / 20 · 10 / 5 |" in e5                                  # the coin's liquidation files
    assert "| 30 / 30 · 0 / 15 |" in e1                                  # the other rules: the L2 book column as before


# ───────────────────────────── the driver writes uncond.csv ─────────────────────────────

def test_driver_writes_uncond_csv_and_the_new_columns(tmp_path):
    ev = tmp_path / "ev"
    ev.mkdir()
    metas = []
    for per in ("2025", "2026"):
        shift = 0 if per == "2025" else 10_000_000
        for i in range(6):
            stop = i % 3 == 0
            meta, bars = mk(stop_fill=stop, exit_px=int(E * 1.03) if stop else XPX)
            d = shift + 1000 * i
            meta.update(period=per, mo="2025-11" if per == "2025" else "2026-02", w="y08" if per == "2025" else "m02", sig=SIG + d, ent=ENT + d, id=f"U{per}{i}")
            bars["sv"][100:130] = 2.0
            bars["b0"] = np.int64(B0 + d // 1000)
            bars["xt"] = (int(bars["b0"]) + np.arange(N + 1)) * 1000 + 10
            meta["orders"] = [[o[0], o[1], o[2], o[3] + d, o[4], o[5], o[6], (o[7] + d) if o[7] else 0] for o in meta["orders"]]
            meta["ext"] = max(o[3] for o in meta["orders"])
            lots = R.parse_lots(meta["orders"])
            meta["pnl"] = 5.0 * C.book_pnl({k: v for k, v in lots.items() if k >= 0})
            meta["cl"] = "stop" if stop else ("win" if meta["pnl"] > 0 else "small")
            meta["kind"] = "stop" if stop else "rt"
            np.savez(ev / f"{meta['id']}.npz", **bars)
            metas.append(meta)
    mp = tmp_path / "meta.jsonl"
    mp.write_text("\n".join(json.dumps(m) for m in metas) + "\n", encoding="utf-8")
    rows = W.run(str(mp), str(ev), None, str(tmp_path / "out"), rules=("E1", "E3", "E7", "E10"))
    un = list(csv.DictReader(open(tmp_path / "out" / "uncond.csv", encoding="utf-8")))
    assert {r["rule"] for r in un} == {"E1", "E7"}                       # E3 / E10 have no state-free condition
    assert len(un) == 2 * 12 and all(int(r["n_eval"]) == 1771 for r in un if r["rule"] == "E1")
    assert all(int(r["n_hold"]) == 1 for r in un if r["rule"] == "E1")   # the toy burst: one window of 60 against the median 30
    assert {"sym", "sig", "line", "period", "month", "rule", "n_eval", "n_hold"} <= set(un[0])
    e3 = [r for r in rows if r["rule"] == "E3"]
    assert e3 and all(r["cls"] == "EVENT" and not np.isnan(r["e3nb_pnl"]) for r in e3) and all(np.isnan(r["e3nb_pnl"]) for r in rows if r["rule"] == "E1")
    assert all(not np.isnan(r["t_min_s"]) for r in rows if r["rule"] == "E1") and sum(not np.isnan(r["t_min_s"]) for r in e3) == 4     # 2 hard-stop trades a period (i = 0, 3), the line K0N only
    rr = RD.read_rows(str(tmp_path / "out" / "rows.csv"))
    U = RD.read_uncond(str(tmp_path / "out" / "uncond.csv"))
    text = RD.read(rr, np.load(tmp_path / "out" / "samples.npz")["S"], U)
    assert "Unconditional rate (V3" in text and "#### E3" in text


def test_cf_class_hard_stop_family_vs_event_stops():
    """round 17 item 4: stop / e3cap / vwap = hard-stop family; capstop / flipstop = own class `evstop` (never a stop); the rest by the sign of the pnl."""
    assert [C.cf_class(k, -1.0) for k in ("stop", "e3cap", "vwap")] == ["stop"] * 3
    assert [C.cf_class(k, 5.0) for k in ("capstop", "flipstop")] == ["evstop"] * 2 and C.cf_class("capstop", -5.0) == "evstop"
    assert C.cf_class("take", 1.0) == "win" and C.cf_class("rt", -1.0) == "small" and C.cf_class("none", 0.0) == "small"


# ───────────────────────────── round 17: evstop class, b_fire, coverage gate, horizon print ─────────────────────────────

def _r17(cl, pnl, key="cf"):
    return {f"{key}_cl": cl, f"{key}_pnl": pnl}


def test_r17_share_never_counts_an_evstop_as_a_stop_and_evshare_is_its_own_line():
    rows = [_r17("stop", -30.0), _r17("evstop", 4.0), _r17("evstop", -2.0), _r17("win", 6.0), _r17("small", -1.0)]
    n, st, mi, pl = RD.share(rows, "cf_cl")
    assert n == 5 and st == pytest.approx(20.0) and pl == pytest.approx(40.0) and mi == pytest.approx(60.0)      # evstop +4 is a plus, evstop -2 a minus; only the hard stop is a stop
    assert RD.evshare(rows, "cf_cl") == (2, pytest.approx(40.0))
    assert RD.evshare([], "cf_cl")[0] == 0 and math.isnan(RD.evshare([], "cf_cl")[1])


def test_r17_ylds_maps_evstop_to_win_or_small_by_sign_so_the_metrics_never_count_a_stop():
    rows = _fake_rows("E1")[:6]
    for r, (cl, pnl) in zip(rows, (("evstop", 5.0), ("evstop", -5.0), ("stop", -30.0), ("win", 3.0), ("small", -1.0), ("evstop", 0.0))):
        r["cf_cl"], r["cf_pnl"] = cl, pnl
    out = RD.ylds(rows, "rule")
    assert [y["cl"] for y in out] == ["win", "small", "stop", "win", "small", "small"]


def test_r17_b_fire_averages_the_shares_over_firings_at_their_own_age():
    def tr(life_s, cl):
        return dict(ent=0, ext=int(life_s * 1000), base_cl=cl, base_pnl=-30.0 if cl == "stop" else 1.0)
    el = [tr(100, "stop"), tr(200, "win"), tr(300, "stop"), tr(400, "win")]
    f0 = dict(t_fire=0, ent=0)                                   # age 0: all 4 open: 2 of 4 stops = 50 %
    f150 = dict(t_fire=150_000, ent=0)                           # age 150 s: 200 / 300 / 400 open: 1 of 3 stops
    n, st, mi, pl = RD.b_fire(el, [f0, f150])
    assert n == 2 and st == pytest.approx((50.0 + 100.0 / 3) / 2) and pl == pytest.approx((50.0 + 200.0 / 3) / 2)
    assert RD.b_fire(el, [dict(t_fire=900_000, ent=0)])[0] == 0 and math.isnan(RD.b_fire(el, [dict(t_fire=900_000, ent=0)])[1])    # nobody open: no b_fire
    assert RD.b_fire(el, [dict(t_fire=-5_000, ent=0)])[1] == pytest.approx(50.0)                                                    # a firing before the entry has age 0


def _cell(block, header_part, row_prefix, col_part):
    """one cell of a printed table, found by its header text (never by a hand-counted position)."""
    lines = block.splitlines()
    hi = next(i for i, ln in enumerate(lines) if ln.startswith("| line · period") and header_part in ln)
    hdr = [c.strip() for c in lines[hi].strip().strip("|").split("|")]
    ci = next(i for i, c in enumerate(hdr) if col_part in c)
    row = next(ln for ln in lines[hi + 1:] if ln.startswith(row_prefix))
    return [c.strip() for c in row.strip().strip("|").split("|")][ci]


def test_r17_read_prints_b_fire_hit_minus_b_fire_and_the_evstop_line():
    rows = _fake_rows("E2")
    for r in rows:
        if r["fired"]:
            r["cf_cl"], r["cf_pnl"] = "evstop", -2.0
    text = RD.read(rows, None)
    e2 = text.split("#### E2")[1].split("####")[0]
    assert "b_fire (per firing, eligible still open at the firing age)" in e2 and "hit − b_fire stop / minus / plus (pp)" in e2
    assert "rule's own stop exits (evstop) of fires n · %" in e2 and "(evstop, not stops)" in e2 and "stop→evstop" in e2
    assert _cell(e2, "b_fire (per firing", "| K0N · Aug–Dec 2025 |", "b_fire (per firing").startswith("15 · ")                      # 15 firings of 60
    assert _cell(e2, "b_fire (per firing", "| K0N · Aug–Dec 2025 |", "rule's own stop exits (evstop) of fires") == "15 · 100 %"    # all ended on a rule stop


def test_r17_coverage_gate_no_read_below_half_the_data_or_below_20_firings():
    rows = _fake_rows("E8")                                      # liq ok on 2 of 3 trades; 15 firings per line-period (< 20)
    text = RD.read(rows, None)
    e8 = text.split("#### E8")[1].split("####")[0]
    assert "Data coverage gate" in e8 and "no read — E8 has data on" in e8 and "fires on 15 (needs ≥ 20)" in e8
    assert "| E8 " in text.split("Verdict table")[1] and "no read" in text.split("Verdict table")[1].split("| E8 ")[1].splitlines()[0]
    for r in rows:                                               # more firings but the data on 1 of 3 trades only
        r["fired"] = 1
        r["liq"] = "ok" if int(r["sym"][1:]) % 3 == 0 else "none"
    e8 = RD.read(rows, None).split("#### E8")[1].split("####")[0]
    assert "has data on 33 % of all trades of the line-period" in e8
    for r in rows:                                               # data everywhere, 60 firings: the gate passes
        r["liq"] = "ok"
    e8 = RD.read(rows, None).split("#### E8")[1].split("####")[0]
    assert "- all four line-periods pass." in e8 and "no read — E8" not in e8


def test_r18_split_tables_for_liquidation_rules_and_evstop_sum_label():
    """critic round 18 A1 / label 2 / label 3: E5 / E8 (E4) printed split at 14.04.2026; the evstop column has its sum % a month; the coverage line says ALL trades."""
    rows = _fake_rows("E8")
    for r in rows:
        if r["period"] == "2026" and int(r["sym"][1:]) % 2 == 0:
            r["ent"] = int(T.ms_of("2026-05-03")) + 3_600_000                  # after the switch
    text = RD.read(rows, None)
    e8 = text.split("#### E8")[1].split("####")[0]
    assert "2026 split at the liquidation-feed switch 14.04.2026" in e8
    assert "| K0N · 1 Jan–13 Apr 2026 |" in e8 and "| K0N · 14 Apr–13 Nov 2026 |" in e8
    assert "n a month · n · Σ % a month" in e8 and "with / without data of ALL trades of the line-period" in e8
    e1 = RD.read(_fake_rows("E1"), None).split("#### E1")[1].split("####")[0]
    assert "2026 split at the liquidation-feed switch" not in e1


def test_r17_e3_read_prints_the_look_ahead_label_and_the_horizon_closes():
    rows = _fake_rows("E3")
    rows[0]["hz"], rows[1]["hz"], rows[1]["e3nb_hz"] = 1, 1, 1
    e3 = RD.read(rows, None).split("#### E3")[1].split("####")[0]
    assert "up to 1 s of it lies after the trigger millisecond" in e3
    assert "closed at the horizon (tape end): E3 n · comparator n" in e3
    assert _cell(e3, "closed at the horizon", "| K0N · Aug–Dec 2025 |", "closed at the horizon") == "2 · 1"
