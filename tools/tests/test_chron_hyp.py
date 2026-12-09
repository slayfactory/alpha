"""TK-970: tests of the hypothesis bank in the chronicle DB (tools/chron.py: hyp add / import / list / show / set, schema v14, check, the site list /chron/h/).
Run: python tools/tests/test_chron_hyp.py. The DB is in a temporary folder."""
import io
import json
import os
import sqlite3
import sys
import unittest
from contextlib import redirect_stderr
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_chron import Base, chron, entry  # noqa: E402

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.modules.setdefault("chron", chron)
import chron_site  # noqa: E402

ROWS = [
    {"aliases": ["Г-01", "P-12"], "title": "Study approaches to old walls as events: held or broken", "class": "wall", "era": "pre-P-42 Bybit densities",
     "source": "docs/research/hypothesis-pool-2026-09-25.md", "src_date": "2026-09-25", "found_by": "owner", "status": "не работает", "verdict": "TK-100 L-1"},
    {"aliases": ["Fable:A1"], "title": "Coin's 3-day rise as a LightGBM feature", "class": "model (ML)", "era": "P-42", "found_by": "Fable 09.12",
     "status": "postponed", "notes": "owner 09.12: «пока это отложим»; Fable top-7 rank 4"},
    {"aliases": ["lever:S1"], "title": "Coin rose 3 days → size ×1.5", "class": "lever", "era": "P-42", "found_by": "TK-881", "status": "candidate"},
]


class TestHyp(Base):
    def setUp(self):
        super().setUp()
        self.st.add_entry(entry("вердикт"), [])   # L-1 exists

    def err(self, *argv):
        e = io.StringIO()
        with redirect_stderr(e):
            rc, out = self.cli(*argv)
        return rc, out, e.getvalue()

    def jfile(self, rows, name="rows.json"):
        p = os.path.join(self.tmp.name, name)
        Path(p).write_text(json.dumps(rows, ensure_ascii=False), encoding="utf-8")
        return p

    def test_migration_v13_to_v14(self):
        db = os.path.join(self.tmp.name, "old.sqlite")
        conn = chron.connect(db)
        for sql in ("DROP TABLE fmap_month", "DROP TABLE fmap_concl", "DROP TABLE fmap", "DROP TABLE fmap_run",   # v15 (TK-974) is re-applied after v14
                    "DROP TABLE hyp_log", "DROP TABLE hyp_alias", "DROP TABLE hyp", "PRAGMA user_version=13"):
            conn.execute(sql)
        conn.close()
        conn = chron.connect(db)
        self.assertEqual(conn.execute("PRAGMA user_version").fetchone()[0], chron.SCHEMA_VERSION)
        st = chron.Store(conn)
        self.assertEqual(st.hyp_add({"title": "x"}), "H-001")
        self.assertEqual(st.check_db(), [])
        conn.close()

    def test_import_ids_aliases_repeat_and_dry_run(self):
        p = self.jfile(ROWS)
        rc, out, _ = self.err("hyp", "import", p, "--dry-run")
        self.assertEqual(rc, 0)
        self.assertIn("new 3", out)
        self.assertEqual(self.st.c.execute("SELECT count(*) FROM hyp").fetchone()[0], 0)
        rc, out = self.cli("hyp", "import", p)
        self.assertIn("new 3, already in the bank 0", out)
        rc, out = self.cli("hyp", "import", p)
        self.assertIn("new 0, already in the bank 3", out)
        self.assertEqual([r["id"] for r in self.st.hyp_list()], ["H-001", "H-002", "H-003"])
        self.assertEqual(self.st.hyp_resolve("P-12"), "H-001")
        self.assertEqual(self.st.hyp_resolve("Fable:A1"), "H-002")
        self.assertEqual(self.st.hyp_get("lever:S1")["status"], "кандидат")   # English synonym → the stored Russian status
        self.st.hyp_set("lever:S1", {"status": "в работе"})
        self.assertEqual(self.st.hyp_get("H-003")["status"], "in work")
        self.assertEqual(self.st.check_db(), [])

    def test_bad_input_writes_nothing(self):
        bad = [dict(ROWS[0]), dict(ROWS[1], status="maybe")]
        with self.assertRaises(chron.ChronError):
            self.st.hyp_import(bad)
        with self.assertRaises(chron.ChronError):
            self.st.hyp_import([dict(ROWS[0], verdict="L-99")])          # a missing chronicle entry
        with self.assertRaises(chron.ChronError):
            self.st.hyp_import([dict(ROWS[0], aliases=["H-007"])])        # an old H id must be prefixed
        with self.assertRaises(chron.ChronError):
            self.st.hyp_import([dict(ROWS[0], title="two\nlines")])
        self.assertEqual(self.st.c.execute("SELECT count(*) FROM hyp").fetchone()[0], 0)
        self.st.hyp_import(ROWS[:2])
        with self.assertRaises(chron.ChronError):   # aliases of two different rows in one new row
            self.st.hyp_import([{"title": "x", "aliases": ["Г-01", "Fable:A1"]}])

    def test_add_show_list_filters(self):
        rc, out = self.cli("hyp", "add", "--title", "Limit exit at the level instead of a taker exit", "--class", "exit", "--era", "P-42",
                           "--found-by", "coordinator", "--alias", "plan1205:H1", "--verdict", "TK-817, L-1")
        self.assertEqual((rc, out.strip()), (0, "H-001"))
        self.assertEqual(self.st.hyp_get("H-001")["verdict"], "TK-817 L-1")
        self.assertEqual(self.st.hyp_get("H-001")["status"], "new")
        rc, out, e = self.err("hyp", "add", "--title", "again", "--alias", "plan1205:H1")
        self.assertEqual(rc, 2)
        self.assertIn("already in the bank", e)
        self.st.hyp_import(ROWS)
        rc, out = self.cli("hyp", "list", "--status", "postponed")
        self.assertIn("Fable:A1", out)
        self.assertNotIn("H-001", out)
        rc, out = self.cli("hyp", "list", "--era", "P-42", "--found-by", "Fable 09.12")
        self.assertIn("— 1 rows: postponed 1", out)
        rc, out = self.cli("hyp", "list", "ОТЛОЖИМ")   # text search: case-insensitive, notes too
        self.assertIn("H-003", out)
        rc, out = self.cli("hyp", "list", "--class", "lever", "--json")
        self.assertEqual([r["id"] for r in json.loads(out)], ["H-004"])
        rc, out = self.cli("hyp", "show", "Г-01")
        self.assertIn("H-002 · Study approaches", out)
        self.assertIn("Г-01 · P-12", out)
        rc, out = self.cli("hyp", "stats")
        self.assertIn("hypotheses 4:", out)

    def test_set_logs_changes_and_rows_are_never_deleted(self):
        self.st.hyp_import(ROWS)
        rc, out = self.cli("hyp", "set", "Fable:A1", "--fable-reval", "weak: by construction", "--next", "LightGBM batch")
        self.assertEqual(rc, 0)
        self.assertIn("H-002: next_step, fable_reval", out)
        rc, out = self.cli("hyp", "set", "H-002", "--fable-reval", "weak: by construction")   # no change — no log row
        self.assertIn("changed 0", out)
        log = self.st.hyp_get("H-002")["log"]
        self.assertEqual([x["field"] for x in log], ["created", "alias", "next_step", "fable_reval"])
        with self.assertRaises(sqlite3.DatabaseError):
            self.st.c.execute("DELETE FROM hyp WHERE id='H-002'")
        with self.assertRaises(sqlite3.DatabaseError):
            self.st.c.execute("UPDATE hyp_log SET new='x'")
        with self.assertRaises(sqlite3.DatabaseError):
            self.st.c.execute("DELETE FROM hyp_log")
        rc, out, e = self.err("hyp", "set", "H-002", "--status", "maybe")
        self.assertEqual(rc, 2)
        rc, out, e = self.err("hyp", "set", "H-404", "--status", "new")
        self.assertIn("no hypothesis H-404", e)

    def test_dedupe_move_alias_and_superseded(self):
        self.st.hyp_import(ROWS)
        rc, out = self.cli("hyp", "set", "H-003", "--move-alias", "Fable:A1", "--alias", "TK-881")
        self.assertEqual(rc, 0)
        self.cli("hyp", "set", "H-002", "--status", "superseded", "--notes", "folded into H-003")
        self.assertEqual(self.st.hyp_resolve("Fable:A1"), "H-003")
        self.assertEqual(self.st.hyp_resolve("TK-881"), "H-003")
        self.assertEqual(self.st.hyp_get("H-002")["status"], "superseded")
        self.assertEqual(self.st.check_db(), [])

    def test_set_from_tsv_batch_all_or_nothing(self):
        self.st.hyp_import(ROWS)
        tsv = os.path.join(self.tmp.name, "reval.tsv")
        Path(tsv).write_text("id\tfable_reval\tstatus\taliases\nГ-01\tconfirmed dead\t\tX-03\nFable:A1\tnovel\t\t\n", encoding="utf-8")
        rc, out = self.cli("hyp", "set", "--from", tsv)
        self.assertEqual(rc, 0)
        self.assertIn("rows 2, changed 2", out)
        self.assertEqual(self.st.hyp_get("X-03")["fable_reval"], "confirmed dead")
        self.assertEqual(self.st.hyp_get("H-001")["status"], "не работает")   # an empty cell — no change
        Path(tsv).write_text("id\tfable_reval\nH-001\tchanged\nH-999\tx\n", encoding="utf-8")
        rc, out, e = self.err("hyp", "set", "--from", tsv)
        self.assertEqual(rc, 2)
        self.assertEqual(self.st.hyp_get("H-001")["fable_reval"], "confirmed dead")   # the broken batch wrote nothing
        Path(tsv).write_text("id\tcolour\nH-001\tred\n", encoding="utf-8")
        rc, out, e = self.err("hyp", "set", "--from", tsv)
        self.assertIn("unknown column colour", e)

    def test_check_finds_a_broken_ref(self):
        self.st.hyp_import(ROWS)
        self.st.c.execute("UPDATE hyp SET verdict='L-77' WHERE id='H-001'")   # bypassing the API
        self.assertIn("hypothesis H-001: verdict refers to missing L-77", self.st.check_db())

    def test_site_list_view(self):
        self.st.hyp_import(ROWS)
        site = chron_site.Site(self.db, self.tmp.name)
        page = site.hyp_page({})
        for x in ("Гипотезы", "H-001", "H-003", "Fable:A1", "/chron/e/1", "/chron/n/TK-100", "любой статус", "postponed</a> <b>1</b>"):
            self.assertIn(x, page)
        page = site.hyp_page({"status": ["postponed"]})
        self.assertIn("H-002", page)
        self.assertNotIn('id="H-001"', page)
        page = site.hyp_page({"era": ["pre-P-42 Bybit densities"], "found_by": ["owner"]})
        self.assertIn('id="H-001"', page)
        self.assertIn("1 строк", page)
        self.assertIn("Fable", site.hyp_page({"q": ["fable:a1"]}))


if __name__ == "__main__":
    unittest.main()
