"""TK-1115 part L: the Python half of the idea lane (`idea_lib.py`), on synthetic windows. The engine's own parts (importer, sweep, masks, nulls) are proved on srv by `prove.sh`."""
import json
import os
import struct
import sys

import numpy as np
import pytest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import idea_lib as L  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))


def mk_win(n=40, seed=1):
    rng = np.random.default_rng(seed)
    t = np.sort(rng.integers(0, 6 * 3_600_000, size=n)).astype(np.int64)
    sym = np.array([f"C{rng.integers(0, 6)}USDT" for _ in range(n)], dtype=object)
    flow = np.round(rng.random(n) * 500, 0)
    flow[3] = np.nan
    return L.Win("w1", 1_700_000_000_000, sym, t, {"pre_flow15_kusd": flow})


def load_example(name):
    return L.load_feature_module(os.path.join(HERE, "examples", name))


def test_spec_e_counts():
    e, p = L.spec_counts(open(os.path.join(HERE, "sets", "spec_e.txt")).read() + "en = all\n")
    assert (e, p) == (5184, 2)
    assert L.spec_counts("s = 1:3:1\nc = 0 3 30\nen = all\n") == (3, 3)


def test_market_state_equals_a_brute_force_reference():
    m = load_example("mkt_state.py")
    w = mk_win()
    out = L.call_feature(m.feature, w)
    t, sym, flow = w.sig_ms, w.sym, np.nan_to_num(w.cols["pre_flow15_kusd"], nan=0.0)
    for i in range(w.n):
        if t[i] - m.LOOKBACK_MS < t[0]:
            assert np.isnan(out["mkt_breadth60"][i]) and np.isnan(out["mkt_flow60"][i])
            continue
        prev = [j for j in range(w.n) if t[j] < t[i] and t[j] >= t[i] - m.LOOKBACK_MS]
        assert out["mkt_breadth60"][i] == len({sym[j] for j in prev})
        assert out["mkt_flow60"][i] == sum(flow[j] for j in prev)


def test_prefix_probe_passes_a_past_only_feature_and_stops_a_look_ahead():
    w = mk_win()
    m = load_example("mkt_state.py")
    assert L.probe(m.feature, w, L.call_feature(m.feature, w)) == []

    def peek(win):  # the next signal's flow: a later row
        f = win.cols["pre_flow15_kusd"]
        return {"next_flow": np.append(f[1:], np.nan)}

    msgs = L.probe(peek, w, L.call_feature(peek, w))
    assert msgs and "reads a later row" in msgs[0]

    def zscore(win):  # normalised over the whole window: every value depends on all rows
        f = win.cols["pre_flow15_kusd"]
        return {"z": (f - np.nanmean(f)) / np.nanstd(f)}

    assert L.probe(zscore, w, L.call_feature(zscore, w))


def test_feature_checks_shapes_names_and_infinite_values():
    w = mk_win()
    with pytest.raises(L.LaneError, match="values for"):
        L.call_feature(lambda x: {"a": np.zeros(3)}, w)
    with pytest.raises(L.LaneError, match="column name"):
        L.call_feature(lambda x: {"sym": np.zeros(x.n)}, w)
    with pytest.raises(L.LaneError, match="infinite"):
        L.call_feature(lambda x: {"a": np.full(x.n, np.inf)}, w)


def test_scale_is_the_largest_power_of_ten_that_fits_an_i32():
    assert L.choose_scale([np.array([1.5, -3.0])]) == 1_000_000
    assert L.choose_scale([np.array([5e5])]) == 1000
    assert L.choose_scale([np.array([5e8])]) == 1
    assert L.choose_scale([np.array([1.0])], given=7) == 7
    with pytest.raises(L.LaneError):
        L.choose_scale([np.array([3e9])])


def test_ftab_round_trip_text_keeps_the_fixed_point_value():
    # the engine rounds `x * scale` half away from zero; a value written as the shortest repr of `i / scale` must read back to the same i
    for sc in (1, 1000, 100000):
        for i in (-2_000_000, -7, 0, 5, 123456, 1_999_999):
            x = i / sc
            y = float(L.fmt_val(x)) * sc
            r = int(np.floor(abs(y) + 0.5)) * (1 if y >= 0 else -1)
            assert r == i


def test_values_csv_is_split_by_window_and_epoch_ms_is_converted(tmp_path):
    p = tmp_path / "v.csv"
    p.write_text("window,sym,sig_epoch_ms,myfeat\nw1,AUSDT,1700000005000,1.5\nw2,BUSDT,1700000009000,2\nzz,CUSDT,1,3\n")
    tabs = [("w1", 1_700_000_000_000, []), ("w2", 1_700_000_004_000, [])]
    meta = {"windows": {}}
    names, scales = L.convert_values_csv(str(p), tabs, str(tmp_path), meta)
    assert names == ["myfeat"] and scales["myfeat"] >= 1
    assert (tmp_path / "ftab-w1.csv").read_text().splitlines() == ["sym,sig_ms,myfeat", "AUSDT,5000,1.5"]
    assert (tmp_path / "ftab-w2.csv").read_text().splitlines() == ["sym,sig_ms,myfeat", "BUSDT,5000,2"]
    p.write_text("window,sym,sig_ms,x,asof_ms\nw1,AUSDT,5000,1,\n")
    with pytest.raises(L.LaneError, match="empty asof_ms"):
        L.convert_values_csv(str(p), tabs, str(tmp_path), {"windows": {}})


def test_asof_after_the_signal_is_refused(tmp_path, capsys):
    tsv = tmp_path / "t.tsv"
    tsv.write_text("w1\t1700000000000\tpre_flow15_kusd\n")
    ind = tmp_path / "in"
    ind.mkdir()
    (ind / "ftab-w1.csv").write_text("sym,sig_ms,pre_flow15_kusd\nAUSDT,1000,5\nBUSDT,2000,6\n")
    f = tmp_path / "f.py"
    f.write_text("def feature(w):\n    return {'x': w.cols['pre_flow15_kusd'], 'asof_ms': w.sig_ms + 1}\n")
    rc = L.main(["feat", "--tables", str(tsv), "--indir", str(ind), "--feature", str(f), "--out", str(tmp_path / "o"), "--probe", "off"])
    assert rc == 2 and "look-ahead, refused" in capsys.readouterr().err
    f.write_text("def feature(w):\n    return {'x': w.cols['pre_flow15_kusd'], 'asof_ms': w.sig_ms - 1}\n")
    assert L.main(["feat", "--tables", str(tsv), "--indir", str(ind), "--feature", str(f), "--out", str(tmp_path / "o"), "--probe", "off"]) == 0
    assert (tmp_path / "o" / "ftab-w1.csv").read_text().splitlines()[0] == "sym,sig_ms,x,asof_ms"


def test_mask_lines_thresholds_are_values_of_the_column_and_drop_something():
    iv = np.array(list(range(0, 100)), dtype=np.int64)
    ents = L.mask_lines("f1", 10, iv, [25, 50, 75], ["hi", "lo"], "tf=30 s=2.5", "1")
    ids = [e[0] for e in ents]
    assert ids == ["f1_le25", "f1_le50", "f1_le75", "f1_ge25", "f1_ge50", "f1_ge75"]
    assert "fa=f1 fo=hi fv=2.4 fu=1" in ents[0][1] and ents[0][1].startswith("f1_le25 from=a tf=30 s=2.5")
    assert abs(ents[0][2]["kept_known"] - 0.25) < 0.02 and abs(ents[3][2]["kept_known"] - 0.75) < 0.02
    # a constant column drops nothing (or everything): no entry
    assert L.mask_lines("c", 1, np.full(50, 7, dtype=np.int64), [25, 50], ["hi", "lo"], "k=1", "1") == []


def box(rid, cells, net16, n=(1, 2, 3)):
    net = list(net16) + [0.0] * (17 - len(net16))
    return struct.pack("<QQ", rid, cells) + struct.pack("<17f", *net) + struct.pack("<3I", *n) + struct.pack("<3f", 0, 0, 0) + struct.pack("<I", 0)


def test_answer_reads_the_dump_by_the_id_layout(tmp_path):
    # 2 exit configs x 3 entries (base + 2 masks) x 2 portfolio cells: id = e * N * P + k * P + rest
    E, N, P = 2, 3, 2
    run = tmp_path / "r"
    (run / "dump").mkdir(parents=True)
    nets = {}
    recs = []
    for e in range(E):
        for k in range(N):
            for r in range(P):
                v = 10 * e + 3 * k + r  # a distinct number per variant; the best of the portfolio cells is r = 1
                nets[(e, k, r)] = v
                recs.append(box(e * N * P + k * P + r, 1, [v / 2.0, v / 2.0]))
    (run / "dump" / "dump-0.bin").write_bytes(b"".join(recs))
    json.dump({"variants": E * N * P, "invalid_variants": 0, "wall_s": 1.0, "threads": 8}, open(run / "run.json", "w"))
    ents = [{"id": "a"}, {"id": "m1", "kept_known": 0.5}, {"id": "m2", "kept_known": 0.75}]
    rows, js, dims = L.answer(str(run), ents, "s = 1 2\np = 2 3\nen = all\n")
    assert dims["E"] == 2 and dims["P"] == 2 and dims["N"] == 3
    base = [nets[(e, 0, 1)] for e in range(E)]  # the best cell is r = 1
    assert rows[0]["best_net"] == pytest.approx(max(base))
    for k in (1, 2):
        mine = [nets[(e, k, 1)] for e in range(E)]
        assert rows[k]["improved"] == sum(m > b for m, b in zip(mine, base))
        assert rows[k]["median_delta"] == pytest.approx(float(np.median(np.array(mine) - np.array(base))))
        assert rows[k]["best_net"] == pytest.approx(max(mine))
        assert rows[k]["trades"] == 6
    txt = L.render(rows, js, dims, "head")
    assert "m1" in txt and "exits better" in txt
    # a grid the reader does not understand is refused, not misread
    with pytest.raises(L.LaneError, match="id layout"):
        L.answer(str(run), ents[:2], "s = 1 2\np = 2 3\nen = all\n")


def test_rs_host_snippet_matches_the_python_feature(tmp_path):
    import shutil

    if not shutil.which("rustc"):
        pytest.skip("no rustc here (the check runs on srv)")
    w = mk_win()
    fn = L.make_rs_compute(os.path.join(HERE, "examples", "hour_utc.rs"), str(tmp_path), ["pre_flow15_kusd"])
    m = load_example("hour_utc.py")
    a, b = fn(w)["hour_utc"], m.feature(w)["hour_utc"]
    assert np.array_equal(a, b)
