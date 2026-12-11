"""TK-985 stage 1b (a), critic round 20 item 5c: tests of `tools/p42/tk985/s1b_exitfirst.py` on SYNTHETIC data only.

  PYTHONUTF8=1 python -m pytest tools/p42/tests/test_tk985_s1b_exitfirst.py -q

Covered: the decision moment = the END of the bar of the detection second; the engine counterfactual of the ev_cf action on a flat synthetic tape (Δ = (cf - base) / 25, % of the 2 500 $ deposit,
engine class kept, exit earlier than the base exit); a trade without a record is a row «no tape», never a number; the per-part sums (stops / small / wins as separate lines, «without the best trade»,
1 bp off every exit).
"""
import json
import os
import sys

import numpy as np
import pytest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk985"))
sys.path.insert(0, HERE)
import s1b_exitfirst as X  # noqa: E402
import test_tk985_ev as EV  # noqa: E402
import test_tk985_s1b_life as LT  # noqa: E402


@pytest.fixture(autouse=True, scope="module")
def _pandas_shim():
    import pyarrow as pa
    try:
        pa.array([1])
    except Exception:
        pass


def test_decisions_are_the_end_of_the_detection_bar_after_the_entry():
    t = LT.mk("a", ke=150, xe=800, secs=[400, 401, 402])
    d = X.decisions([t, LT.mk("none", ke=150, xe=800)])
    assert len(d) == 1 and d[0]["id"] == "a" and d[0]["s"] == 402 and d[0]["rel"] == 252
    assert d[0]["t_ms"] == (t.b0 + 402 + 1) * 1000 and d[0]["part"] == "2025" and d[0]["clause"] == "print"


def test_cf_rows_engine_result_of_exit_at_the_detection(tmp_path):
    meta, bars = EV.mk(exit_px=EV.XPX)                                                              # base: profit 1 % at the exit
    meta["line"] = "K0N"
    np.savez(tmp_path / f"{meta['id']}.npz", **bars)
    ghost = dict(meta, id="GHOSTUSDT-1", n=0)
    (tmp_path / "meta.jsonl").write_text("\n".join(json.dumps(m) for m in (meta, ghost)) + "\n", encoding="utf-8")
    decs = [dict(id=meta["id"], line="K0N", part="2025", s=1900, t_ms=EV.t_of(1900), rel=100, day="d", clause="print"),
            dict(id="MISSING-0", line="K0N", part="2025", s=1900, t_ms=EV.t_of(1900), rel=100, day="d", clause="print"),
            dict(id="GHOSTUSDT-1", line="K0N", part="2025", s=1900, t_ms=EV.t_of(1900), rel=100, day="d", clause="print")]
    rows = X.cf_rows(decs, str(tmp_path))
    r = rows[0]
    assert r["ok"] and r["changed"] == 1 and r["base_cl"] == meta["cl"] and r["base_pnl"] == pytest.approx(meta["pnl"])
    assert r["dpct"] == pytest.approx((r["cf_pnl"] - r["base_pnl"]) / 25.0)
    assert r["dpct"] < 0 and r["cf_hold"] < r["base_hold"] and r["recon"] < 1e-6                     # the flat tape: the 1 % profit of the base exit is given up, minus fees
    assert [x["ok"] for x in rows[1:]] == [False, False] and all("no tape" in x["why"] for x in rows[1:])


def test_render_sums_lines_by_engine_class_and_without_the_best(tmp_path):
    def row(part, cl, base, cf):
        return dict(ok=True, part=part, id=f"{part}-{cl}-{base}", day="d", rel=10, clause="print", base_cl=cl, base_pnl=base, cf_cl="win", cf_pnl=cf, dpct=(cf - base) / 25.0, base_hold=100.0,
                    cf_hold=50.0, recon=0.0, changed=1)
    rows = [row("2025", "stop", -50.0, -10.0), row("2025", "win", 30.0, 5.0), row("2026>=14.04", "stop", -50.0, -25.0), row("2026>=14.04", "small", -2.0, -3.0),
            dict(ok=False, part="2025", id="X", day="d", rel=1, clause="print", why="no tape / record")]
    txt, js = X.render(rows, str(tmp_path / "o.md"))
    assert js["2025"]["n"] == 2 and js["2025"]["sum_dpct"] == pytest.approx(40 / 25 - 25 / 25)             # +1.6 % (the stop) and -1.0 % (the win)
    assert js["2025"]["without_best"] == pytest.approx(-1.0)                                           # the stop's +1.6 removed
    assert js["2025"]["sum_dpct_slip"] == pytest.approx(js["2025"]["sum_dpct"] - 2 * X.SLIP_PCT)
    assert js["all"]["n"] == 4 and js["2026>=14.04"]["n"] == 2
    assert "| 2025 | 2 | 1 · +1.60 | 0 · +0.00 | 1 · -1.00 |" in txt
    assert "Rows without tape / record: 1" in txt and (tmp_path / "o.md").exists()
