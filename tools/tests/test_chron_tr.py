"""TK-838 / В-249: tests of the translations stored beside the chronicle originals (tools/chron.py: tr_put, show / find / protocol show, tr export / import, check).
Run: python tools/tests/test_chron_tr.py. The DB is in a temporary folder; the originals are never changed."""
import gc
import io
import json
import os
import sqlite3
import sys
import unittest
from contextlib import redirect_stderr
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_chron import PROTO, Base, chron, entry  # noqa: E402


def row_of(st, node):
    o = st.tr_orig(node)
    return {"node": node, "lang": "en", "orig_sha": chron.tr_sha(o)}


class TestTranslations(Base):
    def make(self):
        n = self.st.add_entry(entry("Вердикт по уровню", body="Слов владельца: «делаем быстро».\nПрошло 1 113,24 $ за 12 сделок, α = 0,05.\n", hypothesis="уровень держит"), [])
        self.st.new_protocol("P-90-test", "Тест")
        d = self.st.add_psec({"protocol": "P-90", "body": "## 1. Вопрос\nчто делаем\n"}, [])
        p = self.st.add_psec({"protocol": "P-90", "body": "## 2. Правило вердикта\nα = 0,05 до счёта\n", "prereg": True}, [])
        return n, d, p

    def put(self, node, **f):
        r = row_of(self.st, node)
        r.update(f)
        return self.st.tr_put([r], "tester")

    def test_migration_v12_to_v13_and_append_only(self):
        db = os.path.join(self.tmp.name, "old.sqlite")
        conn = chron.connect(db)
        for sql in ("DROP TABLE fmap_month", "DROP TABLE fmap_concl", "DROP TABLE fmap", "DROP TABLE fmap_run",   # v15 / v16 (TK-974) are re-applied after v14
                    "DROP TABLE hyp_log", "DROP TABLE hyp_alias", "DROP TABLE hyp",   # v14 (TK-970) is re-applied after v13
                    "DROP VIEW tr_cur", "DROP TABLE fts_tr", "DROP TABLE tr", "PRAGMA user_version=12"):
            conn.execute(sql)
        conn.close()
        conn = chron.connect(db)
        self.assertEqual(conn.execute("PRAGMA user_version").fetchone()[0], chron.SCHEMA_VERSION)
        self.assertEqual(conn.execute("SELECT count(*) FROM tr").fetchone()[0], 0)
        conn.close()
        n, d, p = self.make()
        self.put(n, title="Verdict on the level", body="Owner's words: «делаем быстро».\nPassed 1 113,24 $ in 12 trades, α = 0,05.\n", hypothesis="the level holds")
        for sql in ("UPDATE tr SET body='x'", "DELETE FROM tr"):
            with self.assertRaises(sqlite3.DatabaseError):
                self.st.c.execute(sql)

    def test_put_show_default_and_orig_and_originals_untouched(self):
        n, d, p = self.make()
        before = [tuple(r) for r in self.st.c.execute("SELECT * FROM entry")] + [tuple(r) for r in self.st.c.execute("SELECT * FROM psec")]
        self.put(n, title="Verdict on the level", body="Owner's words: «делаем быстро».\nPassed 1 113,24 $ in 12 trades, α = 0,05.\n", hypothesis="the level holds")
        self.put(p, title="2. Verdict rule", body="## 2. Verdict rule\nα = 0,05 before the run\n")   # a section written before the run: the translation is added, the row stays
        after = [tuple(r) for r in self.st.c.execute("SELECT * FROM entry")] + [tuple(r) for r in self.st.c.execute("SELECT * FROM psec")]
        self.assertEqual(before, after)
        rc, out = self.cli("show", n)
        self.assertIn("Passed 1 113,24 $ in 12 trades", out)
        self.assertIn("[translated from the original", out)
        self.assertIn("the level holds", out)
        self.assertNotIn("Прошло", out)
        rc, out = self.cli("show", n, "--orig")
        self.assertIn("Прошло 1 113,24 $ за 12 сделок", out)
        self.assertNotIn("[translated", out)
        rc, out = self.cli("show", p)
        self.assertIn("Verdict rule", out)
        rc, out = self.cli("show", p, "--orig")
        self.assertIn("Правило вердикта", out)
        self.assertEqual(self.st.get(n, tr=False)["tr"] if "tr" in self.st.get(n, tr=False) else None, None)
        self.assertEqual(self.st.check_db(), [])

    def test_put_refuses_changed_original_and_missing_field(self):
        n, d, p = self.make()
        r = row_of(self.st, d)
        self.st.edit_psec(d, "## 1. Вопрос\nчто делаем иначе\n")   # the draft changed after the export
        res = self.st.tr_put([dict(r, title="1. Question", body="## 1. Question\nwhat we do\n")], "t")
        self.assertEqual((res["new"], len(res["refused"])), (0, 1))
        self.assertIn("original changed", res["refused"][0][1])
        res = self.st.tr_put([dict(row_of(self.st, n), title="x", body="y")], "t")   # the hypothesis of the original has no translation
        self.assertIn("hypothesis", res["refused"][0][1])
        res = self.st.tr_put([{"node": "L-999", "lang": "en", "title": "x", "body": "y", "orig_sha": "0"}], "t")
        self.assertIn("no such node", res["refused"][0][1])
        self.assertEqual(self.st.tr_stats()["entries"]["translated"], 0)

    def test_stale_translation_found_by_check(self):
        n, d, p = self.make()
        self.put(d, title="1. Question", body="## 1. Question\nwhat we do\n")
        self.assertEqual(self.st.check_db(), [])
        self.st.edit_psec(d, "## 1. Вопрос\nчто делаем иначе\n")
        issues = self.st.check_db()
        self.assertTrue(any("original changed" in i for i in issues), issues)
        self.assertEqual(self.st.tr_stats()["sections"]["stale"], 1)
        self.assertEqual(self.st.get(d)["tr"]["stale"], 1)

    def test_find_searches_both_and_lists_once(self):
        n, d, p = self.make()
        self.put(n, title="Verdict on the level", body="Owner's words: «делаем быстро».\nPassed 1 113,24 $ in 12 trades, α = 0,05.\n", hypothesis="the level holds")
        self.assertEqual(self.st.search("passed trades", kinds=("L",)), [n])
        self.assertEqual(self.st.search("прошло сделок", kinds=("L",)), [n])
        self.assertEqual(self.st.search("level", kinds=("L",)).count(n), 1)
        rc, out = self.cli("find", "passed")
        self.assertIn("Verdict on the level [translated]", out)
        rc, out = self.cli("find", "passed", "--orig")
        self.assertIn("Вердикт по уровню", out)

    def test_protocol_show_translated_marked_and_orig_unchanged(self):
        n, d, p = self.make()
        plain = self.st.protocol_text("P-90")["text"]
        self.put(d, title="1. Question", body="## 1. Question\nwhat we do\n")
        tr = self.st.protocol_text("P-90")
        self.assertEqual(tr["translated_sections"], 1)
        self.assertIn("<!-- translated from the original: PS-%s" % d[3:], tr["text"])
        self.assertIn("## 1. Question", tr["text"])
        self.assertIn("## 2. Правило вердикта", tr["text"])   # the section without a translation stays Russian
        self.assertEqual(self.st.protocol_text("P-90", tr=False)["text"], plain)

    def test_export_md_unchanged_by_translations(self):
        root = Path(self.tmp.name)
        (root / "docs" / "research").mkdir(parents=True)
        (root / "docs" / "research" / "P-90-test.md").write_text(PROTO, encoding="utf-8", newline="\n")
        self.st.import_docs(chron.build_docs(root, ["docs/research/P-90-test.md"], [], None), [])
        before = self.st.reconstruct("docs/research/P-90-test.md")
        sec = self.st.c.execute("SELECT id, heading, body FROM psec WHERE protocol='P-90-test' ORDER BY id LIMIT 1 OFFSET 1").fetchone()
        self.put("PS-%d" % sec["id"], title="T", body="translated body\n")
        self.assertEqual(self.st.reconstruct("docs/research/P-90-test.md"), before)
        self.assertEqual(before, PROTO)
        self.assertEqual(self.st.check_db(), [])

    def test_tr_check(self):
        src = "Слов владельца: «делаем быстро».\nПрошло 1 113,24 $ за 12 сделок, см. TK-838 и `tools/chron.py`.\n"
        good = "Owner's words: «делаем быстро».\nPassed 1 113,24 $ in 12 trades, see TK-838 and `tools/chron.py`.\n"
        self.assertEqual(chron.tr_check(src, good), [])
        self.assertTrue(any("numbers" in x for x in chron.tr_check(src, good.replace("1 113,24", "1113.24"))))   # the number changes its notation
        self.assertTrue(any("numbers" in x for x in chron.tr_check(src, good.replace("12 trades", "13 trades"))))
        self.assertTrue(any("quote lost" in x for x in chron.tr_check(src, good.replace("«делаем быстро»", "«do it fast»"))))
        self.assertTrue(any("ids" in x for x in chron.tr_check(src, good.replace("TK-838", "TK-839"))))
        self.assertTrue(any("Russian left" in x for x in chron.tr_check(src, good.replace("Passed", "Прошло"))))
        self.assertTrue(any("structure" in x for x in chron.tr_check("# Заголовок\nтекст\n", "Heading\ntext\n")))
        lab = "Варианты В0…В4 и `p=1`: в режиме Э200.\n"
        self.assertEqual(chron.tr_check(lab, "Variants В0…В4 and `p=1`: in mode Э200.\n"), [])   # a label the original writes stays
        self.assertTrue(chron.tr_check(lab, "Variants В0…В4 and `p=1`: в mode Э200.\n"))              # a plain Russian word does not

    def test_cli_export_import_roundtrip(self):
        n, d, p = self.make()
        out = os.path.join(self.tmp.name, "tr")
        rc, o = self.cli("tr", "export", "--out", out, "--nodes", "%s,%s" % (n, p))
        self.assertEqual(rc, 0)
        man = json.loads(Path(out, "manifest.json").read_text(encoding="utf-8"))["nodes"]
        self.assertEqual(sorted(man), sorted([n, p]))
        self.assertEqual(Path(out, "ru", "%s.body.txt" % p).read_text(encoding="utf-8"), "## 2. Правило вердикта\nα = 0,05 до счёта\n")
        en = Path(out, "en")
        en.mkdir()
        (en / ("%s.title.txt" % n)).write_text("Verdict on the level", encoding="utf-8")
        (en / ("%s.hypothesis.txt" % n)).write_text("the level holds", encoding="utf-8")
        (en / ("%s.body.txt" % n)).write_text("Owner's words: «делаем быстро».\nPassed 1 113,24 $ in 12 trades, α = 0,05.\n", encoding="utf-8")
        (en / ("%s.title.txt" % p)).write_text("2. Verdict rule", encoding="utf-8")
        (en / ("%s.body.txt" % p)).write_text("## 2. Verdict rule\nα = 0,5 before the run\n", encoding="utf-8")   # the number changed: refused
        buf = io.StringIO()
        with redirect_stderr(buf):
            rc, o = self.cli("tr", "import", out)
        self.assertEqual(rc, 1)
        self.assertIn("REFUSED %s" % p, o)
        self.assertIn("import: new 1", o)
        (en / ("%s.body.txt" % p)).write_text("## 2. Verdict rule\nα = 0,05 before the run\n", encoding="utf-8")
        rc, o = self.cli("tr", "import", out)
        self.assertEqual(rc, 0, o)
        self.assertIn("new 1, same 1", o)
        rc, o = self.cli("tr", "stats")
        self.assertIn("100 %", o)
        # a changed original after the export: the store refuses (the sha differs)
        self.st.add_psec({"protocol": "P-90", "body": "## 3. Draft\none\n"}, [])
        rc, o = self.cli("tr", "export", "--out", os.path.join(self.tmp.name, "tr2"), "--missing")
        self.assertEqual(rc, 0)
        self.assertEqual(self.st.check_db(), [])

    def test_english_forms_of_labels(self):
        self.assertEqual(chron.verdict_norm("Does not work"), "не работает")
        self.assertEqual(chron.verdict_norm("unclear"), "не ясно")
        self.assertEqual(chron.verdict_norm("работает"), "работает")
        n = self.st.add_entry(entry("t", verdict="works", kind="verdict"), [])
        self.assertEqual(self.st.get(n)["entry"]["verdict"], "работает")
        self.assertEqual(self.st.query({"verdict": "works"})["total"], 1)
        rc, out = self.cli("add", "--title", "English title", "--verdict", "descriptive", "--body", "text")
        self.assertEqual(rc, 0)
        self.assertEqual(chron.parse_sections("Entry, Execution and costs; Вход"), ["Вход", "Исполнение и издержки", "Вход"])
        self.assertEqual(chron.entry_kind("Pre-registration of the run"), "prereg")
        self.assertEqual(chron.entry_kind("Freeze of the engine"), "freeze")
        self.assertEqual(chron.entry_kind("Amendment to 13.28"), "amend")
        self.assertEqual(chron.entry_kind("Verdict on the level"), "verdict")
        self.assertEqual(chron.entry_kind("ПРЕДРЕГИСТРАЦИЯ запуска"), "prereg")
        self.assertEqual(chron.section_meta("2. Verdict rule", "x")["kind"], "verdict_rule")
        self.assertEqual(chron.section_meta("3. Gates", "x")["kind"], "gates")
        self.assertEqual(chron.section_meta("1. Правило вердикта", "x")["kind"], "verdict_rule")
        self.assertEqual(chron.section_meta("4. Data and universe", "x")["kind"], "data")
        self.assertEqual(chron.section_meta("5. Details", "written before the run")["prereg"], 1)

    def test_site_shows_translation_by_default_and_original_on_request(self):
        import chron_site
        n, d, p = self.make()
        self.put(n, title="Verdict on the level", body="Owner's words: «делаем быстро».\nPassed 1 113,24 $ in 12 trades, α = 0,05.\n", hypothesis="the level holds")
        self.put(p, title="2. Verdict rule", body="## 2. Verdict rule\nα = 0,05 before the run\n")
        site = chron_site.Site(self.db, None)
        page = site.entry(int(n[2:]))
        self.assertIn("Passed 1 113,24 $ in 12 trades", page)
        self.assertIn("translated from the original", page)
        self.assertNotIn("Прошло 1 113,24", page)
        page = site.entry(int(n[2:]), orig=True)
        self.assertIn("Прошло 1 113,24 $ за 12 сделок", page)
        self.assertIn("show the English translation", page)
        self.assertIn("Verdict rule", site.section(int(p[3:])))
        self.assertIn("Правило вердикта", site.section(int(p[3:]), orig=True))
        self.assertIn("Verdict on the level", site.index({"q": ["passed"]}))
        self.assertIn("Вердикт по уровню", site.index({"q": ["passed"], "orig": ["1"]}))
        self.assertIn("translated from the original", site.protocol("P-90-test"))
        self.assertNotIn("translated from the original", site.protocol("P-90-test", orig=True))
        gc.collect()   # the site opens a connection per page; on Windows the DB file stays locked until it is collected

    # ── the fixes after the verifier's verdict (TK-838)
    def test_russian_headings_keep_the_kind_master_derived(self):
        # headings / titles of the live DB whose derived kind the English keys changed (found by the verifier); master gave «other» / «step» for all ten
        ten = {"PS-239": "Таблица клеток для WF (источник — как П-15 §4: `verdicts.jsonl` «принято» + `run_id` + канонический хеш; выгрузку с хешами делает Инженер в `P-16-scope.json` до счёта)",
               "PS-336": "P-26 — G-016: чистый пересчёт «схождение Gate-фьюча к DEX» (TK-386)",
               "PS-351": "П-28 · TK-394 шаг 2 — двуногий арбитраж Gate ↔ Bybit, два режима (протокол до счёта)",
               "PS-363": "П-29 · TK-401 — отклик Gate на своп DEX по событиям (замена метода TK-392; протокол до счёта, черновик Исследователя 25.10 23:00)",
               "PS-373": "П-30 · TK-409 — DEX↔Gate фьюч по событиям: переделка схождения (TK-386/388) и «ёршика» (TK-385) (черновик Исследователя 26.10; протокол до счёта, Судье)",
               "PS-385": "П-31 · TK-410 — карта связи DEX↔Gate: порог реакции, схождение, кто к кому, деньги, «улетел — догоняет» (черновик Исследователя 26.10; протокол до счёта, Судье)",
               "PS-739": "10a. Результат (20.11.2026, после PASS критика на `2bf80404e`; юнит `tk642-pnl` один раз; отчёт `docs/findings/p42-owner-rules-recheck-2026-11-20.md`)",
               "PS-769": "TK-414 протокол признаков стакана Gate фьючерсов для точек 1/4 (до счёта, 27.10)",
               "PS-802": "0. Что найдено разведкой (числа — `tools/sancho_posts_parse.py`, `data/sancho-posts.csv`, gitignored)"}
        for node, heading in ten.items():
            self.assertEqual(chron.section_meta(heading, "")["kind"], "other", node)
        self.assertEqual(chron.entry_kind("TK-735: реализации мест счёта этапа outcomes (Холм, (v), нет-границы, метрики, DSR) — до присвоения исходов"), "step")   # L-531

    def test_english_keys_only_without_cyrillic_and_on_word_boundaries(self):
        self.assertEqual(chron.section_meta("Gateway notes", "")["kind"], "other")          # «gate» inside a word
        self.assertEqual(chron.section_meta("Metadata", "")["kind"], "other")               # «data» inside a word
        self.assertEqual(chron.section_meta("3. Gate", "")["kind"], "gates")
        self.assertEqual(chron.section_meta("3. Gate ↔ futures", "")["kind"], "gates")      # an English heading: the English keys apply
        self.assertEqual(chron.section_meta("3. Gate ↔ фьюч", "")["kind"], "other")         # a Russian word in the heading: they do not
        self.assertEqual(chron.entry_kind("Resulting plan"), "step")
        self.assertEqual(chron.entry_kind("Outcomes of the run"), "result")
        self.assertEqual(chron.entry_kind("Outcomes: итог"), "result")                       # the Russian key still works for a Cyrillic title
        self.assertEqual(chron.entry_kind("Этап outcomes"), "step")
        # a negated key is not the kind (L-676, PS-1144 of the live DB)
        self.assertEqual(chron.entry_kind("TK-846: pipeline gates — plant PASS, shuffled (b) PASS, shuffled (a') FAIL 5/5; no verdict read"), "step")
        self.assertEqual(chron.entry_kind("Reading, not a verdict"), "step")
        self.assertEqual(chron.entry_kind("The verdict: works"), "verdict")
        h = "TK-846: ruling after the failed (a′) shuffled gate (post hoc, not a pre-registration)"
        self.assertEqual((chron.section_meta(h, "x")["kind"], chron.section_meta(h, "x")["prereg"]), ("amendment", 0))
        self.assertEqual(chron.section_meta("No gate here", "x")["kind"], "other")

    def test_stale_translation_is_never_shown_unmarked(self):
        import chron_site
        n, d, p = self.make()
        self.put(d, title="1. Question", body="## 1. Question\nwhat we do\n")
        self.put(n, title="Verdict on the level", body="Owner's words: «делаем быстро».\nPassed 1 113,24 $ in 12 trades, α = 0,05.\n", hypothesis="the level holds")
        self.assertIn("Question", self.st.label(d))
        self.assertEqual(self.st.query({})["rows"][0]["title_en"], "Verdict on the level")
        self.st.edit_psec(d, "## 1. Вопрос\nчто делаем иначе\n")                              # the draft changed: its translation is stale
        self.st.c.execute("INSERT INTO tr(node, lang, title, hypothesis, body, orig_sha, author, created) VALUES (?,?,?,?,?,?,?,?)",
                          (n, "en", "stale title", "h", "b", "0" * 64, "t", "now"))           # the entry cannot change: a translation made from another original
        self.assertIn("Вопрос", self.st.label(d))
        self.assertNotIn("Question", self.st.label(d))
        self.assertEqual(self.st.label(n), "Вердикт по уровню")
        self.assertIsNone(self.st.query({})["rows"][0]["title_en"])
        self.assertNotIn("stale title", self.st.links_of(n)["out"].__repr__())
        site = chron_site.Site(self.db, None)
        self.assertNotIn("stale title", site.index({}))
        self.assertIn("Вердикт по уровню", site.index({}))
        page = site.protocol("P-90-test")
        self.assertIn("STALE", page)
        self.assertNotIn("what we do", page)
        self.assertIn("что делаем иначе", page)
        self.assertIn("STALE", site.section(int(d[3:])))
        gc.collect()

    def test_locked_section_mark_names_the_binding_original(self):
        import chron_site
        n, d, p = self.make()
        self.put(d, title="1. Question", body="## 1. Question\nwhat we do\n")
        self.put(p, title="2. Verdict rule", body="## 2. Verdict rule\nα = 0,05 before the run\n")
        self.assertEqual(self.st.get(p)["psec"]["locked"], 1)
        self.assertEqual(self.st.get(d)["psec"]["locked"], 0)
        rc, out = self.cli("show", p)
        self.assertIn("the Russian original is the binding text", out)
        rc, out = self.cli("show", d)
        self.assertNotIn("binding text", out)
        text = self.st.protocol_text("P-90")["text"]
        self.assertIn("PS-%s; the Russian original is the binding text" % p[3:], text)
        self.assertNotIn("PS-%s; the Russian original is the binding text" % d[3:], text)
        site = chron_site.Site(self.db, None)
        self.assertIn("the Russian original is the binding text", site.section(int(p[3:])))
        self.assertNotIn("binding text", site.section(int(d[3:])))
        self.assertIn("binding text", site.protocol("P-90-test"))
        gc.collect()

    def test_show_entry_mark_above_the_hypothesis(self):
        n, d, p = self.make()
        self.put(n, title="Verdict on the level", body="Owner's words: «делаем быстро».\nPassed 1 113,24 $ in 12 trades, α = 0,05.\n", hypothesis="the level holds")
        rc, out = self.cli("show", n)
        self.assertLess(out.index("[translated from the original"), out.index("гипотеза: the level holds"))
        self.assertEqual(out.count("[translated from the original"), 1)

    def test_backup_slim_copy_keeps_translations(self):
        n, d, p = self.make()
        self.put(d, title="1. Question", body="## 1. Question\nwhat we do\n")
        dst = os.path.join(self.tmp.name, "slim.sqlite")
        counts = chron.slim_copy(self.db, dst)
        self.assertEqual((counts["tr"], counts["fts_tr"]), (1, 1))
        c = chron.connect(dst)
        self.assertEqual(chron.Store(c).check_db(), [])
        c.close()


if __name__ == "__main__":
    unittest.main()
