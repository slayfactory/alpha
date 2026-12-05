"""TK-848 (PS-1146): the forward observation of TK-803 carries four lines — base, r2, f190, f225. Variants file, the effect of the filter on R2 trades, the R2 counter, sqlite."""
import csv
import datetime
import json
import os
import sqlite3
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
import tk803_fwd as F  # noqa: E402

D = datetime.date
R2_L567 = "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240"   # L-567 verbatim (variants.txt of TK-803)
T0 = "2026-11-05"
DAY0 = 20 * 86_400_000   # 25.11 = T0 + 20 days


def test_variants_are_exactly_r2_plus_nc24():
    v = dict(F.VARIANTS)
    assert [lab for lab, _ in F.VARIANTS] == ["base", "r2", "f190", "f225"]
    assert v["base"] == "" and v["r2"] == R2_L567
    assert v["f190"] == R2_L567 + " nc24=190000" and v["f225"] == R2_L567 + " nc24=225000"
    assert F.FILTER_LINES == ("f190", "f225") and F.READ_N == 60


def row(sym, entry_min, kind="rt", net=1.0, takes=0, dur_min=10):
    e = DAY0 + entry_min * 60_000
    return {"day": D(2026, 11, 25), "sym": sym, "entry_ms": e, "exit_ms": e + dur_min * 60_000, "entry": "25.11 00:00", "exit": "25.11 00:10", "kind": kind,
            "takes": takes, "usd": net * F.POS_K, "net": net}


def test_effect_removed_new_changed():
    r2 = [row("AAA", 10, "stop", -10.0), row("BBB", 20, "rt", 2.0), row("CCC", 30, "rt", 1.0)]
    line = [row("BBB", 20, "rt", 2.0), row("CCC", 30, "stop", -5.0), row("DDD", 40, "rt", 3.0)]
    e = F.effect(r2, line)
    assert [t["sym"] for t in e["removed"]] == ["AAA"]
    assert [t["sym"] for t in e["new"]] == ["DDD"]
    assert [(x["sym"], y["kind"]) for x, y in e["changed"]] == [("CCC", "stop")]
    a = F.agg(e["removed"])
    assert (a["n"], a["stops"], a["usd1"], a["usd3"], a["stops_usd1"]) == (1, 1, -10.0, -30.0, -10.0)
    # Σ(line) − Σ(R2) = Σ new + Δ changed − Σ removed
    d = F.agg(line)["usd1"] - F.agg(r2)["usd1"]
    assert abs(d - (3.0 + (-5.0 - 1.0) - (-10.0))) < 1e-9


def test_effect_identical_lines_is_empty():
    r2 = [row("AAA", 10), row("BBB", 20, "stop", -4.0)]
    e = F.effect(r2, list(r2))
    assert e == {"removed": [], "new": [], "changed": []}


def test_digest_counter_and_table():
    r2 = [row("AAA", 10, "stop", -10.0), row("BBB", 20, "rt", 2.0)]
    tr = {"base": [], "r2": r2, "f190": [row("BBB", 20, "rt", 2.0)], "f225": list(r2)}
    text = "\n".join(F.digest(tr, D(2026, 11, 25), D(2026, 12, 2)))
    assert "R2 forward trades so far: **2 / 60**" in text and "no verdict before" in text
    assert "(8)" in text                                      # 25.11 … 02.12 — 8 days
    assert "| r2 | 2 | -8.00 | -24.00 | 1 | -10.00 |" in text
    assert "| f190 | 1 | +2.00 | +6.00 | 0 | +0.00 |" in text
    assert "| f190 | 1 / -10.00 / 1 | 0 / +0.00 / 0 | 0 / +0.00 | +10.00 |" in text
    assert "| f225 | 0 / +0.00 / 0 | 0 / +0.00 / 0 | 0 / +0.00 | +0.00 |" in text


def make_window(tmp, rows_by_line):
    """Fake window: out/run.json + out/w/<line>/short-trades.csv (columns the report reads)."""
    out = tmp / "out"
    (out / "w").mkdir(parents=True)
    json.dump({"t0": T0, "real": "/x/alpha-nc24.deadbeef", "md5": "d" * 32, "graph_md5": "g" * 32, "symbols": 3}, open(out / "run.json", "w"))
    for lab, _ in F.VARIANTS:
        d = out / "w" / lab
        d.mkdir()
        with open(d / "short-trades.csv", "w", newline="") as fh:
            w = csv.writer(fh)
            w.writerow(["sym", "entry_ms", "exit_ms", "kind", "takes", "net"])
            for t in rows_by_line.get(lab, []):
                w.writerow([t["sym"], t["entry_ms"], t["exit_ms"], t["kind"], t["takes"], t["net"]])
    return out


def test_report_end_to_end_and_sqlite(tmp_path):
    r2 = [row("AAA", 10, "stop", -10.0), row("BBB", 20, "rt", 2.0)]
    win = tmp_path / "w"
    win.mkdir()
    make_window(win, {"base": [row("BBB", 20, "rt", 2.0)], "r2": r2, "f190": [row("BBB", 20, "rt", 2.0), row("DDD", 40, "rt", 3.0)], "f225": list(r2)})
    db = str(tmp_path / "t.sqlite")
    F.cmd_report(str(win), "2026-11-25", "2026-11-26", db)
    text = (win / "out" / "report.md").read_text(encoding="utf-8")
    assert text.startswith("# ") and "R2 forward trades so far: **2 / 60**" in text
    for lab in ("base", "r2", "f190", "f225"):
        assert f"## {lab} — по суткам" in text and f"## {lab} — сделки" in text
    assert "## f190 — R2 trades removed" in text and "## f190 — new trades on freed levels" in text and "DDD" in text
    con = sqlite3.connect(db)
    assert {r[0] for r in con.execute("select cand from tk803_tot")} == {"base", "r2", "f190", "f225"}
    n, rem_n, rem_stops, new_n, r2_n, read_n = con.execute("select n, rem_n, rem_stops, new_n, r2_n, read_n from tk803_line where cand='f190'").fetchone()
    assert (n, rem_n, rem_stops, new_n, r2_n, read_n) == (2, 1, 1, 1, 2, 60)
    # the same day again replaces the rows (one command per day, repeatable)
    F.cmd_report(str(win), "2026-11-25", "2026-11-26", db)
    assert con.execute("select count(*) from tk803_tot").fetchone()[0] == 4 and con.execute("select count(*) from tk803_line").fetchone()[0] == 4
    # a longer window adds rows beside the old ones (history of hi stays)
    F.cmd_report(str(win), "2026-11-25", "2026-11-27", db)
    assert con.execute("select count(*) from tk803_tot").fetchone()[0] == 8


def test_digest_fits_in_automation_head():
    """tk803_fwd_auto.py sends the first 1800 characters of report-latest.md to the coordinator: the counter and both tables must be inside."""
    r2 = [row("S%d" % i, 10 + i, "stop" if i % 7 == 0 else "rt", -3.0 if i % 7 == 0 else 1.0) for i in range(60)]
    tr = {"base": r2[:30], "r2": r2, "f190": r2[:50], "f225": r2[:45] + [row("N1", 999)]}
    head = "\n".join(F.digest(tr, D(2026, 11, 25), D(2027, 1, 20)))
    assert len(head) < 1500
