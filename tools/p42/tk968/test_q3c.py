"""TK-968 P-3 (amendment 11b): the two pure steps of the two-pass null of `q3c.py` — the pass-1 candidate count and the pass-2 selection of the first N_m effective candidates.
  python -m pytest tools/p42/tk968/test_q3c.py"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.dirname(HERE))
import q3c  # noqa: E402


def test_candidate_count_from_the_effective_share():
    # N = 5, p = 1 / 3: ceil((5 + 3 sqrt 5 + 2) / (1 / 3)) = ceil(41.12) = 42; the eligible pool caps it
    assert q3c.n_candidates(5, 1 / 3, 100) == 42
    assert q3c.n_candidates(5, 1 / 3, 20) == 20
    # a certain effect (p = 1): N + 3 sqrt N + 2 candidates
    assert q3c.n_candidates(4, 1.0, 100) == 12
    # a share of 0 (nothing was effective in the grid): the whole pool, never a division by zero
    assert q3c.n_candidates(3, 0.0, 17) == 17
    # nothing needed — nothing drawn
    assert q3c.n_candidates(0, 0.4, 50) == 0


def test_the_draw_is_the_first_effective_candidates_per_month_in_draw_order():
    cands = [(("A", 1), "m1", 10), (("B", 2), "m1", 11), (("C", 3), "m2", 12), (("D", 4), "m1", 13), (("E", 5), "m2", 14), (("F", 6), "m1", 15)]
    eff = {("B", 2): True, ("C", 3): False, ("D", 4): True, ("E", 5): True, ("F", 6): True}
    chosen, short = q3c.select_draw(cands, eff, {"m1": 2, "m2": 1})
    assert chosen == [(("B", 2), 11), (("D", 4), 13), (("E", 5), 14)]  # A is not effective; F comes after the two m1 draws; C is not effective, E is the first m2
    assert not short
    # a month with fewer effective candidates than needed → short
    chosen, short = q3c.select_draw(cands, eff, {"m1": 4, "m2": 1})
    assert [k for k, _ in chosen] == [("B", 2), ("D", 4), ("E", 5), ("F", 6)]
    assert short
    # nothing needed: nothing chosen, not short
    assert q3c.select_draw(cands, eff, {}) == ([], False)


def test_stop_be_gate_needs_20_effective_setups_in_both_years_in_one_cell():
    # a cell with 25 / 30 passes; 25 / 19 and 0 / 40 do not, and two cells do not add up (each cell is judged on its own)
    assert q3c.gate_pass({"301": {"2025": 25, "2026": 30}})
    assert not q3c.gate_pass({"301": {"2025": 25, "2026": 19}})
    assert not q3c.gate_pass({"301": {"2025": 0, "2026": 40}, "302": {"2025": 40, "2026": 0}})
    assert q3c.gate_pass({"301": {"2025": 0, "2026": 40}, "302": {"2025": 20, "2026": 20}})
    assert not q3c.gate_pass({})


def test_null_job_is_skipped_below_20_affected_setups_in_either_year():
    assert q3c.skip_null({"2025": 19, "2026": 80})
    assert q3c.skip_null({"2025": 80, "2026": 0})
    assert not q3c.skip_null({"2025": 20, "2026": 20})


def test_trials_are_the_distinct_row_sets_of_a_family():
    rows = {341: {("A", 1): 5, ("B", 2): 6}, 342: {("A", 1): 5, ("B", 2): 6}, 343: {("A", 1): 5}, 344: {("A", 1): 5, ("B", 2): 7}, 301: {("C", 3): 9}}
    V = {f"v{c}": {"cell": c, "fam": "addon" if c > 340 else "stopbe"} for c in rows}
    assert q3c.distinct_row_sets(rows, V, "addon") == (4, 3)  # 341 = 342; 343 and 344 differ
    assert q3c.distinct_row_sets(rows, V, "stopbe") == (1, 1)


# ---------------------------------------------------------------- amendment 13: slot-wise groups (FIX 28), one «мало сделок» rule (FIX 29), fate table (FIX 30), R5
import csv  # noqa: E402
import json  # noqa: E402
import math  # noqa: E402

import numpy as np  # noqa: E402

import affected as A  # noqa: E402
import q3b  # noqa: E402
from test_q3b import mk, trades  # noqa: E402


def binom_short(c, p, n):
    return sum(math.comb(c, k) * p ** k * (1 - p) ** (c - k) for k in range(n))


def test_tail_size_is_the_smallest_candidate_count_with_tail_below_eps():
    assert q3c.tail_size(0, 0.5) == 0 and q3c.tail_size(3, 0.0) == 0 and q3c.tail_size(4, 1.0) == 4
    for n, p in ((1, 1 / 3), (5, 1 / 3), (15, 0.5), (8, 0.9)):
        c = q3c.tail_size(n, p)
        assert binom_short(c, p, n) <= q3c.TAIL_EPS < binom_short(c - 1, p, n)
    assert q3c.tail_size(1, 1 / 3) == 35  # (2/3)^35 <= 1e-6: a one-slot group needs ~ 14 / p candidates, not the 6 / p of the 3 sigma rule


def test_group_candidates_cover_the_old_rule_the_tail_and_the_pool():
    assert q3c.n_candidates_group(1, 1 / 3, 100) == 35 > q3c.n_candidates(1, 1 / 3, 100)  # 18 by the old rule
    assert q3c.n_candidates_group(15, 1 / 3, 500) >= q3c.n_candidates(15, 1 / 3, 500)  # never below PS-1293
    assert q3c.n_candidates_group(5, 1 / 3, 20) == 20  # capped at the trades open at that delay
    assert q3c.n_candidates_group(3, 0.0, 17) == 17 and q3c.n_candidates_group(0, 0.4, 50) == 0
    assert q3c.parse_group("2025-08|60000") == ("2025-08", 60000)


def test_the_selection_works_per_month_delay_group():
    cands = [(("A", 1), ("m", 60), 5), (("B", 2), ("m", 180), 6), (("C", 3), ("m", 60), 7), (("D", 4), ("m", 60), 8), (("E", 5), ("m", 180), 9)]
    eff = {("A", 1): False, ("B", 2): True, ("C", 3): True, ("D", 4): True, ("E", 5): True}
    chosen, short = q3c.select_draw(cands, eff, {("m", 60): 2, ("m", 180): 1})
    assert [k for k, _ in chosen] == [("B", 2), ("C", 3), ("D", 4)] and not short  # A is not effective; E is the second effective of the 180 s group (one slot)
    assert q3c.select_draw(cands, eff, {("m", 60): 3, ("m", 180): 1})[1]  # the 60 s group has only 2 effective candidates for 3 slots → short


def read_of(eff, n, delta=100.0):
    return dict(eff=eff, n=n, delta=delta, p95=50.0, p50=0.0, ci=(10.0, 200.0), n_months=3, month_share=1.0, drop_month=40.0, drop_coin=30.0, guard_gap=True, guard_ss=True,
                null_short=0, null_n=400)


def test_one_rule_for_the_read_and_the_gate_effective_n_below_20_in_either_year():
    assert q3c.verdict_eff(read_of(19, 80), read_of(60, 80)) == "мало сделок"  # the affected n (80, knock-ons included) does not save a cell with 19 effective setups
    assert q3c.verdict_eff(read_of(60, 80), read_of(0, 80)) == "мало сделок"
    assert A.verdict(read_of(19, 80), read_of(60, 80)) == "работает"  # the old reading: affected n only
    assert q3c.verdict_eff(read_of(25, 5), read_of(30, 4)) == "работает"  # a few affected setups (< 20) with ≥ 20 effective ones: the affected n is no longer the rule
    assert q3c.verdict_eff(read_of(25, 5), read_of(30, 4), r5_skip=True) == q3b.NULL_NOT_RUN  # critic R5: no null, «не работает»
    assert q3c.verdict_eff(read_of(10, 5), read_of(30, 4), r5_skip=True) == "мало сделок"  # «мало сделок» comes first
    assert q3c.skip_null({"2025": 19, "2026": 80}) and not q3c.skip_null({"2025": 20, "2026": 20})
    p = q3c.pass_eff(read_of(19, 80))
    assert p["few"] is True and q3c.pass_eff(read_of(20, 3))["few"] is False
    d = q3c.job_decision("addon", {"2026": 19, "2025": 40}, {"2026": 70, "2025": 90}, [dict(neg=False), dict(neg=False)])
    assert d["skip"] and d["few"] and not d["neg"] and d["reason"].startswith("мало сделок")
    d = q3c.job_decision("addon", {"2026": 30, "2025": 40}, {"2026": 2, "2025": 3}, [dict(neg=False), dict(neg=True)])
    assert d["skip"] and d["neg"] and d["reason"] == "нулевая не считалась: Δ ≤ 0"
    d = q3c.job_decision("stopbe", {"2026": 30, "2025": 40}, {"2026": 2, "2025": 3}, [dict(neg=True), dict(neg=True)])
    assert not d["skip"]  # stop class keeps its null


def test_fate_of_the_base_stops_and_wins_of_the_effective_setups():
    stop_b = mk("S", "2025-03-01", 1, -30.0, stop=True)
    small_b = mk("M", "2025-03-02", 1, -2.0)
    win_b = mk("W", "2025-03-03", 1, 9.0)
    win2_b = mk("X", "2025-03-04", 1, 7.0)
    base = trades([stop_b, small_b, win_b, win2_b])
    act = trades([(stop_b[0], dict(stop_b[1], pnl=-1.0, cl="small")), (small_b[0], dict(small_b[1], pnl=-2.0)), (win_b[0], dict(win_b[1], pnl=0.0, cl="small"))])  # X: no trade in the action run
    pl = {stop_b[0]: dict(k1="be", k2="stop"), win_b[0]: dict(k1="be", k2="be")}
    assert q3c.fate_of(act[stop_b[0]], pl[stop_b[0]]) == "be" and q3c.fate_of(None, {}) == "none"
    assert q3c.fate_of(dict(cl="stop", pnl=-9.0), {"k1": "stop", "k2": "stop"}) == "stop" and q3c.fate_of(dict(cl="win", pnl=3.0), None) == "win"
    ft = q3c.fate_table(base, act, list(base), pl)
    assert ft["stop"]["n"] == 1 and ft["stop"]["base_usd"] == -30.0 and ft["stop"]["fates"]["be"] == [1, -1.0]  # the base stop became a break-even exit, −30 → −1
    assert ft["win"]["n"] == 2 and ft["win"]["fates"]["be"] == [1, 0.0] and ft["win"]["fates"]["none"] == [1, 0.0] and ft["win"]["base_usd"] == 16.0
    assert ft["small"]["fates"]["small"] == [1, -2.0]


# ---- rows1 / rows2 / read on a synthetic engine
MON = (("2025", (9, 10)), ("2026", (2, 3)))
D60, D180 = 60_000, 180_000


def q3c_world():
    items = []
    for y, mos in MON:
        for m in mos:
            for i in range(90):
                items.append(mk(f"Q{i}", f"{y}-{m:02d}-{(i % 27) + 1:02d}", 1 + (i % 20), float(((i * 7) % 13) - 6), m=i % 50, dur=40 + (i % 3) * 30, stop=(i % 10 == 0)))
    return trades(items)


def cell_rows(base, per_month):
    """the cell's rows: the first `per_month` setups of every month, the first 8 at 60 s, the rest at 180 s."""
    rows, seen = {}, {}
    for k, r in base.items():
        c = seen.get(r["mo"], 0)
        if c < per_month:
            rows[k] = k[1] + (D60 if c < 8 else D180)
            seen[r["mo"]] = c + 1
    return rows


def line_with(base, keys, shift):
    return trades([(k, dict(r, pnl=r["pnl"] + (shift if k in keys else 0.0))) for k, r in base.items()])


def build(monkeypatch):
    base = q3c_world()
    rows = {341: cell_rows(base, 15), 361: cell_rows(base, 5), 362: cell_rows(base, 13)}
    V = {"vx2341": dict(cell=341, fam="addon", key="x2", name="add-on toy"), "vx2361": dict(cell=361, fam="addon-profit", key="x2", name="side 361"),
         "vx2362": dict(cell=362, fam="addon-profit", key="x2", name="side 362")}
    X = {"vx2341": line_with(base, set(rows[341]), +5.0), "vx2361": line_with(base, set(rows[361]), +5.0), "vx2362": line_with(base, set(rows[362]), -5.0)}
    P = {("addon", ya): dict(top="vx2341", test=yb, n_cells=1, score=dict(raw=1.0, n=1, chance=0.0, adj=1.0)) for ya, yb in (("2025", "2026"), ("2026", "2025"))}
    monkeypatch.setattr(A, "NULL_DRAWS", 6)
    monkeypatch.setattr(q3c, "fams_run", lambda outr: ["addon"])
    monkeypatch.setattr(q3c, "picks", lambda eng, fams=("addon",): ({}, V, rows, {"addon": ["vx2341"]}, base, {"vx2341": X["vx2341"]}, P, {}))
    mos = sorted({r["mo"] for r in base.values()})
    monkeypatch.setattr(q3c, "grid_unit", lambda f, b, y, cj, eng, G: (np.array([D60, D180]), np.array([0.0, 0.0]), {m: np.array([2 / 3, 2 / 3]) for m in mos}))
    drawn = {}

    def fake_eff(root, var, f, years, b):
        y = years[0]
        if "/p1/" in root:  # the pass-1 engine: a deterministic effective flag per candidate (2 of 3)
            return {k: int(k[0][1:]) % 3 != 0 for k in b if b[k]["y"] == y}
        if var in V:
            return {k: True for k in rows[V[var]["cell"]] if k in b and b[k]["y"] == y}
        return {k: True for k in drawn.get(var, set()) if k in b and b[k]["y"] == y}  # a pass-2 null variant: its selected setups are effective
    monkeypatch.setattr(q3c, "eff_set", fake_eff)

    def fake_load(root, var, years=q3b.YY):
        if var == "c5n":
            return A.Trades({k: r for k, r in base.items() if r["y"] in years})
        if var in X:
            return A.Trades({k: r for k, r in X[var].items() if r["y"] in years})
        return A.Trades({k: r for k, r in line_with(base, drawn[var], +1.0).items() if r["y"] in years})
    monkeypatch.setattr(q3b, "load", fake_load)
    return base, rows, V, X, P, drawn


def test_rows1_rows2_slotwise_groups_and_the_skipped_jobs(tmp_path, monkeypatch):
    base, rows, V, X, P, drawn = build(monkeypatch)
    out = tmp_path / "o"
    out.mkdir()
    q3c.rows1("eng", str(out))
    pk = json.loads((out / "picks.json").read_text(encoding="utf-8"))
    m = pk["meta"]
    assert m["side361|2025"]["skipped"] and m["side361|2025"]["reason"].startswith("мало сделок")  # 10 effective rows a year < 20: FIX 29
    assert m["side362|2026"]["skipped"] and m["side362|2026"]["reason"] == "нулевая не считалась: Δ ≤ 0"  # 26 effective rows, Δ < 0: critic R5 (add-on family rule)
    assert not m["addon|2025"].get("skipped") and not m["addon|2026"].get("skipped")
    assert pk["plan"]["fam"]["addon"]["skip"] is False and pk["plan"]["side"]["361"]["few"] is True
    g = m["addon|2025"]  # the pick job read in 2026: the cell has 30 effective rows a year: per month 8 at 60 s and 7 at 180 s
    assert g["effective"] == 30 and g["per_group"] == {"2026-02|60000": 8, "2026-02|180000": 7, "2026-03|60000": 8, "2026-03|180000": 7}
    assert all(v >= g["per_group"][k] for k, v in g["candidates_per_group"].items())
    assert g["delay_gate_p1"] is True
    # the pass-1 candidates sit at their group's own delay, in their own month, open at that delay
    rws = list(csv.DictReader(open(out / "p1" / "n26" / "x" / "xe.csv")))
    assert rws and {int(r["t_ms"]) - int(r["sig_ms"]) for r in rws} == {D60, D180}
    for r in rws:
        b = base[(r["sym"], int(r["sig_ms"]))]
        assert b["y"] == "2026" and b["ent"] <= int(r["t_ms"]) + 4 < b["ext"]
    # pass 2
    q3c.rows2("eng", str(out))
    pk2 = json.loads((out / "picks.json").read_text(encoding="utf-8"))
    assert pk2["meta"]["addon|2025"]["delay_gate"] is True and pk2["meta"]["addon|2025"]["delays_sel_s"] == pk2["meta"]["addon|2025"]["delays_s"]
    by = {}
    for r in csv.DictReader(open(out / "n26" / "x" / "xe.csv")):
        by.setdefault(int(r["cell"]), []).append(r)
    assert len(by) == 6
    for c, rs in by.items():
        assert sorted(int(r["t_ms"]) - int(r["sig_ms"]) for r in rs) == sorted([D60] * 16 + [D180] * 14)  # exactly the cell's slots: 30, per delay
        assert all(int(r["sym"][1:]) % 3 != 0 for r in rs)  # every selected setup was effective in pass 1


def test_read_end_to_end_with_the_new_tables(tmp_path, monkeypatch):
    base, rows, V, X, P, drawn = build(monkeypatch)
    out = tmp_path / "o"
    out.mkdir()
    q3c.rows1("eng", str(out))
    q3c.rows2("eng", str(out))
    for yb in ("25", "26"):  # the pass-2 engine: every draw variant = the base line with the selected setups moved by +1 $
        for r in csv.DictReader(open(out / f"n{yb}" / "x" / "xe.csv")):
            drawn.setdefault(f"n{r['cell']}", set()).add((r["sym"], int(r["sig_ms"])))
    (out / "gate.json").write_text(json.dumps(dict(stopbe=False, min_eff=20, cells={})))
    monkeypatch.setattr(q3b, "exact_of", lambda: {})
    monkeypatch.setattr(q3c, "per_lot", lambda root, var, years, b: {})
    monkeypatch.setattr(q3c, "meta_sum", lambda *a, **k: None)
    monkeypatch.setattr(q3c, "addon_stats", lambda *a, **k: (0, 0, (float("nan"), float("nan"))))
    monkeypatch.setattr(q3c, "count_gap", lambda *a, **k: dict(acting=0, affected=0, new=0, both=0, explained={}, unexplained=0, share=0.0, stop=False, unexp_keys=[]))
    q3c.read("eng", str(out))
    md = (out / "q3c.md").read_text(encoding="utf-8")
    js = json.loads((out / "q3c.json").read_text(encoding="utf-8"))
    assert "stops-cut % ÷ trades-cut %" not in md and "## Fate of the base stops and the base wins of the EFFECTIVE setups (FIX 30" in md
    assert "base stops" in md and "base wins" in md and "→ be n · $" in md
    assert "## Power line (critic R5)" in md and "## The pick's affected Δ in both directions, effective n (FIX 29)" in md
    assert "null skipped: мало сделок" in md and "null skipped: нулевая не считалась: Δ ≤ 0" in md
    assert js["side_verdicts"]["361"] == "мало сделок" and js["side_verdicts"]["362"] == q3b.NULL_NOT_RUN
    for y in ("2025", "2026"):
        rd = js["reads"][f"addon|{y}"]
        assert rd["eff"] == 30 and "ratio" not in rd["r1"] and set(rd["fate"]) == {"stop", "small", "win"} and rd["pass_"]["few"] is False
        assert rd["fate"]["stop"]["n"] + rd["fate"]["small"]["n"] + rd["fate"]["win"]["n"] == 30
        assert rd["pw"] is not None and rd["reach"][0] > 0
