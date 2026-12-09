"""TK-962 shadow job: variants, key metrics, months, DB, gate. No engine (srv / Linux: the TK-926 helpers import fcntl).

  cd tools/p42/tk962 && python3 -m unittest test_tk962_shadow.py
"""
import io
import contextlib
import math
import os
import sqlite3
import sys
import tempfile
import unittest

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import shadow962 as sh  # noqa: E402

s926 = sh.s926
D = 86_400_000
H = 3_600_000
LO = s926.day_ms(sh.LO)
HI = LO + 10 * D


def t(day, sig_h, kind, usd, sym="AUSDT"):
    """a trade: signal on LO + `day` at hour sig_h, exit 2 h later; usd = net x 5."""
    s = LO + day * D + sig_h * H
    return dict(sym=sym, sig_ms=s, entry_ms=s + 1000, exit_ms=s + 2 * H, kind=kind, net=usd / 5, usd=usd)


class Variants(unittest.TestCase):
    def test_only_e_differs(self):
        a, b = sh.VARIANTS["g30"].split(), sh.VARIANTS["s25"].split()
        self.assertEqual([x for x in a if x not in b], ["e=0.3"])
        self.assertEqual([x for x in b if x not in a], ["e=0.25"])
        self.assertIn("fa=h3n", a)                                         # K5N = overheated OR night, on both

    def test_gate_line_is_the_bot_variant(self):
        self.assertEqual(sh.VARIANTS["g30"], s926.VARIANTS["k5n"])         # TK-926's K5N = the bot's f190c variant string

    def test_start_is_bot_forward_start(self):
        self.assertEqual(sh.LO, "2026-11-25")


class Metrics(unittest.TestCase):
    def setUp(self):
        # exit order: w +10, stop -30 | small -2, small -3, w +5 | stop -30, stop -30 | w +50
        self.tr = [t(0, 1, "trail", 10), t(0, 5, "stop", -30), t(1, 1, "rt", -2), t(1, 3, "rt", -3), t(1, 5, "trail", 5),
                   t(2, 1, "stop", -30, "BUSDT"), t(2, 5, "stop", -30, "CUSDT"), t(3, 1, "trail", 50)]
        self.rows = sh.line_rows(self.tr, LO, HI)
        self.iv = sh.stretches([(x, p) for x, p, _ in self.rows], LO, HI)
        self.m = sh.metrics(self.rows, self.iv, LO, HI)

    def test_classes(self):
        self.assertEqual((sh.klass("stop", -1), sh.klass("rt", -1), sh.klass("trail", 2), sh.klass("rt", 0.0)), ("stop", "small", "win", "small"))

    def test_counts_and_money(self):
        m = self.m
        self.assertEqual((m["n"], m["wn"], m["mn"], m["sn"], m["smn"]), (8, 3, 5, 3, 2))
        self.assertAlmostEqual(m["st"], -90)
        self.assertAlmostEqual(m["sm"], -5)
        self.assertAlmostEqual(m["w"], 65)
        self.assertAlmostEqual(m["tot"], -30)
        self.assertAlmostEqual(m["wr"], 37.5)

    def test_runs(self):
        self.assertEqual(self.m["ss"], 2)                                  # stops in a row: stop, small, small, win, stop, stop -> 2
        self.assertEqual(self.m["ms"], 3)                                  # minuses in a row: stop, small, small -> 3

    def test_rr(self):
        self.assertAlmostEqual(self.m["rr"], (65 / 3) / (95 / 5))

    def test_peak_gap(self):
        # the only new high is the first trade (+10 at LO + 3 h); the line then never gets back: the stretch runs to HI
        self.assertAlmostEqual(self.m["gap"], (HI - (LO + 3 * H)) / D)
        self.assertEqual(self.iv[0], (LO, LO + 3 * H))

    def test_gap_with_new_high(self):
        tr = [t(0, 1, "trail", 10), t(1, 1, "stop", -30), t(5, 1, "trail", 60)]          # new high at day 5 + 3 h
        rows = sh.line_rows(tr, LO, HI)
        iv = sh.stretches([(x, p) for x, p, _ in rows], LO, HI)
        m = sh.metrics(rows, iv, LO, HI)
        self.assertAlmostEqual(m["gap"], 5.0)                              # day 0 + 3 h -> day 5 + 3 h

    def test_sharpe(self):
        dp = np.zeros(10)
        for x, p, _ in self.rows:
            dp[int((x - LO) // D)] += p
        self.assertAlmostEqual(self.m["sh"], dp.mean() / dp.std(ddof=1) * math.sqrt(365))

    def test_empty(self):
        m = sh.metrics([], [(LO, HI)], LO, HI)
        self.assertEqual((m["n"], m["wr"], m["sh"], m["ss"], m["ms"]), (0, 0.0, 0.0, 0, 0))
        self.assertTrue(math.isnan(m["rr"]))

    def test_rows_filter(self):
        old = t(-1, 1, "stop", -30)                                        # signal before LO: not counted
        late = dict(t(9, 23, "trail", 5), exit_ms=HI + H)                  # exits after the cut: not counted
        self.assertEqual(len(sh.line_rows(self.tr + [old, late], LO, HI)), 8)


class Months(unittest.TestCase):
    def test_bounds(self):
        mb = sh.month_bounds(LO, HI)
        self.assertEqual([m[0] for m in mb], ["2026-11", "2026-12"])
        self.assertEqual(mb[0][1:], (LO, s926.day_ms("2026-12-01")))
        self.assertEqual(mb[1][1:], (s926.day_ms("2026-12-01"), HI))

    def test_year_end(self):
        lo, hi = s926.day_ms("2026-12-20"), s926.day_ms("2027-01-05")
        self.assertEqual([m[0] for m in sh.month_bounds(lo, hi)], ["2026-12", "2027-01"])

    def test_report_split_by_month_and_total(self):
        bot = [t(0, 1, "stop", -30), t(8, 1, "trail", 20)]                  # 25.11 and 03.12
        sha = [t(8, 1, "trail", 20)]
        rows = sh.report({"bot": bot, "shadow": sha}, LO, HI)
        by = {(lab, name): m for lab, name, m in rows}
        self.assertEqual((by[("2026-11", "bot")]["sn"], by[("2026-11", "shadow")]["n"]), (1, 0))
        self.assertEqual((by[("2026-12", "bot")]["n"], by[("2026-12", "shadow")]["n"]), (1, 1))
        self.assertAlmostEqual(by[("total", "bot")]["tot"], -10)
        self.assertEqual([r[0] for r in rows], ["2026-11", "2026-11", "2026-12", "2026-12", "total", "total"])
        self.assertIn("| total | shadow |", sh.fmt(rows))


class Gate(unittest.TestCase):
    """the gate: shadow with e 0,30 == the bot's trades exactly (keys, exit, kind, net)."""

    def test_equal_and_different(self):
        a = [dict(sym="A", sig_ms=1, exit_ms=5, kind="stop", net=-6.0), dict(sym="B", sig_ms=2, exit_ms=6, kind="rt", net=0.1)]
        self.assertEqual(s926.gate_bot(a, [dict(x) for x in a]), (2, 0))
        b = [dict(a[0]), dict(a[1], net=0.2)]
        self.assertEqual(s926.gate_bot(a, b), (2, 1))                       # a value differs
        self.assertEqual(s926.gate_bot(a, a[:1]), (1, 1))                   # a trade missing in the bot

    def test_overlap(self):
        a = [t(0, 1, "stop", -30), t(1, 1, "rt", -2)]
        b = [t(1, 1, "rt", -2), t(2, 1, "trail", 9, "XUSDT")]
        self.assertEqual(sh.overlap(a, b), (1, 1))


class Db(unittest.TestCase):
    def setUp(self):
        self.db = os.path.join(tempfile.mkdtemp(), "t.sqlite")
        self.bot = [t(0, 1, "stop", -30), t(1, 1, "trail", 10)]
        self.sha = [t(1, 1, "trail", 10)]

    def rec(self, day="2026-12-04", gd=0):
        return dict(run_day=day, cut_ms=HI, bin="/x/bin", bin_md5="a" * 32, g30_n=2, s25_n=1, gate_bot_n=2, gate_bot_diff=gd, only_bot=1, only_shadow=0, created="x")

    def test_idempotent(self):
        for _ in range(2):
            sh.store(self.db, "2026-12-04", {"bot": self.bot, "shadow": self.sha}, self.rec())
        con = sqlite3.connect(self.db)
        self.assertEqual(con.execute("select count(*) from trade").fetchone()[0], 3)
        self.assertEqual(con.execute("select count(*) from run").fetchone()[0], 1)
        self.assertEqual(con.execute("select usd from trade where line='bot' and kind='stop'").fetchone()[0], -30)

    def test_status_prints_gate_and_table(self):
        sh.store(self.db, "2026-12-04", {"bot": self.bot, "shadow": self.sha}, self.rec())
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            sh.status(self.db)
        out = buf.getvalue()
        self.assertIn("GATE e 0,30 vs bot f190c: 0 of 2 differ (PASS)", out)
        self.assertIn("| 2026-11 | bot |", out)
        self.assertIn("| total | shadow |", out)

    def test_status_shows_gate_fail(self):
        sh.store(self.db, "2026-12-04", {"bot": self.bot, "shadow": self.sha}, self.rec(gd=3))
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            sh.status(self.db)
        self.assertIn("3 of 2 differ (FAIL)", buf.getvalue())


if __name__ == "__main__":
    unittest.main()
