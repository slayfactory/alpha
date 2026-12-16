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

import pytest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fakeclock import FakeClock  # noqa: E402  (tools/tests/fakeclock.py)

ROOT = os.path.join(os.path.dirname(__file__), "..", "..")
PW = os.path.join(ROOT, "tools", "portable-workflow", "hooks")
STATE = tempfile.mkdtemp()
# The env is set per test (patch.dict, restored after), never at import: a joint pytest run shares one process with test_alpha_hooks, whose
# OwnerOrder tests read ALPHA_ORDER_DIR at call time.
ENV = {"CHILD_LIMIT_DIR": STATE, "ALPHA_HOOK_LOG": "off", "WORKFLOW_HOOK_LOG": "off", "WORKFLOW_LOAD_CHECK": "off",  # TK-1113: a spawn run inside alpha would sample srv over ssh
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

    SCRATCH_LINE = ("Turbo-critic final review FIX items 5 and 6. A copy of the record is at "
                    "`C:\\Users\\u\\AppData\\Local\\Temp\\claude\\scratchpad\\tc-v2-for-1092.md`.")

    def test_only_a_scratchpad_path_is_exempt_from_ownership(self):
        """TK-1092 v2: the record copy in the session's scratchpad is outside git; a repo path on a line with a write verb is owned whatever the prose says (v1's read-marker rule is gone)."""
        self.assertEqual(CL.brief_paths(self.SCRATCH_LINE), [])
        self.assertEqual(CL.brief_paths("Fix items from /tmp/x/scratchpad/rec.md and edit tools/z.py"), ["tools/z.py"])
        owned = {"Fix the guard in tools/a/x.py per tools/b/spec.md": ["tools/a/x.py", "tools/b/spec.md"], "Edit the code per `kb/x.md`, then update tools/y.py": ["kb/x.md", "tools/y.py"],
                 "Update the report at docs/x.md": ["docs/x.md"], "Edit tools/a/x.py. A copy of the record is at kb/task/r.md": ["kb/task/r.md", "tools/a/x.py"],
                 "Fix tools/a/x.py, see kb/task/r.md": ["kb/task/r.md", "tools/a/x.py"], "Update the table given in docs/x.md": ["docs/x.md"],
                 "Edit /tmp/x/rec.md": ["/tmp/x/rec.md"]}   # only `scratchpad` is exempt: a tmp / temp directory is not
        for line, want in owned.items():
            self.assertEqual(CL.brief_paths(line), want, line)

    def test_two_executors_cannot_own_one_file_through_a_read_marker(self):
        """The verifier's case: «per» / «see» / «record is at» did not make a repo file shared."""
        self.assertIsNone(CL.spawn_gate(self.brief(0, "Fix tools/a/x.py")))
        self.assertIn("уже у исполнителя", CL.spawn_gate(self.brief(1, "Fix the guard per tools/a/x.py")))
        self.assertIn("уже у исполнителя", CL.spawn_gate(self.brief(2, "Edit tools/b/y.py. A copy of the record is at tools/a/x.py")))

    def test_three_executors_naming_one_scratchpad_record_all_start(self):
        for n in range(3):
            self.assertIsNone(CL.spawn_gate(self.brief(n, self.SCRATCH_LINE + "\nEdit tools/part%d/x.py" % n)), n)
        self.assertEqual(len(live(self.sid)), 3)
        self.assertIn("уже у исполнителя", CL.spawn_gate(self.brief(3, "Fix tools/part1/x.py again")))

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

    # ---- fail closed (TK-1068, owner 14.12 «не с вероятность а работало»): a state that cannot be had is a refusal, never an unrecorded allow ----
    def _bytes(self):
        with open(CL.state_path(self.sid), "rb") as f:
            return f.read()

    def _denied_and_kept(self, mod, d, patcher):
        before = self._bytes()
        clk = FakeClock()  # TK-1093: the bound is in SIMULATED seconds (a count of the waits the code asks for), not in wall seconds that a loaded machine stretches
        with patcher, clk.patched():
            out = mod.spawn_gate(d)
        self.assertEqual(out, mod.BUSY_LINE)
        self.assertLessEqual(clk.waited, 3.5)  # designed worst case 2.5 s (lock) or 0.5 s (state retry): far under the 20 s hook timeout; the wall-clock twin is test_busy_denial_wall_time_under_8_s (timing)
        self.assertEqual(self._bytes(), before)  # nothing saved over, nothing lost
        self.assertEqual(len(live(self.sid)), 2)

    def test_lock_never_obtained_denies_and_keeps_state(self):
        self.fill(2)
        real = os.mkdir
        def mk(path, *a, **k):
            if str(path).endswith(".lock"):
                raise PermissionError(5, "Access denied")
            return real(path, *a, **k)
        self._denied_and_kept(CL, spawn(self.sid, 2), mock.patch("os.mkdir", mk))

    @pytest.mark.timing  # TK-1093: the old wall-clock bound (8 s) of _denied_and_kept; skipped unless ALPHA_TIMING_TESTS=1, the landing set holds the simulated-seconds bound
    def test_busy_denial_wall_time_under_8_s(self):
        self.fill(2)
        real = os.mkdir
        def mk(path, *a, **k):
            if str(path).endswith(".lock"):
                raise PermissionError(5, "Access denied")
            return real(path, *a, **k)
        t0 = time.time()
        with mock.patch("os.mkdir", mk):
            out = CL.spawn_gate(spawn(self.sid, 2))
        self.assertEqual(out, CL.BUSY_LINE)
        self.assertLess(time.time() - t0, 8)

    def test_unreadable_state_denies_and_keeps_file(self):
        self.fill(2)
        real = open
        def op(path, *a, **k):
            if str(path) == CL.state_path(self.sid):
                raise PermissionError(5, "Access denied")
            return real(path, *a, **k)
        self._denied_and_kept(CL, spawn(self.sid, 2), mock.patch("builtins.open", op))

    def test_unwritable_state_denies_and_keeps_file(self):
        self.fill(2)
        real = os.replace
        def rp(src, dst, *a, **k):
            if str(dst) == CL.state_path(self.sid):
                raise PermissionError(5, "Access denied")
            return real(src, dst, *a, **k)
        self._denied_and_kept(CL, spawn(self.sid, 2), mock.patch("os.replace", rp))
        self.assertEqual([n for n in os.listdir(STATE) if n.endswith(".tmp")], [])  # no tmp left behind

    def test_busy_denial_is_in_the_block_log(self):
        self.fill(2)
        lim = WH.limiter()
        log = os.path.join(tempfile.mkdtemp(), "blocks.jsonl")
        real = os.mkdir
        def mk(path, *a, **k):
            if str(path).endswith(".lock"):
                raise PermissionError(5, "Access denied")
            return real(path, *a, **k)
        d = {"hook_event_name": "PreToolUse", "session_id": self.sid, "tool_name": "Agent", "tool_use_id": "busy1",
             "tool_input": {"subagent_type": "Explore", "description": "look", "prompt": "find"}}
        with mock.patch.dict(os.environ, {"WORKFLOW_HOOK_LOG": log}), mock.patch("os.mkdir", mk):
            out = WH.on_pretool(d)
        self.assertEqual(out["hookSpecificOutput"]["permissionDecisionReason"], lim.BUSY_LINE)
        with open(log, encoding="utf-8") as f:
            self.assertIn(lim.BUSY_ID, f.read())

    def test_broken_json_is_kept_aside_not_read_as_a_lost_state(self):
        self.fill(1)
        with open(CL.state_path(self.sid), "w", encoding="utf-8") as f:
            f.write("{not json")
        self.assertIsNone(CL.spawn_gate(spawn(self.sid, 1)))
        self.assertTrue(os.path.exists(CL.state_path(self.sid) + ".corrupt"))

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

    def test_delegated_message_without_the_child_thread_part_ends_the_task(self):
        """An async end can arrive as `Delegated task <id> (<title>) [completed]:` (no «in child thread <id>»)."""
        self.launch(0, self.TASK + "0")
        self.launch(1, self.TASK + "1")
        CL.on_notification(self.sid, f"Delegated task {self.TASK}0 (исп · TK-1 · x [a] · v1) [completed]:\nProtocol ready.")
        self.assertEqual(live(self.sid), [f"toolu_{self.sid}_1"])
        CL.on_notification(self.sid, f"Delegated task {self.TASK}1 (title) [running]:\nstill going")  # not an end
        self.assertEqual(len(live(self.sid)), 1)
        CL.on_notification(self.sid, f"Delegated task {self.TASK}1 (title) [failed]:\nboom")
        self.assertEqual(live(self.sid), [])

    def test_delegated_message_with_the_child_thread_part_still_ends_the_task(self):
        self.launch(0, self.TASK + "0")
        CL.on_notification(self.sid, self.done_msg(self.TASK + "0"))
        self.assertEqual(live(self.sid), [])

    # ---- a spawn that failed or was refused leaves no child ----
    def post(self, n, tool, resp):
        CL.on_post({"session_id": self.sid, "tool_use_id": f"toolu_{self.sid}_{n}", "tool_name": tool, "tool_response": resp})

    def test_post_tool_use_failure_drops_the_entry(self):
        for n, tool in enumerate(("Agent", "mcp__t3-code__delegate_task")):
            CL.spawn_gate(spawn(self.sid, n, tool=tool))
        CL.spawn_gate(spawn(self.sid, 2))
        self.assertEqual(len(live(self.sid)), 3)
        CL.on_post_failure({"hook_event_name": "PostToolUseFailure", "session_id": self.sid, "tool_name": "Agent", "tool_use_id": f"toolu_{self.sid}_0",
                            "error": "Concurrent subagent limit reached. You can run 5 subagents at once"})
        CL.on_post_failure({"hook_event_name": "PostToolUseFailure", "session_id": self.sid, "tool_name": "mcp__t3-code__delegate_task", "tool_use_id": f"toolu_{self.sid}_1",
                            "error": "No project there has this repository"})
        self.assertEqual(live(self.sid), [f"toolu_{self.sid}_2"])
        CL.on_post_failure({"session_id": self.sid, "tool_name": "Bash", "tool_use_id": f"toolu_{self.sid}_2", "error": "x"})  # not a spawn tool: untouched
        self.assertEqual(len(live(self.sid)), 1)

    def test_both_hooks_route_post_tool_use_failure(self):
        for hook in (AH, WH):
            sid = "f%x" % (time.time_ns() & 0xffffffff)
            CL.spawn_gate(spawn(sid, 0))
            self.assertEqual(len(live(sid)), 1)
            self.assertIn("PostToolUseFailure", hook.HANDLERS)
            hook.main(json.dumps({"hook_event_name": "PostToolUseFailure", "session_id": sid, "tool_name": "Agent", "tool_use_id": f"toolu_{sid}_0", "error": "refused"}), standalone=False)
            self.assertEqual(live(sid), [], hook.__name__)

    def test_post_tool_use_with_an_error_response_drops_a_background_entry(self):
        for n, (tool, resp) in enumerate([("Agent", {"is_error": True, "content": "Concurrent subagent limit reached. You can run 5 subagents at once"}),
                                          ("Agent", "Concurrent subagent limit reached. You can run 5 subagents at once"),
                                          ("mcp__t3-code__delegate_task", json.dumps({"error": "No project there has this repository"})),
                                          ("mcp__t3-code__delegate_task", "Error: No project there has this repository"),
                                          ("mcp__t3-code__delegate_task", {"ok": True}),  # no taskId: no child
                                          ("Agent", "plain text without an agent id")]):
            CL.spawn_gate(spawn(self.sid, n, tool=tool))
            self.post(n, tool, resp)
            self.assertEqual(live(self.sid), [], (n, resp))

    def test_post_tool_use_of_a_real_launch_keeps_the_entry(self):
        CL.spawn_gate(spawn(self.sid, 0))
        CL.spawn_gate(spawn(self.sid, 1, tool="mcp__t3-code__delegate_task"))
        self.post(0, "Agent", {"isAsync": True, "agentId": "a6c07f7a314b89422"})
        self.post(1, "mcp__t3-code__delegate_task", {"taskId": self.TASK + "0", "childThreadId": "thread:x"})
        self.assertEqual(len(live(self.sid)), 2)

    def test_top_level_thread_tools_are_not_counted(self):
        for tool in ("mcp__t3-code__t3_thread_launch", "mcp__t3-code__create_threads"):
            self.assertNotIn(tool, CL.SPAWN_NAMES)


class Resume(Env):
    """TK-1076: a child that stopped and was resumed by a SendMessage is live again until its next stop («Running children (1)» with 2 alive)."""
    def setUp(self):
        super().setUp()
        self.sid = "u%x" % (time.time_ns() & 0xffffffff)

    def two(self):
        for i in range(2):
            d = spawn(self.sid, i)
            d["tool_input"]["name"] = "worker%d" % i
            CL.spawn_gate(d)
            CL.on_post({"session_id": self.sid, "tool_use_id": d["tool_use_id"], "tool_response": {"agentId": f"aaaaaaaa{i}"}})

    def send(self, to, tool="SendMessage"):
        CL.on_post({"session_id": self.sid, "tool_name": tool, "tool_use_id": "toolu_send", "tool_input": {"to": to, "message": "go on"}})

    def test_sendmessage_resumes_a_stopped_child_by_id_or_name(self):
        for to in ("aaaaaaaa1", "worker1", "WORKER1"):
            self.sid = "u%x" % (time.time_ns() & 0xffffffff)
            self.two()
            CL.on_subagent_stop({"session_id": self.sid, "agent_id": "aaaaaaaa1", "agent_type": "executor"})
            self.assertEqual(len(live(self.sid)), 1)
            self.send(to)
            self.assertEqual(len(live(self.sid)), 2, to)
            self.send(to)  # a second message to a live child changes nothing
            self.assertEqual(len(live(self.sid)), 2, to)
            CL.on_subagent_stop({"session_id": self.sid, "agent_id": "aaaaaaaa1", "agent_type": "executor"})  # its next stop ends it again
            self.assertEqual(len(live(self.sid)), 1, to)

    def test_resumed_child_is_in_the_context_list_and_ends_by_notification(self):
        self.two()
        CL.on_subagent_stop({"session_id": self.sid, "agent_id": "aaaaaaaa1", "agent_type": "executor"})
        self.send("aaaaaaaa1")
        ctx = CL.owner_prompt({"session_id": self.sid, "prompt": "новая вводная"})
        self.assertIn("Running children (2)", ctx)
        CL.on_notification(self.sid, Limit.note(self, "aaaaaaaa1", f"toolu_{self.sid}_1"))
        self.assertEqual(live(self.sid), [f"toolu_{self.sid}_0"])

    def test_message_to_an_unknown_or_to_a_cancelled_child_revives_nothing(self):
        self.two()
        CL.on_subagent_stop({"session_id": self.sid, "agent_id": "aaaaaaaa1", "agent_type": "executor"})
        for to in ("nobody", "*", "", "aaaaaaaa9"):
            self.send(to)
        self.assertEqual(len(live(self.sid)), 1)
        self.send("aaaaaaaa1", tool="mcp__t3-code__t3_thread_send")  # the second relay tool resumes as well
        self.assertEqual(len(live(self.sid)), 2)


class Relay(Env):
    """The owner's new input reaches the running children (В-310): context on the prompt, a refusal at the Stop without a SendMessage / escape."""
    OWNER = "теперь формат отчёта другой"
    FREE = "Принял, формат другой."

    def setUp(self):
        super().setUp()
        self.sid = "r%x" % (time.time_ns() & 0xffffffff)
        self.tr = tempfile.mkdtemp()

    def child(self, n=0, desc="исп · TK-1 · hooks-t3 · v1", agent="a1b2c3d4e5", **kw):
        d = spawn(self.sid, n)
        d["tool_input"].update({"description": desc, **kw})
        self.assertIsNone(CL.spawn_gate(d))
        CL.on_post({"session_id": self.sid, "tool_use_id": d["tool_use_id"], "tool_response": "agentId: %s" % agent})

    def transcript(self, prompt, *calls):
        ents = [{"type": "user", "message": {"content": prompt}}]
        for name, inp in calls:
            ents.append({"type": "assistant", "message": {"content": [{"type": "tool_use", "name": name, "input": inp}]}})
        path = os.path.join(self.tr, "t%d.jsonl" % time.time_ns())
        with open(path, "w", encoding="utf-8") as f:
            f.write("\n".join(json.dumps(e, ensure_ascii=False) for e in ents) + "\n")
        return path

    def prompt(self, hook, text=None):
        return hook.on_prompt({"hook_event_name": "UserPromptSubmit", "session_id": self.sid, "prompt": text or self.OWNER})

    def stop(self, hook, reply, *calls, prompt=None):
        path = self.transcript(prompt or self.OWNER, *calls)
        return hook.on_stop({"hook_event_name": "Stop", "session_id": self.sid, "transcript_path": path, "last_assistant_message": reply})

    def test_context_lists_live_children_for_both_hooks(self):
        self.child()
        for hook in (AH, WH):
            out = self.prompt(hook)["hookSpecificOutput"]["additionalContext"]
            self.assertIn("hooks-t3", out)
            self.assertIn("SendMessage", out)

    def test_no_children_no_context_no_block(self):
        for hook in (AH, WH):
            self.assertIsNone(self.prompt(hook))
            self.assertIsNone(self.stop(hook, self.FREE))

    def test_notification_is_not_an_owner_prompt(self):
        self.child()
        note = "<task-notification>\n<task-id>zz</task-id>\n<status>running</status>\n</task-notification>"
        self.assertIsNone(self.prompt(AH, note))
        self.assertNotIn("asked", CL.load(self.sid))

    def test_stop_blocks_without_relay_for_both_hooks(self):
        for hook in (AH, WH):
            self.child(n=hash(hook.__name__) & 0xff, desc="исп · TK-1 · hooks-%s · v1" % hook.__name__[:3], agent="aa%08x" % (hash(hook.__name__) & 0xffffff))
            self.prompt(hook)
            out = self.stop(hook, self.FREE)
            self.assertEqual(out["decision"], "block")
            self.assertIn("Вводная владельца не передана", out["reason"])
            self.assertIsNone(self.stop(hook, self.FREE), "checked once per owner prompt: the mark is cleared")

    def test_sendmessage_to_a_child_passes(self):
        self.child(agent="a1b2c3d4e5")
        self.prompt(AH)
        self.assertIsNone(self.stop(AH, self.FREE, ("SendMessage", {"to": "a1b2c3d4e5", "message": "новая вводная"})))

    def test_sendmessage_to_someone_else_still_blocks(self):
        self.child(agent="a1b2c3d4e5")
        self.prompt(AH)
        out = self.stop(AH, self.FREE, ("SendMessage", {"to": "ffffffffff", "message": "x"}))
        self.assertEqual(out["decision"], "block")

    def test_escape_line_with_a_reason_passes_without_does_not(self):
        self.child()
        self.prompt(AH)
        self.assertIsNone(self.stop(AH, self.FREE + "\nИсполнителям: не касается — вопрос про другую задачу"))
        self.prompt(AH)
        self.assertEqual(self.stop(AH, self.FREE + "\nИсполнителям: не касается —")["decision"], "block")

    def test_escape_line_in_the_message_sent_through_the_tool_passes(self):
        send = ("mcp__t3-code__send_to_user", {"message": self.FREE + "\nИсполнителям: не касается — вопрос про другую задачу"})
        for hook in (AH, WH):
            self.child(n=hash(hook.__name__) & 0xff, desc="исп · TK-1 · hooks-%s · v1" % hook.__name__[:3], agent="bb%08x" % (hash(hook.__name__) & 0xffffff))
            self.prompt(hook)
            self.assertIsNone(self.stop(hook, "Принято.", send))  # the closing does not repeat the escape
            self.prompt(hook)
            self.assertEqual(self.stop(hook, "Принято.")["decision"], "block")  # no tool call, no escape: blocked as today

    # ---- TK-1120 item 1: a t3_thread_send to a live delegate child's thread is the relay ----
    THREAD = "thread:7f3a9c10-delegate-child"
    T3SEND = "mcp__t3-code__t3_thread_send"

    def delegate(self, n=0, thread=None, desc="исп · TK-1 · hooks-t3 · v1"):
        d = spawn(self.sid, n, tool="mcp__t3-code__delegate_task")
        d["tool_input"]["title"] = desc
        self.assertIsNone(CL.spawn_gate(d))
        resp = {"taskId": "node:delegated-task:abc%d" % n}
        if thread:
            resp["childThreadId"] = thread
        CL.on_post({"session_id": self.sid, "tool_use_id": d["tool_use_id"], "tool_name": "mcp__t3-code__delegate_task", "tool_response": json.dumps(resp)})

    def test_thread_send_to_a_delegate_child_thread_passes_for_both_hooks(self):
        send = (self.T3SEND, {"threadId": self.THREAD, "message": "новая вводная: формат другой"})
        for hook in (AH, WH):
            self.sid = "d%x" % (time.time_ns() & 0xffffffff)
            self.delegate(thread=self.THREAD)
            self.prompt(hook)
            self.assertIsNone(self.stop(hook, self.FREE, send), hook.__name__)

    def test_thread_send_to_another_thread_or_nothing_still_blocks_for_a_delegate_child(self):
        for hook in (AH, WH):
            self.sid = "e%x" % (time.time_ns() & 0xffffffff)
            self.delegate(thread=self.THREAD)
            self.prompt(hook)
            other = (self.T3SEND, {"threadId": "thread:someone-else", "message": "x"})
            self.assertEqual(self.stop(hook, self.FREE, other)["decision"], "block", hook.__name__)
            self.prompt(hook)
            self.assertEqual(self.stop(hook, self.FREE)["decision"], "block", hook.__name__)  # nothing sent

    def test_delegate_child_with_no_recorded_thread_accepts_any_thread_send(self):  # the response carried no childThreadId: the thread cannot be told, fail open
        self.delegate(thread=None)
        self.prompt(AH)
        self.assertIsNone(self.stop(AH, self.FREE, (self.T3SEND, {"threadId": "thread:any", "message": "x"})))
        self.prompt(AH)
        self.assertEqual(self.stop(AH, self.FREE, ("SendMessage", {"to": "ffffffffff", "message": "x"}))["decision"], "block")  # a native SendMessage to a stranger: still no

    def test_the_thread_is_a_key_of_the_live_delegate_child(self):
        self.delegate(thread=self.THREAD)
        ctx = CL.owner_prompt({"session_id": self.sid, "prompt": "новая вводная"})
        self.assertIn("Running children (1)", ctx)
        self.assertIn(self.THREAD.lower(), CL.load(self.sid)["asked"]["children"][0]["keys"])

    def test_event_turn_is_not_checked(self):
        self.child()
        self.prompt(AH)
        note = "<task-notification>\n<task-id>zz</task-id>\n<status>completed</status>\n</task-notification>"
        self.assertIsNone(self.stop(AH, "Исполнитель закончил.", prompt=note))
        self.assertNotIn("asked", CL.load(self.sid))

    def test_child_that_ended_before_the_prompt_is_not_counted(self):
        self.child()
        self.prompt(AH)
        CL.on_subagent_stop({"session_id": self.sid, "agent_id": "a1b2c3d4e5"})
        self.assertIsNone(self.prompt(AH))
        self.assertIsNone(self.stop(AH, self.FREE))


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
        d["tool_input"].update({"description": "исп · TK-1 · hooks-t3 · v1", "prompt": "«сделай»\nType: edit\nSplit: none — 1 part, x\nSpeed: n/a — x", "effort": "high"})
        return d

    def test_alpha_hook_denies_the_sixth_and_counts_delegate_task(self):
        for i in range(4):
            self.assertIsNone(AH.on_pretool(self.agent(i)))
        d = spawn(self.sid, 4, tool="mcp__t3-code__delegate_task")
        d["tool_input"].update({"task": "Child: executor\n«сделай»\nType: edit\nSplit: none — 1 part, x\nSpeed: n/a — x", "role": "implementation", "isolation": "worktree", "target": {"options": {"effort": "xhigh"}}})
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
        for tool in ("mcp__t3-code__task_cancel", "SendMessage", "mcp__t3-code__t3_thread_send"):  # a message to a stopped child resumes it (TK-1076)
            self.assertRegex(tool, post["matcher"])
        self.assertNotRegex("SendMessageX", post["matcher"])
        self.assertIn("alpha_hooks", post["hooks"][0]["command"])


if __name__ == "__main__":
    unittest.main()
