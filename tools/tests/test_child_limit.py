"""The child limit (owner «лимит 4 штуки + 1 если позволяют ресурсы», В-302): `tools/portable-workflow/hooks/child_limit.py` and its wiring
in `.claude/hooks/alpha_hooks.py` and the portable `workflow_hooks.py`."""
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

ROOT = os.path.join(os.path.dirname(__file__), "..", "..")
PW = os.path.join(ROOT, "tools", "portable-workflow", "hooks")
STATE = tempfile.mkdtemp()
# The env is set per test (patch.dict, restored after), never at import: a joint pytest run shares one process with test_alpha_hooks, whose
# OwnerOrder tests read ALPHA_ORDER_DIR at call time.
ENV = {"CHILD_LIMIT_DIR": STATE, "ALPHA_HOOK_LOG": "off", "WORKFLOW_HOOK_LOG": "off",
       "ALPHA_ORDER_DIR": tempfile.mkdtemp(), "WORKFLOW_SOFT_DIR": tempfile.mkdtemp()}


class Env(unittest.TestCase):
    def setUp(self):
        p = mock.patch.dict(os.environ, ENV)
        p.start()
        self.addCleanup(p.stop)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


with mock.patch.dict(os.environ, ENV):  # the hooks may read their env at import
    CL = load("child_limit_t", os.path.join(PW, "child_limit.py"))
    AH = load("alpha_hooks_t", os.path.join(ROOT, ".claude", "hooks", "alpha_hooks.py"))
    WH = load("workflow_hooks_t", os.path.join(PW, "workflow_hooks.py"))

GOOD, BUSY_RAM, BUSY_CPU = (8.0, 20.0), (2.0, 20.0), (8.0, 85.0)


def spawn(sid, n, bg=True, tool="Agent", **extra):
    inp = {"description": "x", "prompt": "y", "subagent_type": "executor", "run_in_background": bg}
    if tool.endswith("delegate_task"):
        inp = {"task": "t", "mode": "async" if bg else "wait"}
    return {"hook_event_name": "PreToolUse", "session_id": sid, "tool_name": tool, "tool_use_id": f"toolu_{sid}_{n}", "tool_input": inp, **extra}


def live(sid):
    return [e["id"] for e in CL.load(sid)["live"]]


class Limit(Env):
    def setUp(self):
        super().setUp()
        self.sample_calls = 0
        self.res = GOOD

        def fake():
            self.sample_calls += 1
            return self.res
        CL.sample_resources = fake
        self.sid = "s%x" % (time.time_ns() & 0xffffffff)

    def fill(self, n):
        for i in range(n):
            self.assertIsNone(CL.spawn_gate(spawn(self.sid, i)))

    def test_four_allowed_without_measuring(self):
        self.fill(4)
        self.assertEqual(len(live(self.sid)), 4)
        self.assertEqual(self.sample_calls, 0)

    def test_fifth_allowed_on_resources(self):
        self.fill(4)
        self.assertIsNone(CL.spawn_gate(spawn(self.sid, 4)))
        self.assertEqual((len(live(self.sid)), self.sample_calls), (5, 1))

    def test_fifth_blocked_by_ram_cpu_or_no_measurement(self):
        self.fill(4)
        for res, word in ((BUSY_RAM, "2.0 ГБ"), (BUSY_CPU, "85 %"), (None, "не удался")):
            self.res = res
            self.assertIn(word, CL.spawn_gate(spawn(self.sid, 9)))
        self.assertEqual(len(live(self.sid)), 4)

    def test_sixth_blocked_even_with_free_machine(self):
        self.fill(4)
        self.assertIsNone(CL.spawn_gate(spawn(self.sid, 4)))
        calls = self.sample_calls
        why = CL.spawn_gate(spawn(self.sid, 5))
        self.assertIn("5 — предел", why)
        self.assertEqual((self.sample_calls, len(live(self.sid))), (calls, 5))
        self.assertEqual(len(why.splitlines()), 1)

    # ---- path ownership ----
    def brief(self, n, prompt, kind="executor", **inp):
        d = spawn(self.sid, n)
        d["tool_input"].update({"prompt": prompt, "subagent_type": kind, "description": "part %d" % n, **inp})
        return d

    def test_path_overlap_between_executors_blocked(self):
        self.assertIsNone(CL.spawn_gate(self.brief(0, "Edit `tools/a/x.py` and tools/b/y.py")))
        why = CL.spawn_gate(self.brief(1, "Touch tools\\a\\X.py too"))
        self.assertIn("Файл tools/a/x.py уже у исполнителя part 0 — режь иначе или цепочкой", why)
        self.assertEqual(len(live(self.sid)), 1)
        self.assertEqual(CL.load(self.sid)["live"][0]["paths"], ["tools/a/x.py", "tools/b/y.py"])
        self.assertIsNone(CL.spawn_gate(self.brief(2, "Edit tools/c/z.py")))  # disjoint

    def test_path_overlap_ignores_shared_docs_fences_and_non_executors(self):
        self.assertIsNone(CL.spawn_gate(self.brief(0, "Read AGENTS.md and docs/x.md; edit tools/a/x.py")))
        self.assertIsNone(CL.spawn_gate(self.brief(1, "Read AGENTS.md; edit tools/d/q.py\nDo not touch tools/a/x.py")))
        self.assertIsNone(CL.spawn_gate(self.brief(2, "Review tools/a/x.py", kind="verifier")))
        self.assertIsNone(CL.spawn_gate(self.brief(3, "Role: executor\nedit docs/other.md")))  # Role line = executor too

    def test_path_ownership_is_edit_not_run_or_read(self):
        run = "Run `python tools/kb.py check` and `bash tools/land.sh x` before the commit; read tools/chron.py"
        self.assertIsNone(CL.spawn_gate(self.brief(0, run + "\nEdit tools/a/x.py")))
        self.assertIsNone(CL.spawn_gate(self.brief(1, run + "\nEdit tools/b/y.py")))
        self.assertEqual(CL.brief_paths("`tools/land.sh portable-checks` then pytest tools/tests/t.py -q"), [])
        self.assertEqual(CL.brief_paths("Fix tools/kb.py and add tools/tests/test_kb.py"), ["tools/kb.py", "tools/tests/test_kb.py"])
        self.assertIn("уже у исполнителя", CL.spawn_gate(self.brief(2, "Fix tools/a/x.py again")))

    def test_path_ownership_file_list_and_fence_clause(self):
        self.assertEqual(CL.brief_paths("Files to change:\n- tools/a/x.py\n- tools/b/y.py\n\nRead tools/c/z.py"), ["tools/a/x.py", "tools/b/y.py"])
        self.assertEqual(CL.brief_paths("SCOPE: write only `tools/a/x.py`; do not touch tools/b/y.py"), ["tools/a/x.py"])
        self.assertEqual(CL.brief_paths("Read tools/a/x.py for the shape"), [])

    def test_path_overlap_freed_with_the_slot(self):
        self.assertIsNone(CL.spawn_gate(self.brief(0, "Edit tools/a/x.py", run_in_background=False)))
        self.assertIn("уже у исполнителя", CL.spawn_gate(self.brief(1, "Edit tools/a/x.py")))
        CL.on_post({"session_id": self.sid, "tool_name": "Agent", "tool_use_id": f"toolu_{self.sid}_0", "tool_response": "done"})
        self.assertIsNone(CL.spawn_gate(self.brief(1, "Edit tools/a/x.py")))

    def test_path_overlap_delegate_task(self):
        d = spawn(self.sid, 0, tool="mcp__t3-code__delegate_task")
        d["tool_input"].update({"task": "edit tools/a/x.py", "role": "implementation", "title": "T0"})
        self.assertIsNone(CL.spawn_gate(d))
        self.assertIn("уже у исполнителя T0", CL.spawn_gate(self.brief(1, "edit tools/a/x.py")))

    def test_same_call_twice_is_one_child(self):
        self.fill(1)
        self.assertIsNone(CL.spawn_gate(spawn(self.sid, 0)))
        self.assertEqual(len(live(self.sid)), 1)

    def test_no_session_no_state(self):
        d = spawn("", 0)
        self.assertIsNone(CL.spawn_gate(d))

    def test_parallel_spawns_do_not_lose_entries(self):
        out = []
        ts = [threading.Thread(target=lambda i=i: out.append(CL.spawn_gate(spawn(self.sid, i)))) for i in range(9)]
        [t.start() for t in ts]
        [t.join() for t in ts]
        self.assertEqual((len(live(self.sid)), sum(o is None for o in out)), (5, 5))

    # ---- every way a child ends ----
    def test_foreground_leaves_on_post_tool_use(self):
        CL.spawn_gate(spawn(self.sid, 0, bg=False))
        CL.on_post({"session_id": self.sid, "tool_use_id": f"toolu_{self.sid}_0", "tool_response": {"content": "report"}})
        self.assertEqual(live(self.sid), [])

    def test_background_launch_post_tool_use_does_not_end_it(self):
        CL.spawn_gate(spawn(self.sid, 0))
        CL.on_post({"session_id": self.sid, "tool_use_id": f"toolu_{self.sid}_0", "tool_response": {"isAsync": True, "agentId": "a6c07f7a314b89422"}})
        self.assertEqual(len(live(self.sid)), 1)
        self.assertEqual(CL.load(self.sid)["live"][0]["agent"], "a6c07f7a314b89422")

    def note(self, task, tid, status="completed", summary='Agent "x" finished'):
        return (f"<task-notification>\n<task-id>{task}</task-id>\n<tool-use-id>{tid}</tool-use-id>\n<status>{status}</status>\n"
                f"<summary>{summary}</summary>\n</task-notification>")

    def test_notification_ends_background_and_delegate_children(self):
        CL.spawn_gate(spawn(self.sid, 0))
        CL.spawn_gate(spawn(self.sid, 1, tool="mcp__t3-code__delegate_task"))
        for st in ("completed", "failed", "killed"):
            CL.on_notification(self.sid, self.note("t1", f"toolu_{self.sid}_9", st))  # not ours
        self.assertEqual(len(live(self.sid)), 2)
        CL.on_notification(self.sid, self.note("tA", f"toolu_{self.sid}_0", "failed"))
        CL.on_notification(self.sid, self.note("tB", f"toolu_{self.sid}_1", "killed"))
        self.assertEqual(live(self.sid), [])

    def test_waiting_on_background_work_and_running_are_not_an_end(self):
        CL.spawn_gate(spawn(self.sid, 0))
        CL.on_notification(self.sid, self.note("tA", f"toolu_{self.sid}_0", summary='Agent "x" is waiting on its own background work'))
        CL.on_notification(self.sid, self.note("tA", f"toolu_{self.sid}_0", status="running"))
        self.assertEqual(len(live(self.sid)), 1)

    def test_subagent_stop_then_notification_ends_one_child_once(self):
        for i in range(3):
            CL.spawn_gate(spawn(self.sid, i))
            CL.on_post({"session_id": self.sid, "tool_use_id": f"toolu_{self.sid}_{i}", "tool_response": {"agentId": f"aaaaaaaa{i}"}})
        CL.on_subagent_stop({"session_id": self.sid, "agent_id": "aaaaaaaa1", "agent_type": "executor"})
        self.assertEqual(len(live(self.sid)), 2)
        CL.on_notification(self.sid, self.note("aaaaaaaa1", f"toolu_{self.sid}_1"))  # the same child: no second decrement
        CL.on_subagent_stop({"session_id": self.sid, "agent_id": "aaaaaaaa1", "agent_type": "executor"})
        self.assertEqual(len(live(self.sid)), 2)
        CL.on_notification(self.sid, self.note("aaaaaaaa0", f"toolu_{self.sid}_0"))  # notification first, SubagentStop later
        CL.on_subagent_stop({"session_id": self.sid, "agent_id": "aaaaaaaa0", "agent_type": "executor"})
        self.assertEqual(live(self.sid), [f"toolu_{self.sid}_2"])

    def test_subagent_stop_of_a_foreground_child_leaves_the_others(self):
        CL.spawn_gate(spawn(self.sid, 0))
        CL.spawn_gate(spawn(self.sid, 1, bg=False))
        CL.on_subagent_stop({"session_id": self.sid, "agent_id": "zzzzzzzz9", "agent_type": "executor"})
        self.assertEqual(len(live(self.sid)), 2)

    def test_main_stop_drops_foreground_only(self):
        CL.spawn_gate(spawn(self.sid, 0))
        CL.spawn_gate(spawn(self.sid, 1, bg=False))
        CL.on_stop(self.sid)
        self.assertEqual(live(self.sid), [f"toolu_{self.sid}_0"])

    def test_stale_entries_expire(self):
        self.fill(4)
        st = CL.load(self.sid)
        st["live"][0]["t"] -= CL.STALE_S + 60
        st["live"][1]["t"] -= CL.STALE_S + 60
        CL.save(self.sid, st)
        self.assertEqual(len(live(self.sid)), 2)
        self.assertIsNone(CL.spawn_gate(spawn(self.sid, 7)))
        self.assertEqual((len(live(self.sid)), self.sample_calls), (3, 0))

    def test_broken_state_file_fails_open(self):
        with open(CL.state_path(self.sid), "w") as f:
            f.write("{not json")
        self.assertIsNone(CL.spawn_gate(spawn(self.sid, 0)))
        self.assertEqual(len(live(self.sid)), 1)

    # ---- delegate_task: ends with a plain user message, or task_cancel ----
    TASK = "node:delegated-task:command%3Amcp%3A09b9f454%3Adelegate-task%3Af632a5dd-8c17"

    def done_msg(self, task, status="completed"):
        return (f"Delegated task {task} (исп · TK-1 · x · v1) in child thread thread:{task[5:]} [{status}]:\n"
                "Protocol ready (with a [bracket] and (parens) in the result).")

    def launch(self, n, task):
        CL.spawn_gate(spawn(self.sid, n, tool="mcp__t3-code__delegate_task"))
        CL.on_post({"session_id": self.sid, "tool_use_id": f"toolu_{self.sid}_{n}", "tool_name": "mcp__t3-code__delegate_task",
                    "tool_response": json.dumps({"taskId": task, "childThreadId": "thread:x", "link": "[t](t3-thread://v2/x)"})})

    def test_delegate_task_ends_with_a_plain_message(self):
        self.launch(0, self.TASK + "0")
        self.launch(1, self.TASK + "1")
        self.assertEqual(CL.load(self.sid)["live"][0]["task"], self.TASK + "0")
        CL.on_notification(self.sid, self.done_msg(self.TASK + "9"))  # not ours
        CL.on_notification(self.sid, self.done_msg(self.TASK + "0", "running"))  # not an end
        self.assertEqual(len(live(self.sid)), 2)
        CL.on_notification(self.sid, self.done_msg(self.TASK + "0"))
        self.assertEqual(live(self.sid), [f"toolu_{self.sid}_1"])
        CL.on_notification(self.sid, self.done_msg(self.TASK + "1", "failed"))
        self.assertEqual(live(self.sid), [])

    def test_task_cancel_frees_the_slot(self):
        self.launch(0, self.TASK + "0")
        self.launch(1, self.TASK + "1")
        CL.on_post({"session_id": self.sid, "tool_use_id": "c1", "tool_name": "mcp__t3-code__task_cancel", "tool_input": {"taskId": self.TASK + "0"},
                    "tool_response": "{}"})
        self.assertEqual(live(self.sid), [f"toolu_{self.sid}_1"])
        CL.on_post({"session_id": self.sid, "tool_use_id": "c2", "tool_name": "mcp__t3-code__task_cancel", "tool_input": {"taskId": "node:other"}})
        self.assertEqual(len(live(self.sid)), 1)

    def test_both_hooks_route_the_delegated_message(self):
        for hook in (AH, WH):
            sid = "r%x" % (time.time_ns() & 0xffffffff)
            task = self.TASK + hook.__name__[:3]
            CL.spawn_gate(spawn(sid, 0, tool="mcp__t3-code__delegate_task"))
            CL.on_post({"session_id": sid, "tool_use_id": f"toolu_{sid}_0", "tool_name": "mcp__t3-code__delegate_task",
                        "tool_response": {"taskId": task}})
            hook.on_prompt({"session_id": sid, "prompt": self.done_msg(task)})
            self.assertEqual(live(sid), [], hook.__name__)

    def test_top_level_thread_tools_are_not_counted(self):
        for tool in ("mcp__t3-code__t3_thread_launch", "mcp__t3-code__create_threads"):
            self.assertNotIn(tool, CL.SPAWN_NAMES)


class Wiring(Env):
    """The same limit through both hooks, and exactly one of them per project."""
    def setUp(self):
        super().setUp()
        CL_ = AH.limiter()
        self.assertIsNotNone(CL_)
        self.sid = "w%x" % (time.time_ns() & 0xffffffff)
        self.res = GOOD
        CL_.sample_resources = lambda: self.res

    def agent(self, n, **kw):
        d = spawn(self.sid, n, **kw)
        d["tool_input"].update({"description": "исп · TK-1 · hooks-t3 · v1", "prompt": "«сделай» Thesis: x\nDEADLINE 21:30\nSplit: none — 1 part, x"})
        return d

    def test_alpha_hook_denies_the_sixth_and_counts_delegate_task(self):
        for i in range(4):
            self.assertIsNone(AH.on_pretool(self.agent(i)))
        d = spawn(self.sid, 4, tool="mcp__t3-code__delegate_task")
        d["tool_input"].update({"task": "«сделай» Thesis: x\nDEADLINE 21:30\nSplit: none — 1 part, x", "role": "implementation"})
        self.assertIsNone(AH.on_pretool(d))  # the 5th, free machine
        out = AH.on_pretool(self.agent(5))
        self.assertEqual(out["hookSpecificOutput"]["permissionDecision"], "deny")
        self.assertIn("Лимит детей", out["hookSpecificOutput"]["permissionDecisionReason"])

    def test_brief_gate_failure_does_not_take_a_slot(self):
        bad = spawn(self.sid, 0)
        bad["tool_input"]["description"] = "do it"
        self.assertEqual(AH.on_pretool(bad)["hookSpecificOutput"]["permissionDecision"], "deny")
        self.assertEqual(live(self.sid), [])

    def test_alpha_events_decrement(self):
        AH.on_pretool(self.agent(0, bg=False))
        AH.on_posttool({"session_id": self.sid, "tool_use_id": f"toolu_{self.sid}_0", "tool_response": "ok"})
        self.assertEqual(live(self.sid), [])
        AH.on_pretool(self.agent(1))
        AH.on_prompt({"session_id": self.sid, "prompt": "<task-notification>\n<task-id>t</task-id>\n<tool-use-id>toolu_%s_1</tool-use-id>\n"
                      "<status>completed</status>\n<summary>Agent \"x\" finished</summary>\n</task-notification>" % self.sid})
        self.assertEqual(live(self.sid), [])

    def test_portable_hook_has_the_same_limit(self):
        WH.limiter().sample_resources = lambda: BUSY_RAM
        d = lambda n: {"hook_event_name": "PreToolUse", "session_id": self.sid, "tool_name": "Agent", "tool_use_id": f"p{n}",
                       "tool_input": {"subagent_type": "Explore", "description": "look", "prompt": "find"}}
        for i in range(4):
            self.assertIsNone(WH.on_pretool(d(i)))
        self.assertIn("Лимит детей", WH.on_pretool(d(4))["hookSpecificOutput"]["permissionDecisionReason"])
        WH.on_posttool({"session_id": self.sid, "tool_use_id": "p0", "tool_response": "x"})  # a foreground call is over
        self.assertEqual(len(live(self.sid)), 3)

    def run_hook(self, hook, payload, proj):
        env = dict(os.environ, CLAUDE_PROJECT_DIR=proj)
        return subprocess.run([sys.executable, "-S", hook], input=json.dumps(payload), capture_output=True, text=True, env=env, timeout=30).stdout.strip()

    def test_only_one_hook_counts_in_alpha(self):
        sid = "x%x" % (time.time_ns() & 0xffffffff)
        d = {"hook_event_name": "PreToolUse", "session_id": sid, "tool_name": "Agent", "tool_use_id": "q1",
             "tool_input": {"subagent_type": "Explore", "description": "look", "prompt": "find"}}
        self.run_hook(os.path.join(PW, "workflow_hooks.py"), d, os.path.abspath(ROOT))  # the portable one, run inside alpha
        self.assertEqual(live(sid), [])
        self.run_hook(os.path.join(ROOT, ".claude", "hooks", "alpha_hooks.py"), d, os.path.abspath(ROOT))
        self.assertEqual(live(sid), ["q1"])

    def test_registration(self):
        with open(os.path.join(ROOT, ".claude", "settings.json"), encoding="utf-8") as f:
            h = json.load(f)["hooks"]
        pre = [g for g in h["PreToolUse"] if "alpha_hooks" in g["hooks"][0]["command"]][0]
        self.assertGreaterEqual(pre["hooks"][0]["timeout"], 15)
        post = h["PostToolUse"][0]
        for tool in ("Agent", "Task", "mcp__t3-code__delegate_task"):
            self.assertRegex(tool, post["matcher"])
        self.assertRegex("mcp__t3-code__task_cancel", post["matcher"])
        self.assertIn("alpha_hooks", post["hooks"][0]["command"])


if __name__ == "__main__":
    unittest.main()
