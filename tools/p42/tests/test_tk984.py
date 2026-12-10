"""TK-984 part B gates on synthetic books (before any outcome): exact walk, freshening without look-ahead, latency, queue,
partial fill + buy-back, one print given once, engine mirror (gate I1 accounting), linear scaling of the mirror."""
import os
import sys

import pytest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk984"))
import sim984 as S  # noqa: E402

P = 10 ** 8  # 1.0 in price units
Q = 1000  # 1 coin in size units


def test_walk_usd_exact_and_exhausted():
    bids = [(100 * P, 1 * Q), (99 * P, 2 * Q), (98 * P, 5 * Q)]
    q, vw, ex = S.walk_usd(bids, 100 + 198 + 49)  # 1 @100, 2 @99, 0.5 @98
    assert not ex and q == pytest.approx(3.5) and vw == pytest.approx(347 / 3.5 * P)
    q, vw, ex = S.walk_usd(bids, 100 + 198 + 490 + 98)  # 1 coin beyond the book -> at the deepest price, flagged
    assert ex and q == pytest.approx(9.0) and vw == pytest.approx(886 / 9 * P)


def test_walk_qty_exact_and_exhausted():
    asks = [(101 * P, 1 * Q), (102 * P, 1 * Q)]
    vw, ex = S.walk_qty(asks, 1.5)
    assert not ex and vw == pytest.approx((101 + 51) / 1.5 * P)
    vw, ex = S.walk_qty(asks, 3)
    assert ex and vw == pytest.approx((101 + 102 + 102) / 3 * P)


def test_freshen_causal():
    bids = [(100 * P, 2 * Q), (99 * P, 2 * Q), (98 * P, 2 * Q)]
    asks = [(101 * P, 2 * Q), (102 * P, 2 * Q)]
    tape = [(5, 100 * P, 1 * Q, True),  # before tb: already in the book -> ignored
            (10, 99 * P, 1 * Q, True),  # seller print at 99: bid 100 gone, 99 reduced to 1
            (12, 102 * P, 1 * Q, False),  # buyer print at 102: ask 101 gone, 102 reduced to 1
            (20, 98 * P, 2 * Q, True)]  # at T: look-ahead -> not applied
    b, a = S.freshen(bids, asks, tape, tb=10, T=20)
    assert b == [(99 * P, 1 * Q), (98 * P, 2 * Q)]
    assert a == [(102 * P, 1 * Q)]


def trade(takes=((0, 95, 500), ), stop_ms=100, stop_px=101, ent_px=100, lots=1):
    """a synthetic engine order log: lot 0 (and 1) enters at ms 0 at ent_px, a take ladder, the rest stopped at stop_ms."""
    o = []
    for lot in range(lots):
        o.append([lot, 120 + lot, "e1" if lot == 0 else "e2", "market" if lot == 0 else "cond", "fill", 0, ent_px * P, int(S.LOT_U), ""])
        done = 0
        for i, (place, px, share_pm) in enumerate(takes):
            su = int(S.LOT_U * share_pm / 1000)
            o.append([lot, i, f"take{i + 1}", "limit", "place", place, px * P, su, "ladder"])
            o.append([lot, i, f"take{i + 1}", "limit", "fill", 50, px * P, su, ""])
            done += su
        o.append([lot, 100, "stop", "stop", "fill", stop_ms, stop_px * P, int(S.LOT_U) - done, "stop"])
    return o


def flat_book(bid=100, ask=101, depth=10_000, queue_at=None):
    bids = [(bid * P, depth * Q)] + [((bid - i) * P, depth * Q) for i in range(1, 20)]
    if queue_at:
        bids = [(p, queue_at[1] * Q if p == queue_at[0] * P else q) for p, q in bids]
    asks = [((ask + i) * P, depth * Q) for i in range(20)]
    return lambda T: (bids, asks)


def test_mirror_reproduces_engine_accounting():
    lots = S.parse(trade())
    g, f = S.engine_mirror(lots)
    # lot 250 $ at 100: half taken at 95 (+6.25 $), half stopped at 101 (−1.25 $)
    assert g == pytest.approx(125 * 0.05 - 125 * 0.01)
    assert f == pytest.approx(250 * S.TAKER_BPS / 1e4 + 125 * 0.95 * S.MAKER_BPS / 1e4 + 125 * 1.01 * S.TAKER_BPS / 1e4)
    g2, f2 = S.engine_mirror(lots, k=7)
    assert g2 == pytest.approx(7 * g) and f2 == pytest.approx(7 * f)


def test_queue_then_partial_then_buyback():
    lots = S.parse(trade(takes=((0, 95, 500),)))
    book = flat_book(queue_at=(95, 1))  # 1 coin ahead of us at 95
    # entry 250 $ at 100 = 2.5 coin; take need 1.25 coin at 95
    tape = [(2, 95 * P, 1 * Q, True),  # t < arrival (0 + 4 ms): latency -> no fill, queue untouched
            (4, 95 * P, int(1.5 * Q), True),  # at X: queue 1 first, 0.5 to us
            (6, 96 * P, 5 * Q, False),  # buyer print: never fills a buy limit
            (8, 94 * P, int(0.25 * Q), True)]  # through X: 0.25 to us -> 0.75 of 1.25 filled
    r = S.simulate(lots, book, tape, k=1)
    assert r["take_q"] == pytest.approx(1.25) and r["take_fill"] == pytest.approx(0.75)
    # residual 0.5 coin + the stopped 1.25 coin bought back at the stop ms on the asks (101)
    exp_g = 0.75 * (100 - 95) + (1.25 + 0.5) * (100 - 101)
    assert r["gross"] == pytest.approx(exp_g)
    buy = [x for x in r["legs"] if x[0] == "buy"]
    assert len(buy) == 1 and buy[0][2] == pytest.approx(1.75)


def test_print_given_once_in_price_priority():
    lots = S.parse(trade(takes=((0, 96, 250), (0, 95, 250))))  # two takes, 0.625 coin each
    book = flat_book(queue_at=(96, 0))
    tape = [(10, 94 * P, int(1.0 * Q), True)]  # through both: 0.625 to the 96 bid first, 0.375 to the 95 bid
    r = S.simulate(lots, book, tape, k=1)
    assert r["take_fill"] == pytest.approx(1.0)
    assert r["gross"] == pytest.approx(0.625 * 4 + 0.375 * 5 + (0.25 + 1.25) * (100 - 101))


def test_size_walks_deeper():
    lots = S.parse(trade(takes=()))
    book = flat_book(depth=1)  # 1 coin per level, 20 levels
    r1 = S.simulate(lots, book, [], k=1)  # 250 $ -> 2.5 coin, 3 levels
    assert r1["legs"][0][3] == pytest.approx(250 / ((250 - 100 - 99) / 98 + 2) * P)
    rbig = S.simulate(lots, book, [], k=100)  # 25 000 $ -> beyond 20 levels -> flagged
    assert rbig["exh_ent"]


def test_two_lots_same_ms_one_walk():
    lots = S.parse(trade(takes=(), lots=2))
    book = flat_book(depth=3)
    r = S.simulate(lots, book, [], k=1)
    ents = [x for x in r["legs"] if x[0] == "ent"]
    assert len(ents) == 1 and ents[0][2] == pytest.approx(500)


def test_all_flags_off_equals_engine_mirror():
    o = trade(takes=((0, 96, 250), (0, 95, 250)), lots=2)
    lots = S.parse(o)
    for k in (1, 20):
        r = S.simulate(lots, flat_book(), [], k, book_entry=False, book_takes=False, book_exit=False)
        g, f = S.engine_mirror(lots, k)
        assert r["gross"] == pytest.approx(g) and r["fees"] == pytest.approx(f)


def test_engine_unfilled_take_not_counted_twice():
    o = trade(takes=((0, 95, 500),))
    o = [x for x in o if not (x[2] == "take1" and x[4] == "fill")]  # the engine never filled the take
    for x in o:
        if x[2] == "stop":
            x[7] = int(S.LOT_U)  # the whole lot leaves by the stop
    lots = S.parse(o)
    r = S.simulate(lots, flat_book(), [(10, 94 * P, 100 * Q, True)], k=1)
    assert r["take_q"] == 0 and r["take_fill"] == 0
    assert r["gross"] == pytest.approx(2.5 * (100 - 101))


# ---------------------------------------------------------------- tables_b (amendment 1 items 2 and 6)
import tables_b as TB  # noqa: E402


def tb_trade(i, day, kind, eng, cov, nets=None, dep=50_000, sym="AUSDT"):
    ent = TB.ms(day) + i * 60_000
    rows = {S: dict(net=(nets or {}).get(S, eng * S / 500), ent_usd=S, exh=0, take_q=1.0, take_fill=1.0, ent_slip_bps=0.0, dep1_usd=dep,
                    exit_slip_bps=0.0, net_m=0, net_e=0, net_et=0) for S in TB.SIZES} if cov else {}
    return dict(cell="K0N+e", sym=sym, sig=ent, ent=ent, ext=ent + 60_000, day=day, mo=day[:7], kind=kind, eng=eng, eng_not=500.0, hold=1.0,
                status="ok" if cov else "broken", cov=cov, rows=rows, bk=TB.bucket(dep) if cov else None)


def test_extrapolate_additive_by_bucket_then_pool():
    cov = [tb_trade(i, "2026-03-02", "take", 1.0, True, {S: S / 500 * 1.0 - S * 0.001 for S in TB.SIZES}) for i in range(10)]
    unc = tb_trade(99, "2026-03-03", "take", -2.0, False)  # same coin -> its median bucket (10 covered, >= 10) -> delta -0,001
    other = tb_trade(98, "2026-03-03", "stop", -3.0, False, sym="BUSDT")  # stop class has no covered trades -> delta 0
    ex = TB.extrapolate(cov + [unc, other])
    assert ex[id(unc)][10_000][0] == pytest.approx(10_000 * (-2.0 / 500 - 0.001))  # additive: a loss gets worse, not scaled down
    assert ex[id(unc)][10_000][1] == pytest.approx(10_000) and not ex[id(unc)][10_000][2]
    assert ex[id(other)][2_500][0] == pytest.approx(-15.0)


def test_readable_months_rule():
    ts = [tb_trade(i, "2026-02-03", "take", 1.0, i < 5) for i in range(10)]  # 5 / 10 covered -> readable
    ts += [tb_trade(i, "2026-03-03", "take", 1.0, i < 4) for i in range(6)]  # 4 covered < 5 -> not
    ts += [tb_trade(i, "2026-04-03", "take", 1.0, i < 5) for i in range(11)]  # 5 / 11 < 50 % -> not
    tab, rmo = TB.readable(ts)
    assert [tab[m][2] for m in ("2026-02", "2026-03", "2026-04")] == [True, False, False] and rmo["2026"] == {"2026-02"}


def test_metrics_fixed_size_classes_and_streaks():
    ts = [tb_trade(0, "2026-01-05", "stop", 0, True), tb_trade(1, "2026-01-05", "take", 0, True), tb_trade(2, "2026-02-05", "take", 0, True)]
    m = TB.metrics([(ts[0], -100.0), (ts[1], -10.0), (ts[2], 330.0)], 10_000, "2026-01-01", "2026-03-01")
    assert m["stop"] == (1, pytest.approx(-1.0), pytest.approx(-100.0)) and m["small"][0] == 1 and m["win"][0] == 1
    assert m["months"] == {"2026-01": pytest.approx(-1.1), "2026-02": pytest.approx(3.3)} and m["mean_mo"] == pytest.approx(1.1)
    assert m["ss"] == 1 and m["mm"] == 2 and m["rr"] == pytest.approx(330 / 55)


def test_exit_anchor_keeps_depth_cost_drops_stale_top():
    """amendment 3: exit at engine px + (VWAP − best ask); a stale ask top far above the engine price is not charged, depth is."""
    lots = S.parse(trade(takes=(), stop_px=101))
    stale = lambda T: ([(99 * P, 100 * Q)], [(110 * P, 1 * Q), (111 * P, 1000 * Q)])  # noqa: E731
    k = 2.0
    plain = S.simulate(lots, stale, [], k, book_entry=False, book_takes=False)
    anch = S.simulate(lots, stale, [], k, book_entry=False, book_takes=False, exit_anchor=True)
    mirror = S.simulate(lots, stale, [], k, book_entry=False, book_takes=False, book_exit=False)
    assert plain["gross"] < anch["gross"] <= mirror["gross"] + 1e-12
    q = 250 * k / 100  # coins of the lot (entry 100, 250 $ × k)
    vw, _ = S.walk_qty([(110 * P, 1 * Q), (111 * P, 1000 * Q)], q)
    assert anch["gross"] == pytest.approx(q * (100 * P - (101 * P + vw - 110 * P)) / P)


def test_exit_gap_split_market_vs_buyback():
    """critic round 5 item 2: $ over the engine price, engine market exit vs the buy-back of unfilled take qty, kept apart."""
    lots = S.parse(trade(takes=((0, 95, 500),), stop_px=101))  # half the lot rests at 95, never traded through (no tape)
    r = S.simulate(lots, flat_book(bid=100, ask=102), [], 1.0, book_entry=False)
    q = 250 / 100  # coins of the lot
    assert r["take_fill"] == 0 and r["xgap_mkt"] == pytest.approx(q / 2 * 1.0) and r["xgap_bb"] == pytest.approx(q / 2 * 1.0)


# ---------------------------------------------------------------- depth984 (amendment 5)
import depth984 as DP  # noqa: E402


def test_depth_size_cap_and_log_interp():
    assert DP.size_of(40_000, 0.05, 5_000) == pytest.approx(2_000) and DP.size_of(1e6, 0.05, 5_000) == 5_000
    r = {500: 0.002, 5_000: 0.001, 50_000: -0.001}
    assert DP.r_interp(r, 100) == 0.002 and DP.r_interp(r, 1e6) == -0.001
    assert DP.r_interp(r, 500 * 10 ** 0.5) == pytest.approx(0.0015)  # halfway in log size
    assert DP.mde([1.0, -1.0, 1.0, -1.0]) == pytest.approx(2.8 * st_stdev([1.0, -1.0, 1.0, -1.0]) / 2)


def st_stdev(x):
    import statistics
    return statistics.stdev(x)


def test_side_depth_ask_within_one_percent():
    px, qx = DP.S.PX, DP.S.QX
    bids = [(100 * px, 2 * qx), (99.995 * px, 1 * qx), (98 * px, 50 * qx)]  # 98 is beyond 1 % of mid 101
    asks = [(102 * px, 3 * qx), (102.005 * px, 1 * qx), (103 * px, 50 * qx)]  # mid 101 → ask band ≤ 102,01 (103 outside)
    b, a = DP.side_depth(bids, asks)
    assert b == pytest.approx(200 + 99.995) and a == pytest.approx(306 + 102.005)
    assert all(x != x for x in DP.side_depth([], asks))
