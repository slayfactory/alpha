"""TK-1084: the SubagentStart hook `tools/portable-workflow/hooks/subagent_start.py` (the child's task card + the seven moves for a critic / verifier).

The fixtures copy the layout Claude Code writes: `<proj>/<session>.jsonl` (the parent transcript with `Agent` tool calls), `<proj>/<session>/subagents/agent-<id>.jsonl`
(the child's own transcript, its first user message is the brief) and `agent-<id>.meta.json` (description, toolUseId). The event itself carries no prompt (hooks reference,
SubagentStart: common fields + agent_id + agent_type)."""
import importlib.util
import json
import os
import subprocess
import sys
import tempfile
import threading
import time
import unittest
from unittest import mock

PW = os.path.join(os.path.dirname(__file__), "..", "portable-workflow")
HOOK = os.path.join(PW, "hooks", "subagent_start.py")
INSTALL = os.path.join(PW, "install.py")
CFG = {"cards": "kb/task/{id}.md", "id_prefix": "TK", "moves_doc": "docs/research/CRITICAL-THINKING.md"}  # what the project's settings pass as arguments
SETTINGS = os.path.join(os.path.dirname(__file__), "..", "..", ".claude", "settings.json")
spec = importlib.util.spec_from_file_location("subagent_start", HOOK)
S = importlib.util.module_from_spec(spec)
spec.loader.exec_module(S)


def card(tk, status="running", nxt="- Run the grid on srv\n- Then the critic", title="a task"):
    return f'---\nid: {tk}\ntype: task\nstatus: {status}\ntitle: "{tk} — {title}"\n---\n\n## State\n\nsomething long\n\n## Next\n\n{nxt}\n\n## Development paths\n\nx\n'


def spawn(tid, desc, prompt, stype="executor"):
    return {"type": "assistant", "message": {"content": [{"type": "tool_use", "id": tid, "name": "Agent", "input": {"description": desc, "subagent_type": stype, "prompt": prompt}}]}}


class Env:
    """A project root with cards and a Claude project dir with the parent transcript."""

    def __init__(self, cards=None):
        self.root = tempfile.mkdtemp()
        self.proj = tempfile.mkdtemp()
        self.session = "sess-1"
        os.makedirs(os.path.join(self.root, "kb", "task"))
        for tk, text in (cards or {}).items():
            open(os.path.join(self.root, "kb", "task", tk + ".md"), "w", encoding="utf-8").write(text)
        self.parent = os.path.join(self.proj, self.session + ".jsonl")
        self.sub = os.path.join(self.proj, self.session, "subagents")
        os.makedirs(self.sub)

    def parent_calls(self, *calls):
        with open(self.parent, "w", encoding="utf-8") as f:
            for c in calls:
                f.write(json.dumps(c, ensure_ascii=False) + "\n")

    def child(self, aid, prompt=None, meta=None):
        if prompt is not None:
            with open(os.path.join(self.sub, f"agent-{aid}.jsonl"), "w", encoding="utf-8") as f:
                f.write(json.dumps({"type": "user", "message": {"role": "user", "content": prompt}}, ensure_ascii=False) + "\n")
                f.write(json.dumps({"type": "attachment", "attachment": {"hookEvent": "SubagentStart"}}) + "\n")
        if meta is not None:
            json.dump(meta, open(os.path.join(self.sub, f"agent-{aid}.meta.json"), "w", encoding="utf-8"))

    def event(self, aid, agent_type="executor", **kw):
        return {"hook_event_name": "SubagentStart", "session_id": self.session, "transcript_path": self.parent, "cwd": self.root,
                "agent_id": aid, "agent_type": agent_type, **kw}

    def build(self, aid, agent_type="executor", wait=0.0, cfg=CFG):
        with mock.patch.dict(os.environ, {"CLAUDE_PROJECT_DIR": self.root}):
            return S.build(self.event(aid, agent_type), wait=wait, cfg=cfg)


class Card(unittest.TestCase):
    def test_own_transcript_brief_gives_status_and_next(self):
        e = Env({"TK-7": card("TK-7", "running", "- Run the grid on srv\n- Then the critic", "grid")})
        e.child("a1", prompt="Task TK-7: run the grid.\nType: run")
        out = e.build("a1")
        self.assertIn("Task card TK-7 [running]", out)
        self.assertIn("Next: Run the grid on srv | Then the critic", out)
        self.assertNotIn("seven moves", out)  # an executor gets the card only

    def test_description_of_the_meta_counts_with_the_prompt(self):
        e = Env({"TK-8": card("TK-8", "open", "- wait for the run")})
        e.child("a1", prompt="no id in this text", meta={"description": "TK-8 critic pass", "toolUseId": "tu1"})
        self.assertIn("Task card TK-8 [open]", e.build("a1"))

    def test_first_id_without_a_card_falls_to_the_next_with_one(self):
        e = Env({"TK-5": card("TK-5", "done", "- none")})
        e.child("a1", prompt="Task TK-9 (new card) builds on TK-5 and TK-4")
        out = e.build("a1")
        self.assertIn("TK-5 [done]", out)
        self.assertNotIn("TK-9", out)

    def test_no_card_and_no_role_is_silent(self):
        e = Env({"TK-5": card("TK-5")})
        e.child("a1", prompt="Task TK-99: nothing exists for it")
        self.assertEqual(e.build("a1"), "")
        e.child("a2", prompt="read the repository and count the hooks")
        self.assertEqual(e.build("a2"), "")

    def test_next_section_missing_and_cyrillic_next(self):
        e = Env({"TK-6": "---\nstatus: open\ntitle: \"x\"\n---\n\n## State\n\nonly state\n", "TK-7": card("TK-7", "open", "- Дальше: запустить сетку на srv")})
        e.child("a1", prompt="TK-6")
        self.assertIn("Next: (no Next section)", e.build("a1"))
        e.child("a2", prompt="TK-7")
        self.assertIn("запустить сетку", e.build("a2"))

    def test_card_found_in_the_main_checkout_of_a_worktree(self):
        e = Env({"TK-3": card("TK-3", "running")})
        wt = os.path.join(e.root, ".claude", "worktrees", "agent-x")
        os.makedirs(wt)
        e.child("a1", prompt="TK-3")
        ev = e.event("a1")
        ev["cwd"] = wt
        with mock.patch.dict(os.environ, {"CLAUDE_PROJECT_DIR": wt}):
            self.assertIn("TK-3 [running]", S.build(ev, wait=0, cfg=CFG))


class Moves(unittest.TestCase):
    def test_critic_turbo_critic_verifier_get_the_seven_moves_and_the_others_do_not(self):
        e = Env({"TK-7": card("TK-7")})
        e.child("a1", prompt="TK-7 review")
        for role in ("critic", "turbo-critic", "verifier", "plugin:critic"):
            out = e.build("a1", role)
            self.assertEqual(len([ln for ln in out.splitlines() if ln[:2] in {f"{i} " for i in range(1, 8)}]), 7, role)
            self.assertIn("TK-7 [running]", out)
        for role in ("executor", "reader", "light", "general-purpose", "Explore"):
            self.assertNotIn("seven moves", e.build("a1", role), role)

    def test_moves_without_any_brief_or_card(self):
        e = Env()
        e.child("a1", prompt="check the claim")
        out = e.build("a1", "critic")
        self.assertTrue(out.startswith("The seven moves"))
        self.assertNotIn("Task card", out)

    def test_pointer_only_when_the_document_exists(self):
        e = Env()
        e.child("a1", prompt="x")
        self.assertNotIn("CRITICAL-THINKING", e.build("a1", "critic"))
        os.makedirs(os.path.join(e.root, "docs", "research"))
        open(os.path.join(e.root, "docs", "research", "CRITICAL-THINKING.md"), "w").write("x")
        self.assertIn("written out in docs/research/CRITICAL-THINKING.md", e.build("a1", "critic"))
        self.assertNotIn("written out", e.build("a1", "critic", cfg={**CFG, "moves_doc": ""}))


class Config(unittest.TestCase):
    """Nothing project-specific lives in the file: the conventions are arguments of the hook command."""

    def test_parse_args(self):
        self.assertEqual(S.parse_args(["--cards", "c/{id}.md", "--id-prefix", "TK", "--moves-doc", "d.md"]), {"cards": "c/{id}.md", "id_prefix": "TK", "moves_doc": "d.md"})
        self.assertEqual(S.parse_args(["--cards"]), {})  # a valueless argument
        self.assertEqual(S.parse_args(["--unknown", "x", "y"]), {})

    def test_without_arguments_a_critic_gets_the_moves_and_no_card(self):
        e = Env({"TK-7": card("TK-7")})
        e.child("a1", prompt="Task TK-7")
        out = e.build("a1", "critic", cfg={})
        self.assertTrue(out.startswith("The seven moves"))
        self.assertNotIn("Task card", out)
        self.assertEqual(e.build("a1", "executor", cfg={}), "")

    def test_the_id_prefix_narrows_and_the_default_takes_any_capitals_id(self):
        e = Env({"AB-12": card("AB-12", "open", "- ab"), "TK-7": card("TK-7", "open", "- tk")})
        e.child("a1", prompt="see AB-12 and TK-7")
        self.assertIn("AB-12 [open]", e.build("a1", cfg={"cards": "kb/task/{id}.md"}))
        self.assertIn("TK-7 [open]", e.build("a1", cfg={**CFG}))

    def test_the_portable_file_names_no_project_path(self):
        text = open(HOOK, encoding="utf-8").read()
        for word in ("kb/task", "docs/research", "CRITICAL-THINKING"):
            self.assertFalse(word in text, word)
        self.assertFalse('"TK"' in text or "TK-\\d" in text)  # no project id prefix in the code either


class Size(unittest.TestCase):
    def test_at_most_1500_bytes_with_a_huge_cyrillic_card_and_the_moves(self):
        big = "\n".join(f"- пункт {i}: " + "очень длинная строка следующего шага " * 20 for i in range(30))
        e = Env({"TK-7": card("TK-7", "running", big, "заголовок " * 40)})
        e.child("a1", prompt="TK-7")
        for role in ("executor", "critic", "verifier"):
            out = e.build("a1", role)
            self.assertLessEqual(len(out.encode("utf-8")), S.MAX_BYTES, role)
            self.assertIn("TK-7 [running]", out, role)
        self.assertEqual(len(S.fit("я" * 2000, 100).encode("utf-8")) <= 100, True)
        self.assertEqual(S.fit("short", 100), "short")


class Resolution(unittest.TestCase):
    """The event has no prompt: the layers that recover the brief."""

    def test_meta_tool_use_id_selects_the_exact_call_in_the_parent_transcript(self):
        e = Env({"TK-1": card("TK-1", "open", "- one"), "TK-2": card("TK-2", "open", "- two")})
        e.parent_calls(spawn("tu1", "first", "Task TK-1 part A"), spawn("tu2", "second", "Task TK-2 part B"))
        e.child("a2", meta={"description": "second", "toolUseId": "tu2"})  # no transcript of the child yet
        out = e.build("a2")
        self.assertIn("TK-2 [open]", out)
        self.assertNotIn("TK-1", out)

    def test_parent_tail_alone_with_one_candidate_of_the_agent_type(self):
        e = Env({"TK-1": card("TK-1", "open", "- one")})
        e.parent_calls(spawn("tu0", "old reader", "Task TK-5", "reader"), spawn("tu1", "the one", "Task TK-1 x", "critic"))
        self.assertIn("TK-1 [open]", e.build("c1", "critic"))

    def test_two_candidates_with_different_ids_are_ambiguous_so_no_card(self):
        e = Env({"TK-1": card("TK-1"), "TK-2": card("TK-2")})
        e.parent_calls(spawn("tu1", "a", "Task TK-1"), spawn("tu2", "b", "Task TK-2"))
        self.assertEqual(e.build("x1"), "")  # nothing of the two claimed, nothing on disk of ours: a wrong card is worse than none
        self.assertIn("The seven moves", e.build("x1", "executor") + e.build("x1", "critic"))  # a critic still gets the moves

    def test_two_candidates_with_the_same_first_id_are_not_ambiguous(self):
        e = Env({"TK-1": card("TK-1", "open", "- one")})
        e.parent_calls(spawn("tu1", "a", "Task TK-1 part A"), spawn("tu2", "b", "Task TK-1 part B"))
        self.assertIn("TK-1 [open]", e.build("x1"))

    def test_a_call_claimed_by_another_child_is_not_ours(self):
        e = Env({"TK-1": card("TK-1", "open", "- one"), "TK-2": card("TK-2", "open", "- two")})
        e.parent_calls(spawn("tu1", "a", "Task TK-1"), spawn("tu2", "b", "Task TK-2"))
        e.child("other", meta={"description": "a", "toolUseId": "tu1"})
        out = e.build("mine")
        self.assertIn("TK-2 [open]", out)
        self.assertNotIn("TK-1", out)

    def test_child_transcript_wins_over_the_parent(self):
        e = Env({"TK-1": card("TK-1"), "TK-2": card("TK-2")})
        e.parent_calls(spawn("tu1", "a", "Task TK-1"))
        e.child("a1", prompt="Task TK-2 is mine")
        self.assertIn("TK-2", e.build("a1"))

    def test_transcript_path_already_the_childs_own(self):
        e = Env({"TK-4": card("TK-4", "open", "- four")})
        e.child("a1", prompt="Task TK-4")
        ev = e.event("a1")
        ev["transcript_path"] = os.path.join(e.sub, "agent-a1.jsonl")
        with mock.patch.dict(os.environ, {"CLAUDE_PROJECT_DIR": e.root}):
            self.assertIn("TK-4 [open]", S.build(ev, wait=0, cfg=CFG))

    def test_the_brief_arrives_while_the_hook_waits(self):
        e = Env({"TK-4": card("TK-4", "open", "- four")})
        threading.Timer(0.3, lambda: e.child("a1", prompt="Task TK-4")).start()
        t = time.time()
        out = e.build("a1", wait=3.0)
        self.assertIn("TK-4 [open]", out)
        self.assertLess(time.time() - t, 2.0)

    def test_no_source_at_all_waits_the_budget_then_is_silent(self):
        e = Env({"TK-4": card("TK-4")})
        t = time.time()
        self.assertEqual(e.build("a1", wait=0.4), "")
        self.assertGreaterEqual(time.time() - t, 0.4)

    def test_a_found_brief_without_a_tk_id_does_not_wait(self):
        e = Env({"TK-4": card("TK-4")})
        e.child("a1", prompt="no ids here")
        t = time.time()
        self.assertEqual(e.build("a1", wait=3.0), "")
        self.assertLess(time.time() - t, 1.0)

    def test_a_long_parent_transcript_is_read_from_its_tail(self):
        e = Env({"TK-1": card("TK-1", "open", "- one")})
        with open(e.parent, "w", encoding="utf-8") as f:
            f.write(json.dumps(spawn("tuOLD", "old", "Task TK-99", "critic")) + "\n")
            f.write(("x" * 1000 + "\n") * 2000)
            f.write(json.dumps(spawn("tu1", "new", "Task TK-1", "critic")) + "\n")
        with mock.patch.object(S, "TAIL_BYTES", 500_000):
            with mock.patch.dict(os.environ, {"CLAUDE_PROJECT_DIR": e.root}):
                self.assertIn("TK-1 [open]", S.build(e.event("c1", "critic"), wait=0, cfg=CFG))


class Process(unittest.TestCase):
    """The hook as Claude Code runs it: stdin JSON in, stdout JSON out, exit 0 always."""

    def run_hook(self, payload, project, hook=HOOK, extra_env=None, cfg_args=True):
        env = {**os.environ, "CLAUDE_PROJECT_DIR": project, "SUBAGENT_START_LOG": os.path.join(tempfile.mkdtemp(), "err.log"), **(extra_env or {})}
        args = [x for k, v in (("--cards", CFG["cards"]), ("--id-prefix", CFG["id_prefix"]), ("--moves-doc", CFG["moves_doc"])) for x in (k, v)] if cfg_args else []
        p = subprocess.run([sys.executable, "-S", hook, *args], input=payload if isinstance(payload, str) else json.dumps(payload), capture_output=True, text=True, encoding="utf-8", env=env, timeout=30)
        return p, env["SUBAGENT_START_LOG"]

    def test_stdout_is_the_documented_json_shape(self):
        e = Env({"TK-7": card("TK-7", "running", "- go")})
        e.child("a1", prompt="Task TK-7")
        p, _ = self.run_hook(e.event("a1", "critic"), e.root)
        self.assertEqual(p.returncode, 0, p.stderr)
        out = json.loads(p.stdout)
        self.assertEqual(list(out), ["hookSpecificOutput"])
        self.assertEqual(out["hookSpecificOutput"]["hookEventName"], "SubagentStart")
        self.assertIn("TK-7 [running]", out["hookSpecificOutput"]["additionalContext"])
        self.assertLessEqual(len(out["hookSpecificOutput"]["additionalContext"].encode("utf-8")), 1500)

    def test_nothing_matches_prints_nothing(self):
        e = Env()
        e.child("a1", prompt="no ids")
        p, _ = self.run_hook(e.event("a1", "executor"), e.root)
        self.assertEqual((p.returncode, p.stdout, p.stderr), (0, "", ""))
        p, _ = self.run_hook(e.event("a1", "critic"), e.root, cfg_args=False)  # an installed copy without arguments: the moves, no card
        self.assertIn("seven moves", json.loads(p.stdout)["hookSpecificOutput"]["additionalContext"])

    def test_garbage_stdin_and_another_event_pass_silently(self):
        e = Env()
        for payload in ("", "not json", "[1,2]", {"hook_event_name": "Stop"}):
            p, _ = self.run_hook(payload, e.root)
            self.assertEqual((p.returncode, p.stdout), (0, ""), payload)

    def test_a_bug_in_the_hook_is_logged_and_the_child_still_starts(self):
        e = Env({"TK-7": card("TK-7")})
        e.child("a1", prompt="TK-7")
        with mock.patch.object(S, "build", side_effect=RuntimeError("boom")), mock.patch.object(S, "ERROR_LOG", os.path.join(tempfile.mkdtemp(), "e.log")):
            with mock.patch.object(sys, "stdin", mock.Mock(buffer=mock.Mock(read=lambda: json.dumps(e.event("a1")).encode()))):
                self.assertEqual(S.main(), 0)
            self.assertIn("boom", open(S.ERROR_LOG, encoding="utf-8").read())

    def test_off_switch(self):
        e = Env({"TK-7": card("TK-7")})
        e.child("a1", prompt="TK-7")
        p, _ = self.run_hook(e.event("a1"), e.root, extra_env={"WORKFLOW_HOOKS": "off"})
        self.assertEqual(p.stdout, "")

    def test_an_installed_copy_is_silent_when_the_project_registers_its_own(self):
        e = Env({"TK-7": card("TK-7")})
        e.child("a1", prompt="TK-7")
        os.makedirs(os.path.join(e.root, ".claude"))
        installed = os.path.join(tempfile.mkdtemp(), ".claude", "hooks", "subagent_start.py")
        os.makedirs(os.path.dirname(installed))
        open(installed, "w", encoding="utf-8").write(open(HOOK, encoding="utf-8").read())
        p, _ = self.run_hook(e.event("a1"), e.root, hook=installed)
        self.assertIn("TK-7", p.stdout)  # the project has no copy registered: the installed one works
        open(os.path.join(e.root, ".claude", "settings.json"), "w").write('{"hooks": {"SubagentStart": [{"hooks": [{"command": "python tools/portable-workflow/hooks/subagent_start.py"}]}]}}')
        p, _ = self.run_hook(e.event("a1"), e.root, hook=installed)
        self.assertEqual(p.stdout, "")  # the project's own copy fires: no double context


class Wiring(unittest.TestCase):
    def test_the_project_settings_register_the_hook_with_a_short_timeout(self):
        hooks = json.load(open(SETTINGS, encoding="utf-8"))["hooks"]["SubagentStart"]
        cmds = [h for e in hooks for h in e["hooks"]]
        self.assertEqual(len(cmds), 1)
        self.assertIn("tools/portable-workflow/hooks/subagent_start.py", cmds[0]["command"])
        self.assertLessEqual(cmds[0]["timeout"], 10)
        import shlex
        self.assertEqual(S.parse_args(shlex.split(cmds[0]["command"], posix=True)[3:]), CFG)  # the arguments the project passes are the ones the tests use
        self.assertNotIn("matcher", hooks[0])  # every subagent: the hook decides by the brief and the role
        self.assertTrue(os.path.isfile(HOOK))

    def test_the_project_command_runs_the_real_file(self):
        cmd = json.load(open(SETTINGS, encoding="utf-8"))["hooks"]["SubagentStart"][0]["hooks"][0]["command"]
        root = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
        path = cmd.split('"')[1].replace("$CLAUDE_PROJECT_DIR", root)
        self.assertTrue(os.path.isfile(path), path)
        self.assertTrue(cmd.startswith("python -S "))


class Install(unittest.TestCase):
    def install(self, home, *extra):
        return subprocess.run([sys.executable, INSTALL, "--home", home, *extra], capture_output=True, text=True, timeout=60)

    def test_install_copies_and_registers_the_hook_and_check_sees_drift(self):
        home = tempfile.mkdtemp()
        p = self.install(home)
        self.assertEqual(p.returncode, 0, p.stderr)
        c = os.path.join(home, ".claude")
        self.assertTrue(os.path.isfile(os.path.join(c, "hooks", "subagent_start.py")))
        s = json.load(open(os.path.join(c, "settings.json"), encoding="utf-8"))
        ent = s["hooks"]["SubagentStart"]
        self.assertEqual(len(ent), 1)
        self.assertIn("hooks/subagent_start.py", ent[0]["hooks"][0]["command"])
        self.assertLessEqual(ent[0]["hooks"][0]["timeout"], 10)
        self.assertEqual(self.install(home, "--check").returncode, 0)
        again = self.install(home)
        self.assertTrue(all(ln.startswith("same") for ln in again.stdout.strip().splitlines()), again.stdout)
        self.assertEqual(json.load(open(os.path.join(c, "settings.json"), encoding="utf-8")), s)  # a second install adds no second entry
        s["hooks"]["SubagentStart"] = []
        json.dump(s, open(os.path.join(c, "settings.json"), "w", encoding="utf-8"))
        bad = self.install(home, "--check")
        self.assertEqual(bad.returncode, 1)
        self.assertIn("hook SubagentStart", bad.stdout)
        self.install(home)
        self.assertEqual(self.install(home, "--check").returncode, 0)
        open(os.path.join(c, "hooks", "subagent_start.py"), "a").write("# drift\n")
        self.assertIn("differs", self.install(home, "--check").stdout)

    def test_install_keeps_a_foreign_subagent_start_entry(self):
        home = tempfile.mkdtemp()
        c = os.path.join(home, ".claude")
        os.makedirs(c)
        json.dump({"hooks": {"SubagentStart": [{"hooks": [{"type": "command", "command": "other-tool start"}]}]}}, open(os.path.join(c, "settings.json"), "w", encoding="utf-8"))
        self.install(home)
        cmds = [h["command"] for e in json.load(open(os.path.join(c, "settings.json"), encoding="utf-8"))["hooks"]["SubagentStart"] for h in e["hooks"]]
        self.assertEqual(len(cmds), 2)
        self.assertIn("other-tool start", cmds)


if __name__ == "__main__":
    unittest.main()
