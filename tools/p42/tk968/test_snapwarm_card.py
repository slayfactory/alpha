"""TK-968 968-A card lines (snapwarm_card.py): hand-counted checks of the pure helpers."""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import snapwarm as S  # noqa: E402
import snapwarm_card as C  # noqa: E402


def test_offenders_are_the_rows_behind_the_cmp_stats_share():
    ix = {"ntr3": 0, "sell60": 1}
    rng = np.random.default_rng(4)
    a = rng.uniform(1, 9, size=(200, 2))
    b = a.copy()
    b[[3, 77], 1] *= 1.5  # two setups beyond 20 % in sell60
    b[10, 1] *= 1.19  # within the tolerance
    b[5, 0] = np.nan  # one side missing: not counted
    a[9, 1] = 0.0
    b[9, 1] = 0.0  # stored = 0 and unchanged: not counted
    a[11, 1] = 0.0
    b[11, 1] = 0.5  # stored = 0, any change counts
    off, n = C.offenders(a, b, ix, names=("ntr3", "sell60", "absent"))
    assert n == {"ntr3": 199, "sell60": 200}  # a name that is not in the list is skipped here (the gate itself fails on it)
    assert sorted((f, r) for f, r, *_ in off) == [("sell60", 3), ("sell60", 11), ("sell60", 77)]
    assert [x[4] for x in off if x[1] == 11] == [float("inf")]
    r3 = [x for x in off if x[1] == 3][0]
    assert abs(r3[4] - 0.5) < 1e-12 and r3[2] == a[3, 1] and r3[3] == b[3, 1]
    # the same rule as the share of the gate: offenders ÷ n both finite = cmp_stats d20
    assert abs(len(off) / 200 - S.cmp_stats(a[:, 1], b[:, 1])["d20"]) < 1e-12


def test_bit_equal_counts():
    Xs = np.array([[1, np.nan, 3, 0, 1], [1, 2, 3, 0, 1], [1, 2, 3, 0, 1], [9, 9, 9, 9, 9.0]], dtype=np.float32)
    Xw = np.array([[1, np.nan, 3, 0, 1], [1, 2, 3.0000002, 0, 1], [1, 2, 3, 0, 0], [0, 0, 0, 0, 0.0]], dtype=np.float32)
    both = np.array([True, True, True, False])  # row 3 has no frame on one side: not counted
    r = C.all_equal_counts(Xs, Xw, both, ncols=5, nflags=1)
    assert r["n"] == 3 and r["all_eq"] == 1  # NaN against NaN is equal; a one-ulp difference is not bit-equal
    assert r["feat_eq"] == 2  # without the last (flag) column rows 0 and 2 are equal
    assert r["ndiff"] == [0, 1, 1] and r["per_col"] == [0, 0, 1, 0, 1]
    assert C.bit_equal_cols(np.array([[np.nan, 1.0]]), np.array([[np.nan, 1.0]])).all()


def test_warm_status_from_the_meta_line():
    w0 = 1_000_000_000
    m = dict(w0=w0, status="partial", cov=dict(replay_start_rel_w0=-5_400_000, gaps_segment_rel_w0=[-600_000, 1_300_000], unverified_spans_rel_w0=[[1_300_000, 3_100_000]],
                                              unverified_s=1800.0, snaps_ignored_rel_w0=[-1, -2, -3], nosnap=True))
    t = w0 + 1_400_000
    ws = C.warm_status(m, t)
    assert ws["partial"] and ws["n_break"] == 2 and ws["over"] == [(w0 + 1_300_000, w0 + 3_100_000)] and ws["snaps"] == 3 and ws["nosnap"]
    assert abs(ws["age_min"] - (1_400_000 - 1_300_000) / 60_000) < 1e-12  # age since the last chain break
    assert C.status_label(ws, False) == "partial (unverified 1800 s); chain break before the moment ×2; unverified span over the moment"
    assert "warm frame bad-flagged" in C.status_label(ws, True)
    # before the second break only the first (before the window start) counts; the span is not over the moment
    ws0 = C.warm_status(m, w0 + 100_000)
    assert ws0["n_break"] == 1 and ws0["over"] == [] and abs(ws0["age_min"] - (100_000 + 600_000) / 60_000) < 1e-12
    clean = dict(w0=w0, status="ok", cov=dict(replay_start_rel_w0=-5_400_000, gaps_segment_rel_w0=[], unverified_spans_rel_w0=[], unverified_s=0.0, nosnap=True))
    c = C.warm_status(clean, w0 + 200_000, -180_000)
    assert C.status_label(c, False) == "clean" and abs(c["age_min"] - (5_400_000 + 20_000) / 60_000) < 1e-12


def test_own_file_is_a_regular_single_link_file_inside_the_tree_written_in_the_window(tmp_path):
    root = tmp_path / "warm"
    (root / "h").mkdir(parents=True)
    f = root / "h" / "a.tk955"
    f.write_bytes(b"x")
    m = os.path.getmtime(f)
    assert C.own_file(str(f), str(root), m - 100, m + 100)
    assert not C.own_file(str(f), str(root), m + 100, m + 200) and not C.own_file(str(f), str(root), m - 200, m - 100)  # written outside the run's window
    assert not C.own_file(str(f), str(tmp_path / "other"), m - 100, m + 100)  # not inside that tree
    assert not C.own_file(str(root / "h" / "missing"), str(root), m - 100, m + 100)
    stored = tmp_path / "stored.tk955"
    stored.write_bytes(b"x")
    os.link(stored, root / "h" / "linked.tk955")  # a hard link to a file outside the tree: two links
    assert not C.own_file(str(root / "h" / "linked.tk955"), str(root), m - 100, m + 100)
