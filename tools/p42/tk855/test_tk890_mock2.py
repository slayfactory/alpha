"""TK-890: the МПП / МПУ cache of `tk855_mock2.py` is valid only for the aggTrades tape it was computed from (collector `.csv` of a day replaced by the archive zip).

  python3 -m unittest tools/p42/tk855/test_tk890_mock2.py
"""
import os
import sys
import tempfile
import unittest
import zipfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tk855_mock2 as m  # noqa: E402

D0 = 1_796_428_800_000      # 2026-12-05 00:00 UTC
DAY = m.day_of(D0)
ROW1, ROW2 = "1,1.0,1,1,1,1000,true\n", "2,1.1,1,2,2,2000,true\n"


class TapeFp(unittest.TestCase):
    def test_csv_replaced_by_zip_changes_fp_and_invalidates(self):
        with tempfile.TemporaryDirectory() as tree:
            d = os.path.join(tree, "tree", "aggtrades", "AAAUSDT")
            os.makedirs(d)
            base = os.path.join(d, f"AAAUSDT-aggTrades-{DAY}")
            self.assertEqual(m.tape_fp(tree, "AAAUSDT", D0 + 1000, D0 + 5000), "-")
            open(base + ".csv", "w").write(ROW1)
            fp_csv = m.tape_fp(tree, "AAAUSDT", D0 + 1000, D0 + 5000)
            self.assertEqual(fp_csv, "c")
            ext = {"AAAUSDT|1": [0.0, -31.55, fp_csv]}
            self.assertEqual(m.ext_get(ext, "AAAUSDT|1", fp_csv), [0.0, -31.55])
            with zipfile.ZipFile(base + ".zip", "w") as z:      # the archive replaces the collector's day
                z.writestr(f"AAAUSDT-aggTrades-{DAY}.csv", ROW1 + ROW2)
            fp_zip = m.tape_fp(tree, "AAAUSDT", D0 + 1000, D0 + 5000)
            self.assertNotEqual(fp_zip, fp_csv)
            self.assertIsNone(m.ext_get(ext, "AAAUSDT|1", fp_zip))

    def test_old_entry_without_fp_is_stale(self):
        self.assertIsNone(m.ext_get({"A|1": [0.0, -1.0]}, "A|1", "z10"))
        self.assertIsNone(m.ext_get({}, "A|1", "z10"))

    def test_trade_over_midnight_covers_both_days(self):
        with tempfile.TemporaryDirectory() as tree:
            self.assertEqual(m.tape_fp(tree, "AAAUSDT", D0 + 86_400_000 - 1000, D0 + 86_400_000 + 1000), "-,-")


if __name__ == "__main__":
    unittest.main()
