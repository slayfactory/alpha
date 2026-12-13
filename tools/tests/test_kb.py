"""TK-629: проверки tools/kb.py на подставных каталогах (запуск: python tools/tests/test_kb.py). Пишет только во временную папку."""
import datetime
import io
import os
import re
import subprocess
import sys
import tempfile
import unittest
from unittest import mock
from contextlib import redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import kb  # noqa: E402

CARD = "---\nid: {id}\ntype: {type}\nstatus: {status}\ntitle: {title}\ndate: {date}\nlinks: [{links}]\nsupersedes: [{sup}]\n{extra}---\n{body}\n"


class Repo:
    """Временный репозиторий: <tmp>/kb/kb.toml, карточки, файл docs/a.md для ссылок по пути."""

    def __init__(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        (self.root / "kb").mkdir()
        (self.root / "docs").mkdir()
        (self.root / "docs" / "a.md").write_text("файл", encoding="utf-8")
        (self.root / "kb" / "kb.toml").write_text('[check]\norphans = "error"\n', encoding="utf-8")

    def card(self, cid, type_="task", status="open", title="Заголовок", links="", sup="", body="текст", name=None, dirname=None, date="2026-11-20", extra=""):
        d = self.root / "kb" / (dirname or type_)
        d.mkdir(exist_ok=True)
        (d / ((name or cid) + ".md")).write_text(
            CARD.format(id=cid, type=type_, status=status, title=title, links=links, sup=sup, body=body, date=date, extra=extra), encoding="utf-8")

    def kb(self):
        return kb.Kb(self.root / "kb")

    def run(self, *argv):
        buf = io.StringIO()
        with redirect_stdout(buf):
            rc = kb.main(["--kb", str(self.root / "kb")] + list(argv))
        return rc, buf.getvalue()

    def issues(self):
        k = self.kb()
        cards, iss = kb.load_cards(k)
        return {(i.code, i.level) for i in kb.check_cards(k, cards, iss)}


class Parsing(unittest.TestCase):
    def test_front_matter_forms(self):
        meta, body = kb.parse_card_text(
            '---\nid: В-161\ntitle: "Передача: при 260 тыс."\nlinks: [TK-1, "a, b", \'c\']\nsupersedes:\n  - X-1\n  - X-2\n# комментарий\nextra: 5\n---\n\nтело\n')
        self.assertEqual(meta["id"], "В-161")
        self.assertEqual(meta["title"], "Передача: при 260 тыс.")
        self.assertEqual(meta["links"], ["TK-1", "a, b", "c"])
        self.assertEqual(meta["supersedes"], ["X-1", "X-2"])
        self.assertEqual(meta["extra"], "5")
        self.assertEqual(body, "тело")

    def test_front_matter_crlf_and_bom(self):
        meta, body = kb.parse_card_text("﻿---\r\nid: a\r\n---\r\nb\r\n")
        self.assertEqual((meta["id"], body), ("a", "b"))

    def test_front_matter_errors(self):
        for bad in ("без front matter", "---\nid: a\n", "---\nid a\n---\n", "---\nid: a\nid: b\n---\n", "---\nlinks: [a\n---\n"):
            with self.assertRaises(ValueError, msg=bad):
                kb.parse_card_text(bad)

    def test_toml_subset(self):
        cfg = kb.parse_toml('# c\ntitle = "a # b"  # хвост\ntypes = ["x", "y"]\n[check]\norphans = "warn"\n')
        self.assertEqual(cfg, {"title": "a # b", "types": ["x", "y"], "check": {"orphans": "warn"}})
        with self.assertRaises(kb.KbError):
            kb.parse_toml("мусор")

    def test_inline_links_skip_code(self):
        body = "см. [[A-1]] и [[docs/a.md]], не `[[B-2]]`\n```\n[[C-3]]\n```\nещё [[A-1]]"
        self.assertEqual(kb.inline_links(body), ["A-1", "docs/a.md"])

    def test_is_path(self):
        for x in ("docs/a.md", "AGENTS.md", "tools/kb.py", "a.json"):
            self.assertTrue(kb.is_path(x), x)
        for x in ("TK-625", "В-161", "P.42", "v1.2", "srv"):
            self.assertFalse(kb.is_path(x), x)

    def test_fold_yo_and_case(self):
        self.assertEqual(kb.fold("ЁЖ Ёлка"), "еж елка")


class Check(unittest.TestCase):
    def setUp(self):
        self.r = Repo()
        self.addCleanup(self.r.tmp.cleanup)

    def test_clean(self):
        self.r.card("TK-1", links="TK-2, docs/a.md")
        self.r.card("TK-2", body="назад [[TK-1]]")
        self.assertEqual(self.r.issues(), set())
        self.assertEqual(self.r.run("check")[0], 0)

    def test_broken_link_all_kinds(self):
        self.r.card("TK-1", links="TK-9, docs/нет.md", sup="TK-8", body="[[TK-7]]")
        self.r.card("TK-2", links="TK-1")
        out = self.r.run("check")
        self.assertEqual(out[0], 1)
        self.assertEqual(out[1].count("[broken-link]"), 4)

    def test_orphan_is_error_and_configurable(self):
        self.r.card("TK-1")
        self.r.card("TK-2", links="TK-9")
        self.assertIn(("orphan", "error"), self.r.issues())
        (self.r.root / "kb" / "kb.toml").write_text('[check]\norphans = "warn"\n', encoding="utf-8")
        self.assertIn(("orphan", "warning"), self.r.issues())
        self.assertEqual(self.r.run("check")[0], 1)  # битая ссылка TK-2 → TK-9 всё равно ошибка

    def test_path_link_does_not_unorphan(self):
        self.r.card("TK-1", links="docs/a.md")
        self.assertIn(("orphan", "error"), self.r.issues())

    def test_duplicate_id(self):
        self.r.card("TK-1", links="TK-2")
        self.r.card("TK-2", links="TK-1")
        self.r.card("TK-1", type_="finding", links="TK-2", name="TK-1")
        self.assertIn(("duplicate-id", "error"), self.r.issues())

    def test_superseded_needs_replacement(self):
        self.r.card("OLD", status="superseded", links="TK-1")
        self.r.card("TK-1", links="OLD")
        self.assertIn(("no-replacement", "error"), self.r.issues())
        self.r.card("NEW", sup="OLD")
        got = self.r.issues()
        self.assertNotIn(("no-replacement", "error"), got)

    def test_stale_status_warning(self):
        self.r.card("OLD", status="open", links="NEW")
        self.r.card("NEW", sup="OLD")
        self.assertIn(("stale-status", "warning"), self.r.issues())
        self.assertEqual(self.r.run("check")[0], 0)  # предупреждение не валит

    def test_bad_front_matter_fields(self):
        self.r.card("TK-1", status="готово", links="TK-2")
        self.r.card("TK-2", links="TK-1")
        (self.r.root / "kb" / "task" / "TK-3.md").write_text("---\nid: TK-3\ntype: task\n---\n", encoding="utf-8")
        (self.r.root / "kb" / "task" / "TK-4.md").write_text("нет шапки", encoding="utf-8")
        self.r.card("TK-5", links="TK-1")
        (self.r.root / "kb" / "task" / "TK-5.md").write_text(
            CARD.format(id="TK-5", type="task", status="open", title="t", links="TK-1", sup="", body="", date="2026-11-20", extra="").replace("2026-11-20", "20.11.2026"), encoding="utf-8")
        k = self.r.kb()
        cards, iss = kb.load_cards(k)
        msgs = " | ".join(i.msg for i in iss)
        self.assertIn("статус «готово»", msgs)
        self.assertIn("нет обязательного поля", msgs)
        self.assertIn("нет front matter", msgs)
        self.assertIn("ГГГГ-ММ-ДД", msgs)

    def test_path_mismatch_and_unknown_dir(self):
        self.r.card("TK-1", links="TK-2", name="TK-77")
        self.r.card("TK-2", links="TK-1")
        self.r.card("Z-1", type_="task", dirname="чужой")
        got = self.r.issues()
        self.assertIn(("path-mismatch", "error"), got)
        self.assertIn(("unknown-dir", "error"), got)

    def test_cyrillic_id_nfd_file_name(self):
        import unicodedata
        self.r.card("В-161", type_="decision", links="TK-1", name=unicodedata.normalize("NFD", "В-161"), extra="topic: method\n")
        self.r.card("TK-1", links="В-161")
        self.assertEqual(self.r.issues(), set())


class Db(unittest.TestCase):
    def setUp(self):
        self.r = Repo()
        self.addCleanup(self.r.tmp.cleanup)
        self.r.card("TK-625", title="Признак успешных пробоев", links="P-42, docs/a.md", body="Шорт D 14: Ёлка и ёж. Ёж найден.")
        self.r.card("P-42", type_="protocol", title="Пробой уровня", links="TK-625", body="протокол, см. [[TK-625]]")
        self.r.card("В-161", type_="decision", title="Передача дел при 260 тыс.", links="P-42")

    def test_build_links_backlinks(self):
        rc, out = self.r.run("build")
        self.assertEqual(rc, 0)
        self.assertIn("3 карточек", out)
        rc, out = self.r.run("show", "P-42")
        self.assertIn("← TK-625", out)
        self.assertIn("← В-161", out)
        self.assertIn("→ TK-625", out)
        rc, out = self.r.run("show", "TK-625")
        self.assertIn("файл", out)

    def test_fts_cyrillic_yo_prefix_and_hyphen(self):
        self.r.run("build")
        self.assertIn("TK-625", self.r.run("find", "елка")[1])      # ё = е
        self.assertIn("TK-625", self.r.run("find", "ПРОБОЕВ")[1])   # регистр
        self.assertIn("TK-625", self.r.run("find", "пробо")[1])    # префикс
        self.assertIn("В-161", self.r.run("find", "В-161")[1])     # дефис, кириллическая В
        self.assertIn("В-161", self.r.run("find", "передача 260")[1])
        self.assertIn("ничего не найдено", self.r.run("find", "несуществует")[1])
        self.assertTrue(self.r.run("find", 'кавычка"')[0] == 0)    # кавычки в запросе не ломают MATCH

    def test_exact_id_first(self):
        self.r.run("build")
        first = self.r.run("find", "P-42")[1].splitlines()[0]
        self.assertTrue(first.startswith("P-42"))

    def test_list_filters(self):
        self.r.run("build")
        self.assertEqual(len(self.r.run("list")[1].splitlines()), 3)
        self.assertEqual(len(self.r.run("list", "--type", "decision")[1].splitlines()), 1)
        self.assertEqual(len(self.r.run("list", "--status", "done")[1].splitlines()), 0)
        link = self.r.run("list", "--link", "P-42")[1]
        self.assertIn("TK-625", link)
        self.assertIn("В-161", link)
        self.assertNotIn("P-42 ", link)

    def test_autorebuild_on_new_card(self):
        self.r.run("build")
        self.r.card("TK-9", links="P-42", body="новая-уникальная-строка")
        os.utime(self.r.root / "kb" / "task" / "TK-9.md", (4102444800, 4102444800))
        self.assertIn("TK-9", self.r.run("find", "новая-уникальная-строка")[1])

    def test_without_fts5(self):
        k = self.r.kb()
        cards, _ = kb.load_cards(k)
        kb.build_db(k, cards)
        import sqlite3
        conn = sqlite3.connect(str(k.db_path))
        conn.execute("UPDATE meta SET value='0' WHERE key='fts'")
        conn.commit()
        conn.close()
        conn = kb.ensure_db(k)
        try:
            self.assertEqual([r["id"] for r in kb.search(conn, "ёж", 5)], ["TK-625"])
        finally:
            conn.close()

    def test_new_card_template_and_duplicate(self):
        (self.r.root / "kb" / "_templates").mkdir()
        (self.r.root / "kb" / "_templates" / "task.md").write_text("## Дальше\n", encoding="utf-8")
        rc, out = self.r.run("new", "task", "TK-700", 'Заголовок: с "кавычками"')
        self.assertEqual(rc, 0)
        text = (self.r.root / "kb" / "task" / "TK-700.md").read_text(encoding="utf-8")
        meta, body = kb.parse_card_text(text)
        self.assertEqual(meta["title"], 'Заголовок: с "кавычками"')
        self.assertEqual(meta["status"], "open")
        self.assertEqual(body, "## Дальше")
        self.assertEqual(self.r.run("new", "task", "TK-700", "x")[0], 2)
        self.assertEqual(self.r.run("new", "nope", "TK-701", "x")[0], 2)


class Source(unittest.TestCase):
    """TK-1031 / В-296: the `source` card type (SRC-NNN), its statuses, `new source`, find / list, README not a card, per-source subfolder not cards."""

    def setUp(self):
        self.r = Repo()

    def test_new_source_card_fields_and_find_list(self):
        rc, out = self.r.run("new", "source", "SRC-001", "A trader's system")
        self.assertEqual(rc, 0)
        p = self.r.root / "kb" / "source" / "SRC-001.md"
        meta, _ = kb.parse_card_text(p.read_text(encoding="utf-8"))
        self.assertEqual((meta["type"], meta["status"], meta["original"]), ("source", "new", "data/external/SRC-001/"))
        self.assertIn("author", meta)
        self.assertIn("form", meta)
        self.r.card("TK-1", links="SRC-001")
        text = p.read_text(encoding="utf-8").replace("links: []", "links: [TK-1]")
        p.write_text(text, encoding="utf-8")
        self.assertEqual(self.r.issues(), set())
        self.assertIn("SRC-001", self.r.run("find", "trader")[1])
        self.assertIn("SRC-001", self.r.run("list", "--type", "source")[1])

    def test_statuses_read_mapped_and_subfolder_and_readme(self):
        self.r.card("SRC-002", type_="source", status="mapped", links="TK-1", extra="author: x\nform: table\noriginal: data/external/SRC-002/\n")
        self.r.card("TK-1", links="SRC-002")
        src = self.r.root / "kb" / "source"
        (src / "README.md").write_text("no front matter, not a card", encoding="utf-8")
        (src / "SRC-002").mkdir()
        (src / "SRC-002" / "system.md").write_text("no front matter either", encoding="utf-8")
        self.assertEqual(self.r.issues(), set())
        self.assertEqual({c.id for c in kb.load_cards(self.r.kb())[0]}, {"SRC-002", "TK-1"})


class Archive(unittest.TestCase):
    """TK-1018 / TK-1019: правила archive_map (разовые, цепочка базы, keep), скрытие архива в find / show / list, `--all`, поле kind."""

    def setUp(self):
        self.r = r = Repo()
        self.addCleanup(r.tmp.cleanup)
        (r.root / "kb" / "kb.toml").write_text('[view]\ncited_in = ["docs/cite.md"]\nbase_chain = ["D-1"]\n[keep]\nTK-K = "живая линия"\n[archive]\nR-1 = "старый"\n', encoding="utf-8")
        (r.root / "docs" / "cite.md").write_text("правило S-5 действует", encoding="utf-8")
        r.card("D-1", type_="decision", status="done", title="D-1 — база", links="TK-A", extra="topic: strategy\n")
        r.card("D-2", type_="decision", status="superseded", links="D-3")
        r.card("D-3", type_="decision", status="done", sup="D-2", links="D-1")
        r.card("S-5", type_="decision", status="done", links="D-1", extra="topic: method\nkind: one-off\n")   # разовое, но названо в docs/cite.md → остаётся
        r.card("S-7", type_="decision", status="done", links="D-1", extra="topic: method\nkind: one-off\n")   # разовое, исполнено
        r.card("TK-A", status="done", links="D-1")                       # на неё ссылается шаг базы
        r.card("TK-B", status="done", links="D-1")                       # старая, никем не цитируется
        r.card("TK-C", status="done", links="D-1", date="2026-12-10")    # свежая, но не в цепочке и не в keep
        r.card("TK-K", status="done", links="D-1")                       # [keep]: последняя карточка живой линии
        r.card("TK-L", status="open", links="P-2", body="## Next\n\nделать X\n\n## Другое\n\nне это")
        r.card("P-1", type_="protocol", status="done", links="D-1")
        r.card("P-2", type_="protocol", status="running", links="D-1")
        r.card("R-1", type_="runbook", status="running", links="D-1")
        self.k = r.kb()
        self.cards, _ = kb.load_cards(self.k)

    def test_archive_rules(self):
        closed = "задача закрыта: не в цепочке базы и не последняя карточка живой линии"
        self.assertEqual(kb.archive_map(self.k, self.cards), {"D-2": "заменено: D-3", "S-7": "разовое, исполнено", "TK-B": closed, "TK-C": closed,
                                                                "P-1": "протокол прошлой базы или закрытой задачи", "R-1": "старый"})

    def test_find_show_list_hide_archived(self):
        self.assertIn("ничего не найдено", self.r.run("find", "D-2")[1])               # superseded → archive: hidden by default
        out = self.r.run("find", "--all", "D-2")[1]
        self.assertIn("D-2", out)
        self.assertIn("[архив]", out)
        rc, out = self.r.run("show", "D-2")                                              # show by id always reads the card, with the archive note
        self.assertEqual(rc, 0)
        self.assertIn("в архиве: заменено: D-3", out)
        rc, out = self.r.run("show", "--all", "D-2")
        self.assertEqual(rc, 0)
        self.assertIn("в архиве: заменено: D-3", out)
        rc, out = self.r.run("show", "D-1")                                              # live card: archived backlinks are counted, not listed
        self.assertIn("← TK-A", out)
        self.assertNotIn("← S-7", out)
        self.assertRegex(out, r"\(\+\d+ из архива")
        self.assertIn("← S-7", self.r.run("show", "--all", "D-1")[1])
        lst = self.r.run("list")[1]
        self.assertNotIn("TK-B", lst)
        self.assertIn("D-1", lst)
        self.assertIn("TK-B", self.r.run("list", "--all")[1])

    def test_old_db_without_archive_column_is_rebuilt(self):
        import sqlite3
        self.r.run("build")
        conn = sqlite3.connect(str(self.k.db_path))
        conn.execute("UPDATE meta SET value='1' WHERE key='schema'")
        conn.commit()
        conn.close()
        self.assertIn("D-1", self.r.run("find", "D-1")[1])
        conn = sqlite3.connect(str(self.k.db_path))
        self.assertEqual(conn.execute("SELECT value FROM meta WHERE key='schema'").fetchone()[0], kb.SCHEMA_VERSION)
        conn.close()

    def test_kind_check(self):
        self.r.card("D-6", type_="decision", status="done", links="D-1", extra="kind: later\n")
        self.assertIn(("bad-kind", "error"), self.r.issues())


class Memory(unittest.TestCase):
    """TK-1017: kb check reads the owner's memory dir; a cited replaced card = error, a newer linking card = warning."""

    def setUp(self):
        self.r = Repo()
        self.addCleanup(self.r.tmp.cleanup)
        self.mem = self.r.root / "mem"
        self.mem.mkdir()
        self.r.card("В-1", "decision", "superseded", links="В-2")
        self.r.card("В-2", "decision", "done", links="В-1", sup="В-1")
        self.r.card("S-3", "decision", "done", links="В-2")
        self.f = self.mem / "MEMORY.md"
        self.f.write_text("# digest\n1. old rule. [В-1]\n2. ok rule. [В-2, S-3]\n3. none. [no card: E01]\n", encoding="utf-8")

    def check(self, d=None):
        with mock.patch.dict(os.environ, {"KB_MEMORY_DIR": str(d or self.mem)}):
            return self.r.run("check")

    def test_replaced_card_cited_is_error(self):
        rc, out = self.check()
        self.assertEqual(rc, 1)
        self.assertIn("memory MEMORY.md:2: ошибка [memory-stale] cites В-1, replaced by В-2 — update the line", out)
        self.assertNotIn("MEMORY.md:3", out)
        self.assertNotIn("MEMORY.md:4", out)
        self.f.write_text("2. ok rule. [В-2, S-3]\n", encoding="utf-8")
        self.assertEqual(self.check()[0], 0)

    def test_absent_dir_is_skipped(self):
        rc, out = self.check(self.r.root / "nope")
        self.assertEqual(rc, 0, out)
        self.assertNotIn("memory", out)

    def test_newer_linking_card_warns_until_memory_touched(self):
        self.f.write_text("1. rule. [S-3]\n", encoding="utf-8")
        os.utime(self.f, (1000, 1000))
        self.r.card("В-4", "decision", "done", links="S-3")
        rc, out = self.check()
        self.assertEqual(rc, 0, out)
        self.assertIn("memory MEMORY.md:1: предупреждение [memory-new-card] cites S-3, newer card В-4 links it", out)
        self.f.write_text("1. rule. [S-3, В-4]\n", encoding="utf-8")
        self.assertNotIn("memory-new-card", self.check()[1])

    def test_decision_card_needs_memory_field(self):
        r = Repo()
        self.addCleanup(r.tmp.cleanup)
        (r.root / "kb" / "kb.toml").write_text('title = "Т"\n[check]\norphans = "error"\nmemory_from = "2026-12-12"\n', encoding="utf-8")
        r.card("В-1", "decision", "done", links="В-2")
        r.card("В-2", "decision", "done", links="В-1")
        with mock.patch.dict(os.environ, {"KB_MEMORY_DIR": "none"}):
            self.assertEqual(r.run("check")[0], 0)  # dated 2026-11-20: no field needed
            self.assertEqual(r.run("new", "decision", "В-3", "t")[0], 0)
            p = r.root / "kb" / "decision" / "В-3.md"
            t = re.sub(r"(?m)^date: .*$", "date: 2026-12-12", p.read_text(encoding="utf-8")).replace("links: []", "links: [В-1]")
            self.assertIn("memory: ?", t)
            for val, rc in (("?", 1), ("junk", 1), ("none", 0), ("MEMORY.md:11", 0), ("MEMORY.md:11, x.md:2", 0)):
                p.write_text(t.replace("memory: ?", "memory: " + val), encoding="utf-8")
                out = r.run("check")
                self.assertEqual(out[0], rc, (val, out[1]))
            p.write_text(t.replace("memory: ?\n", ""), encoding="utf-8")
            self.assertIn("memory-field", r.run("check")[1])  # missing field


class Plan(unittest.TestCase):
    """TK-1041 / В-300: queue items of docs/plan/PLAN.md carry why: and checked: DD.MM."""

    def setUp(self):
        self.r = Repo()
        self.addCleanup(self.r.tmp.cleanup)
        (self.r.root / "docs" / "plan").mkdir()

    def plan(self, queue, tail=""):
        text = "## B. x\n\n1. old item without anything\n\n## C. Queue now (in order)\n\nRule text.\n\n%s\n\n%s\n## D. Owner decisions\n\n1. not checked\n" % (queue, tail)
        (self.r.root / "docs" / "plan" / "PLAN.md").write_text(text, encoding="utf-8")

    def check(self, today=datetime.date(2026, 12, 13)):
        k = self.r.kb()
        return kb.check_plan(k, [], today)

    def test_good_items_pass(self):
        self.plan("1. A. why: owner words. checked: 13.12.\n2. B. why: x. checked: 10.12.", "Parked: item. no why\n\nRemoved:\n1. gone item\n")
        self.assertEqual(self.check(), [])
        self.assertEqual(self.r.run("check")[0], 0)

    def test_missing_why_and_checked_named_by_number(self):
        self.plan("1. A. why: x. checked: 13.12.\n2. B. checked: 13.12.\n3. C. why: y.")
        got = {(i.path, i.code, i.level) for i in self.check()}
        self.assertEqual(got, {("docs/plan/PLAN.md item 2", "plan-why", "error"), ("docs/plan/PLAN.md item 3", "plan-checked", "error")})
        rc, out = self.r.run("check")
        self.assertEqual(rc, 1)
        self.assertIn("item 2", out)

    def test_invalid_day_month(self):
        self.plan("1. A. why: x. checked: 31.02.\n2. B. why: x. checked: 13.13.")
        self.assertEqual([i.code for i in self.check()], ["plan-checked", "plan-checked"])

    def test_stale_is_warning_not_error(self):
        self.plan("1. A. why: x. checked: 05.12.\n2. B. why: x. checked: 06.12.")
        got = [(i.code, i.level) for i in self.check()]
        self.assertEqual(got, [("plan-stale", "warning")])      # 8 days → warning; 7 days → ok
        self.assertEqual(self.r.run("check")[0], 0)

    def test_year_wrap(self):
        self.plan("1. A. why: x. checked: 30.12.")
        self.assertEqual(self.check(datetime.date(2027, 1, 2)), [])

    def test_no_plan_file_is_silent(self):
        self.assertEqual(self.check(), [])


class Cli(unittest.TestCase):
    def test_script_runs_as_process_and_hook(self):
        r = Repo()
        self.addCleanup(r.tmp.cleanup)
        r.card("TK-1", links="TK-2")
        r.card("TK-2", links="TK-1")
        script = str(Path(kb.__file__).resolve())
        env = dict(os.environ, PYTHONUTF8="1")
        p = subprocess.run([sys.executable, script, "--kb", str(r.root / "kb"), "check"], stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env)
        self.assertEqual(p.returncode, 0, p.stdout)
        r.card("TK-3", links="НЕТ-9")
        p = subprocess.run([sys.executable, script, "--kb", str(r.root / "kb"), "check"], stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env)
        self.assertEqual(p.returncode, 1)
        self.assertIn("broken-link", p.stdout.decode("utf-8"))

    def test_precommit_only_when_kb_staged(self):
        r = Repo()
        self.addCleanup(r.tmp.cleanup)
        g = lambda *a: subprocess.run(["git", "-C", str(r.root)] + list(a), stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=True)
        try:
            g("init", "-q")
        except (OSError, subprocess.CalledProcessError):
            self.skipTest("git недоступен")
        g("config", "user.email", "t@t")
        g("config", "user.name", "t")
        r.card("TK-3", links="НЕТ-9")                      # битая ссылка в kb/
        (r.root / "docs" / "b.md").write_text("x", encoding="utf-8")
        g("add", "docs/b.md")
        self.assertEqual(r.run("precommit")[0], 0)          # kb/ не в коммите → check не запускается
        g("add", "kb")
        self.assertEqual(r.run("precommit")[0], 1)          # kb/ в коммите → битая ссылка ловится
        g("reset", "-q")
        self.assertEqual(r.run("precommit")[0], 0)
        self.assertEqual(r.run("precommit", "--changed")[0], 1)  # любые правки kb/ (для хука Claude)
        rc, out = r.run("install-hook")
        self.assertEqual(rc, 0)
        hook = r.root / ".git" / "hooks" / "pre-commit"
        self.assertIn("# kb-hook", hook.read_text(encoding="utf-8"))
        self.assertIn("уже установлен", r.run("install-hook")[1])


if __name__ == "__main__":
    unittest.main(verbosity=1)
