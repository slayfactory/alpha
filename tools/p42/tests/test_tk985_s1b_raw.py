import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "tk985"))
import s1b_raw as R  # noqa: E402


def _row(sym, tag, k, raw, prints=3, r1=-10.0, n_primary=2, r5=-100.0, dur=40):
    r = dict(sym=sym, tag=tag, k=k, prints=prints, r1=r1, r5=r5, dur=dur, n_primary=n_primary)
    for h in R.HS:
        r[f"raw{h}"] = raw
    return r


def test_resumption_counts_a_new_print_after_the_anchor_only():
    cnt = np.zeros(1000)
    cnt[110] = 1                                           # a print 10 s after the anchor at 100
    cnt[100] = 5                                           # the anchor second itself does not count
    rows = [_row("A", "end", 100, 1.0), _row("A", "start", 100, 1.0), _row("A", "end", 990, 1.0)]
    R.add_resumption(rows, lambda s: cnt, 1000)
    e = rows[0]
    assert e["res5"] == 0.0 and e["res15"] == 1.0 and e["res300"] == 1.0
    assert "res5" not in rows[1]                           # only end anchors
    assert rows[2]["res5"] == 0.0 and rows[2]["res15"] != rows[2]["res15"]   # anchor + h past the grid = nan


def test_stat_down_up_beyond_cost_and_resumption_share():
    rows = [_row("A", "end", 1, v) for v in (10.0, 7.0, 1.0, -7.0, -20.0)]
    for i, r in enumerate(rows):
        r["res60"] = 1.0 if i < 2 else 0.0
    s = R.stat(rows, 60, True)
    assert s["n"] == 5 and s["dn"] == 40.0 and s["up"] == 40.0 and s["down_any"] == 60.0 and s["res"] == 40.0
    assert abs(s["mean"] - (-1.8)) < 1e-9


def test_stat_reports_the_valid_share_n_of_n_all():
    rows = [_row("A", "end", 1, v) for v in (10.0, float("nan"), -20.0, float("nan"))]
    s = R.stat(rows, 60, False)
    assert s["n"] == 2 and s["n_all"] == 4
    lines = R.render([_row("A", tag, 1, v) for tag in ("start", "end") for v in (10.0, float("nan"), -20.0)])
    assert any("2 of 3" in x for x in lines) and any("up beyond" in x and "down beyond" in x for x in lines)


def test_stat_skips_nan_and_empty():
    rows = [_row("A", "end", 1, float("nan"))]
    assert R.stat(rows, 60, False) is None


def test_slices_cover_matched_unmatched_prints_and_coin_class():
    rows = []
    for c in range(20):
        for i in range(10 if c < 2 else 3):
            for tag in ("start", "end"):
                rows.append(_row(f"C{c}", tag, 10 + i, float(i), r1=-float(i), n_primary=i % 2, r5=[-400.0, -200.0, -100.0, -10.0, 20.0][i % 5], dur=[0, 10, 60, 300, 900][i % 5]))
    s = dict(R.slices(rows))
    assert len(s["matched (primary line)"]) + len(s["unmatched (no quiet moment of the same prior move)"]) == len(rows)
    f5 = [k for k in s if k.startswith("prior 5-min")]
    fd = [k for k in s if k.startswith("episode lasted")]
    assert len(f5) == 5 and sum(len(s[k]) for k in f5) == len(rows) and sum(len(s[k]) for k in fd) == len(rows)
    assert len(s["the 10 % of coins with the most episodes"]) > 0
    lines = R.render(rows)
    assert any("Slices — end anchor, h = 300 s" in x for x in lines) and any("RAW event return" in x for x in lines)
