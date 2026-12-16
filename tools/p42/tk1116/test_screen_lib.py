"""TK-1116: line generation of the full screen pass — axes, cell lists, build key -> (level set, cell), the long / off-axis lines, the coverage table (with negative controls)."""
import csv
import json
import os
import subprocess
import sys

import pytest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import screen_lib as sl  # noqa: E402
import screen_values_398 as sv  # noqa: E402
import screen_coverage as sc  # noqa: E402

KEYS = os.path.normpath(os.path.join(HERE, "..", "..", "..", "kb", "task", "TK-1116", "build-keys-398.tsv"))


def old_cell_list(mode, fresh):
    """The cell list of `screen_pass.py` before the axes became parameters (default axes, `grid_gate.BASE_CELL`)."""
    import grid_gate as gg
    base = gg.BASE_CELL[:5] + (0,) if fresh else gg.BASE_CELL
    if mode == "base":
        return [base]
    cells = [base]
    cells += [(e,) + base[1:] for e in range(5) if e != base[0]]
    cells += [base[:1] + (e2,) + base[2:] for e2 in range(4) if e2 != base[1]]
    if mode == "axes":
        for ax in (2, 3, 4):
            cells += [base[:ax] + (v,) + base[ax + 1:] for v in range(gg.SIZES[ax]) if v != base[ax]]
    return cells


@pytest.mark.parametrize("mode", ["base", "neigh", "axes"])
@pytest.mark.parametrize("fresh", [False, True])
def test_cell_list_on_default_axes_equals_the_old_list(mode, fresh):
    assert sl.cell_list(mode, sl.Axes(), fresh) == old_cell_list(mode, fresh)


def test_base_cell_is_the_lane_base_on_every_invocation():
    for name, inv in sl.INVOCATIONS.items():
        ax = inv["axes"]
        assert ax.values(ax.base_cell()) == (0.25, 0.05, 0.4, 0.6, 20.0), name
        assert ax.base_cell()[5] == 1 and ax.base_cell(fresh=True)[5] == 0


def test_axes_cell_counts():
    n = {k: len(sl.cell_list("axes", v["axes"])) for k, v in sl.INVOCATIONS.items()}
    # base + other e + other e2 (3) + natr 5 + t1h 6 + t24 5
    assert n == {"main": 1 + 4 + 3 + 5 + 6 + 5, "evar": 1 + 1 + 3 + 5 + 6 + 5, "long": 1 + 4 + 3 + 5 + 6 + 5}
    for v in sl.INVOCATIONS.values():
        cells = sl.cell_list("axes", v["axes"])
        assert len(set(cells)) == len(cells)


def test_axes_cli_and_limits():
    assert sl.Axes().cli() == "--e-axis 0.05,0.1,0.15,0.25,0.3"   # e is always explicit: the grid's own default E has no 0.25
    assert sl.Axes(e=[0.25, 0.5]).cli() == "--e-axis 0.25,0.5"
    c = sl.INVOCATIONS["main"]["axes"].cli()
    assert c == ("--e-axis 0.05,0.1,0.2,0.25,0.3 --natr-axis 0.2,0.3,0.4,0.6,0.8,1 --t1h-axis 0.1,0.25,0.6,1,2,5,10 --t24-axis 20,100,200,500,1000,2000")
    for inv in sl.INVOCATIONS.values():
        assert len(inv["axes"].v[0]) <= 5          # MAXE of `breakout grid`
        for ax in inv["axes"].v:
            assert ax == sorted(ax) and len(set(ax)) == len(ax) and len(ax) <= 16   # strictly ascending, MAXAX


def test_off_axis_values_of_the_18_keys_are_on_the_run_axes():
    rows = [r for r in sc.key_rows(KEYS) if r["cls"] == "B1-CA"]
    assert len(rows) == 48
    for r in rows:
        inv, sid, vals, wv = sc.answer_of(r)
        ax = sl.INVOCATIONS[inv]["axes"]
        want = dict(kv.split("=") for kv in r["keys"].split())
        got = dict(zip(sl.NAMES, vals))
        for k, v in want.items():
            assert abs(got[k] - float(v)) < 1e-9, (r["keys"], inv)
        # the other four values stay at the base
        for k in sl.NAMES:
            if k not in want:
                assert got[k] == sl.BASE[k]
        assert wv == 1 and ax.base_cell()[5] == 1


def test_key_cell_refuses_a_value_off_the_axes():
    with pytest.raises(ValueError):
        sl.key_cell("e=0.5", sl.INVOCATIONS["main"]["axes"])
    with pytest.raises(ValueError):
        sl.key_cell("natr_min=0.1", sl.INVOCATIONS["main"]["axes"])
    assert sl.key_cell("e=0.5", sl.INVOCATIONS["evar"]["axes"])[0] == 1


def test_invocation_of_a_key():
    assert sl.inv_of_key("L", "natr_min=0.6", "B1-CA") == "long"
    assert sl.inv_of_key("L", "ls=0.5", "B2") == "long"
    assert sl.inv_of_key("S", "e=0.5", "B1-CA") == "evar"
    assert sl.inv_of_key("both", "e=0.2", "B1-CA") == "main"
    assert sl.inv_of_key("both", "t24=2000.0", "B1-CA") == "main"
    assert sl.inv_of_key("S", "tt=5 tb=0.1", "B2") == "main"


def test_every_one_of_the_105_keys_has_an_answer_and_the_set_exists(tmp_path):
    rows = sc.key_rows(KEYS)
    assert len(rows) == 105
    short, long_ = tmp_path / "s.tsv", tmp_path / "l.tsv"
    assert sv.main([KEYS, str(short)]) == 0
    assert sv.main([KEYS, str(long_), "--side", "long"]) == 0
    ids = {"main": set(), "long": set()}
    for f, k in ((short, "main"), (long_, "long")):
        for ln in open(f, encoding="utf-8"):
            if not ln.startswith("#") and ln.strip():
                ids[k].add(ln.split("\t")[0])
    ids["evar"] = {i for i in ids["main"] if i.startswith("B_")}
    by_class = {}
    for r in rows:
        inv, sid, vals, wv = sc.answer_of(r)
        assert sid in ids[inv], (r["keys"], inv, sid)
        by_class[r["cls"]] = by_class.get(r["cls"], 0) + 1
    assert by_class == {"B1-LS": 20, "B1-SIG": 10, "B1-CA": 48, "B2": 27}
    # 46 short + 14 long lines; the long file only holds side L, the short file none
    assert sum(1 for i in ids["main"]) == 46 and sum(1 for i in ids["long"]) == 14
    is_long = lambda i: i == "B_TK-493_L" or i.startswith("V_TK-493_L_")  # noqa: E731
    assert all(is_long(i) for i in ids["long"]) and not any(is_long(i) for i in ids["main"])


def test_long_lines_are_the_k0n_base_with_the_exit_key(tmp_path):
    f = tmp_path / "l.tsv"
    sv.main([KEYS, str(f), "--side", "long"])
    lines = [ln.rstrip("\n").split("\t") for ln in open(f, encoding="utf-8") if not ln.startswith("#")]
    assert lines[0][0] == "B_TK-493_L" and lines[0][3] == "base" and lines[0][1] == sv.K0N_BASE
    byid = {x[0]: x for x in lines}
    assert byid["V_TK-493_L_ls0.5"][1] == sv.K0N_BASE + " ls=0.5" and byid["V_TK-493_L_ls0.5"][2] == "TK-493:L"
    assert byid["V_TK-493_L_tt5_tb0.1"][1].endswith("tt=5 tb=0.1")
    assert len(lines) == 14 and len({x[0] for x in lines}) == 14


def test_blocks_and_task_order():
    assert sl.block_of("tf=15 k=2 d=0.5 n_bounce=2 tau=0.2 nc24=190000", "grid480") == "tf15"
    assert sl.block_of("tf=30 k=2 d=0.5 n_bounce=2 tau=0.2 nc24=190000", "grid480") == "grid384"
    assert sl.block_of("tf=30 k=2", "L-129:both") == "values"
    assert sl.block_of("tf=30 k=2", "TK-493:L", "long") == "long"
    days = {"n1": 11, "wa": 56}
    t = [("n1", "grid384", [1] * 384), ("wa", "tf15", [1] * 96), ("wa", "values", [1] * 46), ("n1", "tf15", [1] * 96)]
    order = [(w, b) for w, b, _ in sl.order_tasks(t, days)]
    assert order[0] == ("wa", "tf15") and order[-1][0] == "n1"


def test_cells_text_is_the_dump_format_and_axes_ids_get_the_long_list():
    ax = sl.INVOCATIONS["main"]["axes"]
    sets = [("A", "tf=30 k=2"), ("B_x", "tf=30 k=2"), ("F", "tf=30 fh=4 fm=50")]
    txt = sl.cells_text(sets, {"B_x"}, ax, "base")
    lines = txt.splitlines()
    assert lines[0] == "A 3 2 2 2 0 1"   # e 0.25 = idx 3, e2 0.05 = 2, natr 0.4 = 2, t1h 0.6 = 2, t24 20 = 0, window variant 1
    by = {}
    for ln in lines:
        by.setdefault(ln.split()[0], []).append(ln.split()[1:])
    assert len(by["A"]) == 1 and len(by["B_x"]) == 24 and by["F"] == [["3", "2", "2", "2", "0", "0"]]
    for cells in by.values():
        for c in cells:
            assert len(c) == 6 and all(x.isdigit() for x in c)
    with pytest.raises(ValueError):
        sl.plan_of("main", sets=sets, axes_ids="nope")


def test_plan_of_preset_and_override():
    p = sl.plan_of("long")
    assert p["side"] == "long" and p["axes_obj"].v[0] == sl.E_LONG
    p = sl.plan_of("main", e_axis="0.25,0.5", side="long")
    assert p["side"] == "long" and p["axes_obj"].v[0] == [0.25, 0.5] and p["axes_obj"].v[2] == sl.NATR_AX
    p = sl.plan_of()
    assert p["side"] == "short" and p["axes_cli"] == "--e-axis 0.05,0.1,0.15,0.25,0.3" and p["axes_obj"].v[0] == sl.DEFAULT["e"]


# ---- the coverage table, on a synthetic run ----

def _write_run(d, wins, drop=None, bad_rc=False, mismatch=0):
    """A complete run dir for the keys of `_keys_file`: main invocation, one block `values`."""
    ax = sl.INVOCATIONS["main"]["axes"]
    sets = [("B_G_S", "tf=30"), ("V_G_S_tt5", "tf=30 tt=5")]
    exp = sl.expected_cells(sets, {"B_G_S"}, ax, "base")
    os.makedirs(d, exist_ok=True)
    json.dump(dict(inv="main", side="short", axes=ax.as_json(), windows=wins, sets=[s for s, _ in sets], blocks={"values": [s for s, _ in sets]},
                   expected_cells={s: [list(c) for c in cs] for s, cs in exp.items()}), open(f"{d}/plan.json", "w"))
    with open(f"{d}/screen-walls.tsv", "w") as f:
        f.write("window\tblock\trc\twall_s\n" + "".join(f"{w}\tvalues\t{1 if bad_rc else 0}\t1.0\n" for w in wins))
    with open(f"{d}/screen-cells.tsv", "w") as f:
        f.write("window\tset\te\te2\tnatr\tt1h\tt24\twin\tseg\tn\tnt\tsum\tpeak\ttrough\tdd\tsq\te_v\te2_v\tnatr_v\tt1h_v\tt24_v\n")
        for w in wins:
            for sid, cs in exp.items():
                for c in cs:
                    if drop == (w, sid, c):
                        continue
                    for seg in (0, 1):
                        vals = "\t".join(f"{v:g}" for v in ax.values(c))
                        f.write(f"{w}\t{sid}\t" + "\t".join(map(str, c[:6])) + f"\t{seg}\t1\t1\t0.0\t0.0\t0.0\t0.0\t0.0\t{vals}\n")
    for w in wins:
        os.makedirs(f"{d}/{w}/values", exist_ok=True)
        ncell = sum(len(cs) for cs in exp.values())
        open(f"{d}/{w}/values/grid.log", "w").write(f"набор x\nпамять исходов: расхождений {mismatch}\nготово: наборов 2, клеток {ncell}, 1.0 с\n")
    return exp


def _keys_file(path):
    hdr = "grid\tside\tid\tsource\tkeys\tkey_classes\tcls\tbuild\n"
    rows = ["G\tS\ta\ts\ttt=5\tB2\tB2\tG|S|tt=5\n", "G\tS\tb\ts\tnatr_min=0.6\tCA\tB1-CA\tG|S|natr_min=0.6\n", "G\tS\tc\ts\tt24=2000\tCA\tB1-CA\tG|S|t24=2000\n"]
    open(path, "w").write(hdr + "".join(rows))


def test_coverage_full_and_negative_controls(tmp_path, capsys):
    kf = tmp_path / "keys.tsv"
    _keys_file(kf)
    wins = ["y08", "n1"]
    out = tmp_path / "cov.tsv"

    def run(d):
        return sc.main(["--keys", str(kf), "--run", f"main={d}", "--out", str(out), "--windows", ",".join(wins)])

    d1 = tmp_path / "full"
    exp = _write_run(d1, wins)
    assert run(d1) == 0
    assert "3 of 3 build keys have a screen line on all 2 windows" in capsys.readouterr().out
    # a dropped cell of one window makes the key PARTIAL and the run fail
    ax = sl.INVOCATIONS["main"]["axes"]
    cell = sl.key_cell("natr_min=0.6", ax)
    d2 = tmp_path / "drop"
    _write_run(d2, wins, drop=("n1", "B_G_S", cell))
    assert run(d2) == 1
    txt = capsys.readouterr().out
    assert "2 of 3 build keys" in txt and "PARTIAL" in txt and "missing cell window n1" in txt
    # a failed task, and an engine cross-check mismatch
    d3 = tmp_path / "rc"
    _write_run(d3, wins, bad_rc=True)
    assert run(d3) == 1 and "rc 1" in capsys.readouterr().out
    d4 = tmp_path / "mm"
    _write_run(d4, wins, mismatch=2)
    assert run(d4) == 1 and "mismatches 4" in capsys.readouterr().out
    # a missing half: the other window is not covered
    assert sc.main(["--keys", str(kf), "--run", f"main={d1}", "--out", str(out), "--windows", "y08,n1,wb"]) == 1
    rows = list(csv.DictReader(open(out), delimiter="\t"))
    assert all(r["status"] == "NONE" or r["status"] == "PARTIAL" for r in rows)
    assert exp  # the plan listed cells


def test_same_cells_compare_and_negative_control(tmp_path):
    import screen_same_cells as ss
    a, b = tmp_path / "a", tmp_path / "b"
    _write_run(a, ["y08"])
    _write_run(b, ["y08"])
    n, bad, _ = ss.compare([str(a), str(b)])
    assert n > 0 and bad == 0
    # change one number of one record of B: the comparison must see it
    f = b / "screen-cells.tsv"
    lines = open(f).read().split("\n")
    cols = lines[1].split("\t")
    cols[11] = "123.0"   # the `sum` column
    lines[1] = "\t".join(cols)
    open(f, "w").write("\n".join(lines))
    n2, bad2, first = ss.compare([str(a), str(b)])
    assert n2 == n and bad2 == 1 and first


def test_default_axes_match_the_grid_constants():
    """The defaults of screen_lib are the engine's: a drift (the smoke of 17.12 compared two runs through the grid's own e default 0.2 instead of 0.25) must fail here."""
    import re
    import grid_gate as gg
    src = open(os.path.join(HERE, "..", "..", "..", "src", "breakout", "grid.rs"), encoding="utf-8").read()

    def const(name):
        m = re.search(r"pub const %s: \[f64; \d+\] = \[([^\]]*)\]" % name, src)
        return [float(x) for x in m.group(1).split(",")]
    assert const("NATR") == sl.DEFAULT["natr_min"] and const("T1H") == sl.DEFAULT["t1h"] and const("T24") == sl.DEFAULT["t24"] and const("E2") == sl.E2
    assert const("E") == [0.05, 0.1, 0.15, 0.2, 0.3] and 0.25 not in const("E")   # why `--e-axis` is always explicit
    assert sl.DEFAULT["e"] == gg.E_AXIS and sl.Axes().base_cell() == gg.BASE_CELL
