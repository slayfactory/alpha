"""TK-974: tests of the feature map in the chronicle DB (tools/chron.py: map import / list / show / runs, schema v15, check, the site page /chron/f/).
Run: python tools/tests/test_chron_fmap.py. The DB is in a temporary folder."""
import io
import json
import os
import sqlite3
import sys
import unittest
from contextlib import redirect_stderr
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_chron import Base, chron  # noqa: E402

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.modules.setdefault("chron", chron)
import chron_site  # noqa: E402


def row(hyp, **kw):
    r = {"hyp": hyp, "item": "e 0,25 on K5N", "kind": "engine pair", "claim": "кандидат", "cell": "ИП", "cell_check": "both years +, critic PASS",
         "source": "/data/tk960/b1/run/c5n → /data/tk960/b3/run/k5n_e25", "paid_gain": "1", "paid_pay": "23", "paid": "+$ стопы → −$ мелкие минусы",
         "sep": "нетто одинаково", "y25_months": 12, "y25_n0": 450, "y25_n1": 425, "y25_st_n": -14, "y25_st_usd": 475.2, "y25_sm_n": 15, "y25_sm_usd": -136.0,
         "y25_sz_usd": -24.0, "y25_w_n": -26, "y25_w_usd": -20.0, "y25_usd": 295.0, "y25_pct0": 0.39, "y25_pct": 0.33, "y25_lift": 1, "y25_weak": 12, "y25_dpp": 0.3,
         "y26_months": 11, "y26_n0": 333, "y26_pct": 0.08}
    r.update(kw)
    return r


class TestFmap(Base):
    def setUp(self):
        super().setUp()
        self.st.hyp_import([{"title": "Shallower first lot e 0,25", "era": "P-42", "status": "кандидат", "aliases": ["TK-851"]},
                            {"title": "Skip when OI falls", "era": "P-42", "status": "не ясно", "aliases": ["lever:OI down"]}])

    def jfile(self, payload):
        p = os.path.join(self.tmp.name, "map.json")
        Path(p).write_text(json.dumps(payload, ensure_ascii=False), encoding="utf-8")
        return p

    def payload(self):
        return {"note": "TK-974 test", "src": "tools/p42/tk974", "rows": [row("H-001"), row("TK-851", main=0, item="e 0,25 on K0N", cell="ИП"),
                                                                        row("lever:OI down", item=None, kind="none", claim="не ясно", cell="не проверено",
                                                                            note="no stored pair", y25_months=None, y26_months=None)],
                "concl": [{"kind": "gain→payment", "text": "1 → 2: 3 rows"}, {"kind": "reopen", "text": "none"}]}

    def test_import_list_show_and_append_only(self):
        rc, out = self.cli("map", "import", self.jfile(self.payload()), "--dry-run")
        self.assertIn("(dry run)", out)
        self.assertEqual(self.st.c.execute("SELECT count(*) FROM fmap").fetchone()[0], 0)
        rc, out = self.cli("map", "import", self.jfile(self.payload()))
        self.assertEqual(rc, 0)
        self.assertIn("run 1, rows 3, conclusions 2", out)
        res = self.st.fmap_list()
        self.assertEqual([r["hyp"] for r in res["rows"]], ["H-001", "H-001", "H-002"])   # aliases resolved to bank ids
        self.assertEqual(res["rows"][0]["title"], "Shallower first lot e 0,25")
        self.assertEqual(len(self.st.fmap_list({"main": True})["rows"]), 2)
        self.assertEqual(len(self.st.fmap_list({"cell": "не проверено"})["rows"]), 1)
        self.assertEqual(len(self.st.fmap_list({"q": "k0n"})["rows"]), 1)
        rc, out = self.cli("map", "show", "TK-851")
        self.assertIn("2025: 1 -14·+475", out)
        self.assertIn("2026: 1 +0·+0", out)
        rc, out = self.cli("map", "list", "--concl")
        self.assertIn("ИП 2", out)
        self.assertIn("[gain→payment] 1 → 2: 3 rows", out)
        for sql in ("UPDATE fmap SET cell='ЛП'", "DELETE FROM fmap", "DELETE FROM fmap_run", "UPDATE fmap_concl SET text='x'"):
            with self.assertRaises(sqlite3.DatabaseError):
                self.st.c.execute(sql)
        self.cli("map", "import", self.jfile(self.payload()))
        self.assertEqual(self.st.fmap_list()["run"], 2)                          # a new load is a new run; the latest is shown
        self.assertEqual(len(self.st.fmap_list({"run": 1})["rows"]), 3)
        self.assertEqual(self.st.check_db(), [])

    def test_bad_input_writes_nothing(self):
        for bad in ({"rows": [row("H-001", cell="TP")]}, {"rows": [row("H-001", claim="works")]}, {"rows": [row("H-999")]},
                    {"rows": [row("H-001", extra=1)]}, {"rows": [row("H-001")], "concl": [{"kind": "x", "text": "y"}]}, {"rows": []}):
            with self.assertRaises(chron.ChronError):
                self.st.fmap_import(bad)
        self.assertEqual(self.st.c.execute("SELECT count(*) FROM fmap_run").fetchone()[0], 0)
        e = io.StringIO()
        with redirect_stderr(e):
            rc, _ = self.cli("map", "import", self.jfile({"rows": [row("H-001", cell="TP")]}))
        self.assertEqual(rc, 2)

    def test_migration_v14_to_v15(self):
        db = os.path.join(self.tmp.name, "old.sqlite")
        conn = chron.connect(db)
        for sql in ("DROP TABLE fmap_concl", "DROP TABLE fmap", "DROP TABLE fmap_run", "PRAGMA user_version=14"):
            conn.execute(sql)
        conn.close()
        conn = chron.connect(db)
        self.assertEqual(conn.execute("PRAGMA user_version").fetchone()[0], chron.SCHEMA_VERSION)
        st = chron.Store(conn)
        self.assertEqual(st.fmap_list()["rows"], [])
        self.assertEqual(st.check_db(), [])
        conn.close()

    def test_site_page(self):
        site = chron_site.Site(self.db, self.tmp.name)
        site.store = lambda: self.st   # one connection: Windows cannot delete the temporary DB while a page connection is open
        self.assertIn("ещё не загружена", site.fmap_page({}))
        self.st.fmap_import(self.payload())
        page = site.fmap_page({})
        self.assertIn("Карта признаков", page)
        self.assertIn("Что чем оплачено", page)
        self.assertIn("+$ стопы → −$ мелкие минусы", page)
        self.assertIn("475 $", page)
        self.assertIn('rowspan="2"', page)
        self.assertIn("no stored pair", page)
        self.assertEqual(site.fmap_page({"cell": ["ЛО"]}).count('class="y0"'), 0)
        self.assertIn("/chron/f/", site.hyp_page({}))   # nav link


if __name__ == "__main__":
    unittest.main()
