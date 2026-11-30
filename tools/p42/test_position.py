"""TK-802 (В-238): позиция 1 500 $ = маржа 500 $ × плечо 3 — единственный источник position.py; номинал движка = NOTIONAL_U; компаундинг от депозита 500 $;
отчёты tk800 / tk799 читают net движка × 3; страница получает те же числа (tk593_page.py → window.P42_POS)."""
import json
import os
import re
import sys

import pytest

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "tk800"))
import position as P  # noqa: E402
import tk684_metrics as M  # noqa: E402


def test_position_numbers():
    assert P.POS_USD == 1500.0 and P.MARGIN_USD == 500.0 and P.LEVERAGE == 3 and P.SCALE == 3.0
    assert P.usd(10.0) == 30.0 and P.pct(50.0) == 10.0
    assert P.usd(1.0) / P.MARGIN_USD == pytest.approx(1.0 / P.MARGIN_ENGINE_USD)      # % от маржи одинаков в $ движка и $ позиции


def test_engine_notional_matches_trade_rs():
    src = open(os.path.join(REPO, "src", "breakout", "trade.rs"), encoding="utf-8").read()
    m = re.search(r"pub const NOTIONAL_U: [^=]+= ([^;]+);", src)
    assert int(m.group(1).replace("_", "")) / 1e6 == P.ENGINE_USD


def test_compound_from_500_deposit():
    # сутки +150 $ на 1 500 $ (= +30 % счёта 500 $), затем −75 $ на позицию при счёте 500 $ (−15 %): 500 × 1,3 × 0,85 = 552,5
    assert P.compound([150.0, -75.0]) == pytest.approx([650.0, 552.5])
    assert P.compound_pct([150.0, -75.0]) == pytest.approx(10.5)
    assert P.compound_pct([]) == 0.0


def test_metrics_margin_is_500():
    assert M.MARGIN == P.MARGIN_USD and M.STAKE == P.ENGINE_USD
    m = M.metrics([0, 2], [30.0, -60.0], ndays=3)
    assert m["dd"] == 60.0 and m["ddp"] == pytest.approx(12.0)


def test_tk800_report_reads_net_times_3(tmp_path, monkeypatch):
    import tk800_run as R
    import datetime
    s = R.stats([{"day": datetime.date(2026, 10, 1), "net": P.usd(10.0), "kind": "tp", "key": 1},
                 {"day": datetime.date(2026, 10, 2), "net": P.usd(-5.0), "kind": "stop", "key": 2}], "2026-10-01", "2026-10-02")
    assert s["sum"] == pytest.approx(15.0) and s["pct"] == pytest.approx(3.0)
    assert s["comp"] == pytest.approx(((1 + 30 / 500) * (1 - 15 / 500) - 1) * 100)


def test_page_gets_position(tmp_path):
    """tk593_page.py вшивает position.page() вместо метки /*__POS__*/null шаблона."""
    tpl = open(os.path.join(HERE, "tk593_template.html"), encoding="utf-8").read()
    assert tpl.count("/*__POS__*/null") == 1 and "const MARGIN = POS.margin" in tpl
    pg = P.page()
    assert json.loads(json.dumps(pg)) == {"pos": 1500.0, "margin": 500.0, "lev": 3, "engine": 500.0, "scale": 3.0, "label": P.LABEL}
