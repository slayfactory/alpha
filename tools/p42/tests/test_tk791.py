"""TK-791: «Сделки» считают wc с суток `lo` (25.09), а не с первых зачётных суток окна (03.10) — `tk736_an.read_cell(…, lo)`."""
import csv
import datetime
import os
import sys

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, HERE)
import tk736_an as A  # noqa: E402

COLS = ["sym", "kind", "entry_px_e8", "gross", "fees", "funding", "net", "sig_ms", "entry_ms", "exit_ms", "level", "sig_min", "entry_min", "exit_min"]
T0 = datetime.datetime(2026, 9, 1, tzinfo=datetime.timezone.utc)
MS = 86_400_000


def _day(iso):
    return int((datetime.datetime.fromisoformat(iso).replace(tzinfo=datetime.timezone.utc) - T0).total_seconds() * 1000) + 3_600_000   # 01:00 UTC суток


def _write(path, days):
    with open(path, "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        w.writerow(COLS)
        for i, d in enumerate(days):
            ms = _day(d)
            w.writerow(["S%d" % i, "take", 100_000_000, 1.0, 0.1, 0.0, 0.9, ms - 60_000, ms, ms + 60_000, 1, 10, 11, 12])


DAYS = ["2026-09-24", "2026-09-25", "2026-10-02", "2026-10-03", "2026-11-13", "2026-11-14"]


def test_default_window_starts_at_first_scoring_day(tmp_path):
    p = tmp_path / "t.csv"
    _write(p, DAYS)
    a = A.read_cell(str(p), int(T0.timestamp() * 1000), "wc")
    assert list(a["sym"]) == ["S3", "S4"]                                   # 03.10 и 13.11: окно wc 03.10–13.11


def test_lo_extends_window_back_to_25_09(tmp_path):
    p = tmp_path / "t.csv"
    _write(p, DAYS)
    a = A.read_cell(str(p), int(T0.timestamp() * 1000), "wc", "2026-09-25")
    assert list(a["sym"]) == ["S1", "S2", "S3", "S4"]                       # с 25.09 по 13.11; 24.09 и 14.11 (окно n1) не берутся
    assert list(a["row"]) == [1, 2, 3, 4]                                   # номера строк файла — для колонок vstop


def test_lo_after_window_start_does_not_cut(tmp_path):
    p = tmp_path / "t.csv"
    _write(p, DAYS)
    a = A.read_cell(str(p), int(T0.timestamp() * 1000), "wc", "2026-11-01")
    assert list(a["sym"]) == ["S3", "S4"]                                   # lo позже начала окна не действует (отбор по суткам — в review_rows)
