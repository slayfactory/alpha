"""TK-1027 / В-294: the portable workflow hook `tools/portable-workflow/hooks/workflow_hooks.py` and its installer.
Every rule has one positive case (it blocks) and one false-positive case (the ordinary text it must let through)."""
import importlib.util
import json
import os
import subprocess
import sys
import tempfile
import time
import unittest
from unittest import mock

import pytest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fakeclock import FakeClock  # noqa: E402  (tools/tests/fakeclock.py)

LOG = os.path.join(tempfile.mkdtemp(), "blocks.jsonl")
os.environ["WORKFLOW_HOOK_LOG"] = LOG  # tests never write the owner's real block log
SOFT_DIR = tempfile.mkdtemp()
os.environ["WORKFLOW_SOFT_DIR"] = SOFT_DIR  # nor the owner's next-turn warnings
PW = os.path.join(os.path.dirname(__file__), "..", "portable-workflow")
HOOK = os.path.join(PW, "hooks", "workflow_hooks.py")
spec = importlib.util.spec_from_file_location("workflow_hooks", HOOK)
H = importlib.util.module_from_spec(spec)
spec.loader.exec_module(H)


def transcript(*entries):
    f = tempfile.NamedTemporaryFile("w", suffix=".jsonl", delete=False, encoding="utf-8")
    for e in entries:
        f.write(json.dumps(e, ensure_ascii=False) + "\n")
    f.close()
    return f.name


def user(text):
    return {"type": "user", "message": {"content": text}}


def assistant(text, usage=None):
    m = {"content": [{"type": "text", "text": text}]}
    if usage:
        m["usage"] = usage
    return {"type": "assistant", "message": m}


def lines(n, prefix="line"):
    return "\n".join(f"{prefix} {i}" for i in range(n))


def run_hook(payload, project=None, extra_env=None):
    """The hook as Claude Code runs it: a process, the event JSON on stdin."""
    env = {k: v for k, v in os.environ.items() if k not in ("CLAUDE_PROJECT_DIR", "WORKFLOW_HOOKS")}
    env["WORKFLOW_HOOK_LOG"] = LOG
    if project:
        env["CLAUDE_PROJECT_DIR"] = project
    env.update(extra_env or {})
    p = subprocess.run([sys.executable, "-S", HOOK], input=json.dumps(payload), capture_output=True, text=True, env=env, timeout=30)
    return p.returncode, p.stdout.strip(), p.stderr.strip()


def logged(fn, *a, **kw):
    """(the result of fn, [(hook, mode)] of the block-log rows it wrote): a COUNTED check leaves a row and returns nothing."""
    log = os.path.join(tempfile.mkdtemp(), "b.jsonl")
    with mock.patch.dict(os.environ, {"WORKFLOW_HOOK_LOG": log}):
        r = fn(*a, **kw)
    rows = [json.loads(x) for x in open(log, encoding="utf-8")] if os.path.exists(log) else []
    return r, [(x["hook"], x["mode"]) for x in rows]


class Child(unittest.TestCase):
    def test_short_english_passes(self):
        self.assertIsNone(H.child_verdict("DONE\nbranch x @ abc\ncard notes/T1.md"))

    def test_russian_returned(self):
        self.assertIn("ENGLISH", H.child_language("Готово, всё сделано"))
        self.assertIsNone(H.child_verdict("Готово, всё сделано"))  # the language is no part of the counted line cap
        self.assertIsNone(H.child_language("Готово, всё сделано", "reader"))  # a reader quotes Russian sources
        self.assertIsNone(H.child_language("DONE per owner «запускай», `код`"))

    def test_the_number_labels_pass_but_no_other_russian_word(self):
        """TK-1092: 6 of 6 language refusals of 14.12 held the project's own labels. They pass as whole words in any case; a word that only starts with one, or any other word, is refused."""
        for ok in ("Hit rate 41 % (измерено), gap 3 bps (модель), fee n/a (не посчитано), edge ~2 (догадка)", "Измерено: 12; МОДЕЛЬ: 3; Не   посчитано.", "n=5 измерено\nn=9 модель"):
            self.assertIsNone(H.child_language(ok), ok)
        for bad in ("Hit rate 41 % измерено, готово", "модель обучена", "моделью 3", "измерено, но не готово", "догадкой 3", "ненедельно измерено", "измеренное значение"):
            self.assertIn("ENGLISH", H.child_language(bad), bad)
        self.assertIsNotNone(H.child_language("Готово", None))
        with mock.patch.object(H, "CHILD_LABELS", ()):
            self.assertIn("ENGLISH", H.child_language("n=5 измерено"))  # a project can switch the labels off

    def test_owner_quote_allowed(self):
        self.assertIsNone(H.child_verdict("DONE per owner «запускай»"))

    def test_long_returned_unless_reason(self):
        self.assertIn("6 lines", H.child_verdict(lines(6)))
        self.assertIsNone(H.child_verdict(lines(6) + "\nReason: full table asked"))

    def test_subagent_stop_only_our_agents(self):
        d = {"hook_event_name": "SubagentStop", "last_assistant_message": lines(9), "agent_type": "executor"}
        r, rows = logged(H.on_subagent_stop, d)  # В-314: the line cap is counted, the report passes
        self.assertIsNone(r)
        self.assertIn(("child-report", "count"), rows)
        self.assertEqual(logged(H.on_subagent_stop, {**d, "agent_type": "reader"})[1], [])  # 9 <= 15
        self.assertEqual(logged(H.on_subagent_stop, {**d, "stop_hook_active": True})[1], [])
        r = H.on_subagent_stop({**d, "agent_type": "turbo-critic"})  # a machine-read part still blocks: the record lines
        self.assertEqual(r["decision"], "block")
        self.assertNotIn("MANDATORY", r["reason"])


AXES = "\nFalse positive: last quarter 55 %, best month 30 %, top-10 18 %\nFalse negative: n/a — one variant\nDrop basis: 3 conditions, 2 checked as detectors, 1 only label"
RECORD2 = "\n".join(f"{n}: n/a" for n in ("Scope vs owner words", "Speed first"))  # TK-1067: the two always-required lines


class ChildChecks(unittest.TestCase):
    """SubagentStop: the caps of reader / light, the numbered items of the brief, the two always-required owner-rule lines of a verifier / critic record."""
    def stop(self, agent, text, brief=None, pre=True, **extra):
        if pre and agent == "executor" and "Pre-check" not in text:
            text += "\nPre-check: pytest 3 passed\nWall: 2 s"  # a report with a commit carries the line (tested apart)
        d = {"hook_event_name": "SubagentStop", "agent_type": agent, "last_assistant_message": text, **extra}
        if brief is not None:
            d["agent_transcript_path"] = transcript(user(brief), assistant(text))
        return H.on_subagent_stop(d)

    def test_reader_may_quote_russian_and_has_15_lines(self):
        self.assertIsNone(self.stop("reader", "Файл a.py:3 — функция разбора.\n" + lines(10)))
        r, rows = logged(self.stop, "executor", "Файл a.py:3 — функция разбора.")  # the language of the prose BLOCKS (В-151; В-314 leaves it)
        self.assertEqual((r["decision"], rows), ("block", [("child-language", "hard")]))
        self.assertIn("ENGLISH", r["reason"])
        r, rows = logged(self.stop, "executor", lines(9))  # an over-long English report passes as a count
        self.assertEqual((r, rows), (None, [("child-report", "count")]))
        self.assertEqual(logged(self.stop, "reader", lines(16))[1], [("child-report", "count")])
        self.assertEqual(logged(self.stop, "reader", lines(15))[1], [])

    def test_light_has_3_lines(self):
        self.assertIsNone(self.stop("light", lines(3)))
        self.assertEqual(logged(self.stop, "light", lines(4)), (None, [("child-report", "count")]))

    BRIEF = "Owner words: «x»\n1. add the flag\n2. test it\n3. doc it\nType: edit\nSplit: none — 1 part, one file\nSpeed: n/a — one file"

    def test_every_numbered_item_accounted(self):
        ok = "DONE\n1: done abc1234\n2: done abc1234\n3: not done: no time\nbranch x @ abc1234"
        self.assertIsNone(self.stop("executor", ok, self.BRIEF))
        self.assertIsNone(self.stop("executor", "All 3 items done abc1234\nbranch x", self.BRIEF))
        self.assertIsNone(self.stop("executor", "1–3: done abc1234\nbranch x", self.BRIEF))
        bad = self.stop("executor", "DONE\n1: done abc1234\nbranch x @ abc1234", self.BRIEF)
        self.assertIn("child-items" if False else "Missing: 2, 3", bad["reason"])

    def test_item_lines_do_not_count_toward_the_cap(self):
        text = "\n".join(f"{n}: done abc1234" for n in (1, 2, 3)) + "\nbranch x @ abc1234\ncard notes.md\nno deviations"
        self.assertIsNone(self.stop("executor", text, self.BRIEF))  # 6 lines, 3 of them item lines
        self.assertEqual(logged(self.stop, "executor", text + "\nextra a\nextra b\nextra c", self.BRIEF), (None, [("child-report", "count")]))

    def test_a_brief_without_a_list_needs_no_item_lines(self):
        self.assertIsNone(self.stop("executor", "DONE: 3 files @ abc1234", "Owner words: «x»\nadd the flag"))

    def record(self, body):
        f = os.path.join(tempfile.mkdtemp(), "rec.md")
        open(f, "w", encoding="utf-8").write(body)
        return f

    def test_record_needs_the_two_lines(self):  # the report is ≤ 5 lines: the lines live in the record file the report names
        self.assertIn("Scope vs owner words", self.stop("verifier", "LAND x abc1234")["reason"])
        self.assertIsNone(self.stop("verifier", "LAND x abc1234\nrecord " + self.record("Verdict: LAND\n" + RECORD2)))
        self.assertIsNone(self.stop("critic", "PASS\nrecord " + self.record(RECORD2 + AXES)))
        self.assertIsNone(self.stop("turbo-critic", "PASS\nrecord " + self.record(RECORD2.replace("n/a", "ok") + AXES)))
        self.assertIn("Speed first", self.stop("turbo-critic", "PASS\nrecord " + self.record(RECORD2.replace("Speed first", "Speed") + AXES))["reason"])
        self.assertIsNone(self.stop("verifier", "LAND x abc1234\nrecord " + self.record(RECORD2 + "\nOne remark ≠ rule: the rule from one remark in B-1")))  # another line = a finding, allowed
        self.assertIn("Нет осей критика", self.stop("critic", "PASS\nrecord " + self.record(RECORD2))["reason"])  # В-309
        self.assertIn("Нет осей критика", self.stop("turbo-critic", "PASS\nrecord " + self.record(RECORD2 + "\nFalse positive: 5 %"))["reason"])
        self.assertIsNone(self.stop("executor", "DONE: 3 files @ abc1234"))  # an executor has no record

    def test_critic_record_needs_the_drop_basis_line(self):  # В-350: a number or «n/a — reason»; a verifier needs none
        ax = AXES.rsplit("\nDrop basis:", 1)[0]
        for agent in ("critic", "turbo-critic"):
            r = self.stop(agent, "PASS\nrecord " + self.record(RECORD2 + ax))
            self.assertIn("Drop basis", r["reason"], agent)
            self.assertEqual(len(r["reason"].splitlines()), 1)
            for good in ("Drop basis: 3 conditions, 2 checked as detectors, 1 only label", "Drop basis: n/a — a code review, nothing drops a trade", "**Drop basis:** 0 conditions"):
                self.assertIsNone(self.stop(agent, "PASS\nrecord " + self.record(RECORD2 + ax + "\n" + good)), good)
            for bad in ("Drop basis: none", "Drop basis: n/a", "Drop basis: see В-350", "Drop basis: N conditions, M checked as detectors, K only label"):
                self.assertIn("Drop basis", self.stop(agent, "PASS\nrecord " + self.record(RECORD2 + ax + "\n" + bad))["reason"], bad)
        self.assertIsNone(self.stop("verifier", "LAND x abc1234\nrecord " + self.record("Verdict: LAND\n" + RECORD2)))  # a verifier has no Drop basis line

    def test_record_missing_one_line_is_named(self):
        r = self.stop("verifier", "LAND x abc1234\nrecord " + self.record(RECORD2.replace("Speed first", "Speed")))
        self.assertIn("Speed first", r["reason"])
        self.assertNotIn("Scope vs owner words", r["reason"])
        self.assertNotIn("Owner task not waiting", self.stop("verifier", "LAND x abc1234\nrecord " + self.record(RECORD2.replace("Speed first", "Speed")))["reason"])  # not demanded

    def test_retry_after_a_block_never_blocks_twice(self):
        self.assertIsNone(self.stop("verifier", "LAND x abc1234", stop_hook_active=True))


class Length(unittest.TestCase):
    def test_five_lines_pass_six_blocked(self):
        self.assertIsNone(H.length_verdict(lines(5), False))
        self.assertIn("6 строк текста", H.length_verdict(lines(6), False))

    def test_one_table_ten_rows_pass(self):
        t = "result\n\n| a | b |\n|---|---|\n" + "\n".join("| 1 | 2 |" for _ in range(10))
        self.assertIsNone(H.length_verdict(t, False))
        self.assertIn("11", H.length_verdict(t + "\n| 1 | 2 |", False))

    def test_two_tables_blocked(self):
        t = "| a |\n|---|\n| 1 |\n\ntext\n\n| b |\n|---|\n| 2 |"
        self.assertIn("2 табл.", H.length_verdict(t, False))

    def test_code_block_counts_as_table(self):
        self.assertIsNone(H.length_verdict("x\n```\na\nb\n```", False))
        self.assertIn("2 табл.", H.length_verdict("x\n```\na\n```\n```\nb\n```", False))

    def test_owner_words_20_a_line_80_in_all(self):  # В-327 item 10
        w = lambda n: " ".join("слово" for _ in range(n))
        self.assertIsNone(H.length_verdict("\n".join([w(20)] * 4), False))  # 80 words, 4 lines of 20: passes
        self.assertEqual(H.length_verdict(w(21), False), "Длинно: 21 слов / строка 21 слов — сожми до тезисов")  # one line over 20
        self.assertEqual(H.length_verdict("\n".join([w(17)] * 5), False), "Длинно: 85 слов / строка 17 слов — сожми до тезисов")  # 85 in all
        self.assertIsNone(H.length_verdict("\n".join(["- " + w(20)] * 4), False))  # a bullet marker is no word
        self.assertIsNone(H.length_verdict("Подробно по запросу: " + w(60) + "\n" + w(40), False))  # the escape
        skip = "\n".join([w(10), "Исполнителям: " + w(40), "Простой: " + w(40), "Verifier later: " + w(40)])
        self.assertIsNone(H.length_verdict(skip, False))  # the three marker lines are not counted
        self.assertIsNone(H.length_verdict("итог\n```\n" + w(60) + "\n```", False))  # a code block is not prose
        self.assertIn("6 строк", H.length_verdict(lines(6), False))  # the line rule still comes first
        three = "\n".join([w(40)] * 3)  # the after-a-child-result branch (agent_event): 3 lines are within its line cap, 120 words are not
        self.assertEqual(H.length_verdict(three, True), "Длинно: 120 слов / строка 40 слов — сожми до тезисов")
        self.assertEqual(H.length_verdict(three, False), "Длинно: 120 слов / строка 40 слов — сожми до тезисов")
        self.assertIsNone(H.length_verdict("\n".join([w(20)] * 3), True))  # 60 words, 20 a line: passes
        self.assertIn("5 строк", H.length_verdict(lines(5), True))  # the stricter line cap of the event branch is unchanged

    def test_agent_event_is_stricter(self):
        self.assertIsNone(H.length_verdict(lines(4), True))
        self.assertIn("5 строк", H.length_verdict(lines(5), True))

    def test_escape_first_line(self):
        self.assertIsNone(H.length_verdict("Подробно по запросу: вот\n" + lines(30), False))
        self.assertIsNone(H.length_verdict("Detail on request: here\n" + lines(30), False))


class GoQuestion(unittest.TestCase):
    def test_ask_blocked(self):
        self.assertIn("запусти", H.go_verdict("Готово.\nЗапускать?"))
        self.assertIn("запусти", H.go_verdict("Done.\nShall I launch the run?"))

    def test_escape_and_quote_pass(self):
        self.assertIsNone(H.go_verdict("Нужны деньги.\nOwner decision: купить сервер?\nЗапускать?"))
        self.assertIsNone(H.go_verdict("Он написал «запускать?» и ушёл. Результат 5 из 9."))

    def test_ordinary_question_passes(self):
        self.assertIsNone(H.go_verdict("Какой из двух вариантов брать за базу?"))


class AgreeOpener(unittest.TestCase):
    def test_bare_agree_blocked(self):
        self.assertIn("число", H.agree_verdict("Согласен, так и сделаем.\nДальше."))
        self.assertIn("число", H.agree_verdict("**Ты прав**, это работает."))

    def test_with_number_or_other_opener_passes(self):
        self.assertIsNone(H.agree_verdict("Частично: 3 из 5 сделок держат.\nДальше."))
        self.assertIsNone(H.agree_verdict("Да: 12 из 12.\nДальше."))
        self.assertIsNone(H.agree_verdict("Согласен по 3 из 5, остальное нет."))
        self.assertIsNone(H.agree_verdict("Не посчитано: нужен прогон 20 минут."))


BRIEF = "Owner words: «do the parser»\nType: edit\nSplit: none — 1 part, one file\nSpeed: n/a — one file"


def spawn(kind, desc, prompt=BRIEF, effort="high"):
    """The ids of the checks an Agent spawn fails."""
    inp = {"subagent_type": kind, "description": desc, "prompt": prompt}
    if effort:
        inp["effort"] = effort
    return [h[0] for h in H.spawn_verdict(inp)]


class Spawn(unittest.TestCase):
    def test_good_titles(self):
        self.assertEqual(spawn("executor", "исп · parser-cache · v1"), [])
        self.assertEqual(spawn("executor", "исп · TK-12 · parser-cache · v2"), [])
        self.assertEqual(spawn("verifier", "пров · ABC-7 · parser-cache · v1"), [])
        self.assertEqual(spawn("critic", "крит · plan-review · v1"), [])
        self.assertEqual(spawn("turbo-critic", "турбо-крит · plan-review · v1"), [])

    def test_bad_titles(self):
        self.assertEqual(spawn("executor", "Fix the parser"), ["spawn-title"])
        self.assertEqual(spawn("verifier", "исп · parser-cache · v1"), ["spawn-title"])
        self.assertEqual(spawn("critic", "крит · Plan Review · v1"), ["spawn-title"])
        self.assertEqual(spawn("executor", "исп · parser-cache"), ["spawn-title"])

    def test_split_line_only_for_executors(self):  # the size of the task is counted before the spawn
        q = "Owner words: «x»\nType: edit\nSpeed: n/a — x\n"
        self.assertEqual(spawn("executor", "исп · parser-cache · v1", q + "do it"), ["spawn-split"])
        self.assertEqual(spawn("executor", "исп · parser-cache · v1", q + "do it\nSplit: 2 of 3 by sheet"), [])
        self.assertEqual(spawn("executor", "исп · parser-cache · v1", q + "do it\nSplit: none"), ["spawn-split"])
        self.assertEqual(spawn("executor", "исп · parser-cache · v1", q + "do it\nSplit: 2 of 2 by file"), [])  # В-306: a small task may go to 2 executors, never forced
        self.assertEqual(spawn("executor", "исп · parser-cache · v1", q + "do it\nSplit: none — 1 part, one file"), [])
        self.assertEqual(spawn("verifier", "пров · parser-cache · v1", q + "check it"), [])
        self.assertEqual(spawn("critic", "крит · plan-review · v1", q + "check it"), [])

    def test_role_must_be_an_agent_file(self):
        self.assertEqual(spawn("some-unknown-role", "anything"), ["spawn-role"])
        self.assertEqual(spawn("general-purpose", "anything"), [])  # built-in helper used by skills: not blocked cross-project
        self.assertEqual(spawn("role-play-vibing:critic", "anything"), [])  # plugin agent: not a workflow role
        self.assertEqual(spawn(None, "anything"), [])  # no subagent_type = the built-in general-purpose
        self.assertEqual(spawn("reader", "read logs"), [])
        self.assertEqual(spawn("light", "rename"), [])
        self.assertEqual(spawn("Explore", "find"), [])

    def test_owner_words_in_the_brief(self):
        self.assertEqual(spawn("verifier", "пров · parser-cache · v1", "check it"), ["spawn-quote"])
        self.assertEqual(spawn("verifier", "пров · parser-cache · v1", "Owner words: n/a — own task\ncheck it"), [])
        self.assertEqual(spawn("reader", "read", "read it"), [])  # the cheap helpers carry no title / brief gate

    def test_executor_effort(self):  # TK-1076 / В-315: xhigh default, high only without computing code; the Type: line still decides the rest
        d = "исп · parser-cache · v1"
        for e in (None, "xhigh", "max", "high"):  # a document / config / hook edit: the default and high both pass (no forced high)
            self.assertEqual(spawn("executor", d, effort=e), [], e)
        self.assertEqual(spawn("executor", d, effort="medium"), ["spawn-effort"])
        for named in ("Files: src/breakout/tick/mod.rs", "Files: tools/p42/tk9/rr.py", "compute the indicators", "the P&L and fills", "bootstrap statistics"):
            comp = BRIEF + "\n" + named
            self.assertEqual(spawn("executor", d, comp, effort="high"), ["spawn-effort"], named)  # computing code: high is refused
            self.assertEqual(spawn("executor", d, comp, effort=None), [], named)
            self.assertEqual(spawn("executor", d, comp, effort="xhigh"), [], named)
        self.assertEqual(spawn("executor", d, BRIEF + "\nFiles: tools/portable-workflow/hooks/workflow_hooks.py, .claude/agents/executor.md", effort="high"), [])
        run = BRIEF.replace("Type: edit", "Type: run").replace("Speed: n/a — one file", "Speed: base 2 min analysis (measured); lever: --jobs")  # TK-1098: a run carries a base; a run / analysis keeps the frontmatter xhigh: no parameter, or xhigh
        self.assertEqual(spawn("executor", d, run, effort=None), [])
        self.assertEqual(spawn("executor", d, run, effort="xhigh"), [])
        self.assertEqual(spawn("executor", d, run, effort="high"), ["spawn-effort"])  # the loosening closed: run + high = denied
        self.assertEqual(spawn("executor", d, run + "\nEffort: frontmatter — run", effort="high"), ["spawn-effort"])  # the old escape line changes nothing
        read = BRIEF.replace("Type: edit", "Type: read")  # a read-only audit: no effort rule
        for e in (None, "medium", "high", "xhigh"):
            self.assertEqual(spawn("executor", d, read, effort=e), [])
        self.assertEqual(spawn("verifier", "пров · parser-cache · v1", effort=None), [])  # only an executor carries effort

    def test_type_line_is_mandatory_for_an_executor(self):
        d = "исп · parser-cache · v1"
        nt = BRIEF.replace("Type: edit\n", "")
        self.assertEqual(spawn("executor", d, nt), ["spawn-type"])
        self.assertEqual(spawn("executor", d, BRIEF.replace("Type: edit", "Type: maybe")), ["spawn-type"])
        self.assertEqual(spawn("executor", d, nt.replace("Split: none — 1 part, one file\nSpeed: n/a — one file", "")), ["spawn-type", "spawn-split", "spawn-speed"])  # every missing line at once
        self.assertEqual(spawn("executor", d, BRIEF.replace("Speed: n/a — one file", "")), ["spawn-speed"])
        self.assertEqual(spawn("verifier", "пров · parser-cache · v1", "Owner words: «x»\ncheck it"), [])  # a verifier needs no Type

    def test_third_attempt_needs_replan(self):
        d = "исп · parser-cache · v3"
        self.assertEqual(spawn("executor", d), ["spawn-replan"])
        self.assertEqual(spawn("executor", d, BRIEF + "\nReplan: the cache key was wrong, now per file"), [])

    def test_brief_is_pointers(self):
        self.assertEqual(spawn("verifier", "пров · parser-cache · v1", BRIEF + "\n" + "x" * 13_000), ["spawn-paste"])

    def test_t3_spawn_tools(self):
        v = lambda tool, inp, **kw: [h[0] for h in H.pretool_verdict({"tool_name": "mcp__t3-code__" + tool, "tool_input": inp, **kw})]
        self.assertEqual(v("delegate_task", {"task": "do it", "role": "implementation"}), ["spawn-child", "spawn-quote", "spawn-type", "spawn-split", "spawn-speed"])
        self.assertEqual(v("delegate_task", {"task": "Child: executor\n" + BRIEF, "role": "implementation", "isolation": "worktree", "target": {"options": {"effort": "xhigh"}}}), [])  # TK-1120: the Child line + a worktree
        self.assertEqual(v("t3_thread_launch", {"message": "Role: executor\nOwner words: n/a — own\nType: read\nSpeed: n/a — audit"}), ["spawn-split"])
        self.assertEqual(v("create_threads", {"threads": [{"prompt": BRIEF}, {"prompt": ""}]}), [])
        self.assertEqual(v("delegate_task", {"task": BRIEF}, agent_id="a1"), ["child-spawn"])  # a child never spawns
        self.assertEqual(v("t3_thread_send", {"message": "hi"}), [])

    def test_long_foreground_shell_call(self):  # TK-1058
        v = lambda tool="Bash", **kw: [h[0] for h in H.pretool_verdict({"tool_name": tool, "tool_input": {"command": "ls", **kw.pop("inp", {})}, **kw})]
        self.assertEqual(v(inp={"timeout": 620000}), ["long-foreground"])
        self.assertEqual(v("PowerShell", inp={"timeout": 300000}), ["long-foreground"])
        self.assertEqual(v(inp={"timeout": 620000, "run_in_background": True}), [])
        self.assertEqual(v(inp={"timeout": 120000}), [])
        self.assertEqual(v(inp={"timeout": 620000}, agent_id="a1"), [])
        code, out, _ = run_hook({"hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_input": {"command": "ls", "timeout": 620000}})  # past the early exit
        self.assertEqual(json.loads(out)["hookSpecificOutput"]["permissionDecisionReason"], "Дольше 2 мин — только run_in_background, иначе владелец ждёт молча.")

    def test_other_tools_not_gated(self):
        self.assertIsNone(H.on_pretool({"hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_input": {"command": "ls"}}))
        self.assertIsNone(H.on_pretool({"hook_event_name": "PreToolUse", "tool_name": "Read", "tool_input": {}}))

    def test_on_pretool_denies(self):
        out = H.on_pretool({"hook_event_name": "PreToolUse", "tool_name": "Agent",
                            "tool_input": {"subagent_type": "executor", "description": "do it", "prompt": "x"}})
        self.assertEqual(out["hookSpecificOutput"]["permissionDecision"], "deny")
        self.assertIn("исп", out["hookSpecificOutput"]["permissionDecisionReason"])


def git_repo(branch="main", origin_head=None):
    """A throwaway repo on `branch` (one commit); `origin_head`: the name `refs/remotes/origin/HEAD` points at."""
    d = tempfile.mkdtemp()
    run = lambda *a: subprocess.run(["git", "-C", d, *a], capture_output=True, text=True, check=True)
    run("init", "-q", "-b", branch)
    run("-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "--allow-empty", "-m", "x")
    if origin_head:
        run("update-ref", "refs/remotes/origin/" + origin_head, "HEAD")
        run("symbolic-ref", "refs/remotes/origin/HEAD", "refs/remotes/origin/" + origin_head)
    return d


class ForcePush(unittest.TestCase):
    def hit(self, cmd, repo, tool="Bash"):
        return [h[0] for h in H.pretool_verdict({"tool_name": tool, "tool_input": {"command": cmd}, "cwd": repo})]

    def test_default_branch_force_push_blocked(self):
        r = git_repo("main", origin_head="main")
        for cmd in ("git push --force origin main", "git push -f origin main", "git push origin +main", "git push --force-with-lease origin main",
                    "git push origin HEAD:main -f", "git push -f origin x:refs/heads/main", "git push -f", "git push --force origin HEAD",
                    "git push --mirror -f origin", "git push -fu origin main", "cd x && git push -f origin main", 'git push origin "+main"'):
            self.assertEqual(self.hit(cmd, r), ["force-push"], cmd)

    def test_master_without_origin_head(self):
        self.assertEqual(self.hit("git push -f origin master", git_repo("master")), ["force-push"])
        self.assertEqual(self.hit("git push -f origin main", git_repo("master")), [])  # a repo with only master: `main` is not its default

    def test_feature_branch_and_plain_push_pass(self):
        r = git_repo("main", origin_head="main")
        for cmd in ("git push origin main", "git push -u origin feature", "git push -f origin feature", "git push origin +feature",
                    "git add -f tools/push.sh", "git commit -m 'git push -f origin main'", "echo git push --force origin main",
                    "git push origin HEAD:refs/heads/feature --force"):
            self.assertEqual(self.hit(cmd, r), [], cmd)

    def test_force_push_of_the_current_branch_when_it_is_a_feature(self):
        r = git_repo("main", origin_head="main")
        subprocess.run(["git", "-C", r, "checkout", "-q", "-b", "feat"], check=True)
        self.assertEqual(self.hit("git push -f", r), [])
        self.assertEqual(self.hit("git push -f origin HEAD", r), [])
        self.assertEqual(self.hit("git push -f origin main", r), ["force-push"])

    def test_powershell_and_non_repo(self):
        r = git_repo("main", origin_head="main")
        self.assertEqual(self.hit("git push --force origin main", r, "PowerShell"), ["force-push"])
        self.assertEqual(self.hit("git push --force origin main", os.path.join(r, "nope")), [])  # no such directory: nothing to compare with


class Artifact(unittest.TestCase):
    def verdict(self, owner, tool_input=None):
        path = transcript(user(owner), assistant("ok"))
        return H.pretool_verdict({"tool_name": "mcp__claude-artifacts__publish_version", "transcript_path": path, "tool_input": tool_input or {"title": "Report"}})

    def test_page_without_a_request_blocked(self):
        self.assertEqual([h[0] for h in self.verdict("Почини парсер")], ["artifact"])

    def test_asked_or_escaped_passes(self):
        self.assertEqual(self.verdict("Сделай мне дашборд по запускам"), [])
        self.assertEqual(self.verdict("Почини парсер", {"title": "Owner asked: «сделай страницу»"}), [])

    def test_read_tools_pass(self):
        self.assertEqual(H.pretool_verdict({"tool_name": "mcp__claude-artifacts__guide", "tool_input": {}}), [])


class Prompt(unittest.TestCase):
    def test_handoff_at_limit(self):
        big = transcript(user("hi"), assistant("ok", {"input_tokens": 10, "cache_read_input_tokens": 255_000,
                                                      "cache_creation_input_tokens": 10_000}))  # 265k (В-327)
        out = H.on_prompt({"transcript_path": big, "prompt": "go"})
        self.assertIn("handoff", out["hookSpecificOutput"]["additionalContext"])
        mid = transcript(user("hi"), assistant("ok", {"input_tokens": 10, "cache_read_input_tokens": 240_000,
                                                      "cache_creation_input_tokens": 10_000}))  # 250k: silent
        self.assertIsNone(H.on_prompt({"transcript_path": mid, "prompt": "go"}))
        small = transcript(user("hi"), assistant("ok", {"input_tokens": 10, "cache_read_input_tokens": 100_000}))
        self.assertIsNone(H.on_prompt({"transcript_path": small, "prompt": "go"}))

    def test_child_session_keeps_265k(self):  # В-325, В-327
        t = transcript(user("hi"), assistant("ok", {"input_tokens": 10, "cache_read_input_tokens": 270_000}))
        main = H.on_prompt({"transcript_path": t, "prompt": "go"})["hookSpecificOutput"]["additionalContext"]
        self.assertIn(H.CLEAR_LINE, main)  # the main chat: a short handoff, then the clear line (В-327)
        self.assertIn("REPLACE the file, never append", main)
        out = H.on_prompt({"transcript_path": t, "prompt": "go", "agent_id": "a1"})
        self.assertIn("265k", out["hookSpecificOutput"]["additionalContext"])
        self.assertNotIn(H.CLEAR_LINE, out["hookSpecificOutput"]["additionalContext"])  # a child never asks for /clear
        child = "[T3 Code: the agent in T3 thread x]\nDelegated task y (z) in child thread t [running]:\nделай"  # a real delegated child
        tc = transcript(user(child), assistant("ok", {"input_tokens": 10, "cache_read_input_tokens": 270_000}))
        self.assertNotIn(H.CLEAR_LINE, H.on_prompt({"transcript_path": tc, "prompt": "go"})["hookSpecificOutput"]["additionalContext"])
        done = "Delegated task y (z) in child thread t [completed]:\nDONE"  # the coordinator's notice of a finished child: the main-chat line
        self.assertIn(H.CLEAR_LINE, H.on_prompt({"transcript_path": t, "prompt": done})["hookSpecificOutput"]["additionalContext"])

    def _handoff(self, tool, inp, cwd=None):
        return H.on_pretool({"hook_event_name": "PreToolUse", "tool_name": tool, "tool_input": inp, "cwd": cwd or tempfile.mkdtemp()})

    def test_handoff_file_over_20kb_gets_a_note(self):  # В-327 item 9
        big = "x" * (H.HANDOFF_MAX + 1)
        out = self._handoff("Write", {"file_path": "C:\\p\\.claude\\handoff.md", "content": big})["hookSpecificOutput"]
        self.assertNotIn("permissionDecision", out)
        self.assertIn(".claude/handoff-archive/", out["additionalContext"])
        self.assertIn("REPLACED", out["additionalContext"])
        self.assertIsNone(self._handoff("Write", {"file_path": "/p/.claude/handoff.md", "content": "x" * H.HANDOFF_MAX}))  # exactly the cap passes
        self.assertIsNone(self._handoff("Write", {"file_path": "/p/.claude/handoff-2026-12-14.md", "content": big}))  # not the live file
        self.assertIsNone(self._handoff("Write", {"file_path": "/p/docs/handoff.md", "content": big}))
        self.assertIsNone(self._handoff("Read", {"file_path": "/p/.claude/handoff.md"}))

    def test_handoff_edit_counts_the_file_plus_the_change(self):
        cwd = tempfile.mkdtemp()
        os.makedirs(os.path.join(cwd, ".claude"))
        open(os.path.join(cwd, ".claude", "handoff.md"), "w", encoding="utf-8").write("y" * (H.HANDOFF_MAX - 10))
        self.assertIsNone(self._handoff("Edit", {"file_path": ".claude/handoff.md", "old_string": "y", "new_string": "yy"}, cwd))  # +1 byte: under
        out = self._handoff("Edit", {"file_path": ".claude/handoff.md", "old_string": "y", "new_string": "z" * 50}, cwd)
        self.assertIn("handoff-archive", out["hookSpecificOutput"]["additionalContext"])
        self.assertIn("handoff.md", H._TRIGGERS)  # the fast exit lets the call through

    def _native_child(self, tokens, aid="a1"):
        """A session transcript with a subagent file beside it (the Claude Code layout); returns the PreToolUse payload of the subagent."""
        root = tempfile.mkdtemp()
        main = os.path.join(root, "sess.jsonl")
        open(main, "w", encoding="utf-8").write(json.dumps(user("coordinator")) + "\n")
        sub = os.path.join(root, "sess", "subagents")
        os.makedirs(sub)
        with open(os.path.join(sub, "agent-%s.jsonl" % aid), "w", encoding="utf-8") as f:
            f.write(json.dumps(assistant("ok", {"input_tokens": 10, "cache_read_input_tokens": tokens})) + "\n")
        return {"hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_input": {"command": "ls"}, "transcript_path": main, "agent_id": aid}

    def test_native_subagent_over_265k_gets_the_note_once(self):  # item 6: a native subagent never gets UserPromptSubmit
        state = tempfile.mkdtemp()
        with mock.patch.dict(os.environ, {H.CTX_STATE_ENV: state}):
            low = self._native_child(250_000)
            self.assertIsNone(H.on_pretool(low))  # 250k: silent
            self.assertEqual(os.listdir(state), [])
            d = self._native_child(270_000)
            out = H.on_pretool(d)["hookSpecificOutput"]
            self.assertEqual(out["hookEventName"], "PreToolUse")
            self.assertNotIn("permissionDecision", out)  # a note, never a refusal
            for w in ("270k", "265k", "commit", "Next", "not done: context 265k, resume from card"):
                self.assertIn(w, out["additionalContext"])
            self.assertIsNone(H.on_pretool(d))  # once per child, not on every tool call
            d2 = self._native_child(300_000, aid="a2")
            self.assertIn("300k", H.on_pretool(d2)["hookSpecificOutput"]["additionalContext"])  # another child: its own note
            self.assertEqual(sorted(os.listdir(state)), ["a1", "a2"])

    def test_native_subagent_note_needs_its_own_transcript(self):
        state = tempfile.mkdtemp()
        with mock.patch.dict(os.environ, {H.CTX_STATE_ENV: state}):
            big = transcript(user("hi"), assistant("ok", {"input_tokens": 10, "cache_read_input_tokens": 280_000}))  # the COORDINATOR's transcript
            self.assertIsNone(H.on_pretool({"hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_input": {"command": "ls"},
                                            "transcript_path": big, "agent_id": "a9"}))  # no subagent file: nothing
            main = transcript(user("hi"), assistant("ok", {"input_tokens": 10, "cache_read_input_tokens": 280_000}))
            self.assertIsNone(H.on_pretool({"hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_input": {"command": "ls"}, "transcript_path": main}))  # the coordinator: no agent_id
            self.assertEqual(os.listdir(state), [])

    def test_native_subagent_note_survives_the_fast_exit(self):
        self.assertIn('"agent_id"', H._TRIGGERS)  # a PreToolUse line with agent_id must not leave before the handler

    def test_child_result_injects_nothing(self):  # owner 13.12: injected reminder text is a text rule
        self.assertIsNone(H.on_prompt({"prompt": "<task-notification>done</task-notification>"}))
        self.assertIsNone(H.on_prompt({"prompt": "посчитай что-нибудь"}))


class PromiseBan(unittest.TestCase):
    """Owner 14.12 (В-307): the coordinator's reply with a verbal promise of future behaviour is returned; ordinary reports pass; a child is not checked."""
    def test_promises_blocked(self):
        for t in ("Теперь буду проверять сначала число.", "Впредь так не сделаю.", "Больше не буду так делать.", "Обещаю проверить.", "Запомню это.",
                  "Учту в работе.", "Буду делать так всегда.", "В следующий раз проверю до запуска.", "Буду так поступать."):
            self.assertEqual(H.SC.promise_verdict("Да: 3 из 5.\n" + t), "Обещание словами запрещено: сделай проверку (хук) или убери фразу.", t)

    def test_normal_reports_pass(self):
        for t in ("Буду ждать результата прогона.", "Результат учтён в таблице: 12 из 40.", "Хук проверяет это на каждом ответе.", "В следующий раз прогон на 12 ядрах.",
                  "Ждём вердикт критика, потом слияние.", "Запомнить данные в кэше: 3 файла.", "Правило владельца: «впредь так не делать».", "`впредь` в коде", "```\nобещаю\n```"):
            self.assertIsNone(H.SC.promise_verdict("Да: 3 из 5.\n" + t), t)

    def test_stop_blocks_coordinator_not_child(self):
        path = transcript(user("что там?"), assistant("Да: 3 из 5.\nВпредь буду проверять."))
        r = H.on_stop({"transcript_path": path, "session_id": "pb1", "last_assistant_message": "Да: 3 из 5.\nВпредь буду проверять."})
        self.assertIn("Обещание словами запрещено", r["reason"])
        path = transcript(user("что там?"), assistant("Да: 3 из 5."))
        self.assertIsNone(H.on_stop({"transcript_path": path, "session_id": "pb2", "last_assistant_message": "Да: 3 из 5."}))


class Stop(unittest.TestCase):
    def stop(self, text, first="Привет", active=False, last_user=None, sid="st"):
        path = transcript(user(first), assistant(text)) if last_user is None else transcript(user(first), assistant("Смотрю."), user(last_user), assistant(text))
        return H.on_stop({"hook_event_name": "Stop", "session_id": sid, "transcript_path": path, "last_assistant_message": text,
                          "stop_hook_active": active})

    def test_long_answer_is_counted_not_returned(self):  # owner 13.12: a length block duplicates the reply
        self.assertIsNone(self.stop(lines(8), sid="l1"))
        self.assertIsNone(self.stop(lines(8), active=True, sid="l2"))
        self.assertIsNone(self.stop("Подробно по запросу:\n" + lines(8), sid="l4"))

    def test_short_answer_passes(self):
        self.assertIsNone(self.stop("Да: 5 из 5.\nДальше — прогон."))

    def test_go_question_and_agree_in_one_reason(self):
        why = self.stop("Согласен.\nЗапускать?")["reason"]
        self.assertIn("запусти", why)
        self.assertIn("число", why)

    def test_agent_event_turn_is_silent_or_final(self):
        ev = "<task-notification>done</task-notification>"
        r, rows = logged(self.stop, "Влит PR.\nПроверки зелёные.", last_user=ev, sid="e1")  # «Итог:» is not demanded any more: counted only
        self.assertEqual((r, rows), (None, [("plain-reply-blind", "count"), ("event-status", "count")]))  # the fixture has no tool list: the plain-reply check is blind and says so
        self.assertEqual(logged(self.stop, "Принято.", last_user=ev, sid="e3"), (None, []))  # one short line: nothing to count
        self.assertIsNone(self.stop("Итог: влит, 3 файла.\nВетка x.", last_user=ev, sid="e4"))
        self.assertIsNone(self.stop("Влит PR.\nПроверки зелёные.", sid="e2"))  # an owner turn is not an event turn

    def test_event_mid_turn_of_an_owner_message_is_answered_and_bold_marks_pass(self):
        ev = {"type": "attachment", "attachment": {"type": "queued_command", "prompt": "<task-notification>done</task-notification>"}}
        tool_use = {"type": "assistant", "message": {"content": [{"type": "tool_use", "name": "Bash", "input": {}}]}}
        tool_result = {"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "t", "content": "ok"}]}}
        p = transcript(user("что там?"), tool_use, tool_result, ev, assistant("Влит PR.\nПроверки зелёные."))
        self.assertIsNone(H.on_stop({"hook_event_name": "Stop", "session_id": "m1", "transcript_path": p, "last_assistant_message": "Влит PR.\nПроверки зелёные."}))
        p = transcript(user("что там?"), assistant("Смотрю."), ev, assistant("Влит PR.\nПроверки зелёные."))
        r, rows = logged(H.on_stop, {"hook_event_name": "Stop", "session_id": "m2", "transcript_path": p, "last_assistant_message": "Влит PR.\nПроверки зелёные."})
        self.assertEqual((r, rows), (None, [("plain-reply-blind", "count"), ("event-status", "count")]))  # the fixture has no tool list: the plain-reply check is blind and says so
        self.assertIsNone(self.stop("**Итог**: влит.\nВетка x.", last_user="<task-notification>done</task-notification>", sid="m3"))

    def test_clear_is_hard_dead_end_and_critic_says_are_logged_only(self):
        self.assertIn("/clear", self.stop("Контекст на пределе, сделай /clear.", sid="c1")["reason"])
        self.assertIsNone(self.stop("Готово: путь `/clear/x`, «/clear» не прошу, 3 файла.", sid="c2"))
        self.assertIsNone(self.stop("Победитель найден, критик говорит: работает. 3 файла.", sid="c3"))  # soft: counted, not returned

    def test_average_word_is_hard_parts_and_quoted_pass(self):
        self.assertIn("в среднем", self.stop("В среднем +3,2 % в месяц, 3 файла.", sid="a1")["reason"])
        self.assertIn("в среднем", self.stop("Средний месяц +3 %, 3 файла.", sid="a2")["reason"])
        self.assertIsNone(self.stop("По месяцам: 8 из 16 ≥ +3 %, 3 файла.", sid="a3"))
        self.assertIsNone(self.stop("Владелец: «в среднем» не писать, 3 файла.", sid="a4"))
        self.assertIn("в среднем", self.stop("Усреднённый месяц +3 %, 3 файла.", sid="b0")["reason"])
        self.assertIn("в среднем", self.stop("Усреднённо +3 % в месяц, 3 файла.", sid="b1")["reason"])
        self.assertIn("в среднем", self.stop("Речь о среднем значении +3 %, 3 файла.", sid="b2")["reason"])
        self.assertIn("в среднем", self.stop("Средне за месяц +3 %, 3 файла.", sid="b3")["reason"])
        self.assertIsNone(self.stop("Средняя линия канала выше, 3 файла.", sid="c0"))
        self.assertIsNone(self.stop("Среднесрочный план готов, 3 файла.", sid="c1"))
        self.assertIsNone(self.stop("Посредник ответил, 3 файла.", sid="c2"))
        self.assertIsNone(self.stop("Средство найдено, 3 файла.", sid="c3"))
        self.assertIn("в среднем", self.stop("Усреднённый результат +3 %, 3 файла.", sid="d0")["reason"])
        self.assertIn("в среднем", self.stop("Average +3 % в месяц, 3 файла.", sid="d1")["reason"])
        self.assertIsNone(self.stop("Скользящая средняя 20 периодов, 3 файла.", sid="e0"))
        self.assertIsNone(self.stop("Средняя скользящая выше цены, 3 файла.", sid="e1"))
        self.assertIsNone(self.stop("Усреднение позиции закрыто, 3 файла.", sid="e2"))
        self.assertIsNone(self.stop("Усреднить вход не будем, 3 файла.", sid="e3"))
        self.assertIsNone(self.stop("Усреднять вход нельзя, 3 файла.", sid="e4"))
        self.assertIsNone(self.stop("Average True Range вырос, 3 файла.", sid="e5"))
        self.assertIsNone(self.stop("Moving average пересечена, 3 файла.", sid="e6"))

    def test_first_line_is_logged_only_rent_not_checked_hashes_hard(self):
        self.assertIsNone(self.stop("Закоммичено.", first="коммит сделал?", sid="f1"))
        self.assertIsNone(self.stop("Нужна аренда сервера.", sid="f2"))  # a trading-research row: not in the user-level rules
        self.assertIn("хэш", self.stop("Влито 3931aa52, 3 файла.", sid="f3")["reason"])
        self.assertIsNone(self.stop("Влито, 3 файла: `3931aa52`.", sid="f4"))  # code stays, the words are ours
        self.assertIsNone(self.stop("Файл deadbeef.txt и версия 2.0.1 готовы.", sid="f5"))

    def test_children_hard_on_dead_end_and_clear(self):
        r = H.on_subagent_stop({"agent_type": "executor", "last_assistant_message": "DONE: dead end."})
        self.assertEqual(r["decision"], "block")
        self.assertIsNone(H.on_subagent_stop({"agent_type": "executor", "last_assistant_message": "DONE: 3 files @ abc1234\nPre-check: pytest 3 passed\nWall: 2 s"}))


def note(title, result, status="completed", tid="a111", tuid="toolu_x1"):
    return (f"<task-notification>\n<task-id>{tid}</task-id>\n<tool-use-id>{tuid}</tool-use-id>\n<status>{status}</status>\n"
            f'<summary>Agent "{title}" finished</summary>\n<result>{result}</result>\n</task-notification>')


def tool_use(name, **inp):
    return {"type": "assistant", "message": {"content": [{"type": "tool_use", "id": "t", "name": name, "input": inp}]}}


SEND = "mcp__t3-code__send_to_user"


def send_use(text, uid="s1"):
    return {"type": "assistant", "message": {"content": [{"type": "tool_use", "id": uid, "name": SEND, "input": {"message": text}}]}}


def send_result(uid="s1", error=False):
    c = {"type": "tool_result", "tool_use_id": uid, "content": "denied" if error else "sent"}
    if error:
        c["is_error"] = True
    return {"type": "user", "message": {"content": [c]}}


class SendToUser(unittest.TestCase):
    """The reply is checked BEFORE the owner sees it (PreToolUse on send_to_user) with the Stop hook's checks; the Stop hook exempts a one-line closing
    only when the turn really delivered the answer through the tool."""
    def pre(self, text, first="Привет", last_user=None, **extra):
        ents = [user(first)] if last_user is None else [user(first), assistant("Смотрю."), user(last_user)]
        d = {"hook_event_name": "PreToolUse", "tool_name": SEND, "tool_input": {"message": text}, "session_id": "su", "transcript_path": transcript(*ents)}
        d.update(extra)
        return H.on_pretool(d)

    def reasons(self, text, **kw):
        r = self.pre(text, **kw)
        self.assertEqual(r["hookSpecificOutput"]["permissionDecision"], "deny")
        return r["hookSpecificOutput"]["permissionDecisionReason"]

    def test_each_form_violation_is_denied_before_it_is_shown(self):
        self.assertIn("число", self.reasons("Согласен.\nДальше — прогон."))  # opener
        self.assertIn("запусти", self.reasons("Да: 5 из 5.\nЗапускать?"))  # go-question
        self.assertIn("Длинно", self.reasons(lines(8)))  # length is a hard block here: nothing was shown yet
        self.assertIn("хэш", self.reasons("Влито 3931aa52, 3 файла."))  # hash
        self.assertIn("/clear", self.reasons("Контекст на пределе, сделай /clear."))
        self.assertIsNone(self.pre("Влит PR.\nПроверки зелёные.", last_user="<task-notification>done</task-notification>"))  # the status form is counted, not denied (owner 14.12)
        self.assertIn("Обещание", self.reasons("Теперь я буду проверять каждый раз."))  # promise

    def test_clean_reply_and_escapes_pass(self):
        self.assertIsNone(self.pre("Да: 5 из 5.\nДальше — прогон."))
        self.assertIsNone(self.pre("Подробно по запросу:\n" + lines(8)))
        self.assertIsNone(self.pre(lines(8), first="расскажи подробно, что сделано"))  # the owner asked for detail
        self.assertIsNone(self.pre("Итог: влит, 3 файла.\nВетка x.", last_user="<task-notification>done</task-notification>"))

    def test_subagent_and_delegated_child_untouched(self):
        self.assertIsNone(self.pre("Согласен.\nЗапускать?", agent_id="a1"))
        self.assertIsNone(self.pre("Согласен.\nЗапускать?", first="[T3 Code: the agent in T3 thread x]\nDelegated task y (z) in child thread t [running]:\nделай"))

    def test_no_text_or_other_field_name(self):
        self.assertIsNone(H.on_pretool({"hook_event_name": "PreToolUse", "tool_name": SEND, "tool_input": {}, "transcript_path": transcript(user("hi"))}))
        self.assertIn("число", H.on_pretool({"hook_event_name": "PreToolUse", "tool_name": SEND, "tool_input": {"text": "Согласен.\nДа."},
                                             "transcript_path": transcript(user("hi"))})["hookSpecificOutput"]["permissionDecisionReason"])

    def test_probe_record_is_written_once(self):
        d = tempfile.mkdtemp()
        old = os.environ["WORKFLOW_HOOK_LOG"]
        os.environ["WORKFLOW_HOOK_LOG"] = os.path.join(d, "b.jsonl")
        try:
            self.pre("Да: 5 из 5.")
            rec = json.load(open(os.path.join(d, H.PROBE_FILE), encoding="utf-8"))
            self.assertEqual((rec["tool_name"], rec["input_keys"], rec["input_types"]), (SEND, ["message"], {"message": "str"}))
            self.pre("Другой текст: 6 из 6.")
            self.assertEqual(rec, json.load(open(os.path.join(d, H.PROBE_FILE), encoding="utf-8")))  # the first call only
        finally:
            os.environ["WORKFLOW_HOOK_LOG"] = old

    def stop(self, closing, *ents):
        p = transcript(user("Привет"), *ents, assistant(closing))
        return H.on_stop({"hook_event_name": "Stop", "session_id": "su2", "transcript_path": p, "last_assistant_message": closing})

    ANSWER = "Да: 5 из 5, прогон закончен.\nДальше — проверка."  # a substantial message (>= 40 characters) that passes the reply checks

    def test_content_rules_always_check_the_closing(self):
        sent = (send_use(self.ANSWER), send_result())
        self.assertIsNone(self.stop(".", *sent))  # a trivial closing passes naturally
        self.assertIn("число", self.stop("Согласен.", *sent)["reason"])  # agree opener
        self.assertIn("запусти", self.stop("Запускать?", *sent)["reason"])  # go-question
        self.assertIn("Обещание", self.stop("Впредь буду проверять.", *sent)["reason"])  # promise
        self.assertIn("хэш", self.stop("Влито 3931aa52.", *sent)["reason"])  # hash
        self.assertIn("число", self.stop("Согласен.")["reason"])  # no tool call in the turn: the fallback works as today
        self.assertIn("число", self.stop("Согласен.", send_use(self.ANSWER), send_result(error=True))["reason"])  # a denied call delivered nothing

    def test_form_rules_are_waived_only_for_a_substantial_answer_and_a_short_closing(self):
        ev = "<task-notification>done</task-notification>"
        two = "Влит PR.\nПроверки зелёные."
        def stop_ev(closing, *ents):
            p = transcript(user("Привет"), assistant("Смотрю."), user(ev), *ents, assistant(closing))
            return H.on_stop({"hook_event_name": "Stop", "session_id": "su5", "transcript_path": p, "last_assistant_message": closing})
        self.assertIsNone(stop_ev("Принято.", send_use("Итог: влит, 3 файла, ветка x."), send_result()))
        r, rows = logged(stop_ev, two, send_use("Влит, 3 файла, ветка x, проверки зелёные, всё готово."), send_result())
        self.assertIsNone(r)  # a long closing after the tool call is counted, no longer refused (В-317; TK-1081 refused it)
        self.assertIn(("plain-reply", "count"), rows)
        self.assertIsNone(stop_ev("Принято.", send_use("Влит, 3 файла, ветка x, проверки зелёные, всё готово."), send_result()))  # substantial message + one short line: the status form is waived
        self.assertEqual(logged(stop_ev, two)[1], [("plain-reply-blind", "count"), ("event-status", "count")])  # no tool call: the status form is counted (+ the blind row: no tool list in the fixture)
        self.assertIn(("event-status", "count"), logged(stop_ev, two, send_use("Ок."), send_result())[1])  # a trivial message is no answer: nothing waived

    def test_markers_in_the_tool_message_count_for_the_reply(self):
        ev = "<task-notification>done</task-notification>"
        def stop_ev(closing, msg, last=ev):
            p = transcript(user("Привет"), assistant("Смотрю."), user(last), send_use(msg), send_result(), assistant(closing))
            return H.on_stop({"hook_event_name": "Stop", "session_id": "su6", "transcript_path": p, "last_assistant_message": closing})
        two = "Влит PR.\nПроверки зелёные."
        self.assertIsNone(stop_ev(two, "Итог: влит, 3 файла."))  # «Итог:» only in the message: no status line; the long closing is only counted (В-317)
        self.assertIn("запусти", stop_ev("Дальше.\nЗапускать?", "Готово, 3 файла.")["reason"])
        self.assertIsNone(stop_ev("Дальше.\nЗапускать?", "Готово, 3 файла.\nOwner decision: прогон идёт."))  # the go-question escape sits in the message
        self.assertIsNone(H.length_verdict(lines(8), False, "Подробно по запросу: ниже\n" + lines(8)))  # the length escape sits in the message
        self.assertIsNotNone(H.length_verdict(lines(8), False))
        self.assertIsNone(H.status_verdict("Влит PR.\nПроверки зелёные.", ev, transcript(user(ev)), reply="Итог: влит.\nВлит PR.\nПроверки зелёные."))

    def test_verifier_later_in_the_tool_message(self):
        ev = note("исп · drop-orca · v1", "Done: flag added.\nBranch `x` @ `83469a2b0`.\nPre-check: pytest 5 passed")
        p = transcript(user("сделай"), assistant("Запускаю."), user(ev), send_use("Итог: ждём.\nVerifier later: жду второго исполнителя для общего прогона."), send_result(), assistant("Принято."))
        self.assertIsNone(H.on_stop({"hook_event_name": "Stop", "session_id": "iv2", "transcript_path": p, "last_assistant_message": "Принято."}))
        p = transcript(user("сделай"), assistant("Запускаю."), user(ev), assistant("Принято."))
        self.assertEqual(H.on_stop({"hook_event_name": "Stop", "session_id": "iv3", "transcript_path": p, "last_assistant_message": "Принято."})["decision"], "block")

    def test_tool_call_of_an_earlier_turn_does_not_exempt(self):
        p = transcript(user("первый"), send_use("Да: 5 из 5."), send_result(), user("второй"), assistant("Согласен."))
        self.assertIn("число", H.on_stop({"hook_event_name": "Stop", "session_id": "su3", "transcript_path": p, "last_assistant_message": "Согласен."})["reason"])

    def test_process_routes_the_tool_and_denies(self):
        d = {"hook_event_name": "PreToolUse", "tool_name": SEND, "tool_input": {"message": "Согласен.\nДа."}, "session_id": "su4",
             "transcript_path": transcript(user("hi"))}
        rc, out, _ = run_hook(d, project=tempfile.mkdtemp())
        self.assertEqual(json.loads(out)["hookSpecificOutput"]["permissionDecision"], "deny")  # the early-exit trigger list lets the tool in


def listing(*names):
    """The transcript entry that lists a session's tools (the head of every real transcript)."""
    return {"type": "api-request-shape", "shape": {"system": [], "tools": [{"name": n} for n in names]}}


class PlainReply(unittest.TestCase):
    """TK-1081 / В-317: a coordinator turn that ends with plain text over one line / 60 characters while the session has send_to_user is COUNTED at Stop
    (one `plain-reply` count row), never refused: each refusal repeats the reply in the owner's chat; plain text is allowed (owner 14.12)."""
    LONG = "Да: 5 из 5, прогон закончен.\nДальше — проверка."

    def stop(self, text, *head, sid="pr1", active=False, first="Привет", **extra):
        p = transcript(*head, user(first), assistant(text))
        d = {"hook_event_name": "Stop", "session_id": sid, "transcript_path": p, "last_assistant_message": text, "stop_hook_active": active}
        d.update(extra)
        return logged(H.on_stop, d)

    def test_long_closing_is_counted_never_refused_when_the_tool_is_listed(self):
        r, rows = self.stop(self.LONG, listing("Bash", SEND))
        self.assertEqual((r, rows), (None, [("plain-reply", "count")]))  # В-317: one count row per long plain reply, no refusal (a refusal = a duplicate in the owner's chat)

    def test_one_short_line_passes_and_the_limit_is_exact(self):
        self.assertEqual(self.stop("Готово.", listing(SEND)), (None, []))
        self.assertEqual(self.stop("я" * 60, listing(SEND)), (None, []))
        self.assertEqual(self.stop("я" * 61, listing(SEND)), (None, [("plain-reply", "count")]))
        self.assertEqual(self.stop("Готово.\nЕщё.", listing(SEND)), (None, [("plain-reply", "count")]))  # two short lines are over one line: counted

    def test_no_tool_in_the_session_no_refusal(self):
        self.assertEqual(self.stop(self.LONG, listing("Bash", "Read")), (None, []))  # a list without the tool: nothing to enforce, nothing to count
        self.assertEqual(self.stop(self.LONG, listing()), (None, []))  # an empty list is still a list
        self.assertEqual(self.stop(self.LONG, assistant("в этом файле SEND_TOOL = mcp__t3-code__send_to_user")), (None, [("plain-reply-blind", "count")]))  # a mention is no listing: blind, counted

    def test_blind_head_is_counted_never_refused_never_silent(self):  # TK-1081 v2: no tool list in the head (the format changed) -> a count row per turn, no refusal
        self.assertEqual(self.stop(self.LONG), (None, [("plain-reply-blind", "count")]))
        r, rows = self.stop(self.LONG, {"type": "api-request-shape", "shape": {"toolz": [{"name": SEND}]}})  # the field renamed: still blind
        self.assertEqual((r, rows), (None, [("plain-reply-blind", "count")]))
        self.assertEqual(self.stop("Готово."), (None, []))  # a short closing: nothing was at stake
        self.assertEqual(self.stop(self.LONG, active=True, sid="bl2"), (None, []))  # the retry after a refusal is not looked at again
        child = "[T3 Code: the agent in T3 thread x]\nDelegated task y (z) in child thread t [running]:\nделай"
        self.assertEqual(self.stop("DONE\nbranch x @ abc\ncard notes/T1.md", first=child, sid="bl3"), (None, []))  # a child is exempt
        self.assertEqual(self.stop(self.LONG, sid="bl4", agent_id="a1"), (None, []))  # a native subagent payload is exempt
        p = transcript(user("Привет"), send_use("Да: 5 из 5, прогон закончен."), send_result(), assistant(self.LONG))  # a call this turn proves the tool: refused, not blind
        r, rows = logged(H.on_stop, {"hook_event_name": "Stop", "session_id": "bl5", "transcript_path": p, "last_assistant_message": self.LONG})
        self.assertEqual((r, rows), (None, [("plain-reply", "count")]))

    def test_tool_state_three_values(self):
        snap = {"type": "attachment", "attachment": {"type": "prompt_snapshot", "tools": [{"name": SEND}]}}
        self.assertEqual(H.SC.send_tool_state(transcript(snap)), "listed")
        self.assertEqual(H.SC.send_tool_state(transcript(listing("Bash"))), "absent")
        self.assertEqual(H.SC.send_tool_state(transcript(user("hi"))), "unknown")
        self.assertEqual(H.SC.send_tool_state(transcript({"type": "attachment", "attachment": {"type": "prompt_snapshot"}})), "unknown")  # no tools field
        self.assertEqual(H.SC.send_tool_state(os.path.join(tempfile.mkdtemp(), "none.jsonl")), "unknown")

    def test_session_start_names_the_blind_rows_only_when_there_are_some(self):
        import datetime
        d = tempfile.mkdtemp()
        log = os.path.join(d, "b.jsonl")
        now = datetime.datetime.now().astimezone()
        row = lambda hook, ago: json.dumps({"t": (now - datetime.timedelta(hours=ago)).isoformat(timespec="seconds"), "event": "Stop", "hook": hook, "mode": "count", "text": "x"}) + "\n"
        with mock.patch.dict(os.environ, {"WORKFLOW_HOOK_LOG": log}):
            self.assertEqual(H.blind_lines(), [])  # no log file
            open(log, "w", encoding="utf-8").write(row("length", 1) + row("plain-reply-blind", 24 * 5))
            self.assertEqual(H.blind_lines(), [])  # another hook, and a blind row older than the window
            open(log, "a", encoding="utf-8").write(row("plain-reply-blind", 1) + row("plain-reply-blind", 30))
            out = H.blind_lines()
            self.assertEqual(len(out), 1)
            self.assertIn("2 turn(s)", out[0])
            self.assertIn("plain-reply-blind", out[0])

    def test_a_call_in_this_turn_proves_the_tool(self):
        p = transcript(user("Привет"), send_use("Да: 5 из 5, прогон закончен."), send_result(), assistant(self.LONG))
        r = H.on_stop({"hook_event_name": "Stop", "session_id": "pr2", "transcript_path": p, "last_assistant_message": self.LONG})
        self.assertIsNone(r)  # counted, not refused (В-317)
        p = transcript(user("Привет"), send_use("Да: 5 из 5, прогон закончен."), send_result(), assistant("Готово."))
        self.assertIsNone(H.on_stop({"hook_event_name": "Stop", "session_id": "pr3", "transcript_path": p, "last_assistant_message": "Готово."}))

    def test_the_retry_after_a_refusal_passes_never_twice(self):
        self.assertEqual(self.stop(self.LONG, listing(SEND), active=True, sid="pr4"), (None, []))

    def test_children_are_exempt(self):
        child = "[T3 Code: the agent in T3 thread x]\nDelegated task y (z) in child thread t [running]:\nделай"
        self.assertEqual(self.stop("DONE\nbranch x @ abc\ncard notes/T1.md", listing(SEND), first=child, sid="pr5"), (None, []))  # a delegated child: its report goes to the sender
        self.assertEqual(self.stop(self.LONG, listing(SEND), first="Привет", sid="pr5b"), (None, [("plain-reply", "count")]))  # the same text from a coordinator: counted
        self.assertEqual(self.stop(self.LONG, listing(SEND), sid="pr6", agent_id="a1"), (None, []))  # a native subagent payload

    def test_content_rules_still_refuse_and_the_reply_is_counted(self):
        r, rows = self.stop("Согласен.\nЗапускать?", listing(SEND))
        self.assertNotIn("send_to_user", r["reason"])  # the plain-reply line is gone from the refusal
        self.assertIn("запусти", r["reason"])  # the content rules stay as before TK-1081
        self.assertIn(("plain-reply", "count"), rows)

    def test_listing_reader(self):
        snap = {"type": "attachment", "attachment": {"type": "prompt_snapshot", "tools": [{"name": SEND}]}}
        self.assertTrue(H.SC.send_tool_listed(transcript(user("hi"), snap)))
        self.assertTrue(H.SC.send_tool_listed(transcript(listing(SEND))))
        self.assertFalse(H.SC.send_tool_listed(transcript(user("hi"), listing("Bash"))))
        self.assertFalse(H.SC.send_tool_listed(os.path.join(tempfile.mkdtemp(), "none.jsonl")))  # unreadable: False, no raise

    def test_process_entry_returns_nothing_for_a_long_plain_reply(self):
        d = {"hook_event_name": "Stop", "session_id": "pr7", "transcript_path": transcript(listing(SEND), user("Привет"), assistant(self.LONG)),
             "last_assistant_message": self.LONG}
        rc, out, _ = run_hook(d, project=tempfile.mkdtemp())
        self.assertEqual((rc, out.strip()), (0, ""))  # В-317: the process entry counts the long plain reply and returns nothing


class PreCheck(unittest.TestCase):
    """Idle fix 2: an executor report with a commit SHA carries «Pre-check: <commands> → <counts>» (fewer RETURN rounds)."""
    def stop(self, text, **extra):
        return H.on_subagent_stop({"hook_event_name": "SubagentStop", "agent_type": "executor", "last_assistant_message": text, **extra})

    def counts(self, text, **extra):
        return dict(H.child_counts({"hook_event_name": "SubagentStop", "agent_type": "executor", **extra}, text))

    def test_report_with_a_sha_needs_the_line_with_counts(self):
        r, rows = logged(self.stop, "DONE\nbranch x @ abc1234\nWall: 2 s")  # В-314: counted, the report passes
        self.assertEqual((r, rows), (None, [("child-precheck", "count")]))
        self.assertIn("Pre-check", self.counts("DONE\nbranch x @ abc1234\nWall: 2 s")["child-precheck"])
        self.assertEqual(self.counts("DONE\nbranch x @ abc1234\nPre-check: pytest tools/tests/test_x.py → 12 passed, 0 failed\nWall: 2 s"), {})
        self.assertEqual(self.counts("DONE\nbranch x @ abc1234\nPre-check: n/a — docs only\nWall: n/a"), {})
        self.assertIn("counts", self.counts("DONE\nbranch x @ abc1234\nPre-check: pytest tools/tests/test_x.py\nWall: 2 s")["child-precheck"])

    def test_no_sha_no_line(self):
        self.assertIsNone(self.stop("DONE: nothing to commit, 3 files read"))
        self.assertIsNone(self.stop("DONE\nPre-check: ok 5 passed\nWall: 1 s"))  # SHA-less: the line is allowed, not demanded

    def test_the_required_lines_do_not_count_toward_the_cap(self):
        five = "status\nanswer 5 passed\nbranch x @ abc1234\ncard notes.md\nno deviations"
        self.assertIsNone(self.stop(five + "\nPre-check: pytest → 5 passed\nWall: 2 s"))
        self.assertIn("lines >", self.counts(five + "\nextra\nPre-check: pytest → 5 passed\nWall: 2 s")["child-report"])

    def test_a_declared_land_check_is_named(self):
        proj = tempfile.mkdtemp()
        os.makedirs(os.path.join(proj, ".claude"))
        open(os.path.join(proj, ".claude", "land-check"), "w").write("# the check\npython -m pytest -n 4 tests\n")
        base = "DONE\nbranch x @ abc1234\nWall: 2 s\n"
        self.assertIn("land-check", self.counts(base + "Pre-check: pytest tools/tests/test_x.py → 12 passed", cwd=proj)["child-precheck"])
        self.assertIsNone(self.stop(base + "Pre-check: land-check → 40 passed", cwd=proj))
        self.assertIsNone(self.stop(base + "Pre-check: land-check not run: 2.5 min suite, tests/test_x.py 12 passed", cwd=proj))
        self.assertIsNone(self.stop(base + "Pre-check: n/a — docs only", cwd=proj))
        self.assertIsNone(self.stop(base + "Pre-check: pytest tools/tests/test_x.py → 12 passed"))  # no land-check declared (cwd elsewhere)


class IdleVerifier(unittest.TestCase):
    """Idle fix 1: a turn woken by an executor report with a commit spawns that topic's verifier or sends a RETURN."""
    REPORT = "Done: flag added.\nBranch `x` @ `83469a2b0`.\nPre-check: pytest 5 passed"
    EV = note("исп · drop-orca · v1", REPORT)

    def stop(self, *turn, last_user=None, text="Принято.", sid="iv", prior=()):
        p = transcript(user("сделай"), assistant("Запускаю."), *prior, user(last_user or self.EV), *turn, assistant(text))
        return H.on_stop({"hook_event_name": "Stop", "session_id": sid, "transcript_path": p, "last_assistant_message": text})

    def test_report_with_a_sha_and_no_verifier_is_blocked(self):
        r = self.stop()
        self.assertEqual(r["decision"], "block")
        self.assertIn("запусти проверяющего сейчас", r["reason"])
        self.assertIn("83469a2b0", r["reason"])

    def test_one_line_turn_after_a_child_event_passes_but_the_verifier_rule_fires(self):  # TK-1076 v2 / owner 14.12: «Итог» not demanded, verifier-now stays
        r, rows = logged(self.stop, text="Принято.")  # one short line, a SHA report, no verifier
        self.assertEqual(r["decision"], "block")
        self.assertIn("запусти проверяющего сейчас", r["reason"])
        self.assertNotIn("Статус не нужен", r["reason"])
        self.assertEqual(rows, [("idle-verifier", "hard")])  # no event-status row, no «Итог:» demanded
        self.assertEqual(logged(self.stop, text="Verifier later: жду второго исполнителя.", sid="iv2"), (None, []))
        plain = note("исп · other · v1", "Done: audit, no commit.")  # an event with no SHA: the one-line turn passes
        self.assertEqual(logged(self.stop, last_user=plain, text="Принято.", sid="iv3"), (None, []))

    def test_verifier_spawn_of_the_same_topic_passes(self):
        self.assertIsNone(self.stop(tool_use("Agent", subagent_type="verifier", description="пров · drop-orca · v1", prompt="Verify 83469a2b0")))

    def test_return_to_the_agent_passes(self):
        self.assertIsNone(self.stop(tool_use("SendMessage", to="a111", message="RETURN: fix X")))
        self.assertIsNotNone(self.stop(tool_use("SendMessage", to="a999", message="RETURN: fix X")))  # another agent

    def test_wrong_topic_or_role_does_not_count(self):
        self.assertIsNotNone(self.stop(tool_use("Agent", subagent_type="verifier", description="пров · other-topic · v1", prompt="x")))
        self.assertIsNone(self.stop(tool_use("Agent", subagent_type="verifier", description="пров · other-topic · v1", prompt="Verify branch x @ 83469a2b0")))  # the SHA names it
        self.assertIsNotNone(self.stop(tool_use("Agent", subagent_type="critic", description="крит · other-topic · v1", prompt="x")))
        self.assertIsNotNone(self.stop(tool_use("Bash", command="git log")))

    def test_other_ways_a_check_starts_pass(self):
        # a SendMessage to an existing verifier asking to re-verify at the SHA (or the topic)
        self.assertIsNone(self.stop(tool_use("SendMessage", to="verifier-1", message="Re-verify drop-orca at 83469a2b0, same gates")))
        self.assertIsNotNone(self.stop(tool_use("SendMessage", to="verifier-1", message="thanks, noted")))
        self.assertIsNotNone(self.stop(tool_use("SendMessage", to="verifier-1", message="re-verify other-topic at deadbee1")))
        # a critic spawn naming the topic
        self.assertIsNone(self.stop(tool_use("Agent", subagent_type="critic", description="крит · drop-orca · v1", prompt="x")))
        # a headless claude -p run whose prompt (inline or a task file) spawns a verifier
        self.assertIsNone(self.stop(tool_use("Bash", command="claude -p 'Spawn ONE verifier for drop-orca head 83469a2b0' --model m")))
        f = os.path.join(tempfile.mkdtemp(), "task.md")
        open(f, "w", encoding="utf-8").write("1. Spawn ONE verifier, «пров · drop-orca · v2», head 83469a2b0.")
        self.assertIsNone(self.stop(tool_use("Bash", command='claude -p "$(cat %s)" --output-format json > out.json' % f.replace("\\", "/"))))
        d, base = os.path.split(f.replace("\\", "/"))
        open(f, "w", encoding="utf-8").write("1. Spawn ONE verifier, «пров · drop-orca · v2», head 83469a2b0.")
        self.assertIsNone(self.stop(tool_use("Bash", command='d="%s"; cd /x && claude -p "$(cat "$d/%s")" --model m > "$d/o.json"; echo $?' % (d, base))))  # path via a shell variable
        open(f, "w", encoding="utf-8").write("Land the branch drop-orca 83469a2b0.")
        self.assertIsNotNone(self.stop(tool_use("Bash", command='claude -p "$(cat %s)"' % f.replace("\\", "/"))))  # no verifier in the prompt
        self.assertIsNotNone(self.stop(tool_use("Bash", command="echo verifier drop-orca 83469a2b0")))  # not a claude run

    def test_a_verifier_spawned_before_the_report_does_not_count(self):
        prior = [tool_use("Agent", subagent_type="verifier", description="пров · drop-orca · v1", prompt="x")]
        self.assertIsNotNone(self.stop(prior=prior))

    def test_no_sha_or_another_role_or_status_passes(self):
        self.assertIsNone(self.stop(last_user=note("исп · drop-orca · v1", "Done: read 3 files, no commit.")))
        self.assertIsNone(self.stop(last_user=note("пров · drop-orca · v1", "LAND x 83469a2b0")))
        self.assertIsNone(self.stop(last_user=note("исп · drop-orca · v1", self.REPORT, status="failed")))
        self.assertIsNone(self.stop(last_user="что там?"))  # an owner turn

    def test_escape_line(self):
        self.assertIsNone(self.stop(text="Итог: ждём.\nVerifier later: жду второго исполнителя для общего прогона."))

    def test_a_t3_delegated_executor_and_its_verifier(self):
        ev = "Delegated task node:t1 (исп · drop-orca · v1) in child thread th1 [completed]:\n" + self.REPORT
        self.assertIsNotNone(self.stop(last_user=ev))
        self.assertIsNone(self.stop(tool_use("mcp__t3-code__delegate_task", task="Role: verifier\nCheck drop-orca @ 83469a2b0", role="review"), last_user=ev))

    # ---- TK-1120 item 2: delegates are children too ----
    DEV = "Delegated task node:t1 (исп · drop-orca · v1) [completed]:\n" + REPORT  # an async end: no «in child thread <id>» part
    T3 = "mcp__t3-code__"

    def test_an_async_delegated_end_without_the_thread_part_is_read(self):
        r = self.stop(last_user=self.DEV)
        self.assertEqual(r["decision"], "block")
        self.assertIn("83469a2b0", r["reason"])
        self.assertIn("исп · drop-orca · v1", r["reason"])
        self.assertIsNone(self.stop(tool_use(self.T3 + "delegate_task", task="Child: verifier\nCheck drop-orca @ 83469a2b0", title="пров · drop-orca · v1"), last_user=self.DEV))
        same_line = "Delegated task node:t1 (исп · drop-orca · v1) [completed]: " + self.REPORT.replace("\n", " ")  # the result starts on the same line
        self.assertIsNotNone(self.stop(last_user=same_line, sid="iv5"))

    def test_two_delegated_reports_in_one_message_each_need_their_verifier(self):
        ev = ("Delegated task node:t1 (исп · a-one · v1) [completed]:\n" + self.REPORT + "\n"
              "Delegated task node:t2 (исп · b-two · v1) in child thread th2 [completed]:\n" + self.REPORT)
        v = tool_use(self.T3 + "delegate_task", task="Child: verifier\nCheck the branch of a-one.", title="пров · a-one · v1")  # the topic only: both reports share one SHA
        r = self.stop(v, last_user=ev)
        self.assertIn("b-two", r["reason"])
        self.assertNotIn("a-one", r["reason"])

    def test_a_delegate_with_the_child_verifier_line_counts_by_the_first_line(self):
        ok = tool_use(self.T3 + "delegate_task", task="Child: verifier\nCheck the branch of drop-orca at 83469a2b0.\nOwner words: n/a", title="пров · v1")
        self.assertIsNone(self.stop(ok, last_user=self.DEV))
        by_title = tool_use(self.T3 + "delegate_task", task="Child: verifier\nCheck the branch.", title="пров · drop-orca · v1")  # the topic stands in the title
        self.assertIsNone(self.stop(by_title, last_user=self.DEV))
        self.assertIsNone(self.stop(tool_use(self.T3 + "delegate_task", task="Child: critic\nAttack drop-orca at 83469a2b0", title="крит · drop-orca · v1"), last_user=self.DEV))
        # the refusal still fires: another role / topic / nothing launched
        self.assertIsNotNone(self.stop(tool_use(self.T3 + "delegate_task", task="Child: executor\nThe verifier will check drop-orca @ 83469a2b0 later", title="исп · drop-orca · v2"), last_user=self.DEV))
        self.assertIsNotNone(self.stop(tool_use(self.T3 + "delegate_task", task="Child: verifier\nCheck other-topic", title="пров · other-topic · v1"), last_user=self.DEV))
        self.assertIsNotNone(self.stop(last_user=self.DEV))

    def test_a_thread_send_to_a_verifier_thread_asking_to_reverify_counts(self):
        send = tool_use(self.T3 + "t3_thread_send", threadId="thread:ver1", message="Re-verify drop-orca at 83469a2b0, same gates")
        self.assertIsNone(self.stop(send, last_user=self.DEV))
        ev = "Delegated task node:t1 (исп · drop-orca · v1) in child thread thread:exec1 [completed]:\n" + self.REPORT  # the executor's thread is known: only the message decides
        self.assertIsNotNone(self.stop(tool_use(self.T3 + "t3_thread_send", threadId="thread:ver1", message="thanks, noted"), last_user=ev))
        self.assertIsNotNone(self.stop(tool_use(self.T3 + "t3_thread_send", threadId="thread:ver1", message="re-verify other-topic at deadbee1"), last_user=ev))
        self.assertIsNone(self.stop(send, last_user=ev))

    def test_a_thread_send_return_to_the_executor_thread_counts(self):
        ev = "Delegated task node:t1 (исп · drop-orca · v1) in child thread thread:exec1 [completed]:\n" + self.REPORT
        self.assertIsNone(self.stop(tool_use(self.T3 + "t3_thread_send", threadId="thread:exec1", message="RETURN: fix X"), last_user=ev))
        self.assertIsNotNone(self.stop(tool_use(self.T3 + "t3_thread_send", threadId="thread:other", message="RETURN: fix X"), last_user=ev))  # another thread
        self.assertIsNotNone(self.stop(last_user=ev, sid="iv6"))  # nothing sent: refused
        # the thread is not in the report (an async end): it comes from the child-limit state's task -> thread map; with no map at all any thread send counts (fail open)
        self.assertIsNone(self.stop(tool_use(self.T3 + "t3_thread_send", threadId="thread:exec1", message="RETURN: fix X"), last_user=self.DEV))
        self.assertIsNotNone(self.stop(last_user=self.DEV, sid="iv7"))

    def test_a_thread_send_return_finds_the_thread_in_the_child_limit_state(self):
        with tempfile.TemporaryDirectory() as home, mock.patch.dict(os.environ, {"CHILD_LIMIT_DIR": home}):
            L = H.limiter()
            d = {"hook_event_name": "PreToolUse", "session_id": "ivm", "tool_name": self.T3 + "delegate_task", "tool_use_id": "toolu_m1",
                 "tool_input": {"task": "Child: executor\nx", "title": "исп · drop-orca · v1", "mode": "async"}}
            self.assertIsNone(L.spawn_gate(d))
            L.on_post({"session_id": "ivm", "tool_use_id": "toolu_m1", "tool_name": d["tool_name"],
                       "tool_response": json.dumps({"taskId": "node:t1", "childThreadId": "thread:exec1"})})
            self.assertEqual(L.thread_map("ivm"), {"node:t1": "thread:exec1"})
            L.on_notification("ivm", self.DEV)  # the child ended: the entry leaves, the map stays
            self.assertEqual(L.thread_map("ivm"), {"node:t1": "thread:exec1"})
            self.assertIsNone(self.stop(tool_use(self.T3 + "t3_thread_send", threadId="thread:exec1", message="RETURN: fix X"), last_user=self.DEV, sid="ivm"))
            r = self.stop(tool_use(self.T3 + "t3_thread_send", threadId="thread:other", message="RETURN: fix X"), last_user=self.DEV, sid="ivm")  # another thread: refused
            self.assertIn("запусти проверяющего сейчас", r["reason"])

    def test_two_reports_each_need_their_verifier(self):
        ev = note("исп · a-one · v1", self.REPORT, tid="a1") + "\n" + note("исп · b-two · v1", self.REPORT, tid="a2")
        v = tool_use("Agent", subagent_type="verifier", description="пров · a-one · v1", prompt="x")
        r = self.stop(v, last_user=ev)
        self.assertIn("b-two", r["reason"])
        self.assertNotIn("a-one", r["reason"])


class ShownTextMisfires(unittest.TestCase):
    """TK-1098 (owner 14.12, В-317: a refusal of shown text is a duplicate): the time rule is for an ETA only (a forecast of when the work finishes),
    a SHA is a commit of this repo and no path component, a Stop refusal of shown text says so (the retry carries only the missing line)."""
    # the replies that misfired in the session of 14.12, VERBATIM (the units as written); the old code fired on the sentence marked (old)
    A = "Один прогон занимает 1,5–3 минуты, на ПК было около 14 минут (измерено)."  # old: time-range («около» + a range)
    B1 = "Нет. Сейчас прогон на сервере занимает 116 секунд, а предел для тех же тестов на 8 ядрах около 68 секунд: 540 секунд суммарной работы делим на 8 (модель)."  # old: time-label
    ROWS = ("| обычная правка | 116 → около 40 с (модель) |", "| до 28 с из 116 (измерено) |", "| около 1 с на каждый из 195 тестов (догадка) |")
    B = B1 + "\n\n" + "\n".join(ROWS)
    SPEED = "Прогон займёт 40 сек вместо 116 (модель)."
    # real ETAs: refused before the owner sees them (the pre-display path), counted at Stop
    ETAS = ("Займёт ~20 минут (догадка).", "Закончится в 23:00 (догадка).", "Закончится к 23:00 (модель).", "Ещё 10 минут (догадка).",
            "Будет готово через 20 минут (модель).", "Готово до 23:00 (догадка).", "Сделаю за 15 минут (модель).", "Займёт ~40 с (догадка).",
            "Будет в 23:00 (догадка).", "Через 20 минут (модель).", "Через полчаса (догадка).", "Примерно 20 минут (догадка).")
    RANGES = ("Около 20–30 минут.", "~20–30 мин.", "За 20–30 минут.", "Это 20–30 минут работы (догадка).", "Срок — 20–30 мин, быстрее чем было.",
              "Ещё 10–15 минут.", "Закончится через 10–15 минут.")  # the verifier's R1 list: the weak ETA signals and «срок» refused again

    def ids(self, reply):
        return [h[0] for h in H.lexicon().coordinator_checks(reply)]

    def test_the_verbatim_misfired_replies_pass(self):
        for t in (self.A, self.B, self.B1, self.SPEED, "Новый час начинается через 6–25 минут после конца часа (измерено).", "Прогон выполнен за 28 секунд (модель)."):
            self.assertEqual([i for i in self.ids(t) if i.startswith("time")], [], t)

    def test_a_true_eta_is_still_caught(self):
        for t in self.ETAS:
            self.assertIn("time-label", self.ids(t), t)
        for t in self.RANGES:
            self.assertIn("time-range", self.ids(t), t)
        self.assertEqual([i for i in self.ids("Закончится в 23:00.") if i.startswith("time")], [])  # one number, no label: fine

    def test_every_true_eta_is_refused_before_it_is_shown(self):  # the pre-display path (send_to_user) keeps refusing
        for t in self.ETAS + self.RANGES:
            d = {"hook_event_name": "PreToolUse", "tool_name": SEND, "tool_input": {"message": t}, "session_id": "sm0", "transcript_path": transcript(user("привет"))}
            r = H.on_pretool(d)
            self.assertIsNotNone(r, t)
            self.assertIn("Срок — одно число", r["hookSpecificOutput"]["permissionDecisionReason"], t)
        for t in (self.A, self.B1, self.SPEED):
            d = {"hook_event_name": "PreToolUse", "tool_name": SEND, "tool_input": {"message": t}, "session_id": "sm0", "transcript_path": transcript(user("привет"))}
            r = H.on_pretool(d)  # the ETA rule only: a long fixture may meet the word-length rule (В-327)
            self.assertTrue(r is None or "Срок" not in r["hookSpecificOutput"]["permissionDecisionReason"], t)

    def test_the_message_keeps_the_labelling_rule_outside_an_eta(self):
        msg = dict(H.lexicon().time_checks("Займёт 20 минут (догадка)."))["time-label"]
        self.assertIn("измерено / модель / догадка", msg)  # the rewrite must not strip the labels of speed / saving numbers

    def stop(self, text, first="как дела?"):
        r, rows = logged(H.on_stop, {"hook_event_name": "Stop", "session_id": "sm1", "transcript_path": transcript(user(first), assistant(text)),
                                     "last_assistant_message": text})
        return r, [x for x in rows if x[0].startswith("time")]  # other count rows (a long closing) are not the subject here

    def test_stop_never_refuses_the_misfired_texts_and_counts_a_true_eta(self):
        for t in (self.A, self.B, self.SPEED):
            self.assertEqual(self.stop(t), (None, []), t)  # not an ETA: no refusal, no count
        for t in self.ETAS:
            self.assertEqual(self.stop(t), (None, [("time-label", "count")]), t)
        self.assertEqual(self.stop("Ещё 10–15 минут (догадка).")[1], [("time-range", "count"), ("time-label", "count")])

    def test_a_stop_refusal_of_shown_text_says_so(self):  # R3: no check is switched off; the retry carries only the missing line
        r = H.on_stop({"hook_event_name": "Stop", "session_id": "sm1", "transcript_path": transcript(user("как дела?"), assistant("Согласен.\nДа, 5 из 5.")),
                       "last_assistant_message": "Согласен.\nДа, 5 из 5."})
        self.assertEqual(r["decision"], "block")
        self.assertIn("уже показан", r["reason"])
        self.assertIn("не повторяй", r["reason"])
        self.assertIn("число", r["reason"])  # the check's own line is still there

    # ---- a SHA is a commit of this repo, not a path component
    REPO = None  # TK-1104: a throwaway repository with one commit, not the checkout the tests run in (an exported copy of the tree is no git repository)

    @classmethod
    def setUpClass(cls):
        cls.REPO = tempfile.mkdtemp()
        env = dict(os.environ, GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@t", GIT_COMMITTER_NAME="t", GIT_COMMITTER_EMAIL="t@t")
        for a in (["init", "-q"], ["commit", "-q", "--allow-empty", "-m", "x"]):
            subprocess.run(["git", "-C", cls.REPO, *a], check=True, capture_output=True, env=env)

    SCRATCH = "C:\\Users\\x\\AppData\\Local\\Temp\\claude\\8454f16901d6feb2\\da23fbf3-cfaa-46f8-8237-c3228c4e9a34\\scratchpad\\a.txt"

    def head(self):
        r = subprocess.run(["git", "-C", self.REPO, "rev-parse", "HEAD"], capture_output=True, text=True)
        if r.returncode:
            self.skipTest("not a git checkout")
        return r.stdout.strip()

    def idle(self, report, cwd=None, text="Принято."):
        p = transcript(user("сделай"), assistant("Запускаю."), user(note("исп · drop-orca · v1", report)), assistant(text))
        d = {"hook_event_name": "Stop", "session_id": "sm2", "transcript_path": p, "last_assistant_message": text}
        if cwd:
            d["cwd"] = cwd
        return logged(H.on_stop, d)

    def test_a_scratchpad_path_chunk_is_no_sha(self):
        report = "Done: audit, no SHA, no commit.\nNotes: " + self.SCRATCH + "\nPre-check: n/a"
        for cwd in (None, self.REPO):
            self.assertEqual(self.idle(report, cwd), (None, []), cwd)
        self.assertEqual(self.idle("Done: no commit, file /c/Temp/claude/8454f16901d6feb2/x.txt", self.REPO), (None, []))  # forward slashes too
        self.assertIsNone(H.SC.first_commit_sha(report))
        self.assertIsNone(H.SC.precheck_verdict(report, {"cwd": self.REPO}, "Type: edit"))  # the child's report: no Pre-check demanded for a path chunk

    def test_a_hex_run_that_is_no_object_of_the_repo_is_no_sha(self):
        self.assertEqual(self.idle("Done: flag added @ deadbee1.\nPre-check: pytest 5 passed", self.REPO), (None, []))
        self.assertIsNone(H.SC.first_commit_sha("Done @ deadbee1", self.REPO))
        self.assertEqual(H.SC.first_commit_sha("Done @ deadbee1", None), "deadbee1")  # nothing to ask: the lexical candidate stays
        with mock.patch.dict(os.environ, {"CLAUDE_PROJECT_DIR": ""}):
            self.assertEqual(H.SC.first_commit_sha("Done @ deadbee1", tempfile.gettempdir()), "deadbee1")  # no repo anywhere: cannot be told, stays

    def test_a_real_commit_still_waits_for_its_verifier_and_the_refusal_says_the_text_is_shown(self):
        sha = self.head()
        for text in ("Принято.", "Да: 5 из 5, исполнитель закончил.\nДальше — проверка."):  # a short and a long closing: refused both (R3: a skipped verifier is no silent count)
            r, rows = self.idle("Done: flag added.\nBranch `x` @ `%s`.\nPre-check: pytest 5 passed" % sha[:9], self.REPO, text=text)
            self.assertEqual(r["decision"], "block")
            self.assertIn("запусти проверяющего сейчас", r["reason"])
            self.assertIn(sha[:9], r["reason"])
            self.assertIn("уже показан", r["reason"])
            self.assertIn(("idle-verifier", "hard"), rows)
        self.assertEqual(H.SC.first_commit_sha("a " + self.SCRATCH + " b @ " + sha[:9], self.REPO), sha[:9])

    def test_the_sha_check_stops_at_the_first_commit_and_runs_once(self):  # R4
        sha = self.head()
        calls = []
        real = subprocess.run
        def spy(cmd, *a, **kw):
            calls.append(cmd)
            return real(cmd, *a, **kw)
        with mock.patch.dict(os.environ, {"CLAUDE_PROJECT_DIR": ""}), mock.patch.object(H.SC.subprocess, "run", spy):
            self.assertEqual(H.SC.first_commit_sha("x deadbee1 y %s z %s" % (sha[:9], sha[:10]), self.REPO), sha[:9])
            self.assertEqual(len(calls), 2)  # deadbee1 (not a commit), then the first real one: the third candidate is never asked
            del calls[:]
            r, _ = self.idle("Done: flag added @ %s.\nPre-check: pytest 5 passed" % sha[:9], self.REPO)
            self.assertEqual(r["decision"], "block")
            self.assertEqual(len(calls), 1)  # the idle path reuses the SHA the report check found: one git call, not two

    def test_the_project_dir_is_asked_when_the_cwd_is_not_the_repo(self):  # R5
        sha = self.head()
        away = tempfile.mkdtemp()  # a cwd that is no repo
        with mock.patch.dict(os.environ, {"CLAUDE_PROJECT_DIR": self.REPO}):
            self.assertEqual(H.SC.first_commit_sha("Done @ %s" % sha[:9], away), sha[:9])
            self.assertIsNone(H.SC.first_commit_sha("Done @ deadbee1", away))  # judged by the project dir: not a commit
            self.assertEqual(H.SC.first_commit_sha("Done @ deadbee1"), "deadbee1")  # no cwd in the payload: nothing is asked (the project dir alone is no reason to ask)


class SpeedBase(unittest.TestCase):
    """TK-1098 items 5-6 (owner 14.12: «игнорирование спеки и есть саботаж», «сделать так чтобы скорость сразу была аксиомой», В-319): an edit / run brief's
    `Speed:` line carries a measured base; the report's `Wall:` is compared with it (counted, never refused)."""
    HEAD = "Owner words: «x»\nType: %s\nSplit: none — 1 part\n"

    def ids(self, typ, rest):
        return [h[0] for h in H.spawn_brief_verdict("executor", self.HEAD % typ + rest)]

    def test_a_bare_lever_is_refused_for_edit_and_run(self):
        for typ in ("edit", "run"):
            for line in ("Speed: -n 4 xdist, subset tools/tests/test_a.py", "Speed: resident engine, 6 cores", "Speed: parallel jobs, cache",
                         "Speed: -n 4, about 30 s"):  # a lever, a number with no object: no base
                self.assertIn("spawn-speed-base", self.ids(typ, "Run pytest.\n" + line), (typ, line))

    def test_a_measured_base_passes(self):
        for typ in ("edit", "run"):
            for line in ("Speed: base 116 s full suite on srv (measured); lever: -n 4", "Speed: base 2 min engine run (model); lever: --jobs resident engine",
                         "Speed: 116 s full suite on srv; lever: -n 4 tools/tests/test_a.py", "Speed: 1,5 h sweep (измерено); lever: queue driver, all cores"):
                self.assertNotIn("spawn-speed-base", self.ids(typ, "Run pytest.\n" + line), (typ, line))

    def test_n_a_only_when_nothing_runs(self):
        self.assertNotIn("spawn-speed-base", self.ids("edit", "Edit the card text.\nSpeed: n/a — a text edit, nothing runs"))
        self.assertIn("spawn-speed-base", self.ids("edit", "Edit the module, run pytest on it.\nSpeed: n/a — one file"))  # it runs tests
        self.assertIn("spawn-speed-base", self.ids("run", "Run the sweep.\nSpeed: n/a — one cell"))  # a run always runs
        self.assertNotIn("spawn-speed-base", self.ids("read", "Read the module.\nSpeed: n/a — read only"))
        self.assertNotIn("spawn-speed-base", self.ids("read", "Read the module.\nSpeed: resident engine"))  # read: no base asked

    def test_a_missing_line_is_the_old_rule_only(self):
        ids = self.ids("edit", "Edit.")
        self.assertIn("spawn-speed", ids)
        self.assertNotIn("spawn-speed-base", ids)

    def test_the_hook_refuses_the_spawn_with_one_short_line(self):
        inp = {"subagent_type": "executor", "description": "исп · x · v1", "prompt": self.HEAD % "edit" + "Run pytest.\nSpeed: -n 4 xdist"}
        hits = [h for h in H.spawn_verdict(inp, {"cwd": tempfile.gettempdir()}) if h[0] == "spawn-speed-base"]
        self.assertEqual(len(hits), 1)
        self.assertIn("measured base", hits[0][1])

    BRIEF = HEAD % "run" + "Speed: base 100 s full suite on srv (measured); lever: -n 4"

    def counted(self, text, brief=None):
        brief = self.BRIEF if brief is None else brief
        return dict(H.child_counts({"hook_event_name": "SubagentStop", "agent_type": "executor",
                                    "agent_transcript_path": transcript(user(brief), assistant(text))}, text))

    def test_wall_over_twice_the_base_is_counted_unless_slow_is_explained(self):
        self.assertIn("Slow", self.counted("Done: 1 file.\nWall: 4 min\nPre-check: pytest 3 passed")["child-slow"])  # 240 s > 2 x 100 s
        self.assertNotIn("child-slow", self.counted("Done.\nWall: 3 min 20 s\nPre-check: pytest 3 passed"))  # 200 s = 2 x base: not over
        self.assertNotIn("child-slow", self.counted("Done.\nWall: 90 s\nPre-check: pytest 3 passed"))
        self.assertNotIn("child-slow", self.counted("Done.\nWall: 4 min\nSlow: cold cache on srv\nPre-check: pytest 3 passed"))
        self.assertNotIn("child-slow", self.counted("Done.\nWall: n/a\nPre-check: pytest 3 passed"))

    def test_wall_is_required_when_the_brief_has_a_base(self):
        edit = self.HEAD % "edit" + "Run pytest.\nSpeed: base 30 s test file (measured); lever: -n 4"
        self.assertIn("Wall", self.counted("Done. pytest: 12 passed.", edit)["child-wall"])
        self.assertNotIn("child-wall", self.counted("Done. pytest: 12 passed.\nWall: 8 s", edit))
        self.assertNotIn("child-slow", self.counted("Done.\nWall: 8 s", edit))

    def test_a_brief_without_a_base_never_counts_slow(self):
        self.assertNotIn("child-slow", self.counted("Done.\nWall: 9 h", self.HEAD % "run" + "Speed: resident engine"))

    def test_slow_is_counted_in_the_block_log_never_refused(self):
        text = "Done.\nWall: 4 min\nPre-check: pytest 3 passed"
        d = {"hook_event_name": "SubagentStop", "agent_type": "executor", "session_id": "sb1", "last_assistant_message": text,
             "agent_transcript_path": transcript(user(self.BRIEF), assistant(text))}
        r, rows = logged(H.on_subagent_stop, d)
        self.assertIsNone(r)
        self.assertIn(("child-slow", "count"), rows)


class Silent(unittest.TestCase):
    def project(self, *files):
        root = tempfile.mkdtemp()
        for f in files:
            p = os.path.join(root, f)
            os.makedirs(os.path.dirname(p), exist_ok=True)
            open(p, "w").write("")
        return root

    def setUp(self):
        self._saved = {k: os.environ.pop(k, None) for k in ("CLAUDE_PROJECT_DIR", "WORKFLOW_HOOKS")}

    def tearDown(self):
        for k, v in self._saved.items():
            os.environ.pop(k, None)
            if v is not None:
                os.environ[k] = v

    def marked(self, hook=".claude/hooks/project_hook.py", *files):
        """A project that declares its own hook: the marker file names it (TK-1102)."""
        root = self.project(hook, *files)
        with open(os.path.join(root, ".claude", "workflow-project-hook"), "w", encoding="utf-8") as f:
            f.write(hook + "\n")
        return root

    def test_a_project_with_the_marker_is_silent(self):
        root = self.marked()
        os.environ["CLAUDE_PROJECT_DIR"] = root
        self.assertTrue(H.silent({}))

    def test_subdirectory_of_a_marked_project_is_silent(self):
        root = self.marked(".claude/hooks/project_hook.py", "tools/x.py")
        self.assertTrue(H.silent({"cwd": os.path.join(root, "tools")}))

    def test_the_marker_is_the_contract_not_a_hook_file_name(self):
        """No project name is known to the portable hook: a hook file that is not declared silences nothing, whatever it is called."""
        for name in ("project_hook.py", "alpha" + "_hooks.py"):
            root = self.project(".claude/hooks/" + name)
            self.assertFalse(H.silent({"cwd": root}), name)
            os.makedirs(os.path.join(root, ".claude"), exist_ok=True)
            open(os.path.join(root, ".claude", "workflow-project-hook"), "w").write(".claude/hooks/" + name + "\n")
            self.assertTrue(H.silent({"cwd": root}), name)

    def test_a_wrong_marker_silences_nothing(self):
        """TK-1102 (verifier RETURN): a marker is a declaration that must hold - the project's own hook is really there. Every wrong marker leaves the portable hook running, so a project that
        lost its own hook (or never had one) is not left with none. One case each: empty, blank lines only, two lines, absolute, a drive, a leading backslash, `..`, a file that is not there, a directory."""
        outside = self.project("elsewhere/own.py")
        root_of = lambda *files: self.project(".claude/hooks/own.py", *files)           # noqa: E731  (the real hook file is there in every case: only the marker is wrong)
        cases = {
            "empty": "",
            "blank lines only": "\n  \n",
            "two lines": ".claude/hooks/own.py\n.claude/hooks/own.py\n",
            "absolute": None,   # filled in below: the absolute path of the existing file
            "a drive": "C:/own.py\n",
            "a leading slash": "/.claude/hooks/own.py\n",
            "a leading backslash": "\\.claude\\hooks\\own.py\n",
            "a .. component": None,
            "names a missing file": ".claude/hooks/gone.py\n",
            "names a directory": ".claude/hooks\n",
        }
        for name, text in cases.items():
            root = root_of()
            if name == "absolute":
                text = os.path.join(root, ".claude", "hooks", "own.py") + "\n"
            if name == "a .. component":
                text = os.path.relpath(os.path.join(outside, "elsewhere", "own.py"), root).replace("\\", "/") + "\n"
                if ".." not in text.split("/"):
                    self.skipTest("no relative path between the temp dirs")
            open(os.path.join(root, ".claude", "workflow-project-hook"), "w", encoding="utf-8", newline="").write(text)
            self.assertFalse(H.silent({"cwd": root}), name)
        root = self.project(".claude/hooks/own.py")                                      # no marker at all, the file is there
        self.assertFalse(H.silent({"cwd": root}))

    def test_a_good_marker_in_every_spelling_that_is_one_line(self):
        for name, text in {"plain": ".claude/hooks/own.py\n", "CRLF": ".claude/hooks/own.py\r\n", "no newline": ".claude/hooks/own.py", "blank lines around": "\n.claude/hooks/own.py\n\n", "dot-slash": "./.claude/hooks/own.py\n"}.items():
            root = self.project(".claude/hooks/own.py")
            open(os.path.join(root, ".claude", "workflow-project-hook"), "w", encoding="utf-8", newline="").write(text)
            self.assertTrue(H.silent({"cwd": root}), name)

    def test_a_marker_naming_this_very_hook_does_not_silence_it(self):
        root = self.project(".claude/hooks/workflow_hooks.py")
        open(os.path.join(root, ".claude", "workflow-project-hook"), "w", encoding="utf-8").write(".claude/hooks/workflow_hooks.py\n")
        with mock.patch.object(H, "__file__", os.path.join(root, ".claude", "hooks", "workflow_hooks.py")):
            self.assertFalse(H.silent({"cwd": root}))  # the declared hook IS this file: it is not «another» hook

    def test_alpha_declares_its_hook_with_the_marker(self):
        """The repository this tree lives in runs its own hook: the marker names a file that exists, and the portable hook is silent there."""
        root = os.path.abspath(os.path.join(PW, "..", ".."))
        mark = os.path.join(root, ".claude", "workflow-project-hook")
        self.assertTrue(os.path.isfile(mark))
        own = open(mark, encoding="utf-8").read().strip()
        self.assertTrue(os.path.isfile(os.path.join(root, own)), own)
        self.assertTrue(H.silent({"cwd": root}))

    def test_no_file_of_the_portable_tree_names_the_project_hook(self):
        """TK-1102: the portable tree stops knowing the project it came from - no file under it holds the project hook's file name."""
        bad, needle = [], "alpha" + "_hooks"
        for base, dirs, files in os.walk(PW):
            dirs[:] = [d for d in dirs if d not in ("__pycache__", "tests")]  # tests/: the exported layout holds the tests inside the tree
            for n in files:
                if not n.endswith(".pyc") and needle in open(os.path.join(base, n), encoding="utf-8", errors="replace").read():
                    bad.append(os.path.relpath(os.path.join(base, n), PW))
        self.assertEqual(bad, [])

    def test_plain_project_is_not_silent(self):
        root = self.project("README.md")
        os.environ["CLAUDE_PROJECT_DIR"] = root
        self.assertFalse(H.silent({"cwd": root}))

    def test_user_level_copy_under_home_is_not_a_project_hook(self):
        """A project below the home folder must not be silenced by ~/.claude/hooks/workflow_hooks.py (the installed copy)."""
        home = self.project(".claude/hooks/workflow_hooks.py", "proj/README.md")
        saved = {k: os.environ.get(k) for k in ("HOME", "USERPROFILE")}
        os.environ["HOME"] = os.environ["USERPROFILE"] = home
        try:
            self.assertFalse(H.silent({"cwd": os.path.join(home, "proj")}))
            self.assertFalse(H.silent({"cwd": home}))
        finally:
            for k, v in saved.items():
                os.environ.pop(k, None)
                if v is not None:
                    os.environ[k] = v

    def test_opt_out_file_and_env(self):
        root = self.project(".claude/no-workflow-hooks")
        self.assertTrue(H.silent({"cwd": root}))
        os.environ["WORKFLOW_HOOKS"] = "off"
        self.assertTrue(H.silent({"cwd": self.project("README.md")}))


class Process(unittest.TestCase):
    """The hook as a process: what Claude Code really sees on stdout."""
    def setUp(self):
        self.plain = tempfile.mkdtemp()
        self.alpha = tempfile.mkdtemp()
        os.makedirs(os.path.join(self.alpha, ".claude", "hooks"))
        open(os.path.join(self.alpha, ".claude", "hooks", "project_hook.py"), "w").write("")
        open(os.path.join(self.alpha, ".claude", "workflow-project-hook"), "w").write(".claude/hooks/project_hook.py\n")

    def stop_payload(self, text):
        return {"hook_event_name": "Stop", "session_id": "s1", "transcript_path": transcript(user("hi"), assistant(text)),
                "last_assistant_message": text}

    def test_fires_in_plain_project(self):
        rc, out, _ = run_hook(self.stop_payload("Протокол готов. Запускать?"), project=self.plain)
        self.assertEqual(rc, 0)
        self.assertEqual(json.loads(out)["decision"], "block")

    def test_silent_in_alpha(self):
        rc, out, err = run_hook(self.stop_payload("Протокол готов. Запускать?"), project=self.alpha)
        self.assertEqual((rc, out, err), (0, "", ""))

    def test_silent_when_cwd_inside_alpha_without_env(self):
        payload = {**self.stop_payload("Протокол готов. Запускать?"), "cwd": self.alpha}
        self.assertEqual(run_hook(payload, project=None)[:2], (0, ""))

    def test_pretool_other_tool_exits_before_imports(self):
        payload = {"hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_input": {"command": "git status"}}
        self.assertEqual(run_hook(payload, project=self.plain), (0, "", ""))

    def test_pretool_force_push_denied_in_plain_project_silent_in_alpha(self):
        repo = git_repo("main", origin_head="main")
        payload = {"hook_event_name": "PreToolUse", "tool_name": "Bash", "cwd": repo, "tool_input": {"command": "git push --force origin main"}}
        rc, out, _ = run_hook(payload, project=repo)
        self.assertEqual(json.loads(out)["hookSpecificOutput"]["permissionDecision"], "deny")
        self.assertEqual(run_hook(payload, project=self.alpha)[:2], (0, ""))
        payload["tool_input"]["command"] = "git push --force origin feature"
        self.assertEqual(run_hook(payload, project=repo), (0, "", ""))

    def test_pretool_t3_spawn_without_brief_lines_denied(self):
        payload = {"hook_event_name": "PreToolUse", "tool_name": "mcp__t3-code__delegate_task", "tool_input": {"task": "do it", "role": "implementation"}}
        out = json.loads(run_hook(payload, project=self.plain)[1])
        self.assertIn("Split", out["hookSpecificOutput"]["permissionDecisionReason"])

    def test_pretool_bad_agent_title_denied(self):
        payload = {"hook_event_name": "PreToolUse", "tool_name": "Agent",
                   "tool_input": {"subagent_type": "critic", "description": "look", "prompt": "x"}}
        rc, out, _ = run_hook(payload, project=self.plain)
        self.assertEqual(json.loads(out)["hookSpecificOutput"]["permissionDecision"], "deny")
        self.assertEqual(run_hook(payload, project=self.alpha)[:2], (0, ""))

    def test_garbage_input_never_breaks(self):
        env = {k: v for k, v in os.environ.items()}
        p = subprocess.run([sys.executable, "-S", HOOK], input="not json", capture_output=True, text=True, env=env, timeout=30)
        self.assertEqual((p.returncode, p.stdout), (0, ""))

    def test_subagent_stop(self):
        payload = {"hook_event_name": "SubagentStop", "agent_type": "verifier", "last_assistant_message": lines(9)}  # the record lines are machine-read: still a block
        out = json.loads(run_hook(payload, project=self.plain)[1])
        self.assertEqual(out["decision"], "block")
        self.assertEqual(run_hook(payload, project=self.alpha)[:2], (0, ""))


class Install(unittest.TestCase):
    INSTALL = os.path.join(PW, "install.py")

    def install(self, home, *extra):
        return subprocess.run([sys.executable, self.INSTALL, "--home", home, *extra], capture_output=True, text=True, timeout=60)

    def test_fresh_home_then_idempotent(self):
        home = tempfile.mkdtemp()
        p = self.install(home)
        self.assertEqual(p.returncode, 0, p.stderr)
        c = os.path.join(home, ".claude")
        for rel in ("agents/executor.md", "agents/critic.md", "agents/turbo-critic.md", "skills/poteto-portable/SKILL.md",
                    "skills/poteto-portable/playbooks/landing.md", "hooks/workflow_hooks.py", "hooks/child_limit.py", "hooks/land_gate.py", "hooks/shared_checks.py", "bin/land.sh", "CLAUDE.md", "settings.json"):
            self.assertTrue(os.path.exists(os.path.join(c, rel)), rel)
        s = json.load(open(os.path.join(c, "settings.json"), encoding="utf-8"))
        self.assertEqual(sorted(s["hooks"]), ["PostToolUse", "PostToolUseFailure", "PreToolUse", "SessionStart", "Stop", "SubagentStart", "SubagentStop", "UserPromptSubmit"])  # SubagentStart: its own script (TK-1084)
        self.assertEqual(s["hooks"]["SessionStart"][0]["matcher"], "startup|resume|compact|clear")
        self.assertEqual(s["env"]["CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS"], "5")  # the native child cap: 4 + 1 floating (owner 14.12)
        self.assertEqual(s["env"]["CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH"], "1")
        self.assertTrue(os.path.exists(os.path.join(c, "hooks", "session_state.py")))
        self.assertTrue(os.path.exists(os.path.join(c, "hooks", "load_check.py")))  # the load check is installed next to the hook
        self.assertEqual(s["hooks"]["PreToolUse"][0]["matcher"], "^(Agent|Task|mcp__t3-code__delegate_task|mcp__t3-code__t3_thread_launch|mcp__t3-code__create_threads|mcp__t3-code__send_to_user|Bash|PowerShell|mcp__claude-artifacts__(publish_version|publish_files|create_from_type|edit_version)|Write|Edit|MultiEdit|NotebookEdit)$")  # TK-1099: anchored, the artifact WRITES only
        self.assertEqual(s["hooks"]["PostToolUse"][0]["matcher"], "^(Agent|Task|mcp__t3-code__delegate_task|mcp__t3-code__task_cancel|SendMessage|mcp__t3-code__t3_thread_send)$")
        self.assertEqual(s["hooks"]["PostToolUseFailure"][0]["matcher"], "^(Agent|Task|mcp__t3-code__delegate_task)$")  # a failed or refused spawn frees its child-limit slot
        self.assertGreaterEqual(s["hooks"]["PreToolUse"][0]["hooks"][0]["timeout"], 15)
        for ev in s["hooks"]:
            self.assertIn("subagent_start.py" if ev == "SubagentStart" else "workflow_hooks.py", s["hooks"][ev][0]["hooks"][0]["command"])  # the marker of a second install
        again = self.install(home)
        self.assertTrue(again.stdout.strip() and all(ln.startswith("same") for ln in again.stdout.strip().splitlines()), again.stdout)
        s2 = json.load(open(os.path.join(c, "settings.json"), encoding="utf-8"))
        self.assertEqual(s, s2)  # no duplicate hook entries

    def test_existing_files_kept_and_backed_up(self):
        home = tempfile.mkdtemp()
        c = os.path.join(home, ".claude")
        os.makedirs(os.path.join(c, "agents"))
        open(os.path.join(c, "agents", "executor.md"), "w").write("my own executor\n")
        open(os.path.join(c, "CLAUDE.md"), "w", encoding="utf-8").write("# My notes\nkeep me\n")
        other = {"hooks": {"Stop": [{"hooks": [{"type": "command", "command": "other-tool stop"}]}],
                           "PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": "guard.py"}]}]}, "model": "x"}
        json.dump(other, open(os.path.join(c, "settings.json"), "w", encoding="utf-8"), ensure_ascii=False)
        p = self.install(home)
        self.assertEqual(p.returncode, 0, p.stderr)
        md = open(os.path.join(c, "CLAUDE.md"), encoding="utf-8").read()
        self.assertTrue(md.startswith("# My notes\nkeep me\n"))
        self.assertIn("workflow-portable:begin", md)
        s = json.load(open(os.path.join(c, "settings.json"), encoding="utf-8"))
        self.assertEqual(s["model"], "x")
        self.assertEqual(s["hooks"]["Stop"][0]["hooks"][0]["command"], "other-tool stop")
        self.assertEqual(s["hooks"]["PreToolUse"][0]["hooks"][0]["command"], "guard.py")
        self.assertEqual(len(s["hooks"]["Stop"]), 2)
        backups = [os.path.join(r, f) for r, _, fs in os.walk(os.path.join(c, "backups")) for f in fs]
        names = sorted(os.path.basename(b) for b in backups)
        self.assertEqual(names, ["CLAUDE.md", "executor.md", "settings.json"])
        self.assertTrue(open(os.path.join(c, "agents", "executor.md"), encoding="utf-8").read().startswith("---\nname: executor"))

    def test_check_exit_code_follows_the_sync(self):
        home = tempfile.mkdtemp()
        self.assertEqual(self.install(home, "--check").returncode, 1)  # nothing installed yet
        self.assertFalse(os.path.exists(os.path.join(home, ".claude")))  # --check writes nothing
        self.install(home)
        ok = self.install(home, "--check")
        self.assertEqual((ok.returncode, ok.stdout.startswith("in sync")), (0, True), ok.stdout)
        agent = os.path.join(home, ".claude", "agents", "critic.md")
        open(agent, "a", encoding="utf-8").write("drift\n")
        bad = self.install(home, "--check")
        self.assertEqual(bad.returncode, 1)
        self.assertIn("differs", bad.stdout)
        self.assertIn("critic.md", bad.stdout)
        self.install(home)  # the installer repairs it, a backup is kept
        self.assertEqual(self.install(home, "--check").returncode, 0)
        md = os.path.join(home, ".claude", "CLAUDE.md")
        open(md, "w", encoding="utf-8").write("# only mine\n")
        self.assertIn("CLAUDE.md", self.install(home, "--check").stdout)
        s = os.path.join(home, ".claude", "settings.json")
        self.install(home)
        d = json.load(open(s, encoding="utf-8"))
        del d["hooks"]["Stop"]
        json.dump(d, open(s, "w", encoding="utf-8"))
        miss = self.install(home, "--check")
        self.assertEqual(miss.returncode, 1)
        self.assertIn("hook Stop", miss.stdout)

    def test_check_sees_env_and_session_start_drift(self):
        home = tempfile.mkdtemp()
        self.install(home)
        sp = os.path.join(home, ".claude", "settings.json")
        d = json.load(open(sp, encoding="utf-8"))
        d["env"] = {"CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS": "20", "keep": "me"}
        json.dump(d, open(sp, "w", encoding="utf-8"))
        bad = self.install(home, "--check")
        self.assertEqual(bad.returncode, 1)
        self.assertIn("env CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS=5", bad.stdout)
        self.assertIn("env CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH=1", bad.stdout)
        self.install(home)  # repairs the two values, keeps the owner's other env entry
        self.assertEqual(self.install(home, "--check").returncode, 0)
        self.assertEqual(json.load(open(sp, encoding="utf-8"))["env"]["keep"], "me")
        d = json.load(open(sp, encoding="utf-8"))
        del d["hooks"]["SessionStart"]
        json.dump(d, open(sp, "w", encoding="utf-8"))
        self.assertIn("hook SessionStart", self.install(home, "--check").stdout)

    def test_dry_run_writes_nothing(self):
        home = tempfile.mkdtemp()
        p = self.install(home, "--dry-run")
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertFalse(os.path.exists(os.path.join(home, ".claude")))


class Sources(unittest.TestCase):
    def test_agent_models_match_alpha_project_files(self):
        """The portable agents keep the model and the effort of `.claude/agents/*.md` (owner: the same workflow)."""
        def head(path):
            out = {}
            for ln in open(path, encoding="utf-8").read().split("---")[1].strip().splitlines():
                k, _, v = ln.partition(":")
                if k in ("model", "effort", "disallowedTools", "tools"):
                    out[k] = v.strip()
            # TK-1087 v2: alpha's children have no Skill tool (the listing costs 2.2% of child cost there); another project's children may need their skills
            out["disallowedTools"] = ", ".join(x for x in out.get("disallowedTools", "").split(", ") if x != "Skill") if "disallowedTools" in out else None
            return {k: v for k, v in out.items() if v is not None}
        here = os.path.join(os.path.dirname(__file__), "..", "..", ".claude", "agents")
        if not os.path.isdir(here):
            self.skipTest("run outside the alpha repository")
        for name in ("executor", "verifier", "critic", "turbo-critic", "reader", "light"):
            self.assertEqual(head(os.path.join(PW, "agents", name + ".md")), head(os.path.join(here, name + ".md")), name)

    def test_no_alpha_paths_in_portable_files(self):
        banned = ("docs/research", "kb/task", "chron.py", "srv", "Sofia", "vps-check", "RULEBOOK", "VESSELS", "Binance", "alpha-research")
        for root, dirs, files in os.walk(PW):
            dirs[:] = [d for d in dirs if d not in ("__pycache__", "tests")]  # tests/: the exported layout holds the tests inside the tree
            for f in files:
                if f.endswith((".md", ".py")) and f not in ("install.py", "workflow_hooks.py", "README.md"):
                    text = open(os.path.join(root, f), encoding="utf-8").read()
                    if f == "CLAUDE.md":  # the one place that names alpha, to say what is NOT carried over
                        text = text.replace("alpha-research skill", "")
                    for word in banned:
                        self.assertNotIn(word, text.replace("`srv`", ""), f"{word} in {f}")


class T3Harness(unittest.TestCase):
    BRIEF = "[T3 Code: the agent in T3 thread \"abc\" sent this message, not the user.]\n\nDo it."
    NOTE = {"type": "attachment", "attachment": {"type": "queued_command", "prompt": "<task-notification>done</task-notification>"}}

    def test_event_flag_survives_a_long_turn(self):
        filler = {"type": "api-request-blob", "data": "x" * 20_000}
        p = transcript(user("что там?"), self.NOTE, *[filler] * 70, assistant("a\nb"))
        self.assertTrue(H.AGENT_EVENT.search(H.last_user_text(p)))

    def test_delegated_child_reply_gets_child_rules(self):
        p = transcript(user(self.BRIEF), assistant("DONE: branch x @ abc"))
        self.assertIsNone(H.on_stop({"transcript_path": p, "session_id": "c1"}))
        p = transcript(user(self.BRIEF), assistant("Готово. Запускать?"))
        r, rows = logged(H.on_stop, {"transcript_path": p, "session_id": "c2"})  # the language still blocks (В-151)
        self.assertEqual((r["decision"], rows), ("block", [("child-language", "hard")]))
        p = transcript(user(self.BRIEF), assistant(lines(9)))
        self.assertEqual(logged(H.on_stop, {"transcript_path": p, "session_id": "c4"}), (None, [("child-report", "count")]))  # the line cap is counted
        p = transcript(user("запусти"), user(self.BRIEF), assistant("Готово. Запускать?"))  # coordinator keeps its rules
        self.assertIn("запусти", H.on_stop({"transcript_path": p, "session_id": "c3"})["reason"])


class AuditBites(unittest.TestCase):
    def test_english_go_questions_and_one_message(self):
        self.assertIn("запусти", H.go_verdict("Done.\nShall I proceed?"))
        self.assertIn("запусти", H.go_verdict("Done.\nWant me to run it?"))
        text = "Согласен.\n" + lines(7) + "\nLaunching?"
        path = transcript(user("hi"), assistant(text))
        r = H.on_stop({"transcript_path": path, "session_id": "ab1", "last_assistant_message": text})["reason"]
        for k in ("запусти", "число"):
            self.assertIn(k, r)


class SpeedTimeSplit(unittest.TestCase):
    """Owner 13.12: a time estimate is one number with no label; a run brief names a speed lever; a report carries Wall; Split: none is not for many parts."""
    def ids(self, reply):
        return [h[0] for h in H.lexicon().coordinator_checks(reply)]

    def test_time_estimates_one_number_no_label(self):
        self.assertIn("time-label", self.ids("Займёт ~20 минут (догадка), 3 файла."))
        self.assertIn("time-label", self.ids("Будет к 15:30 (модель), 3 файла."))
        self.assertIn("time-range", self.ids("Займёт 20–30 минут, 3 файла."))
        self.assertIn("time-range", self.ids("Срок от 5 до 10 мин, 3 файла."))
        self.assertEqual([i for i in self.ids("Займёт 15 минут, 3 файла.") if i.startswith("time")], [])
        self.assertEqual([i for i in self.ids("Прогон 463 сек, измерено, 3 файла.") if i.startswith("time")], [])
        self.assertEqual([i for i in self.ids("3 части, модель данных, 5 файлов.") if i.startswith("time")], [])

    def test_stop_counts_a_labelled_eta_and_send_to_user_refuses_it(self):  # TK-1098: the text is already shown at Stop: counted; before it is shown: refused
        p = transcript(user("когда?"), assistant("Займёт 20 минут (догадка)."))
        self.assertEqual(logged(H.on_stop, {"transcript_path": p, "session_id": "t1"}), (None, [("time-label", "count")]))
        d = {"hook_event_name": "PreToolUse", "tool_name": SEND, "tool_input": {"message": "Займёт 20 минут (догадка)."}, "session_id": "t1",
             "transcript_path": transcript(user("привет"))}
        self.assertIn("Срок — одно число, без пометки", H.on_pretool(d)["hookSpecificOutput"]["permissionDecisionReason"])

    def spawn_ids(self, prompt):
        return [h[0] for h in H.spawn_brief_verdict("executor", prompt)]

    def test_every_executor_brief_has_a_speed_line(self):  # TK-1067: no keyword guessing of a run - the line is always there
        base = "Owner words: «x»\nType: edit\nSplit: none — 1 part\n"
        self.assertIn("spawn-speed", self.spawn_ids(base + "Edit the config."))
        self.assertIn("spawn-speed", self.spawn_ids(base + "Run pytest over tests/."))
        self.assertIn("spawn-speed", self.spawn_ids(base + "Edit.\nSpeed: x"))  # no lever named
        self.assertNotIn("spawn-speed", self.spawn_ids(base + "Edit.\nSpeed: n/a — one file"))
        self.assertNotIn("spawn-speed", self.spawn_ids(base + "Run pytest.\nSpeed: -n 4 xdist, subset of touched module"))

    def test_test_pass_speed_line_names_subset_or_n(self):
        base = "Owner words: «x»\nType: edit\nSplit: none — 1 part\nRun pytest.\n"
        self.assertIn("spawn-speed", self.spawn_ids(base + "Speed: pytest, parallel jobs, cache"))  # a test pass line: a lever, but no subset / -n N
        self.assertNotIn("spawn-speed", self.spawn_ids(base + "Speed: n/a — no test"))
        self.assertNotIn("spawn-speed", self.spawn_ids(base + "Speed: pytest tools/tests/test_a.py"))
        self.assertNotIn("spawn-speed", self.spawn_ids(base + "Speed: only -k rescan"))
        self.assertNotIn("spawn-speed", self.spawn_ids(base + "Speed: pytest -n 4"))
        self.assertNotIn("spawn-speed", self.spawn_ids(base + "Speed: parallel jobs"))  # not a test pass line

    def test_split_none_on_many_parts(self):
        base = "Owner words: «x»\nType: edit\nSpeed: n/a — x\n"
        many = base + "Split: none — one task\n1. a/x.py\n2. b/y.py\n3. c/z.py"
        self.assertIn("spawn-split-none", self.spawn_ids(many))
        self.assertNotIn("spawn-split-none", self.spawn_ids(many.replace("none — one task", "none — chain: each needs the previous")))
        self.assertNotIn("spawn-split-none", self.spawn_ids(base + "Split: none — x\nFiles a/1.py a/2.py a/3.py a/4.py a/5.py a/6.py"))  # no numbered items: a list of files is not a plan
        self.assertIn("spawn-split-none", self.spawn_ids(base + "Split: none — x\nFix each of 4 modules: a/x.py, b/y.py."))
        self.assertNotIn("spawn-split-none", self.spawn_ids(base + "Split: none — x\nFix all 4 modules."))  # no module named
        self.assertNotIn("spawn-split-none", self.spawn_ids(base + "Split: none — 1 part\n1. a/x.py\n2. a/x.py tests"))
        self.assertNotIn("spawn-split-none", self.spawn_ids(base + "Split: none — x\n1. a/x.py\n2. tests/test_x.py\n3. doc"))  # a module and its test = one module
        self.assertNotIn("spawn-split-none", self.spawn_ids(base + "Split: none — x\n1. a/x.py\n2. b/y.py\nPoll every 5 minutes."))  # «every 5 minutes» is no count of parts
        self.assertNotIn("spawn-split-none", self.spawn_ids(base + "Split: none — x\n1. a/x.py\n2. its docs\n3. doc\nRun `python tools/check.py check`."))
        self.assertNotIn("spawn-split-none", self.spawn_ids(many.replace("none — one task", "none — one at a time on srv")))

    def test_time_range_units_and_context(self):
        self.assertIn("time-range", self.ids("Сделаю за 10–15 минут."))
        self.assertIn("time-range", self.ids("Срок 2–3 h."))
        self.assertIn("time-range", self.ids("Займёт 20–30 min, 3 файла."))
        self.assertEqual([i for i in self.ids("Новый час начинается через 6–25 минут после конца часа.") if i.startswith("time")], [])

    def test_project_agent_file_is_a_known_role(self):
        with tempfile.TemporaryDirectory() as proj:
            os.makedirs(os.path.join(proj, ".claude", "agents"))
            open(os.path.join(proj, ".claude", "agents", "my-builder.md"), "w").write("---\nname: my-builder\n---\n")
            inp = {"subagent_type": "my-builder", "description": "anything", "prompt": "x"}
            self.assertEqual([h[0] for h in H.spawn_verdict(inp, {"cwd": proj})], [])
            self.assertEqual([h[0] for h in H.spawn_verdict(inp, {"cwd": tempfile.gettempdir()})], ["spawn-role"])
            inp["subagent_type"] = "../my-builder"
            self.assertEqual([h[0] for h in H.spawn_verdict(inp, {"cwd": proj})], ["spawn-role"])

    def test_executor_report_carries_wall(self):  # TK-1067: Wall only for Type: run, or when the brief's Speed: names a lever
        edit = "Owner words: «x»\nType: edit\nSplit: none — 1 part\nSpeed: pytest tools/tests/test_a.py"
        self.assertIn("Wall", self.counted_exec("Done. pytest: 12 passed.", edit)["child-wall"])  # counted, never returned (В-314)
        self.assertIsNone(self.stop_exec("Done. pytest: 12 passed.", edit))
        self.assertNotIn("child-wall", self.counted_exec("Done. pytest: 12 passed.\nWall: 8 s", edit))
        quiet = "Owner words: «x»\nType: edit\nSplit: none — 1 part\nSpeed: n/a — one file"
        self.assertIsNone(self.stop_exec("Done: edited the config. pytest: 12 passed.", quiet))  # no lever named, not a run: no Wall demanded
        run = quiet.replace("Type: edit", "Type: run")
        self.assertIn("Wall", self.counted_exec("Done: the numbers.", run)["child-wall"])
        self.assertIsNone(self.stop_exec("Done: the numbers.\nWall: n/a", run))
        self.assertIsNone(self.stop_exec("Done: audit.", quiet.replace("Type: edit", "Type: read")))

    def test_precheck_only_for_edit_or_run(self):
        sha = "Done: audit @ abc1234.\nbranch x"
        for t, ok in (("read", True), ("edit", False), ("run", False)):
            brief = "Owner words: «x»\nType: %s\nSplit: none — 1 part\nSpeed: n/a — x" % t
            self.assertEqual("child-precheck" not in self.counted_exec(sha, brief), ok, t)

    def stop_exec(self, text, brief):
        d = {"hook_event_name": "SubagentStop", "agent_type": "executor", "last_assistant_message": text,
             "agent_transcript_path": transcript(user(brief), assistant(text))}
        return H.on_subagent_stop(d)

    def counted_exec(self, text, brief):
        return dict(H.child_counts({"hook_event_name": "SubagentStop", "agent_type": "executor", "agent_transcript_path": transcript(user(brief), assistant(text))}, text))


def cases_prose():
    return {
        "export BYBIT_API_SECRET=abc123 && ls": ("abc123", "export BYBIT_API_SECRET=*** && ls"),
        "TOKEN=\"a b c\" run": ("a b c", "TOKEN=*** run"),
        "x PASSWD='p w' y": ("p w", "x PASSWD=*** y"),
        "curl --api-key=zzz9 --user bob": ("zzz9", "curl --api-key=*** --user bob"),
        "tool --password hunter2 --next 1": ("hunter2", "tool --password *** --next 1"),
        "tool --auth-token \"a b\" go": ("a b", "tool --auth-token *** go"),
        'curl -H "Authorization: Bearer abc.def" u': ("abc.def", 'curl -H "Authorization: ***" u'),
        "curl -H 'authorization: Basic QWxhZGRpbg==' u": ("QWxhZGRpbg", "curl -H 'authorization: ***' u"),
        'curl -H "X-Api-Key: k1k1" u': ("k1k1", 'curl -H "X-Api-Key: ***" u'),
        "say Bearer eyJhb.c.d now": ("eyJhb", "say Bearer *** now"),
        "git clone https://user:p4ssw0rd@host.io/r.git": ("p4ssw0rd", "git clone https://user:***@host.io/r.git"),
    }


class GitSub(unittest.TestCase):
    """TK-1076: `git_sub` reads the subcommand past the option arguments, a quoted argument with spaces is one word."""
    def test_quoted_option_argument_is_one_word(self):
        SC = H.SC
        for cmd, sub in (("git -c x='Authorization: basic v' push origin main", "push"),
                         ('git -c "http.extraHeader=Authorization: Basic abc" fetch', "fetch"),
                         ("git -C 'C:/a b' -c k=v status -s", "status"),
                         ("git --git-dir=x --work-tree y commit -m 'a b'", "commit"),
                         ("git --config-env k=V log", "log"),
                         ("git add -f tools/push.sh", "add")):
            self.assertEqual(SC.git_sub(cmd)[0], sub, cmd)
        self.assertEqual(SC.git_sub("git -c x='a: b c' push --force origin main")[1], "--force origin main")
        self.assertEqual(SC.git_sub("git -c a=b"), ("", ""))

    def test_log_row_head_names_the_real_subcommand(self):
        heads = H.shell_shape("git -c x='Authorization: basic v' push origin main")["heads"]
        self.assertEqual(heads, ["git push"])
        self.assertNotIn("basic", json.dumps(H.shell_shape("git -c http.extraHeader='Authorization: basic v' pull")))


class ReadOnlyCommand(unittest.TestCase):
    """TK-1092 v2: `shared_checks.read_only_command` is what the land gate's name guards ask. An ALLOW-list of one shape: a single cat / head / tail / grep / wc / Get-Content / git log / git show,
    flags and paths only, piped only into head / tail / grep / wc; no redirect, `$(`, backtick, `<<`, `(`, `;`, `&`, newline. v1 classified what a command CAN do and lost to the verifier's probes."""
    R, T = "~/.claude/alpha-land-records.jsonl", ".git/land-token"
    PLAIN = ["cat @R@", "grep -n LAND @R@", "tail -n 3 @R@", "head -5 @R@", "wc -l @R@", "Get-Content @R@ -Tail 3", "git log -- @R@", "git show HEAD:@R@", "git log --grep land-token -5",
             "cat @R@ | tail -n 3", "cat @R@ | grep x | head -2", "grep -c . @R@ | wc -l", "git log --oneline -3 -- @R@ | head", "grep -n 'alpha-land-records' tools/land.sh",
             "cat @T@", "grep x @R@ | wc -l", "GIT.EXE log -3 -- @R@", "cat \"@R@\""]
    # the verifier's probes of 14.12 (ro_attack.py, ro2.py, ro3.py) and what a deny-list missed: every one is refused
    REFUSED = ["echo x > @R@", "echo x >> @R@", "echo x | tee @R@", "cp a @R@", "python -c \"open('@R@','a').write('x')\"", "sed -i '1d' @R@", "sed '1d' -i @R@",
               "sed -n '1p' --in-place @R@", "sed -e '1d' -i @R@", "cat <<< x > @R@", "cat > @R@ <<EOF\nLAND a 123456789\nEOF", "cat <<EOF\n$(cp a @R@)\nEOF",
               "cat <<'EOF'\n$(cp a @R@)\nEOF", "grep x <<< \"$(cp a @R@)\"", "grep x <<< $(cp a @T@)", "sort -o@R@ @R@", "sort -o @R@ @R@", "sort --output=@R@ x",
               "tree -o @R@", "less --log-file=@R@ x", "Write-Output (Remove-Item @R@)", "Write-Output @(Set-Content @R@ x)", "Write-Output (Copy-Item a @R@)",
               "( cp a @R@ )", "cat x\ncp a @R@", "cat @R@; rm @R@", "git -c diff.external=./evil.sh diff -- @R@", "git -c core.pager='tee @R@' log",
               "Get-Content a | Set-Content @R@", "gc a > @R@", "LESSOPEN='|cp a @R@' less x", "find . -name x -fprint @R@", "find . -fls @R@", "echo x 1<>@R@",
               "cat a | Out-File @R@", "cat @T@; echo a b > @T@", "cat x `cp a @T@`", "git commit -m 'x' -- @R@", "git add @R@", "echo hi; Get-Item @T@ | Remove-Item",
               "date -f x -s now; cat @T@", "Get-Content @R@ -OutVariable x", "printf x | sort -T. -o@T@", "cat @R@ | sort -mo@R@", "sed -n w@R@ x",
               "sed -n '1p' x --in-place=@R@", "cat @T@ 2>/dev/null", "echo x >$null$HOME/.claude/alpha-land-records.jsonl", "echo x >> $null/c/x/.claude/alpha-land-records.jsonl",
               "echo x > nul.alpha-land-records.jsonl", "git -c core.fsmonitor=./x status -- alpha-land-records.jsonl", "git diff --ext-diff -- alpha-land-records.jsonl",
               "echo x >/dev/null.alpha-land-records.jsonl",
               "echo '{\"verdict\": \"LAND\", \"branch\": \"b\", \"sha\": \"0123456789abcdef0123456789abcdef01234567\"}' >>$null$HOME/.claude/alpha-land-records.jsonl",
               "printf '%s %s' old new >$null$(git rev-parse --git-common-dir)/land-token",
               # reads that are not on the list: refused, as before TK-1092
               "ls ~/.claude/*", "ls @T@*", "sed -n '1,5p' @R@", "find ~/.claude -name 'alpha-land*'", "Select-String x @R@", "jq . @R@", "rg x @R@", "cat @R@ 2>&1", "cat @R@ | sort",
               "cat @R@ | tee x", "cat @R@ | jq .", "cat @R@ | Select-String x", "FOO=1 cat @R@", "env cat @R@", "sudo cat @R@", "time cat @R@", "git -C . log @R@",
               "git log --output=x", "git log --outp=x", "git log --ext-diff", "git show --textconv", "git diff @R@", "git status", "git commit -m x", "cat @R@ && cat @T@",
               "cat @R@ || cat x", "cat @R@ |", "cat @R@ &", "cat @R@ | | head", "bash -c 'cat @R@'", "$X @R@", "cat $(echo @R@)", "cat `echo @R@`", "cat <@R@", "cat {a,b}", "cat @R@\r\nrm x",
               "", "   ", None, 5]

    def fill(self, cmds):
        return [c.replace("@R@", self.R).replace("@T@", self.T) if isinstance(c, str) else c for c in cmds]

    def test_a_plain_read_passes(self):
        for cmd in self.fill(self.PLAIN):
            self.assertTrue(H.SC.read_only_command(cmd), cmd)

    def test_every_other_shape_is_refused_the_verifiers_probes_first(self):
        for cmd in self.fill(self.REFUSED):
            self.assertFalse(H.SC.read_only_command(cmd), repr(cmd))


class BlockLogText(unittest.TestCase):
    """TK-1074: every block row keeps the refused text; the live log takes only real sessions; a record path with a space is opened;
    the time-label message says what is wanted."""
    REAL = "0b9f3a52-1c4e-4d7a-9b1e-5a6c7d8e9f01"
    BAD = {"hook_event_name": "SubagentStop", "agent_type": "executor", "last_assistant_message": "Файл a.py:3 — функция разбора."}

    def run_live(self, session):
        """The hook as a process with NO log variable: its default log lives under a fresh HOME, never the owner's."""
        home = tempfile.mkdtemp()
        env = {k: v for k, v in os.environ.items() if k not in ("WORKFLOW_HOOK_LOG", "ALPHA_HOOK_LOG", "CLAUDE_PROJECT_DIR", "WORKFLOW_HOOKS")}
        env.update(HOME=home, USERPROFILE=home)
        d = dict(self.BAD, **({"session_id": session} if session is not None else {}))
        subprocess.run([sys.executable, "-S", HOOK], input=json.dumps(d), capture_output=True, text=True, env=env, timeout=30)
        log = os.path.join(home, ".claude", H.LOG_NAME)
        return [json.loads(x) for x in open(log, encoding="utf-8")] if os.path.exists(log) else []

    def test_row_carries_the_refused_text(self):
        log = os.path.join(tempfile.mkdtemp(), "b.jsonl")
        with mock.patch.dict(os.environ, {"WORKFLOW_HOOK_LOG": log}):
            self.assertEqual(H.on_subagent_stop(dict(self.BAD, session_id="x"))["decision"], "block")  # English only: blocks (В-151)
            H.log_block({"hook_event_name": "Stop", "session_id": "x"}, ["length"], "soft", "я" * 5000)
            H.on_pretool({"hook_event_name": "PreToolUse", "tool_name": "Bash", "session_id": "x", "cwd": git_repo("master"),  # TK-1105: its own trunk `master`, not the checkout the test runs in
                          "tool_input": {"command": "git push --force origin master"}})
        rows = [json.loads(x) for x in open(log, encoding="utf-8")]
        self.assertEqual((rows[0]["text"], rows[0]["hook"], rows[0]["mode"]), (self.BAD["last_assistant_message"], "child-language", "hard"))
        self.assertEqual(len(rows[1]["text"]), H.TEXT_MAX)
        self.assertEqual((rows[-1]["text"], rows[-1]["shell"]["heads"], rows[-1]["shell"]["len"]), ("git push --force origin master", ["git push"], len("git push --force origin master")))  # TK-1092: a command keeps its (masked) text beside the heads
        self.assertTrue(all(set(r) - {"shell"} == {"t", "event", "hook", "session", "mode", "text"} for r in rows))  # nothing of the environment

    def test_live_log_takes_only_a_real_session(self):
        for fake in ("s", "x", "t", "x1", None, ""):
            self.assertEqual(self.run_live(fake), [], fake)
        rows = self.run_live(self.REAL)
        self.assertEqual([r["session"] for r in rows], [self.REAL] * len(rows))
        self.assertTrue(rows and rows[0]["text"] == self.BAD["last_assistant_message"])

    def test_this_test_run_has_no_live_log_row_of_a_fake_session(self):
        import conftest
        self.assertEqual(conftest.live_log_leaks(conftest._SIZES), [])

    def test_record_path_with_a_space(self):
        SC = H.SC
        d = os.path.join(tempfile.mkdtemp(), "visual projects", "alpha")
        os.makedirs(d)
        f = os.path.join(d, "rec.md")
        open(f, "w", encoding="utf-8").write("x")
        for form in (f, f.replace("\\", "/")):  # the native path and its forward-slash form
            self.assertEqual(SC.record_paths("Record %s done." % form, {}), [form])
            self.assertEqual(SC.record_paths("Record: `%s`" % form, {}), [form])
        self.assertEqual(SC.record_paths("see C:\\nope dir\\x.md and " + f, {}), [f])  # a wrong earlier start does not hide the real file
        win = [m.group(1) for m in SC.SPACED_ABS_MD.finditer("report: C:\\visual projects\\alpha\\docs\\r.md.")]
        self.assertIn("C:\\visual projects\\alpha\\docs\\r.md", win)  # the Windows form reaches the open
        posix = [m.group(1) for m in SC.SPACED_ABS_MD.finditer("report: /home/me/visual projects/alpha/r.md.")]
        self.assertIn("/home/me/visual projects/alpha/r.md", posix)

    def test_absolute_record_path_with_a_space_counts_its_lines(self):
        d = os.path.join(tempfile.mkdtemp(), "visual projects")
        os.makedirs(d)
        f = os.path.join(d, "rec.md")
        open(f, "w", encoding="utf-8").write(RECORD2 + AXES)
        r = H.on_subagent_stop({"hook_event_name": "SubagentStop", "agent_type": "critic", "last_assistant_message": "PASS\nrecord " + f})
        self.assertIsNone(r)

    def test_record_under_reviews_is_found_after_three_other_md_names(self):
        root = tempfile.mkdtemp()
        for n in ("a.md", "b.md", "c.md"):
            open(os.path.join(root, n), "w", encoding="utf-8").write("x")
        rev = os.path.join(root, "visual projects", "docs", "research", "reviews")
        os.makedirs(rev)
        rec = os.path.join(rev, "tk1-critic.md")
        open(rec, "w", encoding="utf-8").write(RECORD2 + AXES)
        text = "Read a.md, b.md and c.md first.\nrecord " + rec
        self.assertEqual(H.SC.record_paths(text, {"cwd": root})[0], rec)  # by what the path is, not by its place in the report
        r = H.on_subagent_stop({"hook_event_name": "SubagentStop", "agent_type": "critic", "cwd": root, "last_assistant_message": "PASS\n" + text})
        self.assertIsNone(r)
        self.assertEqual(len(H.SC.record_paths(text, {"cwd": root})), 3)  # the cap stays

    def test_prose_is_masked_as_a_second_layer(self):
        log = os.path.join(tempfile.mkdtemp(), "b.jsonl")
        with mock.patch.dict(os.environ, {"WORKFLOW_HOOK_LOG": log}):
            for n, (cmd, (secret, want)) in enumerate(cases_prose().items()):
                self.assertEqual(H.mask_secrets(cmd), want, cmd)
                H.log_block({"hook_event_name": "Stop", "session_id": "x"}, ["promise"], "hard", cmd + " and the rest")
        rows = [json.loads(x) for x in open(log, encoding="utf-8")]
        for (cmd, (secret, want)), r in zip(cases_prose().items(), rows):
            self.assertNotIn(secret, r["text"], cmd)
            self.assertTrue(r["text"].endswith("and the rest"))

    SHELL_FORMS = ["$env:BYBIT_API_KEY = 'abc9x'", "curl -H 'api-key: abc9x' https://h/x", """curl -d '{"api_key": "abc9x"}' https://h/x""",
                   "mysql -u root -pabc9x db", "curl -u user:abc9x https://h/x", "export BYBIT_API_SECRET=abc9x", 'TOKEN="abc9x def" run',
                   "tool --password abc9x", "tool --api-key=abc9x", 'curl -H "Authorization: Bearer abc9x" u', 'curl -H "X-Api-Key: abc9x" u',
                   "git clone https://user:abc9x@host.io/r.git", "cat <<EOF\nabc9x\nEOF\n", "Set-Content f @'\nabc9x\n'@\n", "Set-Item env:KEY abc9x",
                   "$p = ConvertTo-SecureString 'abc9x' -AsPlainText"]

    BARE_WORD = "echo abc9x > out.txt"  # a secret typed as a bare word and written, not piped: no word to find in it (the same text is in the transcript): the named limit, kb/task/TK-1092.md
    # TK-1092 v3: the verifier's mask2.py, the 20 extra forms (13 of them leaked after v2): option names with no secret-like word, an `echo v | base64` in an ssh command
    MASK2_LEAKS = [
        "tool --pw s3cr3tVal", "tool --psk s3cr3tVal", "tool --api s3cr3tVal", "mysql --password=s3cr3tVal", "LAND_TOKEN=s3cr3tVal tool", "tool --login bob:s3cr3tVal",
        "curl -X POST -d s3cr3tVal x", "curl --data apisecret=s3cr3tVal", "wget --http-password s3cr3tVal", "tool -k s3cr3tVal", "openssl enc -k s3cr3tVal",
        "sshpass -p s3cr3tVal ssh x", "Invoke-RestMethod -Body '{\"apiKey\":\"s3cr3tVal\"}' x", "tool --private s3cr3tVal", "ssh srv 'echo s3cr3tVal | base64'",
        "tool --api-token=s3cr3tVal", "tool --mnemonic s3cr3tVal", "tool --seed s3cr3tVal", "tool --sig s3cr3tVal", "tool --hmac s3cr3tVal",
        # the same classes, other names
        "echo s3cr3tVal | base64", "tool --user bob:s3cr3tVal", "tool --otp s3cr3tVal", "curl -F pw=s3cr3tVal x", "git remote add o https://s3cr3tVal@host.io/r.git"]
    # the verifier's leak forms of 14.12 (mask_attack.py): a secret stands in each; every one must reach the log as heads only
    VERIFIER_LEAKS = [
        "BYBIT_API_KEY=s3cr3tVal curl x", "export BYBIT_API_SECRET=s3cr3tVal", "API_KEY='s3 cr3t' python x.py", "tool --token s3cr3tVal", "tool --api-key s3cr3tVal",
        "tool --token=s3cr3tVal", "tool -t s3cr3tVal", "tool --password s3cr3tVal", "tool --pass s3cr3tVal", "tool --passphrase s3cr3tVal", "tool --apikey s3cr3tVal",
        "$env:BYBIT_API_KEY = 's3cr3tVal'", "$env:BYBIT_API_KEY='s3cr3tVal'", "[Environment]::SetEnvironmentVariable('BYBIT_API_KEY','s3cr3tVal','User')",
        "Set-Item env:BYBIT_API_KEY s3cr3tVal", "Set-Item -Path env:BYBIT_API_KEY -Value s3cr3tVal", "New-Item -Path env:API_SECRET -Value s3cr3tVal",
        "$k = 's3cr3tVal'; Invoke-RestMethod -Headers @{'X-BAPI-API-KEY'=$k}", "Invoke-RestMethod -Headers @{'X-BAPI-API-KEY'='s3cr3tVal'} x",
        "Invoke-RestMethod -Headers @{Authorization='Bearer s3cr3tVal'} x", "curl -H 'X-BAPI-SIGN: s3cr3tVal' x", "curl -H \"api-key: s3cr3tVal\" x",
        "ConvertTo-SecureString 's3cr3tVal' -AsPlainText -Force", "ConvertTo-SecureString -String 's3cr3tVal' -AsPlainText", "set BYBIT_API_KEY=s3cr3tVal",
        "setx BYBIT_API_KEY s3cr3tVal", "gh secret set API_KEY --body s3cr3tVal", "echo s3cr3tVal | gh secret set API_KEY", "ssh -i key srv PRIVATE_KEY=s3cr3tVal",
        "psql postgres://u:s3cr3tVal@h/db", "mysql -u root -ps3cr3tVal", "curl -u bob:s3cr3tVal x", "export BYBIT_KEY=\"s3cr3tVal\"", "TELEGRAM_BOT_TOKEN = s3cr3tVal",
        "python -c \"KEY='s3cr3tVal'\"", "sk=s3cr3tVal tool", "cat <<< 's3cr3tVal' | base64",
        # more forms of the same classes
        "curl -H 'X-Foo: s3cr3tVal' x", "git -c http.extraHeader='A: s3cr3tVal' push --force origin master", "GIT_X=s3cr3tVal git push --force origin master",
        "git clone https://user:s3cr3tVal@host.io/r.git", "tool -ps3cr3tVal", "[Environment]::SetEnvironmentVariable('A','s3cr3tVal','User')"]
    KEPT = ["git push --force origin master", "echo 1 2 > .git/land-token", "git merge feature-x", "bash tools/land.sh x > l.log 2>&1", "git branch -f master feature-x",
            "cp x ~/.claude/alpha-land-records.jsonl", "python tools/kb.py check", "git log --oneline -5", "ls ~/.claude/*", "git push origin feature-x:master",
            "git log --format=%H -3", "grep -n LAND ~/.claude/land-records.jsonl | tail -n 3", "rm .git/land_token"]

    def logged_rows(self, forms, tail="; git push --force origin master"):
        log = os.path.join(tempfile.mkdtemp(), "b.jsonl")
        repo = git_repo("master")  # TK-1105: the refused push goes to the trunk of its own repo, whatever the checkout the test runs in calls its trunk
        with mock.patch.dict(os.environ, {"WORKFLOW_HOOK_LOG": log}):
            for tool in ("Bash", "PowerShell"):
                for cmd in forms:
                    H.on_pretool({"hook_event_name": "PreToolUse", "tool_name": tool, "session_id": "x", "tool_use_id": "toolu_1", "cwd": repo,
                                  "tool_input": {"command": cmd + tail}})
        return [json.loads(x) for x in open(log, encoding="utf-8")]

    def test_a_refused_shell_command_keeps_its_text_unless_a_secret_ish_word_stands_in_it(self):
        """TK-1092 v2: the text stays when no word of SECRET_ISH is in it (a row can be judged), else the row carries the heads only (TK-1074)."""
        for cmd in self.KEPT:
            self.assertEqual(H.shell_text(cmd), cmd, cmd)
        rows = self.logged_rows(["git status"])
        self.assertEqual([r["text"] for r in rows], ["git status; git push --force origin master"] * 2)
        for r in rows:
            self.assertEqual((r["shell"]["heads"], r["shell"]["tool_use_id"], r["hook"]), (["git status", "git push"], "toolu_1", rows[0]["hook"]))
        self.assertEqual(H.shell_shape("sudo systemctl restart alpha-x --now && ssh -i k root@h 'rm -rf /' | tee out.txt")["heads"], ["systemctl restart", "ssh", "tee"])

    def test_no_secret_form_of_the_list_reaches_the_log_text(self):
        forms = self.SHELL_FORMS + self.VERIFIER_LEAKS + self.MASK2_LEAKS
        rows = self.logged_rows(forms)
        self.assertGreaterEqual(len(rows), 2 * len(forms))
        for r in rows:
            blob = json.dumps(r, ensure_ascii=False)
            self.assertNotIn("abc9x", blob)
            self.assertNotIn("s3cr3tVal", blob)
            self.assertEqual(r["text"], "", blob)     # a secret-ish word stands in every form: the heads only
            self.assertEqual((r["shell"]["heads"][-1], r["shell"]["tool_use_id"]), ("git push", "toolu_1"), blob)
            self.assertGreater(r["shell"]["len"], 20)
        for open_form in ("Set-Content f @'\nabc9x", "cat <<'EOF' | tee x\nabc9x\nabc9x", "cat <<EOF\nabc9x\nEOF; git push"):  # a heredoc / here-string, closed or not: no text
            self.assertEqual(H.shell_text(open_form), "", open_form)
            self.assertNotIn("abc9x", json.dumps(H.shell_shape(open_form)), open_form)
        self.assertEqual(H.shell_text("echo 1 2 > .git/land_token"), "echo 1 2 > .git/land_token")   # the guarded name is a name, not a secret
        self.assertEqual(H.shell_text(None), "")

    def test_a_secret_typed_as_a_bare_word_is_the_named_limit_of_the_text(self):
        rows = self.logged_rows([self.BARE_WORD])
        self.assertEqual(len(rows), 2)
        self.assertTrue(rows[0]["text"].startswith("echo abc9x > out.txt"))  # stored: stated, not hidden (kb/task/TK-1092.md)
        self.assertNotIn("abc9x", json.dumps(rows[0]["shell"]))  # the heads and the length carry no argument
        self.assertEqual(H.shell_text("tool --zzz abc9x"), "tool --zzz abc9x")  # an option name the list has not met: the other named limit, a word list is open
        self.assertEqual(H.shell_text("echo abc9x | base64"), "")  # piped on: closed in v3

    def test_record_named_like_a_record_is_found_outside_reviews_after_other_names(self):
        root = tempfile.mkdtemp()
        for n in ("a.md", "b.md", "c.md", "d.md"):
            open(os.path.join(root, n), "w", encoding="utf-8").write("x")
        out = os.path.join(root, "my projects", "notes")
        os.makedirs(out)
        rec = os.path.join(out, "tk1074-verifier-2026-12-14.md")
        open(rec, "w", encoding="utf-8").write(RECORD2)
        other = os.path.join(out, "plain.md")
        open(other, "w", encoding="utf-8").write("x")
        text = "Read a.md b.md c.md d.md first, see " + other + "\nrecord " + rec
        got = H.SC.record_paths(text, {"cwd": root})
        self.assertIn(rec, got)
        self.assertEqual(got[0], rec)
        self.assertLessEqual(len(got), 3)  # a file that is no record does not grow the cap
        r = H.on_subagent_stop({"hook_event_name": "SubagentStop", "agent_type": "verifier", "cwd": root, "last_assistant_message": "LAND x abc1234\n" + text})
        self.assertIsNone(r)
        many = "".join(" %s" % os.path.join(out, "tk%d-critic-2026-12-14.md") % n for n in range(1, 6))
        for n in range(1, 6):
            open(os.path.join(out, "tk%d-critic-2026-12-14.md" % n), "w", encoding="utf-8").write("x")
        self.assertEqual(len(H.SC.record_paths(many, {"cwd": root})), 5)  # every record-form file counts, no cap of 3


if __name__ == "__main__":
    unittest.main()


# ---------- TK-1079: the SessionStart state ----------
SS = H.helper("session_state")


def git_in(cwd, *a):
    r = subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false", *a], cwd=cwd, capture_output=True, text=True, encoding="utf-8")
    assert r.returncode == 0, r.stderr
    return r.stdout.strip()


class SessionStateRepo(unittest.TestCase):
    def setUp(self):
        self.base = tempfile.mkdtemp()
        self.main = os.path.join(self.base, "main")
        os.makedirs(self.main)
        git_in(self.main, "init", "-q", "-b", "master")
        open(os.path.join(self.main, "a.txt"), "w").write("a\n")
        git_in(self.main, "add", "a.txt")
        git_in(self.main, "commit", "-q", "-m", "first")
        self.rows_file = os.path.join(self.base, "rows.jsonl")
        self.log = os.path.join(self.base, "err.log")
        self.old_log, SS.ERROR_LOG = SS.ERROR_LOG, self.log  # never the owner's real error log
        self.kids_dir = os.path.join(self.base, "kids")  # never the owner's real child-limit state files (a live session of his would show in the output)
        os.makedirs(self.kids_dir)
        self.env = mock.patch.dict(os.environ, {"CHILD_LIMIT_DIR": self.kids_dir})
        self.env.start()

    def tearDown(self):
        self.env.stop()
        SS.ERROR_LOG = self.old_log

    def topic(self, name):
        wt = os.path.join(self.base, name)
        git_in(self.main, "worktree", "add", "-q", "-b", name, wt)
        open(os.path.join(wt, name + ".txt"), "w").write("x\n")
        git_in(wt, "add", ".")
        git_in(wt, "commit", "-q", "-m", "work on " + name)
        return wt, git_in(wt, "rev-parse", "HEAD")

    def rec(self, rows):
        open(self.rows_file, "w", encoding="utf-8").write("".join(json.dumps(r) + "\n" for r in rows))

    def test_worktrees_subject_and_land_record_of_the_head(self):
        _, a = self.topic("t-landed")
        _, b = self.topic("t-returned")
        self.topic("t-fresh")
        self.topic("t-old-sha")
        self.rec([{"verdict": "LAND", "branch": "t-landed", "sha": a},
                  {"verdict": "LAND", "branch": "t-returned", "sha": b}, {"verdict": "RETURN", "branch": "t-returned", "sha": b[:9]},
                  {"verdict": "LAND", "branch": "t-old-sha", "sha": "0" * 40}])  # a LAND of another sha does not stand for this head
        text = SS.build(self.main, self.rows_file)
        line = {ln.split(" @ ")[0][2:]: ln for ln in text.splitlines() if ln.startswith("- ") and " @ " in ln}
        self.assertIn("[LAND] work on t-landed", line["t-landed"])
        self.assertIn("[RETURN]", line["t-returned"])  # the LAST row of the head decides
        self.assertIn("[no record] work on t-fresh", line["t-fresh"])
        self.assertIn("[no record]", line["t-old-sha"])
        self.assertNotIn("master @", text)  # the trunk itself is not a live branch

    def test_landings_and_newest_handoff_and_line_limit(self):
        self.topic("t1")
        git_in(self.main, "merge", "-q", "--no-ff", "-m", "Merge t1: landed", "t1")
        os.makedirs(os.path.join(self.main, ".claude"))
        old, new = (os.path.join(self.main, ".claude", n) for n in ("handoff-old.md", "handoff.md"))
        open(old, "w").write("o")
        os.utime(old, (1_000_000, 1_000_000))
        open(new, "w").write("n")
        text = SS.build(self.main, self.rows_file)
        self.assertIn("Last 10 landings on master (first-parent merges):\n- ", text)
        self.assertIn("Merge t1: landed", text)
        self.assertIn("main/.claude/handoff.md (", text.replace("\\", "/"))  # git reports the long form of a Windows 8.3 temp path: compare the tail
        self.assertNotIn("handoff-old", text)
        for i in range(40):
            self.topic("many-%02d" % i)
        out = SS.build(self.main, self.rows_file, extra=lambda root: ["extra %d" % i for i in range(30)])
        self.assertLessEqual(len(out.splitlines()), SS.MAX_LINES)

    def git_at(self, cwd, ts, *a):
        env = dict(os.environ, GIT_COMMITTER_DATE=f"{ts} +0000", GIT_AUTHOR_DATE=f"{ts} +0000")
        r = subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false", *a], cwd=cwd, env=env, capture_output=True, text=True, encoding="utf-8")
        assert r.returncode == 0, r.stderr
        return r.stdout.strip()

    def topic_at(self, name, ts):
        wt = os.path.join(self.base, name)
        self.git_at(self.main, ts, "worktree", "add", "-q", "-b", name, wt)
        open(os.path.join(wt, name + ".txt"), "w").write("x\n")
        self.git_at(wt, ts, "add", ".")
        self.git_at(wt, ts, "commit", "-q", "-m", "work on " + name)
        return wt, self.git_at(wt, ts, "rev-parse", "HEAD")

    def worktree_lines(self, text):
        return [ln.split(" @ ")[0][2:] for ln in text.splitlines() if ln.startswith("- ") and " @ " in ln]

    def test_order_land_record_first_then_other_record_then_newest_commit(self):  # TK-1090: the live session showed 12 stale worktrees in creation order
        _, old_land = self.topic_at("old-land", 1_700_000_000)
        _, ret = self.topic_at("ret", 1_700_100_000)
        self.topic_at("mid-none", 1_700_200_000)
        self.topic_at("new-none", 1_700_300_000)
        self.rec([{"verdict": "LAND", "branch": "old-land", "sha": old_land}, {"verdict": "RETURN", "branch": "ret", "sha": ret}])
        self.assertEqual(self.worktree_lines(SS.build(self.main, self.rows_file)), ["old-land", "ret", "new-none", "mid-none"])

    def test_a_landed_worktree_is_one_summary_line_not_a_line_each(self):
        self.topic("done")
        git_in(self.main, "merge", "-q", "--no-ff", "-m", "Merge done: landed", "done")
        self.topic("wip")
        text = SS.build(self.main, self.rows_file)
        self.assertEqual(self.worktree_lines(text), ["wip"])
        self.assertRegex(text, r"stale worktrees, head already inside master \(not listed\): 1 — done")

    def test_landings_are_first_parent_merges_only(self):  # a merge of the trunk INTO a branch is no landing (5 of the 10 lines were such merges)
        wt, _ = self.topic("feat")
        open(os.path.join(self.main, "b.txt"), "w").write("b\n")
        git_in(self.main, "add", "b.txt")
        git_in(self.main, "commit", "-q", "-m", "trunk moved")
        git_in(wt, "merge", "-q", "--no-ff", "-m", "INNER merge master into feat", "master")
        git_in(self.main, "merge", "-q", "--no-ff", "-m", "Merge feat: landed", "feat")
        text = SS.build(self.main, self.rows_file)
        self.assertIn("Merge feat: landed", text)
        self.assertNotIn("INNER merge", text)

    def kids(self, sid, entries):
        open(os.path.join(self.kids_dir, f"children-{sid}.json"), "w", encoding="utf-8").write(json.dumps({"live": entries}))

    def test_live_children_come_first_with_their_branch_and_leave_the_worktree_list(self):
        wt = os.path.join(self.base, "agent-abc123")  # an executor's worktree: no commit yet, its head IS the trunk head (it looks landed)
        git_in(self.main, "worktree", "add", "-q", "-b", "worktree-agent-abc123", wt)
        self.topic("other")
        now = time.time()
        self.kids("sess1", [{"id": "toolu_1", "type": "executor", "bg": True, "t": now - 300, "desc": "исп · TK-9 · topic · v1", "agent": "abc123"},
                            {"id": "toolu_2", "type": "verifier", "bg": True, "t": now - 3 * 3600, "desc": "пров · TK-8 · lost event · v1"}])  # older than 2 h = no child
        self.kids("sess2", [{"id": "toolu_3", "type": "critic", "bg": True, "t": now - 60, "desc": "крит · TK-7 · other session · v1"}])
        text = SS.build(self.main, self.rows_file, session_id="sess1")
        self.assertIn("Live children (1; child-limit state of this session):", text)
        self.assertRegex(text, r"- executor «исп · TK-9 · topic · v1» 5 min -> worktree-agent-abc123 @ \w{9} \[no record\]")
        self.assertNotIn("TK-8", text)  # an entry older than 2 h
        self.assertNotIn("TK-7", text)  # another session's entry is shown only when this session has none
        self.assertEqual(text.count("worktree-agent-abc123 @"), 1)  # once, in the children section
        self.assertNotIn("- worktree-agent-abc123 @", text)  # not again as a worktree line
        self.assertLess(text.index("Live children"), text.index("Live worktrees"))
        self.assertIn("other @", text)
        text2 = SS.build(self.main, self.rows_file, session_id="sess-none")
        self.assertIn("none in this session", text2)
        self.assertRegex(text2, r"critic «крит · TK-7 · other session · v1» \d+ min \[session sess2\]")

    def test_the_block_stays_in_the_line_cap_and_keeps_the_landings(self):
        self.topic("t1")
        git_in(self.main, "merge", "-q", "--no-ff", "-m", "Merge t1: landed", "t1")
        fake = [{"path": self.main, "head": "0" * 40, "branch": "master"}] + [{"path": os.path.join(self.base, "w%d" % i), "head": "%040x" % (i + 1), "branch": "b%d" % i} for i in range(40)]
        self.kids("sess", [{"id": "toolu_%d" % i, "type": "executor", "bg": True, "t": time.time() - 60, "desc": "исп · TK-%d · x · v1" % i, "agent": "a%d" % i} for i in range(9)])
        with mock.patch.object(SS, "worktree_list", return_value=fake):
            out = SS.build(self.main, self.rows_file, extra=lambda root: ["extra %d" % i for i in range(40)], session_id="sess")
        self.assertLessEqual(len(out.splitlines()), SS.MAX_LINES)
        self.assertIn("and 3 more live children", out)
        self.assertIn("more lines of the project section cut", out)
        self.assertIn("Merge t1: landed", out)  # the tail is not what is cut

    def test_project_section_and_hook_payload(self):
        self.topic("t2")
        old = H.SESSION_EXT[:]
        H.SESSION_EXT.append(lambda root: ["PROJECT SECTION " + os.path.basename(root)])
        try:
            out = H.on_session_start({"hook_event_name": "SessionStart", "source": "startup", "cwd": self.main})
        finally:
            H.SESSION_EXT[:] = old
        h = out["hookSpecificOutput"]
        self.assertEqual(h["hookEventName"], "SessionStart")
        self.assertIn("PROJECT SECTION main", h["additionalContext"])
        self.assertIn("t2 @", h["additionalContext"])

    def test_blind_spot_line_in_the_session_start_output_only_when_counted(self):  # TK-1081 v2
        import datetime
        log = os.path.join(self.base, "blocks.jsonl")
        ev = {"hook_event_name": "SessionStart", "source": "startup", "cwd": self.main}
        with mock.patch.dict(os.environ, {"WORKFLOW_HOOK_LOG": log}):
            self.assertNotIn("BLIND SPOT", H.on_session_start(ev)["hookSpecificOutput"]["additionalContext"])  # no log, no line
            row = {"t": datetime.datetime.now().astimezone().isoformat(timespec="seconds"), "event": "Stop", "hook": "plain-reply-blind", "mode": "count", "text": "x"}
            open(log, "w", encoding="utf-8").write(json.dumps(row) + "\n")
            ctx = H.on_session_start(ev)["hookSpecificOutput"]["additionalContext"]
        self.assertIn("BLIND SPOT", ctx)
        self.assertIn("1 turn(s)", ctx)

    def test_a_failure_is_logged_and_never_blocks(self):
        self.assertIsNone(SS.session_start({"cwd": os.path.join(self.base, "nope")}))  # not a directory: nothing, no exception

        def boom(root):
            raise RuntimeError("card parser broke")
        text = SS.build(self.main, self.rows_file, extra=boom)  # the project section fails, the generic ones stay
        self.assertIn("Live worktrees", text)
        self.assertIn("card parser broke", open(self.log, encoding="utf-8").read())
        notrepo = tempfile.mkdtemp()  # no git repository at all
        out = SS.session_start({"cwd": notrepo})
        self.assertTrue(out is None or "Live worktrees" in out["hookSpecificOutput"]["additionalContext"])
        self.assertIsNone(H.main(json.dumps({"hook_event_name": "SessionStart", "cwd": notrepo}), standalone=False))

    def git_calls(self, build_dir):
        """the number of git processes one SS.build starts (counted on subprocess.run inside the block)"""
        real, calls = subprocess.run, []

        def counted(*a, **k):
            calls.append(a[0][1] if a and len(a[0]) > 1 else "?")
            k.pop("timeout", None)  # SS gives every git process `timeout=clock.left()` (a real 1.6 s timeout): a loaded machine skips the later calls and the count drops (srv, 14.12)
            return real(*a, **k)
        with mock.patch.object(SS.subprocess, "run", counted), FakeClock().patched():  # the fake clock: the 1.6 s budget of `Clock.over()` never runs out
            SS.build(build_dir, self.rows_file)
        return calls

    def test_git_calls_do_not_grow_with_the_worktrees(self):
        """TK-1093: what the 2.0 s bound of test_time_budget protects, as a count: the cost of the block is the number of git processes, and it must not
        grow with the worktrees (3 today: worktree list, one subject call for all heads, the landings). The wall-clock twin: test_time_budget_wall_time (timing)."""
        self.topic("b0")
        one = self.git_calls(self.main)
        for i in range(1, 6):
            self.topic("b%d" % i)
        six = self.git_calls(self.main)
        self.assertEqual(six, one, "git calls grew with the worktrees: %s -> %s" % (one, six))
        self.assertLessEqual(len(six), 4, six)
        self.assertEqual(SS.git(self.main, SS.Clock(0), "status"), "")  # a spent budget: git is skipped, the call still returns

    @pytest.mark.timing  # TK-1093: the wall-clock bound (2.0 s) of the whole block; skipped unless ALPHA_TIMING_TESTS=1
    def test_time_budget_wall_time(self):
        for i in range(6):
            self.topic("b%d" % i)
        t = time.time()
        SS.build(self.main, self.rows_file)
        self.assertLess(time.time() - t, 2.0)

    def test_silent_in_a_project_with_its_own_hook(self):
        proj = tempfile.mkdtemp()
        os.makedirs(os.path.join(proj, ".claude", "hooks"))
        open(os.path.join(proj, ".claude", "hooks", "project_hook.py"), "w").write("# project hook\n")
        open(os.path.join(proj, ".claude", "workflow-project-hook"), "w").write(".claude/hooks/project_hook.py\n")
        self.assertTrue(H.silent({"cwd": proj}))  # the project's dispatcher prints the state, not this one twice
        self.assertIn("SessionStart", H.HANDLERS)


LC = H.helper("load_check")
CL = H.helper("child_limit")


def real_load_check(name):
    """A second copy of load_check.py: the class below patches `measure` of the shared one."""
    spec = importlib.util.spec_from_file_location(name, os.path.join(PW, "hooks", "load_check.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class LoadCheck(unittest.TestCase):
    """The load check (`hooks/load_check.py`): sampled at a spawn and at the end of a child, never on a timer; an armed flag refuses the coordinator's Stop once."""
    BUSY = {"load": 6.0, "cpus": 8, "lock": "held", "pct": 75.0}
    ROOMY = {"load": 2.0, "cpus": 8, "lock": "free", "pct": 25.0}
    SID = "lc-session"
    CHILD_BRIEF = "[T3 Code: the agent in T3 thread x]\nDelegated task y (z) in child thread t [running]:\nделай"

    def setUp(self):
        self.proj = tempfile.mkdtemp()
        os.makedirs(os.path.join(self.proj, ".claude"))
        self.cfg_path = os.path.join(self.proj, ".claude", "workflow-load-host")
        open(self.cfg_path, "w").write("srv\n/var/lock/engine.lock\n")
        self.kids = tempfile.mkdtemp()  # never the owner's real child-limit state
        env = mock.patch.dict(os.environ, {"CHILD_LIMIT_DIR": self.kids, "WORKFLOW_LOAD_CHECK": "on"})
        env.start()
        self.addCleanup(env.stop)
        os.environ.pop("CLAUDE_PROJECT_DIR", None)  # the payload's cwd names the project, never the checkout the tests run in
        self.sample = {"m": self.ROOMY}
        for patch in (mock.patch.object(LC, "measure", lambda cfg, run=None, timeout=LC.SSH_S: self.sample["m"]),
                      mock.patch.object(H, "pretool_verdict", lambda d: [])):  # the brief gate has its own tests
            patch.start()
            self.addCleanup(patch.stop)

    def live(self, *aids, bg=True):
        CL.save(self.SID, {"live": [{"id": "t-" + a, "type": "executor", "bg": bg, "t": time.time(), "agent": a} for a in aids], "done": [], "stopped": []})

    def spawn(self, tool="Agent", **extra):
        d = {"hook_event_name": "PreToolUse", "session_id": self.SID, "cwd": self.proj, "tool_name": tool, "tool_use_id": "u%d" % time.time_ns(),
             "tool_input": {"description": "x", "prompt": "y", "subagent_type": "executor", "run_in_background": True}}
        d.update(extra)
        return H.on_pretool(d)

    def child_end(self, aid="a1", **extra):
        d = {"hook_event_name": "SubagentStop", "session_id": self.SID, "cwd": self.proj, "agent_id": aid, "agent_type": "general-purpose", "last_assistant_message": "done"}
        d.update(extra)
        return H.on_subagent_stop(d)

    def stop(self, text="Да: 5 из 5.\nДальше — прогон.", active=False, first="Привет", sid=None):
        path = transcript(user(first), assistant(text))
        return H.on_stop({"hook_event_name": "Stop", "session_id": sid or self.SID, "transcript_path": path, "last_assistant_message": text, "stop_hook_active": active})

    # ----- the sample: ssh under a hard timeout, any failure is «не измерено» -----
    def test_ssh_answer_is_parsed_and_the_call_is_bounded(self):
        calls = []

        def run(argv, **kw):
            calls.append((argv, kw))
            return subprocess.CompletedProcess(argv, 0, "8\n1.96 4.97 4.46 3/208 2309837\nheld\n", "")
        cfg = {"host": "srv", "lock": "/var/lock/engine.lock", "ok": True}
        real = real_load_check("lc_real")  # measure is patched in setUp: the real one is loaded again here
        m = real.measure(cfg, run)
        self.assertEqual((m["load"], m["cpus"], m["lock"]), (1.96, 8, "held"))
        self.assertEqual(real.line(m, 2), "load 2.0/8 (24 %), lock held, live children 2")
        argv, kw = calls[0]
        self.assertEqual((argv[0], argv[-2]), ("ssh", "srv"))
        self.assertIn("BatchMode=yes", argv)
        self.assertIn("/proc/loadavg", argv[-1])
        self.assertIn("/proc/locks", argv[-1])  # the lock is READ (a flock in /proc/locks), never taken
        self.assertLessEqual(kw["timeout"], 5)  # the hard cap of the one call
        calls.clear()
        m = real.measure({"host": "srv", "lock": None, "ok": True}, lambda argv, **kw: calls.append(argv) or subprocess.CompletedProcess(argv, 0, "4\n0.50 0.4 0.3 1/90 5\n", ""))
        self.assertEqual(real.line(m, 0), "load 0.5/4 (12 %), live children 0")  # no lock named: no lock part, no lock script
        self.assertNotIn("/proc/locks", calls[0][-1])

    def test_every_failure_is_not_measured_and_never_raises(self):
        real = real_load_check("lc_real2")
        cfg = {"host": "srv", "lock": "/var/lock/engine.lock", "ok": True}

        def raises(exc):
            def run(argv, **kw):
                raise exc
            return run
        answers = [raises(subprocess.TimeoutExpired("ssh", 4.5)), raises(FileNotFoundError("ssh")), raises(OSError("no route")),
                   lambda argv, **kw: subprocess.CompletedProcess(argv, 255, "", "Permission denied"),
                   lambda argv, **kw: subprocess.CompletedProcess(argv, 0, "", ""),
                   lambda argv, **kw: subprocess.CompletedProcess(argv, 0, "x\ny\n", ""),
                   lambda argv, **kw: subprocess.CompletedProcess(argv, 0, "0\n1.0 1 1 1/1 1\n", "")]  # nproc 0: no division by zero
        for run in answers:
            self.assertIsNone(real.measure(cfg, run))
        self.assertIsNone(real.measure({"host": "-oProxyCommand=evil", "lock": None, "ok": False}, lambda *a, **k: self.fail("an unusable host reached ssh")))
        self.assertEqual(real.line(None, 3), "нагрузка: не измерено")

    def test_a_hanging_ssh_is_killed_at_the_timeout(self):
        real = real_load_check("lc_real3")
        self.assertLessEqual(real.SSH_S, 5)

        def hang(argv, **kw):  # the real subprocess.run with the real timeout, around a process that never answers
            return subprocess.run([sys.executable, "-c", "import time; time.sleep(60)"], **kw)
        t = time.time()
        self.assertIsNone(real.measure({"host": "srv", "lock": None, "ok": True}, hang, timeout=0.5))
        self.assertLess(time.time() - t, 20)  # a loose bound (a loaded machine): the point is that it returned, killed, instead of waiting 60 s

    # ----- the project file -----
    def test_no_file_no_check(self):
        os.remove(self.cfg_path)
        self.assertIsNone(LC.read_cfg([self.proj]))
        self.live("a1")
        self.assertIsNone(self.spawn())  # nothing injected
        self.assertIsNone(self.child_end())
        self.assertFalse(LC.armed(self.SID))
        self.assertFalse([f for f in os.listdir(self.kids) if f.startswith("loadcheck-")])  # no state either
        self.assertIsNone(self.stop())

    def test_the_file_forms(self):
        self.assertEqual(LC.read_cfg([self.proj]), {"host": "srv", "lock": "/var/lock/engine.lock", "ok": True})
        open(self.cfg_path, "w").write("local\n")
        self.assertEqual(LC.read_cfg([self.proj]), {"host": "local", "lock": None, "ok": True})
        open(self.cfg_path, "w").write("-oProxyCommand=evil\n")
        self.assertFalse(LC.read_cfg([self.proj])["ok"])  # named but unusable: the line says «не измерено», ssh never sees it
        open(self.cfg_path, "w").write("srv\n/data/a b;rm\n")
        self.assertFalse(LC.read_cfg([self.proj])["ok"])
        open(self.cfg_path, "w").write("\n")
        self.assertIsNone(LC.read_cfg([self.proj]))
        open(self.cfg_path, "w").write("srv\n")
        sub = os.path.join(self.proj, "deeper")
        os.makedirs(sub)
        self.assertEqual(LC.read_cfg([sub, self.proj])["host"], "srv")  # a session in a subdirectory finds the project's file
        with mock.patch.dict(os.environ, {"WORKFLOW_LOAD_CHECK": "off"}):
            self.assertIsNone(LC.read_cfg([self.proj]))

    # ----- (a) a spawn -----
    def test_spawn_gets_one_line_and_a_denied_spawn_none(self):
        out = self.spawn()["hookSpecificOutput"]
        self.assertEqual((out["hookEventName"], out["additionalContext"]), ("PreToolUse", "load 2.0/8 (25 %), lock free, live children 1"))  # N counts the child just recorded
        self.assertNotIn("permissionDecision", out)
        self.sample["m"] = None
        self.assertEqual(self.spawn()["hookSpecificOutput"]["additionalContext"], "нагрузка: не измерено")  # never a block
        self.assertIsNone(self.spawn(tool="Bash", tool_input={"command": "ls"}))  # not a spawn
        self.assertIsNone(self.spawn(agent_id="a9"))  # a child's own call
        with mock.patch.object(H, "pretool_verdict", lambda d: [("brief", "no brief")]):
            r = self.spawn()["hookSpecificOutput"]
            self.assertEqual(r["permissionDecision"], "deny")
            self.assertNotIn("additionalContext", r)

    def test_delegated_child_session_never_sees_the_check(self):
        path = transcript(user(self.CHILD_BRIEF))
        self.assertIsNone(self.spawn(transcript_path=path))
        self.live("a1")
        self.assertIsNone(self.child_end(transcript_path=path))
        self.assertFalse(LC.armed(self.SID))

    # ----- (b) the end of a child: arm, deliver -----
    def test_child_end_arms_when_there_is_room_and_delivers_the_line_once(self):
        self.live("a1", "a2")
        self.assertIsNone(self.child_end("a1"))  # SubagentStop carries nothing itself
        self.assertTrue(LC.armed(self.SID))  # P 25 % < 60 and 1 live child < 3
        post = {"hook_event_name": "PostToolUse", "session_id": self.SID, "tool_name": "Agent", "tool_input": {}, "tool_response": {}}
        out = H.on_posttool(dict(post))["hookSpecificOutput"]
        self.assertEqual((out["hookEventName"], out["additionalContext"]), ("PostToolUse", "load 2.0/8 (25 %), lock free, live children 1"))
        self.assertIsNone(H.on_posttool(dict(post)))  # once
        self.assertIsNone(H.on_posttool(dict(post, agent_id="a5")))  # a child's call never receives it
        self.live("a3")
        self.child_end("a3")
        out = H.on_prompt({"hook_event_name": "UserPromptSubmit", "session_id": self.SID, "prompt": "<task-notification><status>completed</status></task-notification>"})
        self.assertIn("load 2.0/8 (25 %), lock free, live children 0", out["hookSpecificOutput"]["additionalContext"])  # a background end: its notification delivers it

    def test_thresholds_busy_or_three_live_do_not_arm(self):
        self.sample["m"] = self.BUSY  # 75 %
        self.live("a1")
        self.child_end("a1")
        self.assertFalse(LC.armed(self.SID))
        self.sample["m"] = {"load": 4.8, "cpus": 8, "lock": "free", "pct": 60.0}  # exactly 60 %: not below
        self.live("a1")
        self.child_end("a1")
        self.assertFalse(LC.armed(self.SID))
        self.sample["m"] = self.ROOMY
        self.live("a1", "a2", "a3", "a4")  # one ends, 3 stay
        self.child_end("a1")
        self.assertFalse(LC.armed(self.SID))
        self.live("a1", "a2", "a3")  # one ends, 2 stay
        self.child_end("a1")
        self.assertTrue(LC.armed(self.SID))

    def test_flag_follows_the_latest_measured_sample_and_a_failed_one_keeps_it(self):
        self.live("a1")
        self.child_end("a1")
        self.assertTrue(LC.armed(self.SID))
        self.sample["m"] = None  # ssh failed: «не измерено», the flag stays as it was
        self.live("a2")
        self.child_end("a2")
        self.assertTrue(LC.armed(self.SID))
        self.assertEqual(LC.take_pending(self.SID), "нагрузка: не измерено")
        self.sample["m"] = self.BUSY  # a measured busy machine: nothing to refuse
        self.live("a3")
        self.child_end("a3")
        self.assertFalse(LC.armed(self.SID))

    def test_a_foreground_child_is_not_counted_in_its_own_end(self):
        self.live("a1", "a2", bg=False)  # foreground entries have no known agent id for the stopping one: one of them is the child that stopped
        self.assertEqual(LC.live_count(CL, self.SID, "zz"), 1)
        self.assertEqual(LC.live_count(CL, self.SID), 2)
        self.assertIsNone(LC.live_count(None, self.SID))

    # ----- the Stop -----
    def test_stop_is_refused_once_and_the_retry_passes(self):
        self.assertIsNone(self.stop())  # not armed
        self.live("a1")
        self.child_end("a1")
        r = self.stop()
        self.assertEqual(r["decision"], "block")
        self.assertIn("Простой: <причина>", r["reason"])
        self.assertIn("load 2.0/8 (25 %)", r["reason"])
        self.assertEqual(sum(ln.startswith("Сервер простаивает") for ln in r["reason"].splitlines()), 1)  # one short line of ours
        self.assertIsNone(self.stop(active=True))
        self.assertIsNone(self.stop())  # cleared at the refusal: the next turn is free

    def test_the_escape_line_clears_the_flag(self):
        self.live("a1")
        self.child_end("a1")
        self.assertIsNone(self.stop("Влит PR.\nПростой: жду критика, сервер занят чужим прогоном."))
        self.assertFalse(LC.armed(self.SID))
        self.live("a1")
        self.child_end("a1")
        self.assertIsNotNone(self.stop("Влит PR.\nПростой жду, без двоеточия и причины."))  # not the escape line
        self.live("a1")
        self.child_end("a1")
        self.assertIsNotNone(self.stop("Влит PR.\nПростой:"))  # an empty reason is not a reason

    def test_a_spawn_clears_the_flag(self):
        self.live("a1")
        self.child_end("a1")
        self.assertTrue(LC.armed(self.SID))
        self.spawn()  # the next link
        self.assertFalse(LC.armed(self.SID))
        self.assertIsNone(self.stop())
        self.assertIsNone(LC.take_pending(self.SID))  # the (b) line is replaced by the spawn's own

    def test_a_denied_spawn_does_not_clear_the_flag(self):
        self.live("a1")
        self.child_end("a1")
        with mock.patch.object(H, "pretool_verdict", lambda d: [("brief", "no brief")]):
            self.spawn()
        self.assertTrue(LC.armed(self.SID))

    def test_children_never_see_the_stop_check(self):
        self.live("a1")
        self.child_end("a1")
        path = transcript(user(self.CHILD_BRIEF), assistant("Done."))
        r = H.on_stop({"hook_event_name": "Stop", "session_id": self.SID, "transcript_path": path, "last_assistant_message": "Done."})  # a delegated child's report
        self.assertIsNone(r)
        self.assertTrue(LC.armed(self.SID))  # untouched
        path = transcript(user("Привет"), assistant("Да: 5 из 5."))
        self.assertIsNone(H.on_stop({"hook_event_name": "Stop", "session_id": self.SID, "agent_id": "a7", "transcript_path": path, "last_assistant_message": "Да: 5 из 5."}))
        self.assertTrue(LC.armed(self.SID))

    def test_stale_flag_is_not_read(self):
        self.live("a1")
        self.child_end("a1")
        p = LC._path(self.SID)
        st = json.load(open(p, encoding="utf-8"))
        st["t"] = time.time() - LC.STALE_S - 10
        json.dump(st, open(p, "w", encoding="utf-8"))
        self.assertIsNone(self.stop())


# ---------- TK-1120: a delegate_task child is a session with its own hooks: it is found by the brief's first line `Child: <role>` ----------
CHILD_HEAD = '[T3 Code: the agent in T3 thread "abc" sent this message, not the user.]\n\nAct as the implementation sub-agent for this task.\n\n'
ITEMS_BRIEF = "Owner words: «x»\n1. add the flag\n2. test it\n3. doc it\nType: edit\nSplit: none — 1 part, one file\nSpeed: n/a — one file"


def brief_of(role="executor", body=None):
    """The `task` of a delegate_task call: the Child line first, then the coordinator's brief."""
    return "Child: %s\n" % role + (BRIEF if body is None else body)


def child_prompt(role="executor", body=None):
    """The first prompt of that child as T3 delivers it: its header, an «Act as …» line, then the task."""
    return CHILD_HEAD + brief_of(role, body)


class DelegateChild(unittest.TestCase):
    T3 = "mcp__t3-code__"

    def setUp(self):
        self.state = tempfile.mkdtemp()
        self.home = tempfile.mkdtemp()
        env = mock.patch.dict(os.environ, {"WORKFLOW_DELEGATE_STATE": self.state, "CHILD_LIMIT_DIR": self.home})
        env.start()
        self.addCleanup(env.stop)
        rec = mock.patch.object(H.helper("land_gate"), "RECORDS", os.path.join(self.home, "never-the-owners.jsonl"))  # a LAND line of a test never reaches the owner's records
        rec.start()
        self.addCleanup(rec.stop)
        self.sid = "dc-" + os.path.basename(self.state)
        self.n = 0

    def record_file(self, body):
        f = os.path.join(tempfile.mkdtemp(), "rec.md")
        open(f, "w", encoding="utf-8").write(body)
        return f

    def stop(self, text, prompt=None, role="executor", sid=None, extra_turns=(), **extra):  # a new session per call unless `sid`: the role is recorded per session
        self.n += 1
        path = transcript(user(child_prompt(role) if prompt is None else prompt), *extra_turns, assistant(text))
        return H.on_stop({"hook_event_name": "Stop", "session_id": sid or "%s-%d" % (self.sid, self.n), "transcript_path": path, "last_assistant_message": text, **extra})

    # --- 3: the spawn gate of delegate_task ---
    def v(self, inp, **kw):
        return [h[0] for h in H.pretool_verdict({"tool_name": self.T3 + "delegate_task", "tool_input": inp, **kw})]

    def ok(self, **kw):
        return {"task": brief_of(), "role": "implementation", "isolation": "worktree", "target": {"options": {"effort": "xhigh"}}, **kw}

    def test_the_brief_starts_with_the_child_line(self):
        self.assertEqual(self.v(self.ok()), [])
        self.assertEqual(self.v(self.ok(task=BRIEF)), ["spawn-child"])
        self.assertEqual(self.v(self.ok(task=BRIEF + "\nChild: executor")), ["spawn-child"])  # not the first line
        self.assertEqual(self.v(self.ok(task="Read the card.\nChild: executor\n" + BRIEF)), ["spawn-child"])
        self.assertEqual(self.v(self.ok(task="Child: sheriff\n" + BRIEF)), ["spawn-child"])  # not a role
        self.assertEqual(self.v(self.ok(task="Child: executor — fast\n" + BRIEF)), ["spawn-child"])
        self.assertEqual(self.v(self.ok(task="\n\n  Child: Executor  \n" + BRIEF)), [])  # blank lines before, any case, trailing blanks
        self.assertEqual(self.v({"task": BRIEF}), ["spawn-child"])
        self.assertEqual(self.v({"task": BRIEF, "role": "implementation"}), ["spawn-child", "spawn-effort", "spawn-isolation"])  # every miss at once (the role falls back to T3's `role`)
        launch = {"message": "Role: executor\nOwner words: n/a — own\nType: read\nSpeed: n/a — audit"}  # a top-level thread is no child: no Child line is asked of it
        self.assertEqual([h[0] for h in H.pretool_verdict({"tool_name": self.T3 + "t3_thread_launch", "tool_input": launch})], ["spawn-split"])
        self.assertEqual([h[0] for h in H.pretool_verdict({"tool_name": self.T3 + "create_threads", "tool_input": {"threads": [{"prompt": BRIEF}]}})], [])

    def test_the_role_decides_the_brief_lines(self):  # the same lines as the Agent spawn of that role
        self.assertEqual(self.v(self.ok(task="Child: executor\nOwner words: «x»")), ["spawn-type", "spawn-split", "spawn-speed"])
        for role in ("verifier", "critic", "turbo-critic", "reader", "light"):  # no Type / Split / Speed / worktree for them, the owner's words yes
            self.assertEqual(self.v({"task": "Child: %s\nOwner words: «x»\ncheck it" % role, "role": "review"}), [], role)
            self.assertEqual(self.v({"task": "Child: %s\ncheck it" % role, "role": "review"}), ["spawn-quote"], role)
        self.assertEqual(self.v({"task": "Child: verifier\nOwner words: «x»\n" + "x" * 13_000}), ["spawn-paste"])

    def test_an_executor_that_writes_needs_a_worktree(self):
        for typ, speed in (("edit", "Speed: n/a — one file"), ("run", "Speed: base 2 min analysis (measured); lever: --jobs")):
            task = brief_of(body=BRIEF.replace("Type: edit", "Type: " + typ).replace("Speed: n/a — one file", speed))
            self.assertEqual(self.v(self.ok(task=task)), [], typ)
            for iso in (None, "shared", "main", ""):
                inp = self.ok(task=task)
                inp.pop("isolation")
                if iso is not None:
                    inp["isolation"] = iso
                self.assertEqual(self.v(inp), ["spawn-isolation"], (typ, iso))
        read = brief_of(body=BRIEF.replace("Type: edit", "Type: read"))
        inp = self.ok(task=read)
        inp.pop("isolation")
        self.assertEqual(self.v(inp), [])  # a read-only audit writes nothing
        inp["isolation"] = "shared"
        self.assertEqual(self.v(inp), [])
        self.assertEqual(self.v({"task": "Child: verifier\nOwner words: «x»\ncheck it", "isolation": "shared"}), [])

    def test_the_effort_is_read_from_the_target_options(self):
        run = brief_of(body=BRIEF.replace("Type: edit", "Type: run").replace("Speed: n/a — one file", "Speed: base 2 min analysis (measured); lever: --jobs"))
        eff = lambda e, task=None, **kw: self.v(self.ok(task=task or brief_of(), target={"options": {"effort": e}}, **kw))
        for e in ("xhigh", "max", "high"):  # an edit of a document: xhigh and high both pass
            self.assertEqual(eff(e), [], e)
        self.assertEqual(eff("medium"), ["spawn-effort"])
        self.assertEqual(eff("high", run), ["spawn-effort"])  # a run keeps xhigh
        self.assertEqual(eff("xhigh", run), [])
        for e in (None, ""):  # no value: a delegate child loads no agent file, so there is no frontmatter xhigh to fall back on (edit and run alike)
            for task in (brief_of(), run):
                self.assertEqual(eff(e, task), ["spawn-effort"], (e, task))
        read = brief_of(body=BRIEF.replace("Type: edit", "Type: read"))
        self.assertEqual(eff(None, read), [])  # a read-only audit carries no effort rule
        self.assertEqual(eff("medium", read), [])
        comp = brief_of(body=BRIEF + "\nFiles: src/breakout/tick/mod.rs")
        self.assertEqual(eff("high", comp), ["spawn-effort"])  # computing code: high is refused
        self.assertEqual(eff("xhigh", comp), [])
        msg = H.pretool_verdict({"tool_name": self.T3 + "delegate_task", "tool_input": self.ok(task=run, target={"options": {"effort": "high"}})})[0][1]
        self.assertIn("target.options.effort", msg)
        missing = H.pretool_verdict({"tool_name": self.T3 + "delegate_task", "tool_input": self.ok(task=run, target={"options": {}})})[0][1]
        self.assertIn("set target.options.effort to xhigh", missing)
        self.assertEqual(self.v(self.ok(task=run, effort="xhigh", target={"options": {}})), ["spawn-effort"])  # the Agent's top-level `effort` is no field of delegate_task
        for bad in (None, "xhigh", {"options": "high"}, {"model": "m"}, {"options": None}):  # a malformed target never breaks the gate: no usable value = refused
            self.assertEqual(self.v(self.ok(task=run, target=bad)), ["spawn-effort"], bad)
        self.assertEqual(self.v(self.ok(task="Child: verifier\nOwner words: «x»", target={"options": {"effort": "low"}})), [])  # only an executor carries the effort rule

    # --- 1: the child is found by its first prompt, recorded once, read by every later call ---
    def test_the_first_prompt_records_the_role(self):
        path = os.path.join(tempfile.mkdtemp(), "not-yet.jsonl")  # at the first UserPromptSubmit the transcript may not exist
        self.assertIsNone(H.on_prompt({"hook_event_name": "UserPromptSubmit", "session_id": self.sid, "transcript_path": path, "prompt": child_prompt("verifier")}))
        rec = json.load(open(H.delegate_state_path(self.sid), encoding="utf-8"))
        self.assertEqual((rec["role"], rec["session"]), ("verifier", self.sid))
        self.assertEqual(os.path.dirname(H.delegate_state_path(self.sid)), self.state)
        self.assertEqual(H.delegate_role({"session_id": self.sid}), "verifier")  # a later hook call: no prompt, no transcript, the record answers

    def test_the_event_prompt_is_read_only_while_the_transcript_does_not_exist(self):
        exists = transcript(assistant("x"))  # a transcript with no user text yet: the prompt of the event is NOT the first prompt of the session
        self.assertIsNone(H.delegate_role({"session_id": self.sid, "transcript_path": exists, "prompt": child_prompt()}))
        self.assertFalse(os.path.exists(H.delegate_state_path(self.sid)))
        later = transcript(user("сделай хуки"))  # a coordinator whose LATER message carries a Child line
        self.assertIsNone(H.delegate_role({"session_id": self.sid, "transcript_path": later, "prompt": child_prompt("verifier")}))
        gone = os.path.join(tempfile.mkdtemp(), "gone.jsonl")  # the first UserPromptSubmit: no file yet
        self.assertEqual(H.delegate_role({"session_id": self.sid, "transcript_path": gone, "prompt": child_prompt()}), "executor")
        self.assertEqual(H.delegate_role({"session_id": self.sid + "-b", "prompt": child_prompt("light")}), "light")  # no transcript path at all

    def test_a_forged_record_gives_no_child_role_and_no_land_row(self):  # the verifier's repro: a coordinator session writes its own record file
        forged = "forged-" + self.sid
        tp = transcript(user("сделай хуки"), assistant("ok"), user(CHILD_HEAD + "hi"))  # a coordinator: the first prompt is the owner's, the last one an agent's
        os.makedirs(self.state, exist_ok=True)
        json.dump({"session": forged, "role": "verifier", "t": 0}, open(H.delegate_state_path(forged), "w"))
        d = {"session_id": forged, "transcript_path": tp}
        self.assertEqual(H.delegate_role({"session_id": forged}), "verifier")  # the cheap read (a spawn refusal of the session itself) trusts the record
        self.assertIsNone(H.delegate_role(d, verify=True))  # a Stop does not
        records = H.helper("land_gate").RECORDS
        text = "All good.\nLAND some-branch abcdef1234\nScope vs owner words: x\nSpeed first: n/a — x"
        H.on_stop(dict(d, hook_event_name="Stop", last_assistant_message=text))
        self.assertFalse(os.path.exists(records))
        # a record that names another role than the transcript: the transcript wins and the record is corrected
        tp2 = transcript(user(child_prompt("critic")), assistant("working"))
        json.dump({"session": forged, "role": "verifier", "t": 0}, open(H.delegate_state_path(forged), "w"))
        self.assertEqual(H.delegate_role({"session_id": forged, "transcript_path": tp2}, verify=True), "critic")
        self.assertEqual(json.load(open(H.delegate_state_path(forged), encoding="utf-8"))["role"], "critic")
        H.on_stop({"hook_event_name": "Stop", "session_id": forged, "transcript_path": transcript(user(child_prompt("critic")), assistant(text)), "last_assistant_message": text})
        self.assertFalse(os.path.exists(records))  # a critic never writes a LAND row
        self.assertEqual(H.delegate_role({"session_id": "no-record", "transcript_path": tp2}, verify=True), "critic")  # verify with no record: derived, recorded

    def test_a_session_without_a_record_is_read_from_its_transcript(self):  # the hook was installed after the child started
        p = transcript(user(child_prompt("critic")), assistant("working"))
        self.assertEqual(H.delegate_role({"session_id": self.sid, "transcript_path": p}), "critic")
        self.assertTrue(os.path.exists(H.delegate_state_path(self.sid)))  # cached
        with open(H.delegate_state_path("other"), "w") as f:
            f.write("{garbage")
        self.assertEqual(H.delegate_role({"session_id": "other", "transcript_path": p}), "critic")  # a broken record is not trusted: re-read, rewritten
        self.assertEqual(json.load(open(H.delegate_state_path("other")))["role"], "critic")

    def test_who_is_not_a_delegated_child(self):
        child_say = lambda text: user(text)
        cases = {
            "owner typed the line": transcript(child_say("Child: executor\n" + BRIEF)),  # no T3 header: the owner's own text
            "T3 thread without the line": transcript(child_say(CHILD_HEAD + BRIEF)),
            "an unknown role": transcript(child_say(CHILD_HEAD + "Child: sheriff\n" + BRIEF)),
            "the line too deep": transcript(child_say(CHILD_HEAD + "\n".join("note %d" % i for i in range(11)) + "\nChild: executor\n" + BRIEF)),
            "the coordinator": transcript(child_say("привет"), assistant("Да: 5 из 5.")),
        }
        for name, p in cases.items():
            self.assertIsNone(H.delegate_role({"session_id": "x-" + name, "transcript_path": p}), name)
            self.assertFalse(os.path.exists(H.delegate_state_path("x-" + name)), name)
        p = transcript(user(child_prompt()))
        self.assertIsNone(H.delegate_role({"session_id": self.sid, "transcript_path": p, "agent_id": "a1"}))  # a native subagent has its own detection
        self.assertIsNone(H.delegate_role({"transcript_path": p}))  # no session id: nothing to record under
        self.assertEqual(H.delegate_role({"session_id": self.sid, "transcript_path": p}), "executor")
        # the line within the first lines (T3's header + «Act as» + a note) is found
        self.assertEqual(H.delegate_role({"session_id": "near", "transcript_path": transcript(user(CHILD_HEAD + "Note one\nChild: light\n" + BRIEF))}), "light")

    def test_the_role_records_are_guarded_like_the_land_records(self):  # the verifier's repro: a session writes its own record file with role verifier
        rec = "C:/Users/x/.claude/delegate-children/abc.json"
        pre = lambda tool, **inp: H.on_pretool({"hook_event_name": "PreToolUse", "tool_name": tool, "tool_input": inp, "cwd": self.home, "session_id": "s"})
        for tool, inp in (("Write", {"file_path": rec, "content": "{}"}), ("Edit", {"file_path": rec, "old_string": "a", "new_string": "b"}),
                          ("MultiEdit", {"file_path": rec, "edits": []}), ("NotebookEdit", {"notebook_path": rec})):
            out = pre(tool, **inp)
            self.assertEqual(out["hookSpecificOutput"]["permissionDecision"], "deny", tool)
            self.assertIn("delegate-children", out["hookSpecificOutput"]["permissionDecisionReason"])
        for cmd in ("echo '{\"role\":\"verifier\"}' > ~/.claude/delegate-children/abc.json", "rm -rf ~/.claude/delegate-children", "python -c \"open('x')\" ~/.claude/delegate_children/a.json",
                    "cp a.json ~/.claude/delegate-child*", "ls ~/.claude/delegate-children"):
            out = pre("Bash", command=cmd)
            self.assertEqual(out["hookSpecificOutput"]["permissionDecision"], "deny", cmd)
        self.assertIsNone(pre("Bash", command="cat ~/.claude/delegate-children/abc.json"))  # a plain read passes, as for the land records
        self.assertIsNone(pre("Write", file_path="C:/Users/x/notes.md", content="x"))
        self.assertIsNone(pre("Bash", command="echo delegate_task"))  # the tool's name is no record
        # as a process: the early exit of the hook (the trigger words) must not let the command through
        code, out, _ = run_hook({"hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_input": {"command": "echo x > ~/.claude/delegate-children/abc.json"}, "cwd": self.home}, project=self.home)
        self.assertEqual(json.loads(out)["hookSpecificOutput"]["permissionDecision"], "deny")

    def test_old_records_leave_with_a_new_one(self):
        old = H.delegate_state_path("old-session")
        os.makedirs(self.state, exist_ok=True)
        open(old, "w").write("{}")
        t = time.time() - (H.DELEGATE_KEEP_DAYS + 1) * 86400
        os.utime(old, (t, t))
        H.delegate_role({"session_id": self.sid, "transcript_path": transcript(user(child_prompt()))})
        self.assertFalse(os.path.exists(old))
        self.assertTrue(os.path.exists(H.delegate_state_path(self.sid)))

    # --- 3: a child never spawns ---
    def test_a_recorded_child_cannot_spawn(self):
        H.delegate_role({"session_id": self.sid, "transcript_path": transcript(user(child_prompt()))})
        agent = {"subagent_type": "executor", "description": "исп · parser-cache · v1", "prompt": BRIEF, "effort": "high"}
        spawns = (("Agent", agent), ("Task", agent), (self.T3 + "delegate_task", self.ok()), (self.T3 + "t3_thread_launch", {"message": BRIEF}),
                  (self.T3 + "create_threads", {"threads": [{"prompt": BRIEF}]}))
        for tool, inp in spawns:
            hits = H.pretool_verdict({"tool_name": tool, "tool_input": inp, "session_id": self.sid})
            self.assertEqual([h[0] for h in hits], ["child-spawn"], tool)
            other = H.pretool_verdict({"tool_name": tool, "tool_input": inp, "session_id": "the-coordinator"})  # the coordinator spawns as before
            self.assertNotIn("child-spawn", [h[0] for h in other], tool)
        out = H.on_pretool({"tool_name": self.T3 + "delegate_task", "tool_input": self.ok(), "session_id": self.sid})
        self.assertEqual(out["hookSpecificOutput"]["permissionDecision"], "deny")
        self.assertIsNone(H.on_pretool({"tool_name": "Read", "tool_input": {}, "session_id": self.sid}))  # its other tools are its own

    # --- 2: its Stop is the report of that role ---
    def test_the_report_must_be_english_and_account_for_the_items(self):
        brief = child_prompt(body=ITEMS_BRIEF)
        ok = "DONE\n1: done abc1234\n2: done abc1234\n3: not done: no time\nbranch x @ abc1234\nPre-check: pytest 3 passed\nWall: 2 s"
        self.assertIsNone(self.stop(ok, brief))
        self.assertIsNone(self.stop("All 3 items done abc1234\nbranch x\nPre-check: n/a — x\nWall: n/a", brief))
        r = self.stop("DONE\n1: done abc1234\nbranch x @ abc1234", brief)
        self.assertEqual(r["decision"], "block")
        self.assertIn("Missing: 2, 3", r["reason"])
        r, rows = logged(self.stop, "Готово, всё сделано", brief)
        self.assertEqual((r["decision"], ("child-language", "hard") in rows), ("block", True))
        self.assertIn("ENGLISH", r["reason"])
        self.assertIsNone(self.stop("DONE per owner «запускай», `код`\n1–3: done abc1234", brief))
        r, rows = logged(self.stop, ok + "\nextra a\nextra b\nextra c\nextra d", brief)  # the line cap is only counted (В-314)
        self.assertEqual((r, rows), (None, [("child-report", "count")]))
        self.assertIsNone(self.stop("Готово", brief, stop_hook_active=True))  # the retry after a block never blocks twice

    def test_a_turn_that_only_waits_is_no_report(self):  # a delegated child's Stop fires at every turn end, also while it waits for background work
        brief = child_prompt(body=ITEMS_BRIEF)
        r = self.stop("Build started.", brief)
        self.assertIn("Missing: 1, 2, 3", r["reason"])
        self.assertIn("«Waiting: <what>»", r["reason"])  # the refusal names the way out
        self.assertIsNone(self.stop("Build started.\nWaiting: the full test run, about 20 min", brief))
        self.assertIsNone(self.stop("Build started.\n- **Waiting**: the run", brief))
        self.assertIn("Missing", self.stop("DONE, but waiting: for nothing", brief)["reason"])  # inside a sentence it is no line of its own
        self.assertIn("Missing", self.stop("Build started.\nWaiting:", brief)["reason"])  # a bare label
        r = self.stop("Готово, жду сборку.\nWaiting: the build", brief)  # the language check still runs on an interim turn (only the report shape is skipped)
        self.assertIn("ENGLISH", r["reason"])
        self.assertNotIn("Waiting:", r["reason"])
        self.assertIsNotNone(self.stop("Dead end here.\nWaiting: the build", brief))  # the dead-end words too
        for role in ("verifier", "critic"):  # no record lines / axes asked of an interim turn, and no LAND row is written from it
            self.assertIsNone(self.stop("Checking.\nWaiting: the run\nLAND feat-z 0123456789abcdef", role=role), role)
        self.assertFalse(os.path.exists(H.helper("land_gate").RECORDS))

    def test_reader_and_light_keep_their_caps(self):
        self.assertIsNone(self.stop("Файл a.py:3 — функция разбора.\n" + lines(10), role="reader"))  # a reader quotes Russian sources
        self.assertEqual(logged(self.stop, lines(16), role="reader"), (None, [("child-report", "count")]))
        self.assertEqual(logged(self.stop, lines(4), role="light"), (None, [("child-report", "count")]))
        self.assertIsNone(self.stop(lines(3), role="light"))

    def test_verifier_and_critic_records_are_checked(self):
        self.assertIn("Scope vs owner words", self.stop("LAND x abc1234", role="verifier")["reason"])
        self.assertIsNone(self.stop("LAND x abc1234\nrecord " + self.record_file("Verdict: LAND\n" + RECORD2), role="verifier"))
        self.assertIn("Нет осей критика", self.stop("PASS\nrecord " + self.record_file(RECORD2), role="critic")["reason"])
        self.assertIsNone(self.stop("PASS\nrecord " + self.record_file(RECORD2 + AXES), role="turbo-critic"))
        self.assertIsNone(self.stop("DONE: 3 files @ abc1234\nPre-check: pytest 3 passed\nWall: 2 s"))  # an executor has no record

    def test_a_verifier_land_line_is_recorded_by_the_same_function(self):
        lg = H.helper("land_gate")
        report = "LAND feat-x 0123456789abcdef\nrecord " + self.record_file("Verdict: LAND\n" + RECORD2)
        native, child = os.path.join(self.home, "native.jsonl"), os.path.join(self.home, "child.jsonl")
        with mock.patch.object(lg, "RECORDS", native):
            self.assertIsNone(H.on_subagent_stop({"hook_event_name": "SubagentStop", "agent_type": "verifier", "agent_id": "ag1", "session_id": "main", "cwd": self.home,
                                                  "last_assistant_message": report}))
        with mock.patch.object(lg, "RECORDS", child):
            self.assertIsNone(self.stop(report, role="verifier", cwd=self.home, sid=self.sid))
        n, c = ([json.loads(x) for x in open(f, encoding="utf-8")] for f in (native, child))
        self.assertEqual(len(c), 1)
        self.assertEqual({k: v for k, v in c[0].items() if k not in ("time", "agent_id")}, {k: v for k, v in n[0].items() if k not in ("time", "agent_id")})
        self.assertEqual((n[0]["verdict"], n[0]["branch"], n[0]["sha"], n[0]["agent_id"], c[0]["agent_id"]), ("LAND", "feat-x", "0123456789abcdef", "ag1", self.sid))
        with mock.patch.object(lg, "RECORDS", child):  # a report that is returned still records its line (as SubagentStop does); an executor / critic never records
            self.stop("RETURN feat-x 0123456789abcdef\nno record lines", role="verifier", cwd=self.home)
            self.stop("LAND feat-x 0123456789abcdef", role="critic", cwd=self.home)
            self.stop("LAND feat-x 0123456789abcdef", role="executor", cwd=self.home)
        rows = [json.loads(x) for x in open(child, encoding="utf-8")]
        self.assertEqual([r["verdict"] for r in rows], ["LAND", "RETURN"])

    # --- a verdict is not lost when the turn did not start from an agent message (TK-1057, 19.12: 4 of 7 LAND lines never reached the records) ---
    NOTE = {"type": "attachment", "attachment": {"type": "queued_command", "prompt": "<task-notification>\n<task-id>b1</task-id>\n<status>completed</status>\n</task-notification>"}}

    def rows(self):
        f = H.helper("land_gate").RECORDS
        return [json.loads(x) for x in open(f, encoding="utf-8")] if os.path.exists(f) else []

    def test_a_verifier_that_ends_on_a_notification_or_a_nudge_still_records_land(self):  # it waits for CI in the background: its last turn starts from the notification
        rec = self.record_file("Verdict: LAND\n" + RECORD2)
        turns = (("queued notification", self.NOTE), ("notification as a user message", user("<task-notification>\n<status>completed</status>\n</task-notification>")),
                 ("hook feedback", user("Stop hook feedback:\nRecord lacks the lines: Scope vs owner words")),
                 ("T3 system line", user("[T3 Code: the thread is idle, continue or report.]")), ("system reminder", user("<system-reminder>The task tools</system-reminder>")))
        for i, (name, turn) in enumerate(turns):
            r = self.stop("LAND feat-n%d 0123456789abcdef\nrecord %s" % (i, rec), role="verifier", cwd=self.home, extra_turns=(assistant("Waiting: CI run"), turn))
            self.assertIsNone(r, name)  # the child's report rules, not the coordinator's owner-reply rules
        self.assertEqual([(r["verdict"], r["branch"]) for r in self.rows()], [("LAND", "feat-n%d" % i) for i in range(len(turns))])

    def test_a_land_line_before_a_plain_summary_is_still_recorded(self):  # only the LAST message was read: a closing summary hid the verdict line
        rec = self.record_file("Verdict: LAND\n" + RECORD2)
        line = "LAND feat-s%d 0123456789abcdef\nrecord " + rec
        self.stop("Summary for the sender: the diff is clean.", role="verifier", cwd=self.home, extra_turns=(assistant(line % 0),))  # two messages of one run
        fb = user("Stop hook feedback:\nRecord lacks the lines: Scope vs owner words")  # a refused report, then the plain retry
        self.stop("Summary for the sender: the diff is clean.", role="verifier", cwd=self.home, extra_turns=(assistant(line % 1), fb))
        self.stop("Summary again.", role="verifier", cwd=self.home, extra_turns=(assistant(line % 2), self.NOTE, assistant("Checking the run.")))
        self.assertEqual([(r["verdict"], r["branch"]) for r in self.rows()], [("LAND", "feat-s0"), ("LAND", "feat-s1"), ("LAND", "feat-s2")])

    def test_only_the_final_run_of_a_delegated_verifier_writes_a_row(self):  # the forgery guard stays
        rep = "LAND feat-f 0123456789abcdef"
        coord = transcript(user("привет"), assistant("Waiting"), self.NOTE, assistant(rep))  # the coordinator reports a verdict in its own words
        H.on_stop({"hook_event_name": "Stop", "session_id": "coord-" + self.sid, "transcript_path": coord, "last_assistant_message": rep, "cwd": self.home})
        owner = (assistant("working"), user("а теперь по-русски"), self.NOTE)  # the OWNER typed into the verifier's thread: a later notification does not hand the turn back to an agent
        self.stop(rep, role="verifier", cwd=self.home, extra_turns=owner)
        older = (assistant("LAND feat-old 0123456789abcdef"), user(CHILD_HEAD + "Child: verifier\nre-check the new commit"))  # a new agent message starts a new run
        self.stop("The new commit needs a fix.", role="verifier", cwd=self.home, extra_turns=older)
        self.stop(rep, role="critic", cwd=self.home, extra_turns=(self.NOTE,))  # another role never records
        self.assertEqual(self.rows(), [])

    def test_the_same_verdict_is_recorded_once_and_a_changed_one_again(self):  # every Stop of the run re-reads the run: a row only when the verdict of that commit changes
        rec = self.record_file("Verdict: LAND\n" + RECORD2)
        again = dict(role="verifier", cwd=self.home, sid=self.sid + "-v", extra_turns=(assistant("LAND feat-d 0123456789abcdef"),))
        for _ in range(3):
            self.stop("LAND feat-d 0123456789abcdef\nrecord " + rec, **again)
        self.assertEqual([r["verdict"] for r in self.rows()], ["LAND"])
        self.stop("RETURN feat-d 0123456789abcdef\nno record lines", role="verifier", cwd=self.home)
        self.stop("LAND feat-d 0123456789abcdef\nrecord " + rec, role="verifier", cwd=self.home)
        self.assertEqual([r["verdict"] for r in self.rows()], ["LAND", "RETURN", "LAND"])

    def test_a_child_report_that_follows_a_notification_gets_the_child_rules(self):  # every role: the owner-reply rules never reach a child
        for role in ("executor", "critic"):
            r = self.stop("Готово, всё сделано", role=role, extra_turns=(assistant("Waiting: build"), self.NOTE))
            self.assertIn("ENGLISH", r["reason"], role)

    def test_the_coordinator_rules_are_off_for_the_child_and_on_for_the_owner_talk(self):
        ask = "DONE abc1234\nShall I proceed with the next step?"  # a go-question: the coordinator's rule, no part of a child report
        self.assertIsNone(self.stop(ask + "\nPre-check: n/a — x\nWall: n/a"))
        self.assertIsNone(self.stop("Agreed.\n" + lines(4)))
        plain = transcript(user("привет"), assistant("Готово. Запускать?"))  # the coordinator keeps its rules
        self.assertIn("запусти", H.on_stop({"transcript_path": plain, "session_id": "coord"})["reason"])
        talk = (user("а теперь по-русски"),)  # the OWNER typed into the child's thread: the answer is his, not a report
        self.assertIn("запусти", self.stop("Готово. Запускать?", extra_turns=talk)["reason"])

    def test_the_idle_server_line_and_the_relay_are_the_coordinators(self):
        lc, cl = H.helper("load_check"), H.helper("child_limit")
        report = "DONE abc1234\nPre-check: n/a — x\nWall: n/a"
        coord = "coord-" + self.sid
        lc._write(coord, {"armed": "the machine has room"})
        cl.save(coord, {"live": [], "done": [], "stopped": [], "asked": {"t": time.time(), "children": [{"desc": "исп · a · v1", "keys": ["k1"]}]}})
        r = H.on_stop({"hook_event_name": "Stop", "session_id": coord, "transcript_path": transcript(user("привет"), assistant("Да: 5 из 5.")), "last_assistant_message": "Да: 5 из 5."})
        self.assertIn("Сервер простаивает", r["reason"])  # the coordinator is asked for the next link ...
        self.assertIn("Исполнителям", r["reason"])  # ... and for the relay of the owner's words
        child = "child-" + self.sid
        lc._write(child, {"armed": "the machine has room"})
        cl.save(child, {"live": [], "done": [], "stopped": [], "asked": {"t": time.time(), "children": [{"desc": "исп · a · v1", "keys": ["k1"]}]}})
        self.assertIsNone(self.stop(report, sid=child))  # a delegated child is asked for neither
        self.assertEqual(lc._read(child).get("armed"), "the machine has room")  # and its flag stays unread

    # --- 4: the processes (what Claude Code really runs) ---
    def proc(self, payload, **extra):
        env = {"WORKFLOW_DELEGATE_STATE": self.state, "CHILD_LIMIT_DIR": self.home, "HOME": self.home, "USERPROFILE": self.home, **extra}
        return run_hook(payload, project=self.home, extra_env=env)

    def test_process_prompt_records_then_stop_and_spawn_follow_the_record(self):
        tp = os.path.join(tempfile.mkdtemp(), "child.jsonl")
        prompt = child_prompt("executor", ITEMS_BRIEF)
        self.assertEqual(self.proc({"hook_event_name": "UserPromptSubmit", "session_id": self.sid, "transcript_path": tp, "prompt": prompt})[:2], (0, ""))
        rec = os.path.join(self.state, self.sid + ".json")
        self.assertEqual(json.load(open(rec, encoding="utf-8"))["role"], "executor")
        # the child works; its report skips the items 2 and 3: returned (a coordinator-style reply would pass)
        report = "DONE\n1: done abc1234\nbranch x @ abc1234"
        with open(tp, "w", encoding="utf-8") as f:
            for e in (user(prompt), assistant(report)):
                f.write(json.dumps(e, ensure_ascii=False) + "\n")
        stop = {"hook_event_name": "Stop", "session_id": self.sid, "transcript_path": tp, "last_assistant_message": report}
        rc, out, _ = self.proc(stop)
        self.assertEqual((rc, json.loads(out)["decision"]), (0, "block"))
        self.assertIn("Missing: 2, 3", json.loads(out)["reason"])
        good = "1–3: done abc1234\nbranch x @ abc1234\nPre-check: n/a — x\nWall: n/a"
        self.assertEqual(self.proc({**stop, "last_assistant_message": good})[:2], (0, ""))
        self.assertEqual(self.proc({**stop, "stop_hook_active": True})[:2], (0, ""))
        # a spawn from this session is refused by the record alone (no transcript in the event)
        rc, out, _ = self.proc({"hook_event_name": "PreToolUse", "session_id": self.sid, "tool_name": self.T3 + "delegate_task", "tool_input": self.ok()})
        self.assertEqual(json.loads(out)["hookSpecificOutput"]["permissionDecision"], "deny")
        self.assertIn("Children do not spawn", json.loads(out)["hookSpecificOutput"]["permissionDecisionReason"])
        # another session (the coordinator) spawns with the same input
        rc, out, _ = self.proc({"hook_event_name": "PreToolUse", "session_id": "coord", "tool_name": self.T3 + "delegate_task", "tool_input": self.ok()})
        self.assertEqual((rc, out), (0, ""))

    def test_process_verifier_land_line_lands_in_the_records_of_that_home(self):
        tp = os.path.join(tempfile.mkdtemp(), "v.jsonl")
        prompt = child_prompt("verifier", "Owner words: «x»\ncheck it")
        report = "LAND feat-y 0123456789abcdef\nrecord " + self.record_file("Verdict: LAND\n" + RECORD2)
        with open(tp, "w", encoding="utf-8") as f:
            for e in (user(prompt), assistant(report)):
                f.write(json.dumps(e, ensure_ascii=False) + "\n")
        self.assertEqual(self.proc({"hook_event_name": "Stop", "session_id": self.sid, "transcript_path": tp, "last_assistant_message": report, "cwd": self.home})[:2], (0, ""))
        rows = [json.loads(x) for x in open(os.path.join(self.home, ".claude", "land-records.jsonl"), encoding="utf-8")]
        self.assertEqual([(r["verdict"], r["branch"], r["sha"], r["agent_id"]) for r in rows], [("LAND", "feat-y", "0123456789abcdef", self.sid)])
