import os
import sys
import tempfile

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "tk985"))
import s1b as S  # noqa: E402
import s1b_vessels as V  # noqa: E402


def make(i, cnt_at, per="2025", cl="win", ent=1_100_000, ext=1_900_000, n=1000, b0=1000, line="both", mo="2025-11", lok_off=()):
    cntL = np.zeros(n, np.int16)
    lok = np.ones(n, bool)
    for k in lok_off:
        lok[k] = False
    for k, c in cnt_at.items():
        cntL[k] = c
    return S.Trade(dict(id=i, line=line, period=per, mo=mo, day="d", cl=cl, sig=ent - 1000, ent=ent, ext=ext, trig=0, b0=b0, n=n, ent_px=1000.0, last=np.full(n, 1000.0),
                        hist_ok=True, ev={e: np.zeros(n, bool) for e in S.EVENTS}, ok={e: np.ones(n, bool) for e in S.EVENTS}, cnt=np.zeros(n, np.int16), notl=np.zeros(n, np.float32),
                        lok=lok, thr=None, cntL=cntL, notlL=np.zeros(n, np.float32), thrL=None))


def test_cluster_inside_life_with_end_inside_is_B_and_a_cluster_ending_after_exit_is_only_A():
    # entry bar 100 (second 1100 - b0 1000), exit bar 900
    inside = make("in", {200: 1, 201: 1, 202: 1})                 # 3 prints in 3 s: start 202, last print 202, end 232 (< exit 900)
    late = make("late", {880: 1, 881: 1, 882: 1})                 # start 882, end 912 (> exit 900): the rule cannot fire
    pre = make("pre", {10: 1, 11: 1, 12: 1})                      # starts at 12 < entry bar 100: not in the life
    none = make("none", {})
    rows = V.classify([inside, late, pre, none])
    d = {r["t"].id: r for r in rows}
    assert d["in"]["A"] and d["in"]["B"] and d["in"]["fire"]["e"] == 232
    assert d["late"]["A"] and not d["late"]["B"]
    assert not d["pre"]["A"] and not d["none"]["A"] and not d["none"]["B"]
    dec = V.decisions(rows)
    assert len(dec) == 1 and dec[0]["id"] == "in" and dec[0]["t_ms"] == (1000 + 232 + 1) * 1000 and dec[0]["rel"] == 132


def test_false_end_flags_a_new_print_within_60_and_120_s():
    cn = {200: 1, 201: 1, 202: 1, 232 + 50: 1, 232 + 100: 1}      # end 232; a print at +50 s and at +100 s
    r = V.classify([make("f", cn)])[0]["clusters"][0]
    assert r["res60"] and r["res120"]
    r2 = V.classify([make("g", {200: 1, 201: 1, 202: 1, 232 + 100: 1})])[0]["clusters"][0]
    assert not r2["res60"] and r2["res120"]


def test_running_at_entry_C_union_first_end_and_coverage():
    # entry bar 100, exit bar 900; a cluster detected at 92 (before the entry), kept alive by a print at 120, ends 150 inside the life; a second cluster starts 500, ends 532
    cn = {90: 1, 91: 1, 92: 1, 120: 1, 500: 1, 501: 1, 502: 1}
    both = V.classify([make("c", cn)])[0]
    assert both["C"] and both["fireC"]["e"] == 150 and both["fireC"]["end_in_life"]
    assert both["A"] and both["B"] and both["fire"]["e"] == 532              # B = the cluster that starts in the life
    assert both["U"] and both["fireU"]["e"] == 150                           # the union = the first end: C comes before B
    only_b = V.classify([make("b", {500: 1, 501: 1, 502: 1})])[0]
    assert not only_b["C"] and only_b["U"] and only_b["fireU"]["e"] == 532
    ended_before = V.classify([make("e", {10: 1, 11: 1, 12: 1})])[0]         # starts and ends before the entry: not in the life
    assert not ended_before["C"] and not ended_before["U"]
    ends_late = V.classify([make("l", {880: 1, 881: 1, 882: 1})])[0]         # starts in the life, ends after the exit: A only
    assert ends_late["A"] and not ends_late["U"]
    dc = V.decisions([both], "C")
    assert len(dc) == 1 and dc[0]["grp"] == "C" and dc[0]["t_ms"] == (1000 + 150 + 1) * 1000 and dc[0]["rel"] == 50
    assert V.decisions([both], "B")[0]["t_ms"] == (1000 + 532 + 1) * 1000 and V.decisions([both], "U")[0]["rel"] == 50
    gap = V.classify([make("g", {}, lok_off=(300,)), make("h", {}, lok_off=(50, 1000 - 1))])
    assert not gap[0]["cov"] and gap[1]["cov"]                               # a missing hour inside the life = not covered; outside the life = covered


def test_months_and_render_tables():
    assert abs(V.months("2025") - 153.0 / 30.44) < 1e-9
    rows = V.classify([make("in", {200: 1, 201: 1, 202: 1}, cl="win"), make("k", {200: 1, 201: 1, 202: 1}, cl="stop", line="K0N", per="2026<=13.04", mo="2026-02")])
    cf = [dict(ok=True, part="2025", base_cl="win", base_pnl=25.0, cf_pnl=20.0, dpct=-0.2, line="both", grp="B"),
          dict(ok=True, part="2026<=13.04", base_cl="stop", base_pnl=-40.0, cf_pnl=-10.0, dpct=1.2, line="K0N", grp="B")]
    with tempfile.TemporaryDirectory() as d:
        txt, js = V.render(rows, cf, f"{d}/o.md")
    assert "Vessels row" in txt and "ceiling" in txt and "K5N + e" in txt
    assert "covered (all life hours present)" in txt and "gap to the next rung (TK-984)" in txt and "0.80" in txt and "0.82" in txt and "0.13" in txt and "0.01" in txt
    assert js["all/all"]["n"] == 2 and abs(js["all/all"]["always"] - 1.0) < 1e-9 and abs(js["all/all"]["ceiling"] - 1.2) < 1e-9
