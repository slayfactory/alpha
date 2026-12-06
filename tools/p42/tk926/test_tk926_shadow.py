"""TK-926 shadow job (В-262): rule state, closed-trade reading, shadow detection, $ and the idempotent DB write. No engine.

  python -m unittest tools/p42/tk926/test_tk926_shadow.py
"""
import os
import sqlite3
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import shadow as sh  # noqa: E402

T0 = sh.day_ms("2026-11-05")
CUT = sh.day_ms("2026-12-09")
RF = sh.day_ms(sh.RULE_FROM)
HDR = "sym,level,sig_min,entry_min,exit_min,entry_px_e8,kind,takes,gross,fees,funding,net,entry_day,sig_ms,entry_ms,exit_ms\n"


def tr(sym, sig_abs, kind, net, hold=600_000):
    s = sig_abs - T0
    return f"{sym},1,0,0,0,1,{kind},0,0,0,0,{net},0,{s},{s + 4},{s + hold}\n"


class Rule(unittest.TestCase):
    def test_collecting(self):
        self.assertEqual(sh.rule_state(59, 500.0, 0, 100, 10), "collecting 59 of 60")

    def test_switch(self):
        self.assertTrue(sh.rule_state(60, 10.0, 6, 100, 10).startswith("switch"))      # 10 % ≤ 10 %
        self.assertEqual(sh.rule_state(60, 10.0, 7, 100, 10), "keep current base")      # Σ > 0 but stops 11,7 % > 10 %

    def test_keep_k5n(self):
        self.assertEqual(sh.rule_state(60, -1.0, 9, 100, 10), "keep K5N")               # 15 % ≥ 1,5 × 10 %
        self.assertEqual(sh.rule_state(60, -1.0, 8, 100, 10), "keep current base")      # 13,3 % < 15 %
        self.assertEqual(sh.rule_state(60, 0.0, 30, 100, 10), "keep current base")      # Σ = 0: neither branch


class Build(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.mkdtemp()
        a, b, c, e = RF + 3_600_000, RF + 7_200_000, RF - 3_600_000, CUT - 60_000
        open(f"{self.d}/k0.csv", "w").write(HDR + tr("AUSDT", a, "stop", -6.5) + tr("BUSDT", b, "trail", 3.0) + tr("CUSDT", c, "rt", 1.0)
                                            + tr("DUSDT", e, "rt", 0.5) + tr("EUSDT", a, "forced", 0.1))
        open(f"{self.d}/k5.csv", "w").write(HDR + tr("BUSDT", b, "trail", 3.0) + tr("XUSDT", b, "rt", -0.2))
        open(f"{self.d}/ftab.csv", "w").write("sym,sig_ms,n60,nc24,h3,s0004,h3n,m3,s1,zm\n"
                                              f"AUSDT,{a - T0},300,4800,1,0,1,0,0,1\nBUSDT,{b - T0},100,4800,0,0,0,0,0,1\nCUSDT,{c - T0},400,4800,1,0,1,0,0,1\n")

    def test_rows(self):
        k0 = sh.read_trades(f"{self.d}/k0.csv", T0, CUT)
        k5 = sh.read_trades(f"{self.d}/k5.csv", T0, CUT)
        self.assertEqual([x["sym"] for x in k0], ["AUSDT", "BUSDT", "CUSDT"])          # forced and exit ≥ cut dropped
        rows, added = sh.build(k0, k5, sh.read_ftab(f"{self.d}/ftab.csv", T0), RF)
        by = {r["sym"]: r for r in rows}
        self.assertEqual((by["AUSDT"]["shadow"], by["BUSDT"]["shadow"], by["CUSDT"]["shadow"]), (1, 0, 1))
        self.assertEqual((by["AUSDT"]["in_rule"], by["CUSDT"]["in_rule"]), (1, 0))        # C is before RULE_FROM
        self.assertAlmostEqual(by["AUSDT"]["usd"], -32.5)
        self.assertAlmostEqual(by["AUSDT"]["heat"], 1.5)
        self.assertEqual([x["sym"] for x in added], ["XUSDT"])
        t = sh.totals(rows, k5, RF)
        self.assertEqual((t["shadow_n"], t["shadow_stops"], t["unflag_n"], t["unflag_stops"], t["shadow_h3_not1"]), (1, 1, 2, 0, 0))
        self.assertAlmostEqual(t["shadow_sum"], -32.5)
        self.assertEqual(t["state"], "collecting 1 of 60")
        self.assertEqual(sh.gate_bot(k5, k5), (2, 0))
        self.assertEqual(sh.gate_bot(k5, k5[:1]), (1, 1))

    def test_store_idempotent(self):
        k0 = sh.read_trades(f"{self.d}/k0.csv", T0, CUT)
        k5 = sh.read_trades(f"{self.d}/k5.csv", T0, CUT)
        rows, _ = sh.build(k0, k5, sh.read_ftab(f"{self.d}/ftab.csv", T0), RF)
        rec = dict(sh.totals(rows, k5, RF), run_day="2026-12-08", cut_ms=CUT, bin="b", bin_md5="m", k0n_n=3, k5n_n=2, added_n=1, gate_bot_n=2,
                   gate_bot_diff=0, created="x")
        db = f"{self.d}/t.sqlite"
        sh.store(db, "2026-12-08", rows, rec)
        sh.store(db, "2026-12-08", rows, rec)
        con = sqlite3.connect(db)
        self.assertEqual(con.execute("SELECT count(*) FROM shadow_trade").fetchone()[0], 3)
        self.assertEqual(con.execute("SELECT count(*) FROM shadow_latest WHERE shadow = 1 AND in_rule = 1").fetchone()[0], 1)
        self.assertEqual(con.execute("SELECT shadow_n, state FROM shadow_run").fetchall(), [(1, "collecting 1 of 60")])
        self.assertIsNone(con.execute("SELECT h3 FROM shadow_trade WHERE sym = 'DUSDT'").fetchone())


class Tree(unittest.TestCase):
    def test_link_tree_closed_days_only(self):
        d = tempfile.mkdtemp()
        bot, root = f"{d}/bot", f"{d}/root"
        for kind, names in (("aggtrades", ["AUSDT-aggTrades-2026-12-07.zip", "AUSDT-aggTrades-2026-12-08.csv", "AUSDT-aggTrades-2026-12-09.csv"]),
                            ("klines", ["2026-12-08.csv", "2026-12-09.csv", "funding.csv"])):
            os.makedirs(f"{bot}/tree/{kind}/AUSDT")
            for n in names:
                open(f"{bot}/tree/{kind}/AUSDT/{n}", "w").write("x")
        old = (sh.BOT, sh.ROOT)
        sh.BOT, sh.ROOT = bot, root
        try:
            self.assertEqual(sh.link_tree("2026-12-09"), 4)
        finally:
            sh.BOT, sh.ROOT = old
        self.assertEqual(sorted(os.listdir(f"{root}/tree/aggtrades/AUSDT")), ["AUSDT-aggTrades-2026-12-07.zip", "AUSDT-aggTrades-2026-12-08.csv"])
        self.assertEqual(sorted(os.listdir(f"{root}/tree/klines/AUSDT")), ["2026-12-08.csv", "funding.csv"])


if __name__ == "__main__":
    unittest.main()
