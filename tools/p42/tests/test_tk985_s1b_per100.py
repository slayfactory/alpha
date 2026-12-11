import json
import os
import sys
import tempfile

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "tk985"))
import s1b_per100 as P  # noqa: E402


def _row(sym, tag, day, minute, raw, ep, prints=4):
    r = dict(sym=sym, tag=tag, day=day, minute=minute, prints=prints, n_primary=3, r1=-5.0)
    for h in (60, 300):
        r[f"raw{h}"] = raw
        r[f"ep{h}"] = ep
    return r


def test_per100_counts_events_base_and_cost():
    rows = [_row("A", "end", "2025-11-01", 1, raw, ep) for raw, ep in [(10.0, 8.0), (-4.0, -2.0), (20.0, 7.0), (5.0, 5.0)]]
    s = P.per100(rows, 300)
    assert s["n"] == 4 and s["coins"] == 1
    assert s["down"] == 75.0                       # raw > 0 in 3 of 4
    assert s["base_down"] == 50.0                  # matched means (raw - effect): 2, -2, 13, 0 -> 2 of 4 > 0
    assert s["eff_pos"] == 75.0 and s["eff_cost"] == 50.0


def test_per100_matched_mean_base_is_raw_minus_effect():
    rows = [_row("A", "end", "d", 1, 10.0, 12.0), _row("A", "end", "d", 2, 10.0, 4.0)]
    s = P.per100(rows, 300)
    assert s["base_down"] == 50.0                  # matched means -2 and +6
    assert abs(s["mean_base"] - 2.0) < 1e-9


def test_per100_skips_unmatched_and_nan():
    rows = [_row("A", "end", "d", 1, 10.0, float("nan")), _row("A", "end", "d", 2, float("nan"), 3.0)]
    assert P.per100(rows, 300) is None


def test_per_coin_share_and_slices_split_market_minutes_and_top_coins():
    rng = np.random.default_rng(1)
    rows = []
    for c in range(30):
        for i in range(5 if c < 27 else 40):
            for tag in ("start", "end"):
                rows.append(_row(f"C{c}", tag, f"2025-11-{1 + (i % 28):02d}", 100 * c + i if c % 2 else 7, 12.0, float(rng.normal(5, 3))))
    s = dict(P.slices(rows))
    assert set(s) >= {"all", "outside market minutes", "the 10 % of coins with the most episodes", "the other 90 % of coins"}
    assert len(s["the 10 % of coins with the most episodes"]) > 0
    c = P.per_coin([r for r in rows if r["tag"] == "end"], 300)
    assert c["coins"] == 30 and c["share"] > 90


def test_main_writes_tables():
    with tempfile.TemporaryDirectory() as d:
        rows = [_row(f"C{c}", tag, f"2025-11-{1 + (c % 20):02d}", c, 8.0, 6.0) for c in range(12) for tag in ("start", "end") for _ in range(3)]
        json.dump(rows, open(f"{d}/b-rows-0.json", "w"))
        P.main(d, f"{d}/o.md")
        t = open(f"{d}/o.md", encoding="utf-8").read()
        assert "of 100 events" in t and "Slices — end anchor" in t and "Slices — start anchor" in t
