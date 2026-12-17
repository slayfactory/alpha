"""TK-1125 window: tests of the driver and the pieces of the report that are decided by code (run on srv: /data/tk592/venv/bin/python -m pytest -q test_window.py, or plain python)."""
import json
import os

import numpy as np

import critic_pass5 as cr
import pass5 as p5
import window as wi
import wick_armed as wa
import wick_sample as ws


def test_outcome_label_follows_the_registered_rule():
    assert wi.outcome_label(1.5, 0.2, 0.1, 30)[0] == 1                 # point > 0, both lower ends > 0
    assert wi.outcome_label(1.5, 0.2, -0.1, 30)[0] == 2                # a date interval covers zero
    assert wi.outcome_label(1.5, -0.2, 0.1, 30)[0] == 2                # a coin-day interval covers zero
    assert wi.outcome_label(0.0, 0.2, 0.1, 30)[0] == 3                 # point <= 0 is outcome 3 whatever the ends
    assert wi.outcome_label(-2.0, -3.0, -3.0, 30)[0] == 3
    assert "30 dates" in wi.outcome_label(1.5, -0.2, 0.1, 30)[1]
    assert "30 seen" not in wi.outcome_label(-2.0, -3.0, -3.0, 30)[1] and "42 of 279" in wi.outcome_label(-2.0, -3.0, -3.0, 30)[1]
    assert wi.outcome_label(-2.0, -3.0, -3.0, 90)[1] == "the plus of the 12 seen months is not in the 90 new days at this definition and size"


def test_cap_takes_first_come_and_knows_a_fill_late():
    ti = np.array([0.0, 1.0, 2.0, 10.0, 11.0])
    xt = np.array([5.0, 6.0, 7.0, 20.0, 21.0])
    # K = 2, lag 0: the third fill (t = 2) finds two open -> skipped; at t = 10 the first three are closed
    assert cr.cap_admit(ti, xt, 2, 0.0).tolist() == [True, True, False, True, True]
    # lag 8: the bot learns a fill 8 ms late, so at t = 1 and 2 no earlier fill is known open yet -> all three taken; at t = 10 and 11 the three are known open (the exits at 5, 6, 7 are known only from 13, 14, 15) -> skipped
    assert cr.cap_admit(ti, xt, 2, 8.0).tolist() == [True, True, True, False, False]
    assert cr.cap_admit(ti, xt, 10 ** 9, 8.0).all()


def test_draw_lists_every_coin_day_over_the_size_floor_and_is_deterministic(tmp_path, monkeypatch):
    fake = [("AAAUSDT", "2026-11-14", 1.0, 25_000), ("AAAUSDT", "2026-11-15", 1.0, 19_999), ("BBBUSDT", "2026-11-14", 0.5, 30_000), ("BBBUSDT", "2026-11-16", 2.0, 20_000)]
    seen = []

    def fake_rows():
        seen.append((ws.FIRST_DAY, ws.LAST_DAY))
        return list(fake)
    monkeypatch.setattr(ws, "day_rows", fake_rows)
    wi.draw(str(tmp_path / "a"), "2026-11-14", "2026-11-16")
    wi.draw(str(tmp_path / "b"), "2026-11-14", "2026-11-16")
    ra, rb = (json.load(open(tmp_path / x / "draw.json")) for x in "ab")
    assert ra["rows"] == rb["rows"]
    assert sorted(r[:2] for r in ra["rows"]) == [["AAAUSDT", "2026-11-14"], ["BBBUSDT", "2026-11-14"], ["BBBUSDT", "2026-11-16"]]       # the 19 999-byte file is out
    assert all(r[4] == "w" for r in ra["rows"]) and ra["facts"]["coin_days"] == 3 and ra["facts"]["coins"] == 2 and ra["facts"]["dates"] == 2
    assert seen[0] == ("2026-11-14", "2026-11-16")
    wi.draw(str(tmp_path / "c"), "2026-11-14", "2026-11-16", 2)
    assert json.load(open(tmp_path / "c" / "draw.json"))["facts"]["coin_days"] == 2


def test_run_moves_the_date_assert_of_pass5_to_the_last_date_of_the_list(tmp_path, monkeypatch):
    json.dump(dict(seed=1, facts={}, rows=[["X", "2026-11-14", 1.0, 30000, "w"], ["Y", "2026-12-13", 1.0, 30000, "w"]]), open(tmp_path / "draw.json", "w"))
    got = {}
    monkeypatch.setattr(p5, "run", lambda out, shard, nsh, deadline: got.update(cut=p5.CUT, args=(out, shard, nsh, deadline)))
    keep = p5.CUT
    try:
        wi.run(str(tmp_path), 3, 8, 100.0)
        assert got["cut"] == "2026-12-13" and got["args"] == (str(tmp_path), 3, 8, 100.0)
    finally:
        p5.CUT = keep


def _shard(d, n_cd, shard=0):
    """A run directory with n_cd coin-days of one event each (the shape pass5.run writes)."""
    os.makedirs(d, exist_ok=True)
    E = np.zeros((n_cd, wa.NCOL + 1))
    E[:, wa.NCOL] = np.arange(n_cd)
    np.savez_compressed(os.path.join(d, f"events-{shard}.npz"), E=E, T=np.zeros((n_cd, wa.NTW)), X=np.zeros((n_cd, p5.NX)), E0=E.copy(), R0=np.zeros((n_cd, p5.NR + 1)))
    meta = [dict(sym=f"S{i}", date="2026-11-14", grp="w", capped=0, h10=0.0) for i in range(n_cd)]
    json.dump(dict(meta=meta, planned=n_cd + 1, wall=10.0), open(os.path.join(d, f"meta-{shard}.json"), "w"))


def test_load_many_shifts_the_coin_day_index_by_the_coin_days_before(tmp_path):
    _shard(str(tmp_path / "a"), 3)
    _shard(str(tmp_path / "b"), 2)
    N, meta, planned, wall = wi.load_many([str(tmp_path / "a"), str(tmp_path / "b")])
    assert len(meta) == 5 and planned == 4 + 3 and wall == 20.0
    assert N["E"][:, wa.NCOL].tolist() == [0, 1, 2, 3, 4] and N["E0"][:, wa.NCOL].tolist() == [0, 1, 2, 3, 4]
    assert N["X"].shape == (5, p5.NX) and N["R0"].shape == (5, p5.NR + 1)


if __name__ == "__main__":
    import pytest
    raise SystemExit(pytest.main(["-q", __file__]))
