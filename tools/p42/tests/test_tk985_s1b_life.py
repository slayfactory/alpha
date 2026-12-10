"""TK-985 stage 1b (a), critic round 18 part B: tests of `tools/p42/tk985/s1b_life.py` on SYNTHETIC trades only.

  PYTHONUTF8=1 python -m pytest tools/p42/tests/test_tk985_s1b_life.py -q

Covered: Clopper-Pearson bound (known values), the power per cell `min_x` (item 2), `value` (no data = None, never 0), `match_cell` on a toy part for the 5-min and the whole-life window
(item 3) and the ladder kinds c1 / c2 / c3 (item 4), `summarize` (p_le = exact Poisson-binomial CDF, the old `np.convolve.reduce` bug), firings inside the open trade only (item 5),
`business` (N, K, b_fire), B recall (item 7) and `main` end to end: the report prints all six sections, the power line and the recall ceilings.
"""
import json
import math
import os
import pickle
import sys
import tempfile

import numpy as np
import pytest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk985"))
import s1b as S  # noqa: E402
import s1b_life as LF  # noqa: E402


@pytest.fixture(autouse=True, scope="module")
def _pandas_shim():
    import pyarrow as pa
    try:
        pa.array([1])
    except Exception:
        pass


N = 1000
B0 = 1_750_000_000                                                      # 2025-06
B0_2026 = 1_780_000_000                                                 # 2026-05-29: after the 14.04.2026 split


def prints(secs, notional=1.0):
    cnt = np.zeros(N, np.int16)
    notl = np.zeros(N, np.float32)
    for s in secs:
        cnt[s] += 1
        notl[s] += notional
    return cnt, notl


def mk(i, per="2025", cl="open", ke=50, xe=900, trig_k=0, secs=(), thr=None, bad=(), ev_b=(), last=None, line="x"):
    """a toy trade: entry second index ke, exit xe, stop trigger at second trig_k (0 = none); short-liquidation prints at `secs`; `bad` = [(a, b)] unreadable seconds of the liquidation feed."""
    cnt, notl = prints(secs)
    lok = np.ones(N, bool)
    for a, b in bad:
        lok[a:b] = False
    okL = lok.copy()
    okL[:59] = False
    pb = np.concatenate(([0], np.cumsum(~lok)))
    k = np.arange(N)
    okL &= (pb[k + 1] - pb[np.maximum(k - 59, 0)]) == 0
    evL = S.cluster_cond(cnt.astype(np.float64), notl.astype(np.float64), thr) & okL
    evB = np.zeros(N, bool)
    for k_ in ev_b:
        evB[k_] = True
    b0 = B0_2026 if per == "2026" else B0
    return S.Trade(dict(id=i, line=line, period=per, mo="m", day=1, cl=cl, sig=(b0 + ke) * 1000 - 1000, ent=(b0 + ke) * 1000, ext=(b0 + xe) * 1000,
                        trig=(b0 + trig_k) * 1000 if trig_k else 0, b0=b0, n=N, ent_px=1000.0, last=np.full(N, 1000.0) if last is None else last, hist_ok=thr is not None,
                        ev=dict(L=evL, S=np.zeros(N, bool), B=evB), ok=dict(L=okL, S=np.ones(N, bool), B=np.ones(N, bool)), cnt=cnt, notl=notl, lok=lok, thr=thr))


# ───────────────────────────── statistics ─────────────────────────────

def test_cp_upper_known_values():
    assert LF.cp_upper(0, 10) == pytest.approx(1 - 0.05 ** (1 / 10), abs=1e-9)
    assert LF.cp_upper(0, 42) == pytest.approx(1 - 0.05 ** (1 / 42), abs=1e-9)
    assert LF.cp_upper(5, 5) == 1.0 and math.isnan(LF.cp_upper(0, 0))
    u = LF.cp_upper(3, 42)
    cdf = sum(math.comb(42, i) * u ** i * (1 - u) ** (42 - i) for i in range(4))
    assert cdf == pytest.approx(0.05, abs=1e-9)                       # the bound is where P(X <= 3) = 5 %
    assert LF.cp_upper(0, 42) < LF.cp_upper(1, 42) < LF.cp_upper(3, 42)


def test_min_x_is_the_smallest_reaching_alpha_and_none_when_unreachable():
    ms = [0.05] * 9
    x = LF.min_x(ms)
    assert S.poisson_binomial_ge(ms, x) <= 0.025 and S.poisson_binomial_ge(ms, x - 1) > 0.025
    assert x == 3                                                       # P(X >= 3 | 9 x 0.05) = 0.0084 ; P(X >= 2) = 0.0712
    assert LF.min_x([0.001] * 9) == 1                                     # P(X >= 1) = 0.009 <= 0.025
    assert LF.min_x([0.999, 0.999]) is None                             # even all preceded: p ~ 1
    assert LF.min_x([]) is None


def test_pb_le_is_the_exact_cdf_and_complements_ge():
    ms = [0.1, 0.5, 0.9, 0.25]
    for x in range(0, 5):
        assert LF.pb_le(ms, x) == pytest.approx(1 - (S.poisson_binomial_ge(ms, x + 1) if x < 4 else 0.0), abs=1e-12)
    assert LF.pb_le([0.2], 0) == pytest.approx(0.8)


def test_summarize_reports_p_le_and_x_star_without_the_old_convolve_crash():
    rows = [dict(x=1, m=0.05, m_n=20, m_hit=1, m_nd=0), dict(x=0, m=0.1, m_n=10, m_hit=1, m_nd=2), dict(x=0, m=0.0, m_n=8, m_hit=0, m_nd=0), dict(x=None, m=0.5, m_n=2, m_hit=1, m_nd=0)]
    s = LF.summarize(rows, 1)
    assert s["n"] == 3 and s["of"] == 4 and s["sx"] == 1
    assert s["sm"] == pytest.approx(0.15) and s["p"] == pytest.approx(S.poisson_binomial_ge([0.05, 0.1, 0.0], 1))
    assert s["p_le"] == pytest.approx(LF.pb_le([0.05, 0.1, 0.0], 1)) and 0 < s["p_le"] <= 1
    assert s["pairs"] == 38 and s["nd"] == 2
    # set 2 drops stops with < 5 matched
    s2 = LF.summarize(rows, 2)
    assert s2["n"] == 3
    assert LF.summarize([dict(x=1, m=0.5, m_n=4, m_hit=2, m_nd=0)], 2) == dict(n=0, of=1)
    assert "|" not in LF.fmt_cell(s).split("|")[0]                       # the cell string holds plain columns, no escaped bar


# ───────────────────────────── value / matched cells ─────────────────────────────

def test_value_no_data_is_none_never_zero():
    t = mk("a", secs=[300, 301, 302], bad=[(150, 160)])                 # unreadable 150-159 also blanks the 60-s windows ending up to second 218
    assert LF.value(t, "L", 250, 400) == 1                              # the cluster condition holds from 302 on, the window is readable
    assert LF.value(t, "L", 100, 190) is None and LF.value(t, "L", 210, 300) is None                           # window crosses the unreadable seconds: no data
    assert LF.value(t, "L", 300, 290) is None and LF.value(t, "L", -5, 10) is None and LF.value(t, "L", 900, N + 5) is None
    assert LF.value(t, "c1", 100, 190) is None                          # ladder kinds share the no-data rule
    assert LF.value(t, "c3", 250, 400) == 1 and LF.value(t, "c1", 400, 500) == 0
    with pytest.raises(ValueError):
        LF.value(t, "zz", 0, 10)


def test_ladder_c1_c2_c3_count_prints_in_the_window_only():
    t = mk("a", secs=[300, 310])
    assert LF.value(t, "c1", 290, 320) == 1 and LF.value(t, "c2", 290, 320) == 1 and LF.value(t, "c3", 290, 320) == 0
    assert LF.value(t, "c1", 200, 300) == 0                             # b is exclusive: second 300 is outside [200, 300)
    assert LF.value(t, "c2", 200, 311) == 1


def test_match_cell_toy_5min_and_whole_life_windows():
    # the stop: entered second 100, stopped at 450 (age 350 s); its cluster holds on seconds 162-221 (inside the 5-min window [150, 440)); the array starts 100 s before the entry
    s = mk("s", cl="stop", ke=100, xe=450, trig_k=450, secs=[160, 161, 162])
    # matched trades (open at age 350 s): j1 has a cluster in ITS 5-min window, j2 none, j3 ended before the age, j4 has one only early in its life, seconds 100-121 (whole-life window only)
    j1 = mk("j1", ke=100, xe=900, secs=[260, 261, 262])
    j2 = mk("j2", ke=100, xe=900)
    j3 = mk("j3", ke=100, xe=350, secs=[160, 161, 162])
    j4 = mk("j4", ke=100, xe=900, secs=[60, 61, 62])
    T = [s, j1, j2, j3, j4]
    r5 = LF.match_cell(T, "L", "5 min", 1)
    assert len(r5) == 1 and r5[0]["x"] == 1
    assert (r5[0]["m_n"], r5[0]["m_hit"], r5[0]["m_nd"]) == (3, 1, 0)   # j1 yes, j2 no, j4 no (its cluster ends at 121 < 150), j3 excluded (ended before the age)
    rw = LF.match_cell(T, "L", "whole life", 1)
    assert rw[0]["x"] == 1 and (rw[0]["m_n"], rw[0]["m_hit"]) == (3, 2)  # whole life [100, 440): j4's early cluster (100-121) now counts
    assert rw[0]["m"] == pytest.approx(2 / 3) and [h[0].id for h in rw[0]["hits"]] == ["j1", "j4"]
    # an unreadable matched window is `not evaluable`, not a zero
    j5 = mk("j5", ke=100, xe=900, bad=[(300, 310)])
    r = LF.match_cell(T + [j5], "L", "5 min", 1)[0]
    assert (r["m_n"], r["m_nd"]) == (3, 1)
    # ladder on the same toy: prints >= 1 in the 5-min window
    assert LF.match_cell(T, "c1", "5 min", 1)[0]["m_hit"] == 1


def test_match_cell_set2_keeps_only_matched_moments_with_the_same_excursion():
    last = np.full(N, 1000.0)
    last[100:] = 1020.0                                                 # +200 bps from second 100 on
    s = mk("s", cl="stop", ke=50, xe=400, trig_k=400, last=last)        # excursion at the window start (second 100 > entry) = +200 bps
    flat = mk("flat", ke=50, xe=900)                                   # excursion 0 at its window start -> |0 - 200| > 25: dropped from set 2
    near = mk("near", ke=50, xe=900, last=last)
    r1 = LF.match_cell([s, flat, near], "L", "5 min", 1)[0]
    r2 = LF.match_cell([s, flat, near], "L", "5 min", 2)[0]
    assert r1["m_n"] == 2 and r2["m_n"] == 1 and r2["exc"] == pytest.approx(200.0)


# ───────────────────────────── firings / business ─────────────────────────────

def test_firings_only_inside_the_open_trade_and_readable():
    # bursts at 60-62 (before the entry at 150), 400-402 (inside), 900-902 (after the exit at 800)
    t = mk("a", ke=150, xe=800, secs=[60, 61, 62, 400, 401, 402, 900, 901, 902])
    assert LF.firings(t) == [402]
    t2 = mk("b", ke=150, xe=800, secs=[400, 401, 402], bad=[(380, 420)])
    assert LF.firings(t2) == []                                         # unreadable at the detection second: no firing


def test_firings_print_only_ignores_the_notional_clause():
    secs = [400, 450]                                                   # two prints, 50 s apart: only the notional clause (thr) holds at the first
    t = mk("a", ke=150, xe=800, secs=secs, thr=0.5)
    assert LF.firings(t, False) == [400] and LF.firings(t, True) == []
    assert LF.clause_at(t, 400) == "notional"
    t3 = mk("c", ke=150, xe=800, secs=[400, 401, 402], thr=0.5)
    assert LF.clause_at(t3, 402) == "print + notional" and LF.clause_at(mk("d", secs=[400, 401, 402]), 402) == "print"


def test_business_counts_firings_k_on_stops_and_b_fire():
    s = mk("s", cl="stop", ke=150, xe=800, trig_k=800, secs=[400, 401, 402])
    j = mk("j", ke=150, xe=900)                                         # open at the firing age and not a stop
    short = mk("short", ke=150, xe=250)                                 # already closed at that age: not in b_fire
    b = LF.business([s, j, short], False)
    assert (b["N"], b["K"]) == (1, 1) and b["share"] == pytest.approx(100.0)
    assert b["b_fire"] == pytest.approx(50.0)                           # trades open at age 252 s: s (stop) and j -> 1 of 2
    b0 = LF.business([j, short], False)
    assert b0["N"] == 0 and math.isnan(b0["share"]) and math.isnan(b0["b_fire"])


# ───────────────────────────── main end to end ─────────────────────────────

def _dump(t):
    return dict(id=t.id, line=t.line, period=t.period, mo=t.mo, day=t.day, cl=t.cl, sig=t.sig, ent=t.ent, ext=t.ext, trig=t.trig, b0=t.b0, n=t.n, ent_px=t.ent_px, last=t.last,
                hist_ok=t.hist_ok, ev=t.ev, ok=t.ok, cnt=t.cnt, notl=t.notl, lok=t.lok, thr=t.thr)


def test_main_prints_all_sections_power_and_recall_ceilings(tmp_path):
    ts = [mk("s1", per="2025", cl="stop", ke=50, xe=400, trig_k=400, secs=[110, 111, 112]),
          mk("s2", per="2025", cl="stop", ke=50, xe=380, trig_k=380),
          mk("o1", per="2025", ke=50, xe=900, secs=[210, 211, 212]), mk("o2", per="2025", ke=50, xe=900), mk("o3", per="2025", ke=50, xe=900),
          mk("s3", per="2026", cl="stop", ke=50, xe=400, trig_k=400, ev_b=[]), mk("p1", per="2026", ke=50, xe=900), mk("p2", per="2026", ke=50, xe=900)]
    d = tmp_path / "a2"
    d.mkdir()
    pickle.dump([_dump(t) for t in ts], open(d / "tr-0.pkl", "wb"))
    md = tmp_path / "out.md"
    js = tmp_path / "out.json"
    LF.main(str(d), str(md), None, str(js))
    txt = md.read_text(encoding="utf-8")
    for h in ("### 1. L", "### 2. Recall ladder", "### 3. Business read", "### 4. Exit at the first cluster", "### 4b. Cluster STATE", "### 5. B and S", "### 6. Price-alone control"):
        assert h in txt, h
    assert "smallest X with p ≤ 0.025" in txt and "whole life" in txt and "set 2 = the fast stops only" in txt
    assert "Reading:" in txt and "Net sum per part" in txt and "first firing" in txt.lower()
    assert "Recall ceiling:" in txt and "result file `b-ctrl-0.json` not there yet" in txt
    j = json.loads(js.read_text())
    assert j["recall"]["defined"][1] == 3 and j["B"]["n"] == 3 and j["B"]["x"] == 0 and "whole_life_expected" in j["B"]
    assert j["recall"]["print_only"][0] >= 1                            # s1: its cluster precedes the stop
    assert "5 min|1|2025" in j["cells_L"] and "5 min|2|2026>=14.04" in j["cells_L"]


def test_main_with_the_ctrl_dir_prints_the_control_table(tmp_path):
    t = mk("s1", per="2025", cl="stop", ke=50, xe=400, trig_k=400, secs=[110, 111, 112], last=np.concatenate((np.full(100, 1000.0), np.linspace(1000, 1030, N - 100))))
    d = tmp_path / "a2"
    d.mkdir()
    pickle.dump([_dump(t)], open(d / "tr-0.pkl", "wb"))
    c = tmp_path / "b"
    c.mkdir()
    edges = [0.0, 10.0, 20.0, 40.0, 80.0, 160.0]
    coin = dict(sym="X", n=[5, 10, 20, 10, 5], L=[0, 1, 2, 1, 0], P=[0, 1, 2, 1, 0], c1=[0, 2, 4, 2, 0], c2=[0, 1, 2, 1, 0], c3=[0, 1, 2, 1, 0])
    json.dump(dict(edges=edges, coins=[coin], errors=[]), open(c / "b-ctrl-0.json", "w"))
    LF.main(str(d), str(tmp_path / "o.md"), str(c), None)
    txt = (tmp_path / "o.md").read_text(encoding="utf-8")
    assert "### 6. Price-alone control — same rise" in txt and "1 coins, 0 coin errors" in txt


def test_cp_lower_and_ci95_match_the_defining_equations():
    lo, hi = LF.ci95(5, 18)
    assert LF.cp_lower(0, 10) == 0.0 and math.isnan(LF.cp_lower(1, 0))
    sf = 1 - sum(math.comb(18, i) * lo ** i * (1 - lo) ** (18 - i) for i in range(5))              # P(X >= 5 | lo) = 2.5 %
    cdf = sum(math.comb(18, i) * hi ** i * (1 - hi) ** (18 - i) for i in range(6))                  # P(X <= 5 | hi) = 2.5 %
    assert sf == pytest.approx(0.025, abs=1e-9) and cdf == pytest.approx(0.025, abs=1e-9)
    assert 0.09 < lo < 0.11 and 0.52 < hi < 0.55                                                    # the critic's «5 of 18: ≈ 10–53 %»


def test_business_unit_is_the_trade_first_firing_only():
    s = mk("s", cl="stop", ke=150, xe=900, trig_k=900, secs=[400, 401, 402, 800, 801, 802])       # two firings on ONE trade
    assert LF.firings(s) == [402, 802]
    j = mk("j", ke=150, xe=950)
    b = LF.business([s, j], False)
    assert (b["N"], b["K"], b["firings"]) == (1, 1, 2)
    assert b["b_fire"] == pytest.approx(50.0)                                                       # at the FIRST firing's age (252 s): s and j open, 1 stop of 2


def test_trade_rows_counterfactual_values_and_costs():
    last = np.full(N, 1000.0)
    last[402:] = 1020.0                                                                             # +200 bps at detection (adverse for the short)
    last[800:] = 980.0                                                                              # the trade ends at 980: a win of +200 bps
    w = mk("w", ke=150, xe=800, secs=[400, 401, 402], last=last)
    st = mk("st", cl="stop", ke=150, xe=800, trig_k=800, secs=[400, 401, 402], last=last)
    rw, rs = LF.trade_rows([w])[0], LF.trade_rows([st])[0]
    assert rw["ok"] and rw["rel"] == 252 and rw["clause"] == "print"
    assert rw["exc"] == pytest.approx(200.0) and rw["fin"] == pytest.approx(200.0) and rw["gross"] == pytest.approx(-400.0)
    assert rw["net"] == pytest.approx(-400.0 - LF.COST_OTHER_BP) and rs["net"] == pytest.approx(-400.0 - LF.COST_STOP_BP)
    nolast = mk("n", ke=150, xe=800, secs=[400, 401, 402], last=np.zeros(N))
    assert LF.trade_rows([nolast])[0]["ok"] is False                                                # no price = not evaluable, never a number
    assert LF.trade_rows([mk("q", ke=150, xe=800)]) == []                                           # no firing: no row


def test_state_vs_detect_separates_an_entry_time_fact_from_a_detection_in_the_trade():
    # cluster state (seconds 202-261) only BEFORE the entry at 300: 5-min state yes, whole life no, no detection inside the trade
    a = mk("a", cl="stop", ke=300, xe=450, trig_k=450, secs=[200, 201, 202])
    d = LF.state_vs_detect(a)
    assert d["x5"] == 1 and d["xw"] == 0 and d["first"] is None and d["on_entry"] is False
    assert d["pre"] > 0 and d["inside"] == 0
    # cluster running AT the entry (condition seconds 282-341, detection 282 before the entry): state inside the trade, no detection inside
    b = mk("b", cl="stop", ke=300, xe=450, trig_k=450, secs=[280, 281, 282])
    d = LF.state_vs_detect(b)
    assert d["on_entry"] is True and d["pre"] > 0 and d["inside"] > 0 and d["first"] is None and d["xw"] == 1
    # a cluster that appears inside the trade: detected, first = seconds after the entry
    c = mk("c", cl="stop", ke=300, xe=450, trig_k=450, secs=[350, 351, 352])
    d = LF.state_vs_detect(c)
    assert d["first"] == 52 and d["pre"] == 0 and d["on_entry"] is False


def test_b_gets_its_matched_share_in_both_windows(tmp_path):
    t = [mk("s", per="2025", cl="stop", ke=100, xe=450, trig_k=450, ev_b=[200]), mk("m", per="2025", ke=100, xe=900, ev_b=[300]), mk("k", per="2025", ke=100, xe=900)]
    d = tmp_path / "a2"
    d.mkdir()
    pickle.dump([_dump(x) for x in t], open(d / "tr-0.pkl", "wb"))
    js = tmp_path / "o.json"
    LF.main(str(d), str(tmp_path / "o.md"), None, str(js))
    j = json.loads(js.read_text())["B"]
    assert (j["n"], j["x"], j["whole_life_n"], j["whole_life"]) == (1, 1, 1, 1)
    assert j["expected"] == pytest.approx(0.5) and j["whole_life_expected"] == pytest.approx(0.5)  # m: 1 of 2 matched trades has the BTC event
    assert "expected from the same-age matched trades" in (tmp_path / "o.md").read_text(encoding="utf-8")
