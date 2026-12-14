"""TK-970: tests of the hypothesis bank in the chronicle DB (tools/chron.py: hyp add / import / list / show / set, schema v14, check).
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

ROWS = [
    {"aliases": ["Г-01", "P-12"], "title": "Study approaches to old walls as events: held or broken", "class": "wall", "era": "pre-P-42 Bybit densities",
     "source": "docs/research/hypothesis-pool-2026-09-25.md", "src_date": "2026-09-25", "found_by": "owner", "status": "не работает", "verdict": "TK-100 L-1", "vessel": "none"},
    {"aliases": ["Fable:A1"], "title": "Coin's 3-day rise as a LightGBM feature", "class": "model (ML)", "era": "P-42", "found_by": "Fable 09.12",
     "status": "postponed", "vessel": "wins", "notes": "owner 09.12: «пока это отложим»; Fable top-7 rank 4"},
    {"aliases": ["lever:S1"], "title": "Coin rose 3 days → size ×1.5", "class": "lever", "era": "P-42", "found_by": "TK-881", "status": "candidate", "vessel": "size"},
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
        self.assertEqual(st.hyp_add({"title": "x", "vessel": "none"}), "H-001")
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



class TestVessel(Base):
    """TK-1066 (schema v17): the vessel field on hyp rows and entries, the task link, `known`, `migrate`, the check of new П-42 rows."""

    def setUp(self):
        super().setUp()
        self.st.add_entry(entry("вердикт"), [])   # L-1 exists (ROWS refer to it)

    def err(self, *argv):
        e = io.StringIO()
        with redirect_stderr(e):
            rc, out = self.cli(*argv)
        return rc, out, e.getvalue()

    def old_v16(self, name="v16.sqlite"):
        """A DB as it stood at v16: the schema + steps 3..16, two old rows (a П-42 verdict without a vessel, a П-42 hyp row without one)."""
        db = os.path.join(self.tmp.name, name)
        c = sqlite3.connect(db, isolation_level=None)
        for stmt in chron.split_sql(chron.SCHEMA) + [x for v in sorted(chron.MIGRATE) if v < 17 for x in chron.split_sql(chron.MIGRATE[v])]:
            c.execute(stmt)
        c.execute(chron.FTS_SQL)
        c.execute("INSERT INTO entry(project, kind, title, body, h, created) VALUES ('П-42', 'verdict', 'old', 'text', 'h', '2026-11-20T10:00+04:00')")
        c.execute("INSERT INTO fts(node, title, body) VALUES ('L-1', 'old', 'text')")
        c.execute("INSERT INTO hyp(id, title, era, status, created, updated) VALUES ('H-001', 'old idea', 'P-42', 'не работает', 't', 't')")
        c.execute("PRAGMA user_version=16")
        c.close()
        return db

    def test_vessel_norm(self):
        n = chron.vessel_norm
        self.assertEqual(n("size, stops"), "stops,size")
        self.assertEqual(n("wins wins"), "wins")
        self.assertEqual(n("Small_Minuses"), "small-minuses")
        self.assertIsNone(n("  "))
        self.assertEqual(n("none"), "none")
        for bad in ("none,wins", "stop", "gauge,speed"):
            with self.assertRaises(chron.ChronError):
                n(bad)

    def test_migrate_v16_old_rows_ok_new_rows_need_a_vessel_and_repeat_is_a_noop(self):
        db = self.old_v16()
        conn = chron.connect(db)
        st = chron.Store(conn)
        self.assertEqual(conn.execute("PRAGMA user_version").fetchone()[0], chron.SCHEMA_VERSION)
        self.assertIn("vessel", [x[1] for x in conn.execute("PRAGMA table_info(entry)")])
        self.assertEqual([x[1] for x in conn.execute("PRAGMA table_info(hyp)")][-2:], ["vessel", "task"])
        self.assertEqual(st.check_db(), [])                      # the old rows are no error
        self.assertEqual(dict(conn.execute("SELECT key, value FROM meta WHERE key LIKE 'vessel_after%'").fetchall()), {"vessel_after_entry": "1", "vessel_after_hyp": "1"})
        conn.execute("PRAGMA user_version=16")                   # the step runs again over the finished schema: columns and boundary stay
        conn.close()
        conn = chron.connect(db)
        st = chron.Store(conn)
        self.assertEqual(st.check_db(), [])
        n = st.add_entry({"kind": "verdict", "project": "П-42", "title": "new", "body": "b"}, [])
        h = st.hyp_add({"title": "new idea", "era": "P-42"})
        self.assertEqual(sorted(x.split(":")[0] for x in st.check_db()), sorted([n, h]))
        st.add_entry({"kind": "verdict", "project": "П-42", "title": "corr", "body": "b", "corrects": n, "vessel": "stops,gauge"}, [])
        st.hyp_set(h, {"vessel": "size"})
        self.assertEqual([x.split(":")[0] for x in st.check_db()], [n])
        conn.close()

    def test_check_scope_pre_p42_notes_and_other_kinds(self):
        st = self.st
        st.hyp_add({"title": "old world", "era": "pre-P-42 Bybit densities"})
        st.add_entry({"kind": "note", "project": "П-42", "title": "n", "body": "b"}, [])
        st.add_entry({"kind": "verdict", "project": "G-022", "title": "v", "body": "b"}, [])
        self.assertEqual(st.check_db(), [])
        h = st.hyp_add({"title": "no era is a П-42 idea"})
        self.assertEqual([x.split(":")[0] for x in st.check_db()], [h])

    def test_check_cli_exit_code(self):
        self.st.add_entry({"kind": "verdict", "project": "П-42", "title": "v", "body": "b"}, [])
        rc, out = self.cli("check")
        self.assertEqual(rc, 1)
        self.assertIn("a П-42 verdict entry without a vessel", out)
        rc, _ = self.cli("add", "--title", "v2", "--project", "P-42", "--vessel", "wins,size", "--body", "b")
        self.assertEqual(rc, 0)
        self.assertEqual(self.st.get("L-3")["entry"]["vessel"], "wins,size")
        rc, _, e = self.err("add", "--title", "v3", "--vessel", "speed")
        self.assertEqual(rc, 2)
        self.assertIn("only", e)

    def test_hyp_vessel_and_task_set_list_tsv(self):
        self.st.hyp_import(ROWS)
        rc, _ = self.cli("hyp", "set", "H-003", "--vessel", "wins,stops", "--task", "tk-1066 TK-7")
        self.assertEqual(rc, 0)
        r = self.st.hyp_get("H-003")
        self.assertEqual((r["vessel"], r["task"]), ("stops,wins", "TK-1066 TK-7"))
        self.assertIn(("vessel", "size", "stops,wins"), [(x["field"], x["old"], x["new"]) for x in r["log"]])
        rc, _, e = self.err("hyp", "set", "H-003", "--task", "ticket 5")
        self.assertEqual(rc, 2)
        tsv = os.path.join(self.tmp.name, "v.tsv")
        Path(tsv).write_text("id\tvessel\nH-001\tnone\nH-002\tsize\n", encoding="utf-8")
        rc, _ = self.cli("hyp", "set", "--from", tsv)
        self.assertEqual(rc, 0)
        rc, out = self.cli("hyp", "list", "--vessel", "stops", "--json")
        self.assertEqual([x["id"] for x in json.loads(out)], ["H-003"])
        self.assertEqual(self.st.hyp_get("H-002")["vessel"], "size")

    def test_known_shows_every_status_group_and_the_unassigned_count(self):
        st = self.st
        st.add_entry(entry("v", project="П-42", vessel="stops"), [])
        rows = [("works", "stops", "TK-1 L-1", "go on"), ("candidate", "stops,size", None, "check"), ("unclear", "stops", None, None),
                ("dropped", "stops", "TK-2", "worse by profit, still a stop idea"), ("does not work", "stops", "TK-3", "other sign"),
                ("new", "stops", None, None), ("does not work", "wins", "TK-4", None), ("works", None, None, None)]
        for i, (stt, ves, v, nx) in enumerate(rows):
            st.hyp_add({"title": "idea %d" % i, "status": stt, "vessel": ves, "verdict": v, "next_step": nx, "era": "pre-P-42 Bybit densities"})
        rc, out = self.cli("known", "--vessel", "stops")
        self.assertEqual(rc, 0)
        pos = [out.index(g) for g in ("работает (1)", "кандидат (1)", "не ясно (1)", "dropped (1)", "не работает (1)", "new (1)")]
        self.assertEqual(pos, sorted(pos))
        self.assertIn("worse by profit, still a stop idea", out)
        self.assertIn("TK-3", out)
        self.assertNotIn("idea 6", out)                                 # a wins row
        self.assertIn("entries tagged: L-2", out)
        self.assertTrue(out.rstrip().endswith("unassigned: 1 (hypothesis rows without a vessel, of 8)"))
        rc, out = self.cli("known", "--vessel", "size")
        self.assertIn("кандидат (1)", out)
        self.assertEqual(self.err("known", "--vessel", "stops,size")[0], 2)

    def test_known_columns_era_class_dates_and_unassigned(self):
        """TK-1082: era / class are the stored fields, made = src_date, L-verdict = newest ts of the L-N entries in the verdict; --unassigned lists the rows with no vessel."""
        st = self.st
        st.add_entry(entry("old verdict", ts="2026-10-12T10:00+04:00"), [])      # L-2
        st.add_entry(entry("new verdict", ts="2026-12-06"), [])                  # L-3
        st.hyp_add({"title": "has all", "status": "works", "vessel": "stops", "era": "P-42", "class": "filter", "src_date": "2026-12-03", "verdict": "TK-9 L-2 L-3"})
        st.hyp_add({"title": "bare", "status": "does not work", "vessel": "stops", "verdict": "TK-9"})
        st.hyp_add({"title": "loose a", "status": "dropped", "era": "pre-P-42 Bybit densities", "class": "wall"})
        st.hyp_add({"title": "loose b", "status": "new", "era": "P-42"})
        st.hyp_add({"title": "loose c", "status": "dropped", "verdict": "TK-7"})
        st.c.execute("INSERT INTO entry(kind, title, body, h, created) VALUES ('verdict', 'undated', 'text', 'h', '2026-12-14T10:00+04:00')")   # L-4: an entry whose source has no date (ts NULL)
        st.hyp_add({"title": "loose d", "status": "dropped", "verdict": "L-4"})
        rc, out = self.cli("known", "--vessel", "stops")
        self.assertEqual(rc, 0)
        self.assertIn("era P-42 · class filter · made 2026-12-03 · derived L-verdict 2026-12-06", out)
        self.assertIn("era — · class — · made — · derived L-verdict verdict without L-N", out)   # a bare row: nothing is invented, the empty date says why
        rc, out = self.cli("known", "--vessel", "stops", "--json")
        rows = {r["title"]: r for g in json.loads(out)["groups"].values() for r in g}
        self.assertEqual((rows["has all"]["made"], rows["has all"]["last_verdict"]), ("2026-12-03", "2026-12-06"))
        self.assertEqual((rows["bare"]["made"], rows["bare"]["last_verdict"]), (None, None))
        rc, out = self.cli("known", "--unassigned")
        self.assertEqual(rc, 0)
        self.assertIn("unassigned: 4 hypothesis rows without a vessel, of 6", out)
        self.assertIn("loose a", out)
        self.assertIn("dropped", out)
        self.assertIn("class wall", out)
        self.assertNotIn("has all", out)
        self.assertIn("by status: dropped 3 · new 1", out)
        self.assertIn("by era: — 2 · P-42 1 · pre-P-42 Bybit densities 1", out)
        self.assertIn("derived L-verdict = NOT a stored field", out)             # the legend is on this screen
        self.assertIn("by derived L-verdict: no verdict 2 · L-N without a date 1 · verdict without L-N 1", out)
        self.assertRegex(out, r"loose c .*derived L-verdict verdict without L-N")
        self.assertRegex(out, r"loose d .*derived L-verdict L-N without a date")
        self.assertRegex(out, r"loose a .*derived L-verdict no verdict")
        rc, out = self.cli("known", "--unassigned", "--json")
        self.assertEqual(sorted(r["title"] for r in json.loads(out)["rows"]), ["loose a", "loose b", "loose c", "loose d"])
        for argv in (("known",), ("known", "--vessel", "stops", "--unassigned")):    # exactly one of the two (argparse exits with 2)
            with redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as x:
                self.cli(*argv)
            self.assertEqual(x.exception.code, 2)

    def test_migrate_command_is_idempotent(self):
        for _ in range(2):
            rc, out = self.cli("migrate")
            self.assertEqual(rc, 0)
            self.assertIn("schema v%d" % chron.SCHEMA_VERSION, out)

    def test_slim_backup_keeps_the_boundary(self):
        self.st.add_entry(entry("a"), [])
        dst = os.path.join(self.tmp.name, "slim.sqlite")
        chron.slim_copy(self.db, dst)
        c = chron.connect(dst)
        self.assertEqual(c.execute("SELECT value FROM meta WHERE key='vessel_after_entry'").fetchone()[0], "0")
        c.close()


if __name__ == "__main__":
    unittest.main()
