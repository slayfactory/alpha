"""TK-889: a malformed backfill row (`rt` + fewer than 10 fields, a non-numeric agg id / T) is skipped by `backfill()` — it must not raise after the websocket rows of the
cycle were written (TK-885 verifier nit, `tk855_fwdbot.py`). Needs the `zstd` binary (srv / Sofia).

  python3 -m unittest tools/p42/tk855/test_tk889_fwdbot.py
"""
import io
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tk855_fwdbot as bot  # noqa: E402

DAY, D0 = "2026-12-05", 1_796_428_800_000      # 2026-12-05 00:00 UTC


def rt(sym, agg, t, px="1.5", q="2", maker="1"):
    return "\t".join(["rt", str(t + 900), sym, str(agg), str(t), px, q, str(agg * 10), str(agg * 10), maker]) + "\n"


class Backfill(unittest.TestCase):
    def test_rt_row(self):
        self.assertEqual(bot.rt_row(rt("AAAUSDT", 7, D0 + 5).encode())[3], "7")
        for bad in ("rt\t1\tAAAUSDT\t7\n", "rt\t1\tAAAUSDT\tx\t5\t1\t1\t1\t1\t1\n", "rt\t1\tAAAUSDT\t7\tT\t1\t1\t1\t1\t1\n", "rt\n"):
            self.assertIsNone(bot.rt_row(bad.encode()), bad)

    @unittest.skipUnless(shutil.which("zstd"), "no zstd")
    def test_backfill_skips_malformed(self):
        with tempfile.TemporaryDirectory() as tmp:
            os.makedirs(os.path.join(tmp, DAY))
            rows = [rt("AAAUSDT", 1, D0 + 1000), "rt\t1\tAAAUSDT\t2\n", rt("AAAUSDT", 3, D0 + 3000), "rt\t1\tAAAUSDT\t4\tT\t1\t1\t1\t1\t1\n", rt("BBBUSDT", 5, D0 + 5000),
                    rt("AAAUSDT", 6, D0 + 80_000_000)]      # the last one is ahead of the cut: waits in the state
            raw = os.path.join(tmp, "raw.tsv")
            open(raw, "w").write("".join(rows))
            subprocess.run(["zstd", "-q", "-f", raw, "-o", os.path.join(tmp, DAY, "backfill-0.tsv.zst")], check=True)
            old, bot.COL = bot.COL, tmp
            try:
                outs = {}
                st = {"files": {}, "last": {}}
                n = bot.backfill(DAY, D0 + 60_000, {"AAAUSDT", "BBBUSDT"}, D0, st, lambda s: outs.setdefault(s, io.StringIO()))
            finally:
                bot.COL = old
            self.assertEqual(n, 3)
            self.assertEqual(outs["AAAUSDT"].getvalue().count("\n"), 2)
            self.assertEqual(outs["BBBUSDT"].getvalue().count("\n"), 1)
            self.assertEqual(outs["AAAUSDT"].getvalue().split("\n")[0], f"1,1.5,2,10,10,{D0 + 1000},true")
            fs = st["bf"]["backfill-0.tsv.zst"]
            self.assertEqual(fs["off"], os.path.getsize(raw))      # the whole stream consumed (bad rows too)
            self.assertEqual(len(fs["pend"]), 1)


if __name__ == "__main__":
    unittest.main()
