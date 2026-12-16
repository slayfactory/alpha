"""TK-1115 part LL: the signal-list helper (`siglist.py`) — epoch ms → the window's grid ms, the window span, the dump → list round trip."""
import os
import subprocess
import sys

import pytest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import siglist as S  # noqa: E402

T0 = "2025-09-11"  # y10
T0_MS = 1757548800000  # 2025-09-11 00:00 UTC, the number in xtable.json `t0_epoch_ms` of the window y10
DAY = S.DAY_MS


def lst(tmp_path, rows, name="in.csv"):
    p = tmp_path / name
    p.write_text("id,sym,sig_ms,side,lp_e8\n" + "".join(",".join(str(c) for c in r) + "\n" for r in rows), encoding="utf-8")
    return str(p)


def test_t0_epoch_ms_is_the_midnight_utc_of_the_date():
    assert S.t0_epoch_ms(T0) == T0_MS
    assert S.t0_epoch_ms("2026-03-01") - S.t0_epoch_ms("2026-02-01") == 28 * DAY


def test_split_converts_to_grid_ms_and_keeps_the_warm_up_days(tmp_path):
    rows = S.read_list(
        lst(
            tmp_path,
            [
                (2, "BBBUSDT", T0_MS + 14 * DAY + 5000, "short", 111),  # day 14, the first signal day of the grid: kept (the warm-up before the owned days; phase 1 has its signals there too)
                (9, "BBBUSDT", T0_MS + 14 * DAY - 1, "short", 112),  # day 13: the portfolio has no day for it (an unsigned underflow in the engine): dropped
                (0, "AAAUSDT", T0_MS + 20 * DAY + 7, "short", 222),  # an owned day
                (0, "AAAUSDT", T0_MS + 20 * DAY + 7, "long", 222),  # the other side: dropped
                (3, "AAAUSDT", T0_MS - 1, "short", 333),  # before the grid start (also before its first signal day)
                (4, "AAAUSDT", T0_MS + 51 * DAY, "short", 444),  # 2025-11-01 00:00: after the last owned day (2025-10-31)
                (5, "AAAUSDT", T0_MS + 51 * DAY - 1, "short", 555),  # the last ms of the last owned day
            ],
        )
    )
    kept, c = S.split(rows, T0_MS, "2025-10-31", "span")
    assert kept == [(2, "BBBUSDT", 14 * DAY + 5000, "short", 111), (0, "AAAUSDT", 20 * DAY + 7, "short", 222), (5, "AAAUSDT", 51 * DAY - 1, "short", 555)]
    assert c == dict(rows=7, kept=3, before_start=2, after_end=1, long=1, not_in_universe=0)


def test_a_coin_outside_the_window_universe_is_dropped_and_counted_not_passed_to_the_engine(tmp_path):
    rows = S.read_list(lst(tmp_path, [(1, "AAA", T0_MS + 15 * DAY + 10, "short", 5), (2, "ZZZ", T0_MS + 15 * DAY + 20, "short", 6), (3, "BBB", T0_MS + 15 * DAY + 30, "short", 7)]))
    kept, c = S.split(rows, T0_MS, "2025-10-31", "span", {"AAA", "BBB"})
    assert [r[1] for r in kept] == ["AAA", "BBB"] and c["not_in_universe"] == 1 and c["kept"] == 2
    kept, c = S.split(rows, T0_MS, "2025-10-31", "span", None)  # no universe given: nothing is judged
    assert len(kept) == 3 and c["not_in_universe"] == 0


def test_window_mode_keeps_the_grid_signal_days_and_needs_no_owned_day(tmp_path):
    rows = S.read_list(lst(tmp_path, [(1, "A", T0_MS + 73 * DAY, "short", 5), (2, "A", T0_MS + 14 * DAY, "short", 6), (3, "A", T0_MS + 74 * DAY, "short", 7), (4, "A", T0_MS, "short", 8)]))
    kept, c = S.split(rows, T0_MS, None, "window")
    assert [r[2] for r in kept] == [14 * DAY, 73 * DAY] and c["after_end"] == 1 and c["before_start"] == 1
    with pytest.raises(S.ListError, match="last owned day"):
        S.split(rows, T0_MS, None, "span")


def test_a_repeated_signal_is_refused_but_a_repeated_level_is_not(tmp_path):
    ok = S.read_list(lst(tmp_path, [(7, "A", T0_MS + 15 * DAY + 10, "short", 5), (7, "A", T0_MS + 15 * DAY + 20, "short", 5), (7, "B", T0_MS + 15 * DAY + 10, "short", 9)]))
    kept, _ = S.split(ok, T0_MS, "2025-10-31")
    assert len(kept) == 3  # one level id on two signals of a coin and on another coin: a level fires again
    twice = S.read_list(lst(tmp_path, [(7, "A", T0_MS + 15 * DAY + 10, "short", 5), (7, "A", T0_MS + 15 * DAY + 10, "short", 6)], "twice.csv"))
    with pytest.raises(S.ListError, match="repeated"):
        S.split(twice, T0_MS, "2025-10-31")


@pytest.mark.parametrize(
    "text,msg",
    [
        ("sym,id,sig_ms,side,lp_e8\n1,A,1,short,5\n", "header"),
        ("id,sym,sig_ms,side,lp_e8\n1,A,1,short\n", "4 fields"),
        ("id,sym,sig_ms,side,lp_e8\n1,A,x,short,5\n", "line 2"),
        ("id,sym,sig_ms,side,lp_e8\n1,A,1,up,5\n", "side"),
        ("id,sym,sig_ms,side,lp_e8\n1,A,1,short,0\n", "positive"),
        ("id,sym,sig_ms,side,lp_e8\n-1,A,1,short,5\n", "u32"),
        ("id,sym,sig_ms,side,lp_e8\n", "no rows"),
    ],
)
def test_malformed_lists_stop_with_the_line(tmp_path, text, msg):
    p = tmp_path / "bad.csv"
    p.write_text(text, encoding="utf-8")
    with pytest.raises(S.ListError, match=msg):
        S.read_list(str(p))


def test_dump_to_list_to_window_file_is_the_identity_on_grid_ms(tmp_path):
    dump = tmp_path / "short-sigsx.csv"
    dump.write_text(
        "sym,level,sig_ms,dist_e8,level_px_e8,born,end,first_bar,natr_e8,members\n"
        "AIAUSDT,2,1213203055,31,28001000,1,2,3,4,5:6\n"
        "AVNTUSDT,0,1248502475,12,195700000,1,2,3,4,\n"
        "AVNTUSDT,0,1248541913,0,195700000,1,2,3,4,\n",
        encoding="utf-8",
    )
    rows = S.from_dump(str(dump), T0_MS)
    assert rows[0] == (2, "AIAUSDT", 1213203055 + T0_MS, "short", 28001000) and len(rows) == 3
    out = tmp_path / "w.csv"
    S.write_list(str(out), rows)
    kept, _ = S.split(S.read_list(str(out)), T0_MS, None, "window")
    assert [(r[1], r[0], r[2], r[4]) for r in kept] == [("AIAUSDT", 2, 1213203055, 28001000), ("AVNTUSDT", 0, 1248502475, 195700000), ("AVNTUSDT", 0, 1248541913, 195700000)]


def test_cli_split_writes_the_engine_file_and_says_what_it_dropped(tmp_path):
    src = lst(tmp_path, [(1, "A", T0_MS + 15 * DAY + 1000, "short", 5), (2, "A", T0_MS - 5, "short", 6)])
    out = tmp_path / "out.csv"
    r = subprocess.run(
        [sys.executable, "-I", os.path.join(HERE, "siglist.py"), "split", "--list", src, "--t0", T0, "--own", "2025-10-01,2025-10-31", "--out", str(out), "--window", "y10", "--symbols", "A,B C"],
        capture_output=True,
        text=True,
    )
    assert r.returncode == 0, r.stderr
    assert out.read_text(encoding="utf-8") == f"id,sym,sig_ms,side,lp_e8\n1,A,{15 * DAY + 1000},short,5\n"
    assert "before the first signal day 1" in r.stderr and "kept 1" in r.stderr and "universe 0" in r.stderr
    r2 = subprocess.run(
        [sys.executable, "-I", os.path.join(HERE, "siglist.py"), "split", "--list", src, "--t0", "2030-01-01", "--own", "2030-01-02,2030-01-31", "--out", str(out)],
        capture_output=True,
        text=True,
    )
    assert r2.returncode == 2 and "no row of the list falls in the window" in r2.stderr


def test_restricted_universe_is_the_rows_coins_plus_the_reference_coins_in_the_universe_order(tmp_path):
    uni = ["AAA", "BTCUSDT", "CCC", "DDD", "ETHUSDT", "ZZZ"]
    kept = [(1, "ZZZ", 5, "short", 1), (2, "CCC", 6, "short", 1), (3, "ZZZ", 7, "short", 1)]
    assert S.restricted_universe(uni, kept, ["BTCUSDT", "ETHUSDT"]) == ["BTCUSDT", "CCC", "ETHUSDT", "ZZZ"]
    assert S.restricted_universe(uni, kept, ["BTCUSDT", "SOLUSDT"]) == ["BTCUSDT", "CCC", "ZZZ"]   # a reference coin the universe does not hold is left out, never added
    assert S.restricted_universe(["A"], [], []) == []


def test_cli_split_restrict_out_writes_the_cut_universe_and_default_is_off(tmp_path):
    src = lst(tmp_path, [(1, "CCC", T0_MS + 15 * DAY + 1000, "short", 5), (2, "DDD", T0_MS + 16 * DAY, "short", 6), (3, "AAA", T0_MS - 5, "short", 6)])
    out, res = tmp_path / "out.csv", tmp_path / "syms.txt"
    base = [sys.executable, "-I", os.path.join(HERE, "siglist.py"), "split", "--list", src, "--t0", T0, "--own", "2025-10-01,2025-10-31", "--out", str(out), "--window", "y10", "--symbols", "AAA,BTCUSDT,CCC,DDD,ETHUSDT,ZZZ"]
    r = subprocess.run(base, capture_output=True, text=True)
    assert r.returncode == 0, r.stderr
    assert not res.exists() and "restricted" not in r.stderr
    r = subprocess.run(base + ["--restrict-out", str(res)], capture_output=True, text=True)
    assert r.returncode == 0, r.stderr
    assert res.read_text(encoding="utf-8") == "BTCUSDT,CCC,DDD,ETHUSDT\n"   # AAA's only row is before the first signal day: its coin is not needed
    assert "restricted universe 4 of 6 coins" in r.stderr


@pytest.mark.skipif(os.name != "posix", reason="the scripts run on srv (a Windows `bash` on PATH is WSL)")
@pytest.mark.parametrize("script", ["build_set.sh", "idea.sh", "dump_lists.sh", os.path.join("..", "tk1108", "batch_bench.sh")])
def test_the_list_lane_scripts_parse_and_the_help_names_the_list_option(script):
    r = subprocess.run(["bash", "-n", os.path.join(HERE, script)], capture_output=True, text=True)
    assert r.returncode == 0, r.stderr
    if script == "idea.sh":
        h = subprocess.run(["bash", os.path.join(HERE, "idea.sh"), "-h"], capture_output=True, text=True)
        assert "SIGLIST" in h.stdout and "list → tables → answer" in h.stdout, h.stdout[-400:]
