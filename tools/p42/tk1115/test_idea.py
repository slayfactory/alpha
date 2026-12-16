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
    rc = L.main(["feat", "--tables", str(tsv), "--indir", str(ind), "--feature", str(f), "--out", str(tmp_path / "o"), "--probe", "off", "--allow-unchecked"])
    assert rc == 2 and "look-ahead, refused" in capsys.readouterr().err
    f.write_text("def feature(w):\n    return {'x': w.cols['pre_flow15_kusd'], 'asof_ms': w.sig_ms - 1}\n")
    assert L.main(["feat", "--tables", str(tsv), "--indir", str(ind), "--feature", str(f), "--out", str(tmp_path / "o"), "--probe", "off", "--allow-unchecked"]) == 0
    assert (tmp_path / "o" / "ftab-w1.csv").read_text().splitlines()[0] == "sym,sig_ms,x,asof_ms"


def mk_lane(tmp_path):
    """A one-window lane input: the tables tab and the exported signals."""
    tsv = tmp_path / "t.tsv"
    tsv.write_text("w1\t1700000000000\tpre_flow15_kusd\n")
    ind = tmp_path / "in"
    ind.mkdir()
    (ind / "ftab-w1.csv").write_text("sym,sig_ms,pre_flow15_kusd\nAUSDT,1000,5\nBUSDT,2000,6\nCUSDT,3000,7\nDUSDT,4000,8\n")
    return tsv, ind


def feat(tmp_path, tsv, ind, f, *extra, out="o"):
    return L.main(["feat", "--tables", str(tsv), "--indir", str(ind), "--feature", str(f), "--out", str(tmp_path / out), *extra])


def test_values_csv_without_asof_is_refused_unless_allowed_and_then_marked(tmp_path, capsys):
    tsv, ind = mk_lane(tmp_path)
    f = tmp_path / "v.csv"
    f.write_text("window,sym,sig_ms,myf\nw1,AUSDT,1000,1\nw1,BUSDT,2000,2\n")
    assert feat(tmp_path, tsv, ind, f) == 2
    err = capsys.readouterr().err
    assert "no asof_ms column" in err and "ALLOW_UNCHECKED=1" in err
    assert not (tmp_path / "o" / "feature.json").exists()
    assert feat(tmp_path, tsv, ind, f, "--allow-unchecked") == 0
    meta = json.load(open(tmp_path / "o" / "feature.json"))
    assert meta["unchecked_known_at"] and "without an asof_ms" in meta["unchecked_known_at"][0] and meta["known_at_check"] == "none"
    # with the column the run is checked (by the importer) and carries no marker
    f.write_text("window,sym,sig_ms,myf,asof_ms\nw1,AUSDT,1000,1,900\nw1,BUSDT,2000,2,1900\n")
    assert feat(tmp_path, tsv, ind, f, out="o2") == 0
    meta = json.load(open(tmp_path / "o2" / "feature.json"))
    assert meta["unchecked_known_at"] == [] and "asof_ms" in meta["known_at_check"]


def test_probe_warn_and_off_need_the_override_and_are_marked(tmp_path, capsys):
    tsv, ind = mk_lane(tmp_path)
    f = tmp_path / "peek.py"
    f.write_text("import numpy as np\ndef feature(w):\n    c = w.cols['pre_flow15_kusd']\n    return {'nx': np.append(c[1:], np.nan)}\n")
    # the default stops the look-ahead
    assert feat(tmp_path, tsv, ind, f) == 2 and "reads a later row" in capsys.readouterr().err
    # a quieter probe is refused without the override, whatever the feature does
    for mode in ("warn", "off"):
        assert feat(tmp_path, tsv, ind, f, "--probe", mode) == 2
        assert f"PROBE={mode}" in capsys.readouterr().err
    # with the override the run goes on and says so
    assert feat(tmp_path, tsv, ind, f, "--probe", "warn", "--allow-unchecked") == 0
    meta = json.load(open(tmp_path / "o" / "feature.json"))
    assert any("prefix probe findings overridden" in x for x in meta["unchecked_known_at"])
    assert feat(tmp_path, tsv, ind, f, "--probe", "off", "--allow-unchecked", out="o3") == 0
    meta = json.load(open(tmp_path / "o3" / "feature.json"))
    assert meta["unchecked_known_at"] == ["prefix probe off"] and meta["known_at_check"] == "none"
    # the override alone changes nothing for a feature the default probe stops
    assert feat(tmp_path, tsv, ind, f, "--allow-unchecked", out="o4") == 2
    # a clean feature under the default probe is checked, no marker
    f.write_text("import numpy as np\ndef feature(w):\n    c = w.cols['pre_flow15_kusd']\n    return {'pv': np.append(np.nan, c[:-1])}\n")
    assert feat(tmp_path, tsv, ind, f, out="o5") == 0
    meta = json.load(open(tmp_path / "o5" / "feature.json"))
    assert meta["unchecked_known_at"] == [] and "prefix probe" in meta["known_at_check"]


def test_feature_exception_is_a_lane_error_with_the_place(tmp_path, capsys):
    tsv, ind = mk_lane(tmp_path)
    f = tmp_path / "bad.py"
    f.write_text("def feature(w):\n    return {'x': w.cols['no_such_column']}\n")
    assert feat(tmp_path, tsv, ind, f) == 2
    err = capsys.readouterr().err
    assert "KeyError" in err and "bad.py:2" in err and "Traceback" not in err


def mk_run(tmp_path, meta_extra):
    """A finished-run directory (plan, spec, feature.json, a dump of 1 exit config x 2 entries x 1 cell) for the answer header and the ledger line."""
    run = tmp_path / "run"
    (run / "ftab").mkdir(parents=True)
    (run / "xgrid" / "dump").mkdir(parents=True)
    (run / "xgrid" / "dump" / "dump-0.bin").write_bytes(box(0, 1, [1.0, 1.0]) + box(1, 1, [2.0, 2.0]))
    json.dump({"variants": 2, "invalid_variants": 0, "wall_s": 1.0, "threads": 8}, open(run / "xgrid" / "run.json", "w"))
    json.dump({"entries": [{"id": "a"}, {"id": "m1", "kept_known": 0.5}], "variants": 2}, open(run / "plan.json", "w"))
    (run / "spec.txt").write_text("s = 1\nen = all\n")
    meta = {"feature": "/x/f.csv", "sha256": "ab" * 32, "names": ["f1"], **meta_extra}
    json.dump(meta, open(run / "ftab" / "feature.json", "w"))
    return run


def test_answer_header_and_ledger_line_carry_the_unchecked_marker(tmp_path, capsys):
    run = mk_run(tmp_path, {"known_at_check": "none", "unchecked_known_at": ["values.csv without an asof_ms column: nothing shows each value was known at the signal"]})
    assert L.main(["answer", "--run", str(run), "--set", "t", "--windows", "1"]) == 0
    txt = open(run / "answer.txt", encoding="utf-8").read()
    assert txt.splitlines()[1].startswith("!! UNCHECKED known_at: values.csv without an asof_ms column")
    ledger = tmp_path / "ledger.jsonl"
    assert L.main(["ledger", "--run", str(run), "--set", "t", "--tag", "x", "--file", str(ledger)]) == 0
    line = json.loads(ledger.read_text().splitlines()[-1])
    assert line["unchecked_known_at"] and line["known_at_check"] == "none"
    # a checked run: the header names the check, no marker, the ledger holds an empty list
    (tmp_path / "b").mkdir()
    run = mk_run(tmp_path / "b", {"known_at_check": "asof_ms, checked by the engine's importer", "unchecked_known_at": []})
    assert L.main(["answer", "--run", str(run), "--set", "t", "--windows", "1"]) == 0
    txt = open(run / "answer.txt", encoding="utf-8").read()
    assert "UNCHECKED" not in txt and txt.splitlines()[1].startswith("known_at check: asof_ms")
    assert L.main(["ledger", "--run", str(run), "--set", "t", "--tag", "x", "--file", str(ledger)]) == 0
    assert json.loads(ledger.read_text().splitlines()[-1])["unchecked_known_at"] == []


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


def test_wt_answer_reads_the_weight_axis_as_the_last_axis_of_the_ids(tmp_path):
    # 2 exit configs x 2 portfolio cells x 4 weights (one, w1 and two shuffled controls of w1): id = e * P + cell * W + k, P = 2 * 4
    E, C, W = 2, 2, 4
    P = C * W
    run = tmp_path / "r"
    (run / "dump").mkdir(parents=True)
    nets, recs = {}, []
    for e in range(E):
        for c in range(C):
            for k in range(W):
                v = 10 * e + 3 * c + (5 * k if k == 1 else k)  # w1 (k = 1) is the best weight at every exit config; the controls (2, 3) sit between
                nets[(e, c, k)] = v
                recs.append(box(e * P + c * W + k, 1, [v / 2.0, v / 2.0]))
    (run / "dump" / "dump-0.bin").write_bytes(b"".join(recs))
    json.dump({"variants": E * P, "invalid_variants": 0, "wall_s": 1.0, "threads": 8}, open(run / "run.json", "w"))
    ents = [
        {"id": "one", "mean_weight": 1.0},
        {"id": "w1", "mean_weight": 0.5},
        {"id": "w1_sh1", "mean_weight": 0.5, "ctrl_of": "w1"},
        {"id": "w1_sh2", "mean_weight": 0.5, "ctrl_of": "w1"},
    ]
    spec = "s = 1 2\np = 2 3\nwt = one w1 w1_sh1 w1_sh2\nen = all\n"
    rows, js, dims = L.answer(str(run), ents, spec, wt=True)
    assert dims["E"] == 2 and dims["P"] == 2 and dims["N"] == 4 and dims["wt"] is True
    for k in range(W):
        assert rows[k]["best_net"] == pytest.approx(max(nets[(e, c, k)] for e in range(E) for c in range(C)))
    assert rows[1]["improved"] == 2 and rows[2]["improved"] == 2  # at both exit configs the best box of w1 and of the controls beats `one`
    c = rows[1]["ctrl"]
    assert c["k"] == 2 and c["p_best_net"] == pytest.approx(1 / 3)  # the real best row is above both controls: p = (1 + 0) / (2 + 1)
    txt = L.render(rows, js, dims, "head")
    assert "w1_sh1" not in txt.split("controls of")[0] and "controls of w1 (2 shuffles" in txt and "mean weight" in txt
    # a weight axis that does not divide the portfolio cells is refused, not misread
    with pytest.raises(L.LaneError, match="id layout"):
        L.answer(str(run), ents[:3], "s = 1 2\np = 2 3\nwt = one w1 w1_sh1\nen = all\n", wt=True)


def test_shuffled_controls_keep_the_values_of_each_window_and_stratum(tmp_path):
    tabs = [("w1", 1_700_000_000_000, [])]
    day = 86_400_000
    rows = ["sym,sig_ms,wf,asof_ms"]
    vals = []
    for i in range(60):  # 30 signals in the first 30-day stratum, 30 in the second; every 7th unknown
        ms = (i // 30) * 31 * day + i * 1000
        v = "" if i % 7 == 3 else f"{(i * 37 % 100) / 100:.2f}"
        vals.append(v)
        rows.append(f"S{i}USDT,{ms},{v},{ms - 1}")
    (tmp_path / "ftab-w1.csv").write_text("\n".join(rows) + "\n")
    ctl = L.shuffle_controls(str(tmp_path), tabs, ["wf"], 3, "seedtext")
    assert ctl == {"wf": ["wf_sh1", "wf_sh2", "wf_sh3"]}
    head, out = L.read_ftab_text(str(tmp_path / "ftab-w1.csv"))
    assert head == ["sym", "sig_ms", "wf", "wf_sh1", "wf_sh2", "wf_sh3", "asof_ms"]  # asof_ms stays last
    pos = {h: i for i, h in enumerate(head)}
    differs = 0
    for c in ctl["wf"]:
        for lo, hi in ((0, 30), (30, 60)):
            part = out[lo:hi]
            assert sorted(r[pos["wf"]] for r in part) == sorted(r[pos[c]] for r in part)  # the same multiset in a stratum, unknown stays unknown
        assert sum(r[pos["wf"]] == "" for r in out) == sum(r[pos[c]] == "" for r in out)
        differs += sum(r[pos["wf"]] != r[pos[c]] for r in out)
    assert differs > 60  # the tie between a value and its signal is cut
    # the same seed gives the same controls; another seed another ones
    first = [r[pos["wf_sh1"]] for r in out]
    for seed, same in (("seedtext", True), ("other", False)):
        d = tmp_path / seed
        d.mkdir()
        (d / "ftab-w1.csv").write_text("\n".join(rows) + "\n")
        L.shuffle_controls(str(d), tabs, ["wf"], 3, seed)
        again = [r[pos["wf_sh1"]] for r in L.read_ftab_text(str(d / "ftab-w1.csv"))[1]]
        assert (again == first) is same


def test_wt_plan_checks_the_weight_values_and_writes_the_weight_axis(tmp_path, capsys):
    run = tmp_path / "run"
    (run / "ftab").mkdir(parents=True)
    tsv = tmp_path / "t.tsv"
    tsv.write_text("w1\t1700000000000\t\n")
    (run / "import-w1.log").write_text("file rows 3 matched 3 unmatched 0 repeated 0, table rows without a value 0, asof none\n")
    base = tmp_path / "base.txt"
    base.write_text("a tf=30 k=2\n")
    spec = tmp_path / "spec.txt"
    spec.write_text("s = 1 2\np = 2 3\n")

    def plan(name, vals):
        (run / "ftab" / "ftab-w1.csv").write_text(f"sym,sig_ms,{name}\n" + "".join(f"S{i}USDT,{1000 + i},{v}\n" for i, v in enumerate(vals)))
        json.dump({"feature": "/f.csv", "sha256": "0" * 64, "names": [name], "scales": {name: 1000}}, open(run / "ftab" / "feature.json", "w"))
        return L.main(["plan", "--run", str(run), "--tables", str(tsv), "--base-line-file", str(base), "--spec", str(spec), "--plan", "wt"])

    assert plan("wf", [0.5, 1.2, 0.3]) == 2 and "above 1" in capsys.readouterr().err
    assert plan("wf", [0.5, -0.1, 0.3]) == 2 and "negative" in capsys.readouterr().err
    assert plan("one", [0.5, 0.2, 0.3]) == 2 and "engine's own stake" in capsys.readouterr().err
    assert plan("wf", [0.5, 1.0, ""]) == 0
    assert (run / "spec.txt").read_text().splitlines() == ["s = 1 2", "p = 2 3", "wt = one wf", "en = all"]
    assert (run / "entries.txt").read_text().splitlines() == ["a tf=30 k=2"]  # no mask lines
    plan_j = json.load(open(run / "plan.json"))
    assert plan_j["mode"] == "wt" and plan_j["variants"] == 2 * 2 * 2 and plan_j["entries"][1] == {"id": "wf", "mean_weight": pytest.approx(0.75), "unknown": 1, "rows": 3}


# ───────────────────────── the key check (TK-1115 part LL, the verifier's finding): a row without a key passes the filter ─────────────────────────


def test_key_gap_is_one_rule_with_the_threshold_above_one_percent():
    assert L.key_gap("t", 100, 0)[0] == "ok" and L.key_gap("t", 0, 0)[0] == "ok"
    lv, line = L.key_gap("t", 100, 1)  # exactly 1 % is not above the threshold
    assert lv == "ok" and "no_key 1 of 100" in line
    lv, line = L.key_gap("t", 100, 2)
    assert lv == "warn" and line.startswith("!! WARN key check t") and "no_key 2 of 100 candidates (2.0 %" in line and "PASS the filter" in line
    lv, line = L.key_gap("t", 100, 100)  # nothing matched
    assert lv == "fail" and line.startswith("!! FAIL key check t") and "no_key 100 of 100" in line
    assert L.key_gap("t", 1, 1)[0] == "fail"


def mk_plan_run(tmp_path, log, extra_win=None):
    """A one-window run for `plan`: the importer's line `log`, a feature column of three signals."""
    run = tmp_path / "run"
    (run / "ftab").mkdir(parents=True)
    tsv = tmp_path / "t.tsv"
    tsv.write_text("w1\t1700000000000\t\n")
    (run / "import-w1.log").write_text(log)
    (run / "ftab" / "ftab-w1.csv").write_text("sym,sig_ms,f1\n" + "".join(f"S{i}USDT,{1000 + i},{i}\n" for i in range(3)))
    json.dump({"feature": "/f.csv", "sha256": "0" * 64, "names": ["f1"], "scales": {"f1": 1}}, open(run / "ftab" / "feature.json", "w"))
    base = tmp_path / "base.txt"
    base.write_text("a tf=30 k=2\n")
    spec = tmp_path / "spec.txt"
    spec.write_text("s = 1 2\np = 2 3\n")
    return run, ["plan", "--run", str(run), "--tables", str(tsv), "--base-line-file", str(base), "--spec", str(spec)]


def test_plan_warns_loud_with_counts_above_one_percent_and_the_answer_head_carries_it(tmp_path, capsys):
    run, argv = mk_plan_run(tmp_path, "file rows 95 matched 95 unmatched 0 repeated 0, table rows without a value 5, asof none\n")
    assert L.main(argv) == 0  # a warning, not a refusal
    err = capsys.readouterr().err
    assert "!! WARN key check import" in err and "no_key 5 of 100 candidates (5.0 %" in err and "w1 5/100" in err
    kc = json.load(open(run / "plan.json"))["key_check"]
    assert kc["level"] == "warn" and kc["import"] == {"cands": 100, "no_key": 5} and kc["engine"] is None
    # the answer of that run: the WARN is in the head (line 2 on, after the title and the known_at line), exit 0
    (run / "xgrid" / "dump").mkdir(parents=True)
    (run / "xgrid" / "dump" / "dump-0.bin").write_bytes(box(0, 1, [1.0, 1.0]) + box(1, 1, [2.0, 2.0]))
    json.dump({"variants": 2, "invalid_variants": 0, "wall_s": 1.0, "threads": 8}, open(run / "xgrid" / "run.json", "w"))
    plan = json.load(open(run / "plan.json"))
    plan["entries"] = [{"id": "a"}, {"id": "m1", "kept_known": 0.5}]
    plan["variants"] = 2
    json.dump(plan, open(run / "plan.json", "w"))
    (run / "spec.txt").write_text("s = 1\nen = all\n")
    assert L.main(["answer", "--run", str(run), "--set", "t", "--windows", "1"]) == 0
    head = open(run / "answer.txt", encoding="utf-8").read().splitlines()[:6]
    assert any(h.startswith("!! WARN key check import") and "5 of 100" in h for h in head)


def test_plan_below_the_threshold_is_quiet_on_stderr(tmp_path, capsys):
    run, argv = mk_plan_run(tmp_path, "file rows 99 matched 99 unmatched 0 repeated 0, table rows without a value 1, asof none\n")
    assert L.main(argv) == 0
    cap = capsys.readouterr()
    assert "WARN" not in cap.err and "key check import" in cap.out and "no_key 1 of 100" in cap.out
    assert json.load(open(run / "plan.json"))["key_check"]["level"] == "ok"


def test_plan_exits_2_before_the_sweep_when_no_key_meets_the_table(tmp_path, capsys):
    run, argv = mk_plan_run(tmp_path, "file rows 3 matched 0 unmatched 3 repeated 0, table rows without a value 3, asof none\n")
    assert L.main(argv) == 2
    err = capsys.readouterr().err
    assert "idea: import problem" in err or "!! FAIL key check" in err  # the older rule (a window that matched nothing) or the new one: both refuse
    assert not (run / "plan.json").exists() and not (run / "entries.txt").exists()  # nothing is left for the sweep to run
    # the new rule alone: the file matched some rows elsewhere (matched 2), yet every row of the TABLE is without a key (repeated keys cannot make that) -> the table's n_sig is the denominator
    run2 = tmp_path / "r2"
    (run2 / "tables" / "w1" / "batch" / "super").mkdir(parents=True)
    json.dump({"n_sig": 40}, open(run2 / "tables" / "w1" / "batch" / "super" / "xtable.json", "w"))
    (run2 / "import-w1.log").write_text("file rows 2 matched 2 unmatched 0 repeated 2, table rows without a value 40, asof none\n")
    kc = L.key_check(str(run2), [("w1", 0, [])])
    assert kc["level"] == "fail" and kc["import"] == {"cands": 40, "no_key": 40} and kc["lines"][0].startswith("!! FAIL key check import")


def test_answer_exits_2_when_the_plan_says_nothing_matched(tmp_path, capsys):
    run = mk_run(tmp_path, {"known_at_check": "asof_ms, checked"})
    plan = json.load(open(run / "plan.json"))
    plan["key_check"] = {"level": "fail", "lines": ["!! FAIL key check engine filter: no_key 9 of 9 candidates (100 %): nothing matched"], "import": {"cands": 9, "no_key": 0}, "engine": {"cands": 9, "no_key": 9}}
    json.dump(plan, open(run / "plan.json", "w"))
    assert L.main(["answer", "--run", str(run), "--set", "t", "--windows", "1"]) == 2
    assert "!! FAIL key check engine filter" in open(run / "answer.txt", encoding="utf-8").read()
    assert "exit 2" in capsys.readouterr().err


def mk_engine_meta(root, w, vid, stat):
    d = root / w / "engine" / vid
    d.mkdir(parents=True)
    json.dump({"id": vid, "params": "P", "short": {"trades": 1, **({"filter_[cands,dropped,no_key,no_value]": stat} if stat else {})}}, open(d / "meta.json", "w"))


def test_keycheck_reads_the_engine_counters_of_the_batches_and_exits_2_only_when_all_are_missing(tmp_path, capsys):
    mk_engine_meta(tmp_path, "y08", "a", [40, 5, 12, 0])
    mk_engine_meta(tmp_path, "y09", "a", [60, 7, 0, 3])
    argv = ["keycheck", "--set-dir", str(tmp_path), "--windows", "y08 y09"]
    assert L.main(argv) == 0
    out = capsys.readouterr().out
    assert "!! WARN key check engine filter of the set: no_key 12 of 100 candidates (12.0 %" in out and "y08 12/40" in out and "y09" not in out.split("windows")[-1]
    mk_engine_meta(tmp_path, "m01", "a", [30, 2, 30, 0])
    assert L.main(["keycheck", "--set-dir", str(tmp_path), "--windows", "m01"]) == 2
    assert "!! FAIL key check engine filter of the set: no_key 30 of 30" in capsys.readouterr().out
    mk_engine_meta(tmp_path, "m02", "a", None)  # an unfiltered entry line: no counters, nothing to say, exit 0
    assert L.main(["keycheck", "--set-dir", str(tmp_path), "--windows", "m02 wa"]) == 0
    assert "no filter counters" in capsys.readouterr().out


def test_plan_finds_the_engine_counters_through_the_runs_link_to_the_batch(tmp_path, capsys):
    setd = tmp_path / "set"
    (setd / "w1" / "batch" / "super").mkdir(parents=True)
    (setd / "w1" / "batch" / "xbatch.json").write_text("{}")
    mk_engine_meta(setd, "w1", "a", [50, 4, 20, 1])
    run, argv = mk_plan_run(tmp_path, "file rows 3 matched 3 unmatched 0 repeated 0, table rows without a value 0, asof none\n")
    (run / "tables" / "w1" / "batch").mkdir(parents=True)
    try:
        os.symlink(setd / "w1" / "batch" / "xbatch.json", run / "tables" / "w1" / "batch" / "xbatch.json")
    except (OSError, NotImplementedError):
        pytest.skip("no symlinks here")
    assert L.main(argv) == 0
    err = capsys.readouterr().err
    assert "!! WARN key check engine filter (the set's entry line): no_key 20 of 50 candidates (40.0 %" in err
    kc = json.load(open(run / "plan.json"))["key_check"]
    assert kc["level"] == "warn" and kc["engine"] == {"cands": 50, "no_key": 20} and kc["import"]["no_key"] == 0


def test_build_set_list_mode_calls_the_same_rule_before_its_exit(tmp_path):
    import subprocess
    sh = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "build_set.sh"), encoding="utf-8").read()
    call = 'python3 "$HERE/idea_lib.py" keycheck --set-dir "$OUT" --windows "$WINS" || bad=1'
    assert call in sh and sh.index(call) < sh.index('[ "$bad" = 0 ] || exit 3')  # in list mode, after the list stats, before the native columns
    # the exit code build_set.sh relies on, through the script entry (a process, as the shell calls it)
    mk_engine_meta(tmp_path, "y08", "a", [10, 0, 10, 0])
    lib = os.path.join(os.path.dirname(os.path.abspath(__file__)), "idea_lib.py")
    r = subprocess.run([sys.executable, lib, "keycheck", "--set-dir", str(tmp_path), "--windows", "y08"], capture_output=True, text=True)
    assert r.returncode == 2 and "!! FAIL key check" in r.stdout
