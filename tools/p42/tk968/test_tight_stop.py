"""TK-968 P-3 (amendment 13, critic fix on PS-1297 + R3): the fire-price rule of the tighter stop and the pre-D9 screening checks of `tight_stop.py`.
  python -m pytest tools/p42/tk968/test_tight_stop.py"""
import os
import sys
import types

import numpy as np
import pytest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.dirname(HERE))
import tight_stop as ts  # noqa: E402

PX = 100.0


def px_bps(*bps):
    """frame prices = the entry price PX moved by the given bps (up = adverse for a short)."""
    return np.array([PX * (1 + b / 1e4) for b in bps])


def test_beyond_at_the_fire_exits_at_the_fire_frame_price_not_at_x():
    # the fire frame is already +180 bps, X = 100: a stop placed through the price fills at the market = the fire price
    kind, loss = ts.hit_class(px_bps(180, 120, 90), PX, 100)
    assert kind == "beyond" and abs(loss - 180) < 1e-9
    # exactly at X counts as beyond too (price >= entry + X)
    assert ts.hit_class(px_bps(100, 50), PX, 100)[0] == "beyond"
    # money: the loss is the fire's bps, not X (150 bps of $1 500 = $22.5 against $15)
    assert ts.delta_usd(180, -30.0) == pytest.approx(-0.018 * 1500 + 30.0)
    assert ts.delta_usd(180, -30.0) < ts.delta_usd(100, -30.0)


def test_a_later_hit_exits_at_x_without_slippage():
    kind, loss = ts.hit_class(px_bps(40, 70, 130, 90), PX, 100)
    assert (kind, loss) == ("later", 100.0)  # the frame at +130 reaches X; the exit is at −X, not at the frame's +130
    assert ts.delta_usd(loss, 0.0) == pytest.approx(-15.0)
    # the same path with X 150: never reached
    assert ts.hit_class(px_bps(40, 70, 130, 90), PX, 150) == (None, 0.0)


def test_one_path_two_distances_the_counts_are_separate():
    p = px_bps(120, 160, 90)
    assert ts.hit_class(p, PX, 100)[0] == "beyond"  # already beyond at the fire for X 100
    assert ts.hit_class(p, PX, 150) == ("later", 150.0)  # inside X 150 at the fire, reached by the next frame
    assert ts.hit_class(np.array([]), PX, 100) == (None, 0.0)
    assert ts.hit_class(px_bps(-30), PX, 100) == (None, 0.0)  # a single frame in profit: nothing


def test_the_fire_frame_alone_decides_beyond_not_the_max_of_the_path():
    # a path whose max is beyond X but whose fire frame is inside it is a LATER hit (−X), never an exit at the max
    kind, loss = ts.hit_class(px_bps(60, 400), PX, 100)
    assert kind == "later" and loss == 100.0


def _frames(trades):
    F = types.SimpleNamespace()
    F.S = [dict(sym=s, t=t) for s, t in trades]
    return F


def test_screening_checks_fail_loudly(tmp_path):
    d, qd = tmp_path / "full", tmp_path / "q"
    d.mkdir()
    qd.mkdir()
    mark = tmp_path / ".done-merge"
    F = _frames([("A", 1), ("B", 2)])
    T = [0, 1]
    q1 = dict(T=[0, 1], keys=[("A", 1), ("B", 2)])
    # no frames file: refuse (the frames would be rebuilt from the overwritten f/)
    mark.write_text("")
    with pytest.raises(SystemExit, match="missing"):
        ts.check_pre_d9(str(d), str(qd), F, T, q1, str(mark))
    # the frames file is NEWER than the merge mark: not a pre-D9 pair
    fr = d / "frames.npz"
    fr.write_text("x")
    os.utime(mark, (1_000, 1_000))
    os.utime(fr, (2_000, 2_000))
    with pytest.raises(SystemExit, match="does not predate"):
        ts.check_pre_d9(str(d), str(qd), F, T, q1, str(mark))
    # the merge mark itself is missing
    with pytest.raises(SystemExit, match="merge mark"):
        ts.check_pre_d9(str(d), str(qd), F, T, q1, str(tmp_path / "nomark"))
    # the frames predate the mark: passes; then the pass checks
    os.utime(fr, (500, 500))
    ts.check_pre_d9(str(d), str(qd), F, T, q1, str(mark))
    with pytest.raises(SystemExit, match="not the same pass"):
        ts.check_pre_d9(str(d), str(qd), F, T, dict(q1, T=[0]), str(mark))
    with pytest.raises(SystemExit, match="not the same pass"):
        ts.check_pre_d9(str(d), str(qd), F, T, dict(q1, keys=[("A", 1), ("C", 2)]), str(mark))
    # a pickle without keys is checked on the trade list only
    ts.check_pre_d9(str(d), str(qd), F, T, dict(T=[0, 1]), str(mark))
