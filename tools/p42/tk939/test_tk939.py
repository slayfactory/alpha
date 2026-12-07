"""TK-939 forward combo job: the flag computation vs TK-938 on historical trades (srv: TK-930 kept windows), the prereg rule, bot reading, DB.

  cd /data/tk939/code/p42/tk939 && /data/tk939/venv/bin/python -m unittest test_tk939.py
"""
import json
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import fwd  # noqa: E402

RUN = "/data/tk930/run"
FLAGS = "/data/tk935/out/shapes-flags.csv"


@unittest.skipUnless(os.path.exists(f"{RUN}/meta.jsonl") and os.path.exists(FLAGS), "needs srv TK-930 windows")
class FlagsVsTK938(unittest.TestCase):
    """all 32 TK-938 combo hits + 8 sell bursts + 8 bid walls w/o combo + 8 TK-940 A hits (not combo) + 12 C hits: S2 / S7 / S9 / combo / A / C must be equal."""

    def test_exact(self):
        ref = fwd.ref_flags(FLAGS)
        metas = {(m["sym"], int(m["t"])): m for m in map(json.loads, open(f"{RUN}/meta.jsonl")) if m.get("status") == "ok"}
        keys = sorted(k for k in ref if k in metas)
        hits = [k for k in keys if ref[k]["combo"]]
        burst = [k for k in keys if ref[k]["S7"] == 1][::11][:8]
        wall = [k for k in keys if ref[k]["S2"] == 1 and not ref[k]["combo"]][::11][:8]
        a940 = [k for k in keys if ref[k]["A"] and k not in hits][::2][:10]
        c940 = [k for k in keys if ref[k]["C"] and k not in hits + a940][::4][:12]
        pick = hits + burst + wall + a940 + c940
        self.assertEqual(len(hits), 32)
        self.assertGreaterEqual(len(pick), 64)
        bad = []
        for k in pick:
            got = fwd.verify_one((RUN, metas[k]))[1]
            if any(got.get(f) != ref[k][f] for f in ("S2", "S7", "S9", "combo", "A", "C")):
                bad.append((k, ref[k], got))
        self.assertEqual(bad, [])


class Combo(unittest.TestCase):
    def test_collecting(self):
        self.assertEqual(fwd.rule_state(7, -500.0, 7, 100, 0), "collecting 7 of 8 hits")

    def test_rule(self):
        self.assertEqual(fwd.rule_state(8, 0.0, 4, 100, 1), "не работает")          # V = 0
        self.assertEqual(fwd.rule_state(8, -10.0, 2, 100, 12), "работает")          # 25 % ≥ 2 × 12 %
        self.assertEqual(fwd.rule_state(8, -10.0, 2, 100, 13), "не ясно")           # 25 % < 26 %
        self.assertEqual(fwd.rule_state(8, -10.0, 2, 100, 12.5), "работает")        # exactly 2 ×

    def test_flag_none(self):
        import shapes
        orig = shapes.flags
        try:
            for s2, s7, s9, want in ((True, False, True, 1), (None, False, True, 0), (True, None, True, 0), (True, False, None, 0), (True, True, True, 0)):
                shapes.flags = lambda r, q, a=(s2, s7, s9): {fwd.S2N: a[0], fwd.S7N: a[1], fwd.S9N: a[2]}
                self.assertEqual(fwd.combo_flags({})["combo"], want)
        finally:
            shapes.flags = orig

    def test_cut_frozen(self):
        self.assertEqual(fwd.Q["blink_b"], 0.035693822210801675)
        fz = fwd.frozen940()
        self.assertEqual((fz["p60"], fz["cut"]), (0.01911192813958497, 0.4487804878048781))
        self.assertEqual(fwd.rank940("blink", None), 0.0)
        self.assertEqual(fwd.rank940("blink", 1e9), 1.0)


HDR_T = "sym,level,sig_min,entry_min,exit_min,entry_px_e8,kind,takes,gross,fees,funding,net,entry_day,sig_ms,entry_ms,exit_ms\n"
HDR_S = "sym,level,sig_ms,role,px_e8,from_ms,to_ms,reason\n"


class BotAndDB(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.mkdtemp()
        os.makedirs(f"{self.d}/f190c")
        json.dump({"env": {"P42_T0": "2026-11-05"}}, open(f"{self.d}/run-env.json", "w"))
        self.t0 = fwd.day_ms("2026-11-05")

    def write(self, rows):
        with open(f"{self.d}/f190c/short-trades.csv", "w") as f:
            f.write(HDR_T + "".join(f"{s},1,0,0,0,100000000,{k},0,0,0,0,{n},0,{sig},{sig + 4},{sig + 600000}\n" for s, sig, k, n in rows))
        with open(f"{self.d}/f190c/short-setup.csv", "w") as f:
            f.write(HDR_S + "".join(f"{s},1,{sig},level,99000000,0,0,x\n" for s, sig, _, _ in rows))

    def test_read_and_upsert(self):
        a = fwd.day_ms("2026-12-08") - self.t0
        b = fwd.day_ms("2026-12-01") - self.t0
        self.write([("AUSDT", a, "stop", -6.0), ("BUSDT", b, "rt", 1.2), ("CUSDT", a + 5, "forced", 0.3)])
        tr = fwd.read_bot(self.d)
        self.assertEqual(len(tr), 2)                                   # forced dropped
        x = tr[("AUSDT", self.t0 + a)]
        self.assertEqual((x["out"], x["usd"], x["L"], x["E"]), ("stop", -30.0, 0.99, 1.0))
        self.assertEqual(tr[("BUSDT", self.t0 + b)]["out"], "win")
        c = fwd.db(f"{self.d}/t.sqlite")
        fwd.upsert_bot(c, tr, {("BUSDT", self.t0 + b)}, "now")
        fwd.upsert_bot(c, tr, {("BUSDT", self.t0 + b)}, "now2")      # idempotent
        rows = c.execute("select sym, in_rule, in_tk938, status, present from trade order by sym").fetchall()
        self.assertEqual(rows, [("AUSDT", 1, 0, "pending", 1), ("BUSDT", 0, 1, "pending", 1)])
        # outcome refresh + a trade leaving the bot's file
        self.write([("AUSDT", a, "rt", 0.5)])
        fwd.upsert_bot(c, fwd.read_bot(self.d), set(), "now3")
        self.assertEqual(c.execute("select out, usd from trade where sym = 'AUSDT'").fetchone(), ("win", 2.5))
        self.assertEqual(c.execute("select present from trade where sym = 'BUSDT'").fetchone(), (0,))
        # summary counts only ok forward trades
        c.execute("update trade set status = 'ok', S2 = 1, S7 = 0, S9 = 1, combo = 1, A = 0, C = 1 where sym = 'AUSDT'")
        s = fwd.summary(c)
        self.assertEqual((s["n"], s["hits"], s["hit_usd"]), (1, 1, 2.5))
        self.assertEqual((fwd.summary(c, col="A")["hits"], fwd.summary(c, col="C")["hits"]), (0, 1))


class Report(unittest.TestCase):
    def test_highs_longest(self):
        D = fwd.DAYMS
        tr = [(1 * D, 5.0), (3 * D, -10.0), (6 * D, 4.0), (10 * D, 7.0)]   # eq 5, -5, -1, 6 → highs at day 1 and day 10
        hs = fwd.highs(tr, 0)
        self.assertEqual(hs, [1 * D, 10 * D])
        self.assertEqual(fwd.longest(hs, 0, 12 * D), 9.0)                 # day 1 → day 10
        self.assertEqual(fwd.longest(hs, 2 * D, 8 * D), 6.0)              # no high inside: the whole window

    def test_rows(self):
        d = tempfile.mkdtemp()
        c = fwd.db(f"{d}/r.sqlite")
        t = fwd.day_ms("2026-12-08")
        for i, (o, usd, combo) in enumerate((("win", 10.0, 0), ("stop", -30.0, 1), ("loss", -2.0, 0), ("win", 25.0, 0))):
            c.execute("insert into trade(sym, sig_ms, out, usd, combo, A, C, status, present, in_rule, in_tk938) values (?, ?, ?, ?, ?, 0, 0, 'ok', 1, 1, 0)",
                      [f"S{i}", t + i * fwd.DAYMS, o, usd, combo])
        rows = fwd.report_rows(c, "in_rule = 1", t + 10 * fwd.DAYMS)
        base = [r for r in rows if r.startswith("| total | base")][0]
        flag = [r for r in rows if r.startswith("| total | TK-938 flag")][0]
        self.assertIn("| 1 · -30.0 | 1 · -2.0 | 2 · +35.0 | +3.0 | — | 1 |", base)     # highs: +10 only (eq 10, -20, -22, 3)
        self.assertIn("| 0 · +0.0 | 1 · -2.0 | 2 · +35.0 | +33.0 | 1 | 2 |", flag)    # highs: +10, +33


if __name__ == "__main__":
    unittest.main()
