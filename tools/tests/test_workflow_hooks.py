"""TK-1027 / В-294: the portable workflow hook `tools/portable-workflow/hooks/workflow_hooks.py` and its installer.
Every rule has one positive case (it blocks) and one false-positive case (the ordinary text it must let through)."""
import importlib.util
import json
import os
import subprocess
import sys
import tempfile
import unittest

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


class Child(unittest.TestCase):
    def test_short_english_passes(self):
        self.assertIsNone(H.child_verdict("DONE\nbranch x @ abc\ncard notes/T1.md"))

    def test_russian_returned(self):
        self.assertIn("ENGLISH", H.child_verdict("Готово, всё сделано"))

    def test_owner_quote_allowed(self):
        self.assertIsNone(H.child_verdict("DONE per owner «запускай»"))

    def test_long_returned_unless_reason(self):
        self.assertIn("6 lines", H.child_verdict(lines(6)))
        self.assertIsNone(H.child_verdict(lines(6) + "\nReason: full table asked"))

    def test_subagent_stop_only_our_agents(self):
        d = {"hook_event_name": "SubagentStop", "last_assistant_message": lines(9), "agent_type": "executor"}
        self.assertEqual(H.on_subagent_stop(d)["decision"], "block")
        self.assertIsNone(H.on_subagent_stop({**d, "agent_type": "reader"}))
        self.assertIsNone(H.on_subagent_stop({**d, "stop_hook_active": True}))
        self.assertEqual(H.on_subagent_stop({**d, "agent_type": "turbo-critic"})["decision"], "block")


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


class Spawn(unittest.TestCase):
    def v(self, kind, desc):
        return H.spawn_verdict({"subagent_type": kind, "description": desc, "prompt": "x\nSplit: none — 1 part, one file"})

    def test_good_titles(self):
        self.assertIsNone(self.v("executor", "исп · parser-cache · v1"))
        self.assertIsNone(self.v("executor", "исп · TK-12 · parser-cache · v2"))
        self.assertIsNone(self.v("verifier", "пров · ABC-7 · parser-cache · v1"))
        self.assertIsNone(self.v("critic", "крит · plan-review · v1"))
        self.assertIsNone(self.v("turbo-critic", "турбо-крит · plan-review · v1"))

    def test_bad_titles(self):
        self.assertIn("исп", self.v("executor", "Fix the parser"))
        self.assertIn("пров", self.v("verifier", "исп · parser-cache · v1"))
        self.assertIn("крит", self.v("critic", "крит · Plan Review · v1"))
        self.assertIsNotNone(self.v("executor", "исп · parser-cache"))

    def test_split_line_only_for_executors(self):  # the size of the task is counted before the spawn
        def sv(kind, desc, prompt):
            return H.spawn_verdict({"subagent_type": kind, "description": desc, "prompt": prompt})
        self.assertIn("Split", sv("executor", "исп · parser-cache · v1", "do it"))
        self.assertIsNone(sv("executor", "исп · parser-cache · v1", "do it\nSplit: 2 of 3 by sheet"))
        self.assertIsNone(sv("executor", "исп · parser-cache · v1", "do it\nSplit: none — 1 part, one file"))
        self.assertIn("Split", sv("executor", "исп · parser-cache · v1", "do it\nSplit: none"))
        self.assertIsNone(sv("verifier", "пров · parser-cache · v1", "check it"))
        self.assertIsNone(sv("critic", "крит · plan-review · v1", "check it"))

    def test_other_agents_and_tools_not_gated(self):
        self.assertIsNone(self.v("reader", "read logs"))
        self.assertIsNone(self.v("general-purpose", "anything"))
        self.assertIsNone(H.on_pretool({"hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_input": {"command": "ls"}}))

    def test_on_pretool_denies(self):
        out = H.on_pretool({"hook_event_name": "PreToolUse", "tool_name": "Agent",
                            "tool_input": {"subagent_type": "executor", "description": "do it", "prompt": "x"}})
        self.assertEqual(out["hookSpecificOutput"]["permissionDecision"], "deny")


class Prompt(unittest.TestCase):
    def test_handoff_at_limit(self):
        big = transcript(user("hi"), assistant("ok", {"input_tokens": 10, "cache_read_input_tokens": 260_000,
                                                      "cache_creation_input_tokens": 6_000}))
        out = H.on_prompt({"transcript_path": big, "prompt": "go"})
        self.assertIn("handoff", out["hookSpecificOutput"]["additionalContext"])
        small = transcript(user("hi"), assistant("ok", {"input_tokens": 10, "cache_read_input_tokens": 100_000}))
        self.assertIsNone(H.on_prompt({"transcript_path": small, "prompt": "go"}))

    def test_child_result_injects_nothing(self):  # owner 13.12: injected reminder text is a text rule
        self.assertIsNone(H.on_prompt({"prompt": "<task-notification>done</task-notification>"}))
        self.assertIsNone(H.on_prompt({"prompt": "посчитай что-нибудь"}))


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
        self.assertIn("Статус не нужен", self.stop("Влит PR.\nПроверки зелёные.", last_user=ev, sid="e1")["reason"])
        self.assertIsNone(self.stop("Принято.", last_user=ev, sid="e3"))
        self.assertIsNone(self.stop("Итог: влит, 3 файла.\nВетка x.", last_user=ev, sid="e4"))
        self.assertIsNone(self.stop("Влит PR.\nПроверки зелёные.", sid="e2"))  # an owner turn is not an event turn

    def test_event_mid_turn_of_an_owner_message_is_answered_and_bold_marks_pass(self):
        ev = {"type": "attachment", "attachment": {"type": "queued_command", "prompt": "<task-notification>done</task-notification>"}}
        tool_use = {"type": "assistant", "message": {"content": [{"type": "tool_use", "name": "Bash", "input": {}}]}}
        tool_result = {"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "t", "content": "ok"}]}}
        p = transcript(user("что там?"), tool_use, tool_result, ev, assistant("Влит PR.\nПроверки зелёные."))
        self.assertIsNone(H.on_stop({"hook_event_name": "Stop", "session_id": "m1", "transcript_path": p, "last_assistant_message": "Влит PR.\nПроверки зелёные."}))
        p = transcript(user("что там?"), assistant("Смотрю."), ev, assistant("Влит PR.\nПроверки зелёные."))
        self.assertIn("Статус не нужен", H.on_stop({"hook_event_name": "Stop", "session_id": "m2", "transcript_path": p, "last_assistant_message": "Влит PR.\nПроверки зелёные."})["reason"])
        self.assertIsNone(self.stop("**Итог**: влит.\nВетка x.", last_user="<task-notification>done</task-notification>", sid="m3"))

    def test_clear_is_hard_dead_end_and_critic_says_are_logged_only(self):
        self.assertIn("/clear", self.stop("Контекст на пределе, сделай /clear.", sid="c1")["reason"])
        self.assertIsNone(self.stop("Готово: путь `/clear/x`, «/clear» не прошу, 3 файла.", sid="c2"))
        self.assertIsNone(self.stop("Победитель найден, критик говорит: работает. 3 файла.", sid="c3"))  # soft: counted, not returned

    def test_first_line_and_said_are_logged_only_hashes_and_rent_not_checked(self):
        self.assertIsNone(self.stop("Закоммичено.", first="коммит сделал?", sid="f1"))
        self.assertIsNone(self.stop("Влито 3931aa52, нужна аренда сервера.", sid="f2"))  # the user-level rules have neither row

    def test_children_hard_on_dead_end_and_clear(self):
        r = H.on_subagent_stop({"agent_type": "executor", "last_assistant_message": "DONE: dead end."})
        self.assertEqual(r["decision"], "block")
        self.assertIsNone(H.on_subagent_stop({"agent_type": "executor", "last_assistant_message": "DONE: 3 files @ abc1234"}))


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

    def test_alpha_project_is_silent(self):
        root = self.project(".claude/hooks/alpha_hooks.py")
        os.environ["CLAUDE_PROJECT_DIR"] = root
        self.assertTrue(H.silent({}))

    def test_subdirectory_of_alpha_is_silent(self):
        root = self.project(".claude/hooks/alpha_hooks.py", "tools/x.py")
        self.assertTrue(H.silent({"cwd": os.path.join(root, "tools")}))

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
        open(os.path.join(self.alpha, ".claude", "hooks", "alpha_hooks.py"), "w").write("")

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
        payload = {"hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_input": {"command": "git push"}}
        self.assertEqual(run_hook(payload, project=self.plain), (0, "", ""))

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
        payload = {"hook_event_name": "SubagentStop", "agent_type": "executor", "last_assistant_message": lines(9)}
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
                    "skills/poteto-portable/playbooks/landing.md", "hooks/workflow_hooks.py", "hooks/child_limit.py", "CLAUDE.md", "settings.json"):
            self.assertTrue(os.path.exists(os.path.join(c, rel)), rel)
        s = json.load(open(os.path.join(c, "settings.json"), encoding="utf-8"))
        self.assertEqual(sorted(s["hooks"]), ["PostToolUse", "PreToolUse", "Stop", "SubagentStop", "UserPromptSubmit"])
        self.assertEqual(s["hooks"]["PreToolUse"][0]["matcher"], "Agent|Task|mcp__t3-code__delegate_task")  # the T3 spawn tool is gated and counted too
        self.assertEqual(s["hooks"]["PostToolUse"][0]["matcher"], "Agent|Task|mcp__t3-code__delegate_task|mcp__t3-code__task_cancel")
        self.assertGreaterEqual(s["hooks"]["PreToolUse"][0]["hooks"][0]["timeout"], 15)
        for ev in s["hooks"]:
            self.assertIn("workflow_hooks.py", s["hooks"][ev][0]["hooks"][0]["command"])  # the marker of a second install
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
            return out
        here = os.path.join(os.path.dirname(__file__), "..", "..", ".claude", "agents")
        if not os.path.isdir(here):
            self.skipTest("run outside the alpha repository")
        for name in ("executor", "verifier", "critic", "turbo-critic", "reader", "light"):
            self.assertEqual(head(os.path.join(PW, "agents", name + ".md")), head(os.path.join(here, name + ".md")), name)

    def test_no_alpha_paths_in_portable_files(self):
        banned = ("docs/research", "kb/task", "chron.py", "srv", "Sofia", "vps-check", "RULEBOOK", "VESSELS", "Binance", "alpha-research")
        for root, _, files in os.walk(PW):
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
        self.assertIn("ENGLISH", H.on_stop({"transcript_path": p, "session_id": "c2"})["reason"])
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


if __name__ == "__main__":
    unittest.main()
