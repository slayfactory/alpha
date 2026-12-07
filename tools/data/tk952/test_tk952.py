"""TK-952 tests: our-collector decode, CHFT book replay (chain / snapshot / best), trade comparison cells."""
import os
import sys
from collections import defaultdict

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "..", "p42", "tk930"))

import book as bk  # noqa: E402
import ours  # noqa: E402


def test_decode_deltas_per_symbol_and_file():
    # base 1e18 ns; two symbols interleaved; du / da / f deltas per symbol, first row absolute
    L = [
        "#BASE\t1000000000000000000",
        "0\tb\t0\t5\t0\tAUSDT\t100\t1.0\t2\t1.1\t3",
        "1000000\tb\t1000000\t6\t0\tBUSDT\t500\t9\t1\t10\t1",
        "2000000\tb\t1000000\t7\t0\tAUSDT\t3\t1.0\t5\t1.1\t3",
        "3000000\tt\t1000000\t4\t1\tAUSDT\t70\t1.0\t7\t2\t1000\t1\t",
        "4000000\tt\t1000000\t4\t1\tAUSDT\t0\t1.1\t1\t0\t0\t0\t",
        "5000000\tc\t1000000\tclosed\tx",
    ]
    acc = defaultdict(lambda: defaultdict(list))
    conn = []
    ours.decode_file(iter(L), 0, acc, conn)
    a = acc["AUSDT"]["b"]
    assert [r[3] for r in a] == [100, 103]
    assert a[0][0] == 10**18 and a[0][1] == 10**12 - 5
    assert acc["BUSDT"]["b"][0][3] == 500
    t = acc["AUSDT"]["t"]
    assert t[0][3] == 70 and t[0][6] == 1000 and t[0][7] == 1002  # a, f, l
    assert t[1][3] == 71 and t[1][6] == 1003 and t[1][7] == 1003  # next agg: da 0 -> a+1, f 0 -> l+1
    assert t[0][8] is True and t[1][8] is False
    assert conn[0]["what"] == "closed"


def mk(rows):
    """rows: (snap, U, u, pu, bid, px, qty) -> loaded dict."""
    n = len(rows)
    z = np.zeros(n, np.int64)
    return dict(rt=z, E=np.arange(n, dtype=np.int64), T=z, snap=np.array([r[0] for r in rows]), U=np.array([r[1] for r in rows]),
                u=np.array([r[2] for r in rows]), pu=np.array([r[3] for r in rows]), bid=np.array([r[4] for r in rows]),
                px=np.array([r[5] for r in rows], float), qty=np.array([r[6] for r in rows], float))


def test_book_snapshot_chain_best():
    rows = [
        (True, -1, 100, -1, True, 10.0, 1), (True, -1, 100, -1, True, 9.0, 1), (True, -1, 100, -1, False, 11.0, 1),
        (False, 90, 99, 89, True, 10.0, 5),  # older than the snapshot: skipped
        (False, 95, 105, 99, True, 10.5, 2),  # first after the snapshot: U <= 101
        (False, 106, 110, 105, True, 10.5, 0),  # best bid removed -> 10.0
        (False, 106, 110, 105, False, 11.0, 0), (False, 106, 110, 105, False, 11.5, 3),
        (False, 120, 125, 115, True, 10.2, 1),  # break: pu 115 != 110
    ]
    B = bk.Book()
    M = B.run_hour(mk(rows))
    assert B.stale == 1
    assert list(M["u"]) == [105, 110, 125]
    assert list(M["bb"]) == [10.5, 10.0, 10.2]
    assert list(M["ba"]) == [11.0, 11.5, 11.5]
    assert list(M["brk"]) == [False, False, True]
    assert list(M["ver"]) == [True, True, False]


def test_book_bad_first_after_snapshot_is_break():
    rows = [(True, -1, 100, -1, True, 10.0, 1), (True, -1, 100, -1, False, 11.0, 1), (False, 150, 160, 149, True, 10.1, 1)]
    M = bk.Book().run_hour(mk(rows))
    assert list(M["brk"]) == [True] and list(M["ver"]) == [False]


def test_trade_cells():
    import overlap
    C = dict(rt=np.array([5, 6, 7, 8]) * 10**6, E=np.array([1, 2, 3, 4]), id=np.array([1, 2, 2, 5]), p=np.array([1.0, 1.0, 1.0, 0.0]),
             q=np.array([1.0, 1.0, 1.0, 0.0]), T=np.array([1, 2, 2, 4]), ot=np.array([0, 0, 0, 1], np.int8))
    O = dict(t_T=np.array([1, 3]), t_f=np.array([1, 3]), t_l=np.array([2, 4]), t_a=np.array([10, 11]), t_p=np.array([1.0, 2.0]),
             t_q=np.array([2.0, 2.0]), t_rx=np.array([4, 6]) * 10**6, t_E=np.array([1, 3]))
    V = dict(id=np.array([1, 2, 3, 4, 5]), p=np.array([1.0, 1.0, 2.0, 2.0, 3.0]), q=np.array([1.0, 1.0, 1.0, 1.0, 1.0]), T=np.array([1, 2, 3, 3, 4]))
    r = overlap.trades_cmp(C, O, {}, V, 0, 10, [(4, 5)])
    assert r["cells"] == {"both": 2, "chft_only": 0, "ours_only": 2, "neither": 1, "ours_missing_with_backfill": 1,
                          "ours_missing_in_outage": 1, "chft_missing_in_our_outage": 1,
                          "chft_zero_only": 1}
    assert r["chft_dup_ids"] == 1 and r["chft_dup_ids_all_rows"] == 1 and r["chft_zero_rows"] == 1 and r["chft_zero_by_type"] == {"NA": 1}
    assert r["chft_zero_in_vision"] == 1 and r["chft_zero_vision_price_pos"] == 1
    assert r["ours_px_mismatch_ids"] == 0 and r["ours_qty_mismatch_aggs"] == 0
    assert r["chft_missing_spans"] == [(3, 3, 3, 4)]


def test_trade_windows_mask_unfetched_hours():
    import overlap
    z = np.zeros(0, np.int64)
    C = dict(rt=np.array([1, 2]) * 10**6, E=np.array([1, 30]), id=np.array([1, 3]), p=np.array([1.0, 1.0]), q=np.array([1.0, 1.0]),
             T=np.array([1, 30]), ot=np.array([0, 0], np.int8))
    O = dict(t_T=z, t_f=z, t_l=z, t_a=z, t_p=np.zeros(0), t_q=np.zeros(0), t_rx=z, t_E=z)
    V = dict(id=np.array([1, 2, 3]), p=np.ones(3), q=np.ones(3), T=np.array([1, 15, 30]))
    r = overlap.trades_cmp(C, O, {}, V, 0, 40, [], [(0, 10), (20, 40)])  # id 2 lies in an hour that was not fetched
    assert r["ref_ids"] == 2 and r["cells"]["neither"] == 0 and r["cells"]["chft_only"] == 2


def test_outage_windows_include_minutes_without_series_rows(tmp_path):
    import json as js
    import overlap
    p = tmp_path / "s.jsonl"
    rows = [{"t": 0, "lost_ms": 0}, {"t": 60, "lost_ms": 5}, {"t": 240, "lost_ms": 0}, {"start": 1}, {"t": 120, "lost_ms": 0}, {"t": 120, "lost_ms_late": 3}]
    p.write_text(chr(10).join(js.dumps(r) for r in rows))
    assert overlap.outage_windows(str(p), 0, 10**9) == [(60_000, 120_000), (180_000, 240_000)]  # 60 lossy, 120 late loss kept, 180 absent


def test_union_referee_masks_unfetched_hours():
    import overlap
    z = np.zeros(0, np.int64)
    C = dict(rt=np.array([1, 2]) * 10**6, E=np.array([1, 30]), id=np.array([1, 3]), p=np.array([1.0, 1.0]), q=np.array([1.0, 1.0]),
             T=np.array([1, 30]), ot=np.array([0, 0], np.int8))
    O = dict(t_T=z, t_f=z, t_l=z, t_a=z, t_p=np.zeros(0), t_q=np.zeros(0), t_rx=z, t_E=z)
    r = overlap.trades_cmp(C, O, {}, None, 0, 40, [], [(0, 10), (20, 40)])  # no Vision: id 2 (time ~15) lies in an unfetched hour
    assert r["ref_ids"] == 2 and r["cells"]["neither"] == 0 and r["cells"]["chft_only"] == 2
