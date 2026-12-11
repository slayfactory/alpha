"""TK-985 stage 1b (a) attack helpers (`s1b_attack.py`): the regime split, the hours a window / history needs, the vendor plan row."""
import datetime as dt
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk985"))
import s1b_attack as A  # noqa: E402

UTC = dt.timezone.utc


def _ms(y, m, d, h=0):
    return int(dt.datetime(y, m, d, h, tzinfo=UTC).timestamp() * 1000)


def test_part_of_splits_2026_at_the_switch_midnight_utc():
    assert A.part_of(dict(period="2025", ent=_ms(2025, 10, 1))) == "2025"
    assert A.part_of(dict(period="2026", ent=_ms(2026, 4, 13, 23))) == "2026<=13.04"
    assert A.part_of(dict(period="2026", ent=_ms(2026, 4, 14, 4))) == "2026>=14.04"
    assert A.part_of(dict(period="2026", ent=_ms(2026, 4, 14, 2))) == "2026<=13.04"      # the switch is 03:32 UTC, not midnight
    assert A.part_of(dict(period="2026", ent=_ms(2026, 1, 2))) == "2026<=13.04"


class _T:
    def __init__(self, b0):
        self.b0 = b0


def test_needed_hours_cover_the_window_and_its_60_s_lookback():
    b0 = int(dt.datetime(2026, 1, 1, 10, 0, tzinfo=UTC).timestamp())        # tape starts 10:00:00
    k = 3600 + 200                                                           # anchor = 11:03:20
    h = list(A.needed_hours(_T(b0), k))
    a = (b0 + k - 300 - 59) // 3600                                          # 10:58:21 -> hour 10
    assert h[0] == a and h[-1] == (b0 + k - 11) // 3600 and len(h) == 2      # 10h and 11h; a window wholly inside one hour gives one hour
    assert len(list(A.needed_hours(_T(b0), 1800))) == 1


def test_vendor_eta_counts_plan_rows_up_to_the_last_missing_hour(tmp_path, monkeypatch):
    plan = tmp_path / "plan.csv"
    hrs = [dt.datetime(2025, 6, 28, 5 + i, tzinfo=UTC) for i in range(5)]
    plan.write_text("kind,hour,symbol\n" + "".join(f"all,{x:%Y-%m-%d %H},\n" for x in hrs))
    vd = tmp_path / "all"
    vd.mkdir()
    (vd / "2025-06-28_05.parquet").write_bytes(b"x")
    monkeypatch.setattr(A, "PLAN", str(plan))
    monkeypatch.setattr(A, "VDIR", str(vd))
    ep = lambda x: int(x.timestamp()) // 3600
    tot, done, upto = A.vendor_eta({ep(hrs[3])})
    assert (tot, done, upto) == (5, 1, 4)
    assert A.vendor_eta(set())[2] == 0
