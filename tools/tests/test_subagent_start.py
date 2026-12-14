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

import pytest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fakeclock import FakeClock  # noqa: E402  (tools/tests/fakeclock.py)
from wfroot import PW  # noqa: E402  (TK-1104: the one place the tree is found)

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


def accepted(tid, aid):
    """The parent-transcript line of an ACCEPTED spawn (shape copied from a real session: the text names the agent id, no is_error)."""
    text = f"Async agent launched successfully. (This tool result is internal metadata)\nagentId: {aid} (internal ID - do not mention to user. Use SendMessage with to: '{aid}')\nThe agent is working in the background."
    return {"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": tid, "content": [{"type": "text", "text": text}]}]},
            "toolUseResult": {"isAsync": True, "status": "async_launched", "agentId": aid}}


def refused(tid, why="PreToolUse:Agent hook error: the effort parameter is missing"):
    """The line of a REFUSED spawn: an error result, no agent id."""
    return {"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": tid, "is_error": True, "content": why}]}}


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


BRIEF_1083 = ("Task TK-1083 (land-test-map gaps).\nContext: TK-1078 landed the map; TK-1080 is the trunk gate prototype.\nType: edit")
D1083 = "исп · TK-1083 · land-test-map-gaps · v1"


class Card(unittest.TestCase):
    def test_description_in_the_meta_gives_status_and_next(self):
        e = Env({"TK-7": card("TK-7", "running", "- Run the grid on srv\n- Then the critic", "grid")})
        e.child("a1", prompt="Task TK-7: run the grid.", meta={"description": "исп · TK-7 · grid · v1", "toolUseId": "tu1"})
        out = e.build("a1")
        self.assertIn("Task card TK-7 [running]", out)
        self.assertIn("Next: Run the grid on srv | Then the critic", out)
        self.assertNotIn("seven moves", out)  # an executor gets the card only

    def test_real_case_1083_the_id_of_the_description_not_the_first_id_of_the_brief(self):
        # the first version showed TK-1078 (named in the context line of the brief) for the child of TK-1083
        e = Env({"TK-1078": card("TK-1078", "done", "- landed"), "TK-1083": card("TK-1083", "running", "- the map gaps")})
        e.child("a1", prompt=BRIEF_1083, meta={"description": D1083, "toolUseId": "tu1"})
        out = e.build("a1")
        self.assertIn("Task card TK-1083 [running]", out)
        self.assertNotIn("TK-1078", out)

    def test_real_case_1083_without_its_own_card_no_other_card_is_shown(self):
        e = Env({"TK-1078": card("TK-1078", "done", "- landed")})  # TK-1083 has no card yet (a new task)
        e.child("a1", prompt=BRIEF_1083, meta={"description": D1083, "toolUseId": "tu1"})
        self.assertEqual(e.build("a1"), "")
        self.assertIn("The seven moves", e.build("a1", "critic"))
        self.assertNotIn("TK-1078", e.build("a1", "critic"))

    def test_real_case_1081_the_context_id_comes_first_in_the_brief(self):
        e = Env({"TK-1074": card("TK-1074", "done", "- x"), "TK-1081": card("TK-1081", "open", "- the reply gate")})
        e.child("a1", prompt="Builds on TK-1074 (block log). Task TK-1081.", meta={"description": "исп · TK-1081 · plain-text-reply-gate · v1", "toolUseId": "tu1"})
        self.assertIn("Task card TK-1081 [open]", e.build("a1"))

    def test_a_description_without_an_id_gives_no_card_even_when_the_brief_has_ids(self):
        e = Env({"TK-1058": card("TK-1058")})
        e.child("a1", prompt="Task: TK-1058 (create the card)", meta={"description": "Block long foreground commands", "toolUseId": "tu1"})
        self.assertEqual(e.build("a1"), "")

    def test_next_section_missing_and_cyrillic_next(self):
        e = Env({"TK-6": "---\nstatus: open\ntitle: \"x\"\n---\n\n## State\n\nonly state\n", "TK-7": card("TK-7", "open", "- Дальше: запустить сетку на srv")})
        e.child("a1", meta={"description": "исп · TK-6 · x · v1"})
        self.assertIn("Next: (no Next section)", e.build("a1"))
        e.child("a2", meta={"description": "исп · TK-7 · x · v1"})
        self.assertIn("запустить сетку", e.build("a2"))

    def test_card_found_in_the_main_checkout_of_a_worktree(self):
        e = Env({"TK-3": card("TK-3", "running")})
        wt = os.path.join(e.root, ".claude", "worktrees", "agent-x")
        os.makedirs(wt)
        e.child("a1", meta={"description": "исп · TK-3 · x · v1"})
        ev = e.event("a1")
        ev["cwd"] = wt
        with mock.patch.dict(os.environ, {"CLAUDE_PROJECT_DIR": wt}):
            self.assertIn("TK-3 [running]", S.build(ev, wait=0, cfg=CFG))


class WorktreeCards(unittest.TestCase):
    """TK-1090: a NEW task's card exists only in its executor's worktree until the landing; 11 of the 12 children after the hook went live had no card on the trunk."""

    def wt_card(self, e, name, tk, text, mtime=None):
        d = os.path.join(e.root, ".claude", "worktrees", name, "kb", "task")
        os.makedirs(d, exist_ok=True)
        p = os.path.join(d, tk + ".md")
        open(p, "w", encoding="utf-8").write(text)
        if mtime:
            os.utime(p, (mtime, mtime))
        return p

    def test_real_case_1089_the_verifier_gets_the_card_that_only_the_executors_worktree_has(self):
        e = Env()  # the trunk has no TK-1089 card: the executor wrote it in its worktree
        self.wt_card(e, "agent-aabb", "TK-1089", card("TK-1089", "running", "- verify the plain reply"))
        e.child("ver1", meta={"description": "пров · TK-1089 · plain-reply-allowed · v1"})
        out = e.build("ver1", "verifier")
        self.assertIn("TK-1089 [running]", out)
        self.assertIn("verify the plain reply", out)
        self.assertIn("The seven moves", out)

    def brief_for(self, e, aid, desc, prompt, agent_type="verifier"):
        e.parent_calls(spawn("tu-" + aid, desc, prompt, agent_type), accepted("tu-" + aid, aid))  # the description and the brief come from the parent transcript

    def test_the_worktree_the_brief_names_wins_over_the_trunk_and_over_the_newer_file(self):
        e = Env({"TK-5": card("TK-5", "open", "- the trunk copy")})
        self.wt_card(e, "agent-named", "TK-5", card("TK-5", "running", "- the named worktree copy"), mtime=1_700_000_000)  # the OLDEST file
        self.wt_card(e, "agent-other", "TK-5", card("TK-5", "running", "- another worktree copy"), mtime=1_900_000_000)  # the newest
        self.brief_for(e, "v1", "пров · TK-5 · x · v1", "Verify TK-5, branch `worktree-agent-named`. Worktree: `C:\\p\\.claude\\worktrees\\agent-named`.")
        ctx, r = Rows.decide(e, "v1", "verifier")
        self.assertIn("the named worktree copy", ctx)
        self.assertEqual((r["outcome"], r["card"]), ("matched", "named_worktree"))

    def test_the_branch_name_in_the_brief_names_the_worktree_too(self):
        e = Env()
        self.wt_card(e, "agent-aaa", "TK-5", card("TK-5", "running", "- aaa copy"))
        self.wt_card(e, "agent-bbb", "TK-5", card("TK-5", "running", "- bbb copy"))
        self.brief_for(e, "v1", "пров · TK-5 · x · v1", "Verify TK-5 @ abc123, branch `worktree-agent-bbb`.")
        self.assertIn("bbb copy", Rows.decide(e, "v1", "verifier")[0])

    def test_without_a_named_worktree_the_trunk_wins_even_when_a_worktree_file_is_newer(self):  # the turbo-critic of TK-1073: the trunk copy, every worktree has a copy after a merge of master
        e = Env({"TK-5": card("TK-5", "open", "- the trunk copy")})
        os.utime(os.path.join(e.root, "kb", "task", "TK-5.md"), (1_700_000_000, 1_700_000_000))
        self.wt_card(e, "agent-1", "TK-5", card("TK-5", "running", "- worktree one"), mtime=1_900_000_000)
        self.wt_card(e, "agent-2", "TK-5", card("TK-5", "running", "- worktree two"), mtime=1_900_000_001)
        self.brief_for(e, "c1", "крит · TK-5 · x · v1", "Review the work of TK-5 in the main checkout.", "critic")
        ctx, r = Rows.decide(e, "c1", "critic")
        self.assertIn("the trunk copy", ctx)
        self.assertEqual((r["outcome"], r["card"]), ("matched", "trunk"))

    def test_the_only_worktree_copy_is_used_and_two_copies_are_ambiguous_never_the_newest(self):
        e = Env()
        self.wt_card(e, "agent-1", "TK-5", card("TK-5", "running", "- worktree one"), mtime=1_700_000_000)
        self.brief_for(e, "v1", "пров · TK-5 · x · v1", "Verify TK-5.")
        ctx, r = Rows.decide(e, "v1", "verifier")
        self.assertIn("worktree one", ctx)
        self.assertEqual((r["outcome"], r["card"]), ("matched", "worktree"))
        self.wt_card(e, "agent-2", "TK-5", card("TK-5", "running", "- worktree two"), mtime=1_900_000_000)  # a second copy, newer, the brief names neither
        ctx, r = Rows.decide(e, "v1", "verifier")
        self.assertNotIn("Task card", ctx)
        self.assertIn("The seven moves", ctx)  # the moves do not depend on the card
        self.assertEqual((r["outcome"], r["reason"], r["candidates"]), ("silent", "ambiguous", 2))

    REAL_1073 = os.path.join(os.path.dirname(__file__), "fixtures", "TK-1073-card.md")  # a frozen copy of the real card of the turbo-critic's task (a test must not read the live card, whose text moves)

    def two_named(self, trunk, copy_a, copy_b):
        """The real TK-1073 case (TK-1090 v3): a brief that names TWO worktrees; copy_* / trunk are the card texts (None = no file there)."""
        e = Env({"TK-1073": trunk} if trunk is not None else None)
        for name, text in (("agent-aaa", copy_a), ("agent-bbb", copy_b)):
            if text is not None:
                self.wt_card(e, name, "TK-1073", text)
        self.brief_for(e, "tc1", "турбо-крит · TK-1073 · workflow-final-review · v3",
                       "Final review. Worktrees to read: `C:\\p\\.claude\\worktrees\\agent-aaa` and `C:\\p\\.claude\\worktrees\\agent-bbb`.", "turbo-critic")
        return Rows.decide(e, "tc1", "turbo-critic")

    def test_real_case_1073_two_named_worktrees_with_identical_copies_give_that_copy(self):
        real = open(self.REAL_1073, encoding="utf-8").read()
        ctx, r = self.two_named(real + "\n<!-- older trunk copy -->\n", real, real)
        self.assertIn("Task card TK-1073", ctx)
        self.assertEqual((r["outcome"], r["card"]), ("matched", "named_worktree_same"))  # identical copies decide before the trunk

    def test_real_case_1073_two_named_worktrees_that_differ_fall_to_the_trunk(self):
        real = open(self.REAL_1073, encoding="utf-8").read()
        ctx, r = self.two_named(real, real, real + "\nan edit that only worktree bbb has\n")
        self.assertIn("Task card TK-1073", ctx)
        self.assertEqual((r["outcome"], r["card"]), ("matched", "trunk"))

    def test_real_case_1073_two_named_worktrees_that_differ_and_no_trunk_card_are_ambiguous(self):
        real = open(self.REAL_1073, encoding="utf-8").read()
        ctx, r = self.two_named(None, real, real + "\nan edit that only worktree bbb has\n")
        self.assertNotIn("Task card", ctx)
        self.assertIn("The seven moves", ctx)
        self.assertEqual((r["outcome"], r["reason"], r["candidates"]), ("silent", "ambiguous", 2))

    def test_identical_apart_from_line_endings_counts_as_identical(self):
        real = open(self.REAL_1073, encoding="utf-8").read().replace("\r\n", "\n")
        e = Env()
        d = os.path.join(e.root, ".claude", "worktrees")
        for name, nl in (("agent-aaa", "\n"), ("agent-bbb", "\r\n")):
            os.makedirs(os.path.join(d, name, "kb", "task"))
            open(os.path.join(d, name, "kb", "task", "TK-1073.md"), "w", encoding="utf-8", newline="").write(real.replace("\n", nl))
        self.brief_for(e, "tc1", "турбо-крит · TK-1073 · x · v3", "Worktrees: `.claude/worktrees/agent-aaa` and `.claude/worktrees/agent-bbb`.", "turbo-critic")
        self.assertEqual(Rows.decide(e, "tc1", "turbo-critic")[1]["card"], "named_worktree_same")

    def test_another_id_never_matches(self):
        e = Env()
        self.wt_card(e, "agent-x", "TK-6", card("TK-6", "running", "- another task"))
        self.brief_for(e, "c1", "крит · TK-5 · x · v1", "Review TK-5.", "critic")
        ctx, r = Rows.decide(e, "c1", "critic")
        self.assertNotIn("another task", ctx)
        self.assertEqual(r["reason"], "no_card_file")

    def test_a_card_that_no_tree_has_stays_silent(self):  # an executor of a brand-new task: its own card is not written yet
        e = Env()
        e.child("x1", meta={"description": "исп · TK-9 · new · v1"})
        self.assertEqual(e.build("x1", "executor"), "")


class Rows(unittest.TestCase):
    """TK-1090: one row per start (matched / silent + reason), so a count decides what the card half is worth."""

    @staticmethod
    def decide(e, aid, agent_type="executor", wait=0.0, cfg=CFG):
        with mock.patch.dict(os.environ, {"CLAUDE_PROJECT_DIR": e.root}):
            return S.decide(e.event(aid, agent_type), wait=wait, cfg=cfg)

    def row(self, e, aid, agent_type="executor", wait=0.0, cfg=CFG, **env):
        with mock.patch.dict(os.environ, env):
            return self.decide(e, aid, agent_type, wait, cfg)

    def test_matched_row(self):
        e = Env({"TK-7": card("TK-7", "running", "- go")})
        e.child("a1", meta={"description": "исп · TK-7 · x · v1"})
        ctx, r = self.row(e, "a1", "critic")
        self.assertEqual((r["outcome"], r["reason"], r["src"], r["desc_id"], r["card"], r["moves"]), ("matched", "card", "meta", "TK-7", "trunk", True))
        self.assertEqual((r["agent_id"], r["agent_type"], r["bytes"] > 0, "transcript_path" in r["keys"]), ("a1", "critic", True, True))

    def test_every_silence_has_its_reason(self):
        e = Env({"TK-7": card("TK-7")})
        e.child("noid", meta={"description": "words only"})
        e.child("nocard", meta={"description": "исп · TK-99 · x · v1"})
        e.child("ok", meta={"description": "исп · TK-7 · x · v1"})
        self.assertEqual(self.row(e, "noid")[1]["reason"], "no_task_id")
        self.assertEqual(self.row(e, "nocard")[1]["reason"], "no_card_file")
        self.assertEqual(self.row(e, "nobody")[1]["reason"], "no_description")
        self.assertEqual(self.row(e, "ok", cfg={})[1]["reason"], "no_cards_arg")
        ctx, r = self.row(e, "ok", WORKFLOW_HOOKS="off")
        self.assertEqual((ctx, r["outcome"], r["reason"]), ("", "silent", "off"))
        ev = e.event("ok")
        del ev["transcript_path"]
        with mock.patch.dict(os.environ, {"CLAUDE_PROJECT_DIR": e.root}):
            self.assertEqual(S.decide(ev, wait=0, cfg=CFG)[1]["reason"], "no_transcript_path")

    def test_a_silent_start_counts_the_pending_spawns_and_names_the_single_guess(self):
        e = Env({"TK-1": card("TK-1")})
        e.parent_calls(spawn("tuA", "исп · TK-1 · a · v1", "A"), spawn("tuB", "пров · TK-2 · b · v1", "B", "verifier"))  # nothing answered yet
        r = self.row(e, "newcomer", "executor")[1]
        self.assertEqual((r["reason"], r["pending"], r["guess"]), ("no_description", 1, "TK-1"))  # one executor spawn pending: a guess for the count, never a card
        self.assertEqual(r["outcome"], "silent")
        e.parent_calls(spawn("tuA", "исп · TK-1 · a · v1", "A"), spawn("tuC", "исп · TK-3 · c · v1", "C"), refused("tuC"), spawn("tuD", "исп · TK-4 · d · v1", "D"))
        r = self.row(e, "newcomer", "executor")[1]
        self.assertEqual((r["pending"], r["guess"]), (2, ""))  # two pending (the refused one is answered): no guess
        e.parent_calls(spawn("tuA", "исп · TK-1 · a · v1", "A"), accepted("tuA", "other"))
        self.assertEqual(self.row(e, "newcomer", "executor")[1]["pending"], 0)

    def test_the_copy_that_stays_silent_for_the_projects_own_writes_no_row(self):
        e = Env({"TK-7": card("TK-7")})
        e.child("a1", meta={"description": "исп · TK-7 · x · v1"})
        os.makedirs(os.path.join(e.root, ".claude"))
        open(os.path.join(e.root, ".claude", "settings.json"), "w").write('{"hooks": {"SubagentStart": [{"hooks": [{"command": "python tools/portable-workflow/hooks/subagent_start.py"}]}]}}')
        with mock.patch.dict(os.environ, {"CLAUDE_PROJECT_DIR": e.root}), mock.patch.object(S, "__file__", os.path.join(tempfile.mkdtemp(), ".claude", "hooks", "subagent_start.py")):
            self.assertEqual(S.decide(e.event("a1"), wait=0, cfg=CFG), ("", None))

    def test_main_appends_exactly_one_json_line_per_start(self):
        e = Env({"TK-7": card("TK-7", "running", "- go")})
        e.child("a1", meta={"description": "исп · TK-7 · x · v1"})
        rows = os.path.join(tempfile.mkdtemp(), "sub", "rows.jsonl")  # the directory does not exist yet
        for aid in ("a1", "a2"):
            p, _ = Process.run_hook(Process(), e.event(aid), e.root, extra_env={"SUBAGENT_START_ROWS": rows})
            self.assertEqual(p.returncode, 0, p.stderr)
        got = [json.loads(x) for x in open(rows, encoding="utf-8").read().splitlines()]
        self.assertEqual([(r["agent_id"], r["outcome"], r["reason"]) for r in got], [("a1", "matched", "card"), ("a2", "silent", "no_description")])
        self.assertTrue(all(r["hook_ms"] >= 0 and r["t"] for r in got))

    def test_a_test_run_never_writes_the_real_rows_file(self):
        e = Env()
        with mock.patch.object(S, "ROWS", os.path.join(tempfile.mkdtemp(), "real.jsonl")) as _, mock.patch.dict(os.environ, {"PYTEST_CURRENT_TEST": "x"}):
            os.environ.pop("SUBAGENT_START_ROWS", None)
            S.log_row({"outcome": "silent"})
            self.assertFalse(os.path.exists(S.ROWS))

    WAIT_CASES = (("executor", CFG, False), ("general-purpose", CFG, False), ("reader", CFG, False),
                  ("critic", {}, False), ("verifier", {"moves_doc": "x.md"}, False),  # no --cards: nothing depends on the description
                  ("critic", CFG, True), ("turbo-critic", CFG, True), ("verifier", CFG, True))

    def test_who_waits_a_critic_turbo_critic_verifier_with_cards_only(self):  # TK-1090 v2: every other start looks once; the moves need no description
        e = Env({"TK-1": card("TK-1")})
        e.parent_calls(spawn("tu1", "исп · TK-1 · a · v1", "A"))  # nothing names agent «nobody»: a poll would last the whole window
        for agent_type, cfg, waits in self.WAIT_CASES:
            t = time.time()
            ctx, r = self.row(e, "nobody", agent_type, wait=0.5, cfg=cfg)
            dt = time.time() - t
            self.assertEqual(r["wait"].startswith("poll"), waits, (agent_type, cfg, r["wait"]))
            self.assertEqual(dt >= 0.5, waits, (agent_type, cfg, dt))  # a lower bound: a loaded machine only makes it longer

    @pytest.mark.timing  # TK-1090 v4 (TK-1093): the upper bounds are wall-clock; skipped unless ALPHA_TIMING_TESTS=1. The landing set keeps «who waits» above
    def test_the_starts_that_do_not_wait_return_at_once(self):
        e = Env({"TK-1": card("TK-1")})
        e.parent_calls(spawn("tu1", "исп · TK-1 · a · v1", "A"))
        for agent_type, cfg, waits in self.WAIT_CASES:
            if not waits:
                t = time.time()
                ctx, r = self.row(e, "nobody", agent_type, wait=0.5, cfg=cfg)
                self.assertLess(time.time() - t, 0.4, (agent_type, cfg))
                self.assertLess(r["waited_ms"], 400)
        self.assertEqual(self.row(e, "nobody", "executor")[1]["wait"], "none:role")
        self.assertEqual(self.row(e, "nobody", "verifier", cfg={})[1]["wait"], "none:no_cards_arg")
        self.assertIn("The seven moves", self.row(e, "nobody", "verifier", cfg={})[0])  # still delivered, without the wait

    def test_an_executor_still_gets_the_card_when_the_description_is_already_there(self):  # a v2 executor: one look is enough when the result is in the parent
        e = Env({"TK-1": card("TK-1", "open", "- v2 work")})
        e.parent_calls(spawn("tu1", "исп · TK-1 · a · v2", "A"), accepted("tu1", "agE"))
        ctx, r = self.row(e, "agE", "executor")
        self.assertIn("TK-1 [open]", ctx)
        self.assertEqual((r["wait"], r["card"]), ("none:role", "trunk"))

    def test_the_rows_file_keeps_only_its_newest_lines_past_the_cap(self):
        rows = os.path.join(tempfile.mkdtemp(), "rows.jsonl")
        with mock.patch.object(S, "ROWS", rows), mock.patch.object(S, "ROWS_MAX_BYTES", 2000), mock.patch.object(S, "ROWS_KEEP", 5), \
                mock.patch.dict(os.environ, {"SUBAGENT_START_ROWS": rows}):
            for i in range(60):
                S.log_row({"outcome": "silent", "reason": "no_description", "agent_id": "a%02d" % i, "pad": "x" * 100})
            lines = open(rows, encoding="utf-8").read().splitlines()
        self.assertLessEqual(len(lines), 5 + 20)  # at most ROWS_KEEP plus what fits until the next cut
        ids = [json.loads(x)["agent_id"] for x in lines]
        self.assertEqual(ids[-1], "a59")  # the newest row is the last line, every line is whole JSON
        self.assertEqual(ids, sorted(ids))
        self.assertGreater(len(lines), 0)
        self.assertLess(os.path.getsize(rows), 2000 + 400)

    def test_the_wait_is_counted_from_the_start_of_the_process_and_the_parent_is_parsed_once_per_size(self):
        e = Env({"TK-1": card("TK-1")})
        e.parent_calls(spawn("tu1", "исп · TK-1 · a · v1", "A"))
        with mock.patch.dict(os.environ, {"CLAUDE_PROJECT_DIR": e.root}):
            ctx, r = S.decide(e.event("nobody", "critic"), wait=2.5, cfg=CFG, t0=time.time() - 10)  # the window was spent before the first look
        self.assertEqual(r["reason"], "no_description")
        first = S.scan_parent(e.parent)
        self.assertIs(S.scan_parent(e.parent), first)  # unchanged size: the cached scan
        with open(e.parent, "a", encoding="utf-8") as f:
            f.write(json.dumps(accepted("tu1", "agX")) + "\n")
        again = S.scan_parent(e.parent)
        self.assertIsNot(again, first)
        self.assertEqual(again[1], {"agX": "tu1"})
        self.assertGreaterEqual(S.POLL_S, 2.5)

    @pytest.mark.timing  # TK-1090 v4 (TK-1093): the wall-clock bound of the test above (a spent window returns within 1 s); skipped unless ALPHA_TIMING_TESTS=1
    def test_a_window_spent_before_the_first_look_returns_at_once(self):
        e = Env({"TK-1": card("TK-1")})
        e.parent_calls(spawn("tu1", "исп · TK-1 · a · v1", "A"))
        t = time.time()
        with mock.patch.dict(os.environ, {"CLAUDE_PROJECT_DIR": e.root}):
            S.decide(e.event("nobody", "critic"), wait=2.5, cfg=CFG, t0=time.time() - 10)
        self.assertLess(time.time() - t, 1.0)


class Moves(unittest.TestCase):
    def test_critic_turbo_critic_verifier_get_the_seven_moves_and_the_others_do_not(self):
        e = Env({"TK-7": card("TK-7")})
        e.child("a1", meta={"description": "крит · TK-7 · review · v1"})
        for role in ("critic", "turbo-critic", "verifier", "plugin:critic"):
            out = e.build("a1", role)
            self.assertEqual(len([ln for ln in out.splitlines() if ln[:2] in {f"{i} " for i in range(1, 8)}]), 7, role)
            self.assertIn("TK-7 [running]", out)
        for role in ("executor", "reader", "light", "general-purpose", "Explore"):
            self.assertNotIn("seven moves", e.build("a1", role), role)

    def test_moves_without_any_card(self):
        e = Env()
        e.child("a1", meta={"description": "крит · TK-9 · review · v1"})
        out = e.build("a1", "critic")
        self.assertTrue(out.startswith("The seven moves"))
        self.assertNotIn("Task card", out)

    def test_pointer_only_when_the_document_exists(self):
        e = Env()
        e.child("a1", meta={"description": "крит · x · v1"})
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
        e.child("a1", meta={"description": "крит · TK-7 · x · v1"})
        out = e.build("a1", "critic", cfg={})
        self.assertTrue(out.startswith("The seven moves"))
        self.assertNotIn("Task card", out)
        self.assertEqual(e.build("a1", "executor", cfg={}), "")

    def test_the_id_prefix_narrows_and_the_default_takes_any_capitals_id(self):
        e = Env({"AB-12": card("AB-12", "open", "- ab"), "TK-7": card("TK-7", "open", "- tk")})
        e.child("a1", meta={"description": "исп · AB-12 · TK-7 · v1"})
        self.assertIn("AB-12 [open]", e.build("a1", cfg={"cards": "kb/task/{id}.md"}))  # the default: any CAPITALS-digits id, the first one of the description
        self.assertIn("TK-7 [open]", e.build("a1", cfg={**CFG}))  # the prefix narrows to TK

    def test_the_portable_file_names_no_project_path(self):
        text = open(HOOK, encoding="utf-8").read()
        for word in ("kb/task", "docs/research", "CRITICAL-THINKING"):
            self.assertFalse(word in text, word)
        self.assertFalse('"TK"' in text or "TK-\\d" in text)  # no project id prefix in the code either


class Size(unittest.TestCase):
    def test_at_most_1500_bytes_with_a_huge_cyrillic_card_and_the_moves(self):
        big = "\n".join(f"- пункт {i}: " + "очень длинная строка следующего шага " * 20 for i in range(30))
        e = Env({"TK-7": card("TK-7", "running", big, "заголовок " * 40)})
        e.child("a1", meta={"description": "исп · TK-7 · x · v1"})
        for role in ("executor", "critic", "verifier"):
            out = e.build("a1", role)
            self.assertLessEqual(len(out.encode("utf-8")), S.MAX_BYTES, role)
            self.assertIn("TK-7 [running]", out, role)
        self.assertEqual(len(S.fit("я" * 2000, 100).encode("utf-8")) <= 100, True)
        self.assertEqual(S.fit("short", 100), "short")


class Resolution(unittest.TestCase):
    """The event has no prompt and no description: only a source that is certain for THIS agent gives the description."""

    def two_spawns(self, e):
        e.parent_calls(spawn("tu1", "исп · TK-1 · a · v1", "Task TK-1 part A"), accepted("tu1", "agA"), spawn("tu2", "исп · TK-2 · b · v1", "Task TK-2 part B"), accepted("tu2", "agB"))

    def test_real_case_1080_a_refused_spawn_is_never_matched(self):
        # the first version gave an unknown executor the card of TK-1080, whose spawn the hooks had refused and left in the parent transcript
        e = Env({"TK-1080": card("TK-1080", "open", "- the gate"), "TK-1082": card("TK-1082", "open", "- chron")})
        e.parent_calls(spawn("tuR", "исп · TK-1080 · git-level-trunk-gate · v1", "Task TK-1080"), refused("tuR"),
                       spawn("tuOK", "исп · TK-1082 · chron-known-columns · v1", "Task TK-1082"), accepted("tuOK", "agOK"))
        self.assertEqual(e.build("unknown"), "")  # nobody names this agent: no card, not even the refused one
        self.assertIn("The seven moves", e.build("unknown", "critic"))
        self.assertNotIn("Task card", e.build("unknown", "critic"))
        self.assertIn("TK-1082 [open]", e.build("agOK"))  # the accepted one is matched by its agent id

    def test_a_refused_call_with_the_prompt_of_the_accepted_one_does_not_confuse(self):
        e = Env({"TK-2": card("TK-2", "open", "- two")})
        e.parent_calls(spawn("tuR", "исп · TK-2 · b · v1", "the same brief"), refused("tuR"), spawn("tuOK", "исп · TK-2 · b · v1", "the same brief"), accepted("tuOK", "agB"))
        e.child("agB", prompt="the same brief")
        self.assertIn("TK-2 [open]", e.build("agB"))

    def test_accepted_result_names_the_agent_without_any_file_of_the_child(self):
        e = Env({"TK-1": card("TK-1", "open", "- one"), "TK-2": card("TK-2", "open", "- two")})
        self.two_spawns(e)
        self.assertIn("TK-2 [open]", e.build("agB"))
        self.assertNotIn("TK-1", e.build("agB"))
        self.assertIn("TK-1 [open]", e.build("agA"))

    def test_meta_tool_use_id_selects_the_exact_call(self):
        e = Env({"TK-1": card("TK-1", "open", "- one"), "TK-2": card("TK-2", "open", "- two")})
        e.parent_calls(spawn("tu1", "исп · TK-1 · a · v1", "A"), spawn("tu2", "исп · TK-2 · b · v1", "B"))  # no result lines yet
        e.child("a2", meta={"toolUseId": "tu2"})  # a meta without a description
        out = e.build("a2")
        self.assertIn("TK-2 [open]", out)
        self.assertNotIn("TK-1", out)

    def test_own_first_message_equal_to_one_prompt_of_the_parent(self):
        e = Env({"TK-1": card("TK-1", "open", "- one"), "TK-2": card("TK-2", "open", "- two")})
        e.parent_calls(spawn("tu1", "исп · TK-1 · a · v1", "Task part A"), spawn("tu2", "исп · TK-2 · b · v1", "Task part B"))  # no results, no meta
        e.child("x1", prompt="Task part B")
        self.assertIn("TK-2 [open]", e.build("x1"))

    def test_the_same_prompt_under_two_descriptions_is_ambiguous_so_no_card(self):
        e = Env({"TK-1": card("TK-1"), "TK-2": card("TK-2")})
        e.parent_calls(spawn("tu1", "исп · TK-1 · a · v1", "one brief"), spawn("tu2", "исп · TK-2 · b · v1", "one brief"))
        e.child("x1", prompt="one brief")
        self.assertEqual(e.build("x1"), "")

    def test_the_same_prompt_retried_under_one_description_is_not_ambiguous(self):
        e = Env({"TK-1": card("TK-1", "open", "- one")})
        e.parent_calls(spawn("tu1", "исп · TK-1 · a · v1", "one brief"), refused("tu1"), spawn("tu2", "исп · TK-1 · a · v1", "one brief"))
        e.child("x1", prompt="one brief")
        self.assertIn("TK-1 [open]", e.build("x1"))

    def test_nobody_names_the_agent_and_the_agent_type_alone_decides_nothing(self):
        e = Env({"TK-1": card("TK-1"), "TK-2": card("TK-2")})
        e.parent_calls(spawn("tu1", "исп · TK-1 · a · v1", "A"), spawn("tu2", "исп · TK-2 · b · v1", "B"))  # one executor each, none accepted
        self.assertEqual(e.build("x1", "executor"), "")

    def test_meta_wins_over_the_parent_transcript(self):
        e = Env({"TK-1": card("TK-1", "open", "- one"), "TK-2": card("TK-2", "open", "- two")})
        e.parent_calls(spawn("tu1", "исп · TK-1 · a · v1", "A"), accepted("tu1", "a9"))
        e.child("a9", meta={"description": "исп · TK-2 · b · v1", "toolUseId": "tuX"})
        self.assertIn("TK-2 [open]", e.build("a9"))

    def test_transcript_path_already_the_childs_own(self):
        e = Env({"TK-4": card("TK-4", "open", "- four")})
        e.child("a1", meta={"description": "исп · TK-4 · x · v1"})
        ev = e.event("a1")
        ev["transcript_path"] = os.path.join(e.sub, "agent-a1.jsonl")
        with mock.patch.dict(os.environ, {"CLAUDE_PROJECT_DIR": e.root}):
            self.assertIn("TK-4 [open]", S.build(ev, wait=0, cfg=CFG))

    def test_the_description_arrives_while_the_hook_waits(self):
        """TK-1093: counted on a simulated clock, not in wall seconds. The description file appears after the third poll; the hook polls once more and returns,
        long before the 3.0 s budget (the wall-clock twin: test_the_description_arrives_while_the_hook_waits_wall_time, marked timing)."""
        e = Env({"TK-4": card("TK-4", "open", "- four")})
        clk, polls, real = FakeClock(), [], S.resolve  # TK-1090: the look at the sources is resolve(); only a critic / turbo-critic / verifier polls

        def late(inp):
            r = real(inp)
            polls.append(clk.waited)
            if len(polls) == 3:
                e.child("a1", meta={"description": "исп · TK-4 · x · v1"})
            return r
        with mock.patch.object(S, "resolve", late), clk.patched():
            out = e.build("a1", "verifier", wait=3.0)
        self.assertIn("TK-4 [open]", out)
        self.assertEqual(len(polls), 4)  # three polls that found nothing, the fourth found it
        self.assertEqual(len(clk.sleeps), 3)
        self.assertLess(clk.waited, 1.0)  # it stopped when found (0.3 simulated s of the 3.0 s budget)

    @pytest.mark.timing  # TK-1093: the old wall-clock form (a real Timer, 2.0 s); skipped unless ALPHA_TIMING_TESTS=1
    def test_the_description_arrives_while_the_hook_waits_wall_time(self):
        e = Env({"TK-4": card("TK-4", "open", "- four")})
        threading.Timer(0.3, lambda: e.child("a1", meta={"description": "исп · TK-4 · x · v1"})).start()
        t = time.time()
        out = e.build("a1", "verifier", wait=3.0)
        self.assertIn("TK-4 [open]", out)
        self.assertLess(time.time() - t, 2.0)

    def test_no_source_at_all_waits_the_budget_then_is_silent(self):
        e = Env({"TK-4": card("TK-4")})
        t = time.time()
        self.assertNotIn("Task card", e.build("a1", "critic", wait=0.4))
        self.assertGreaterEqual(time.time() - t, 0.4)

    def test_a_found_description_without_an_id_does_not_wait(self):
        """TK-1093: no sleep at all on a simulated clock (the wall-clock twin: ..._wall_time, marked timing)."""
        e = Env({"TK-4": card("TK-4")})
        e.child("a1", meta={"description": "just words"})
        clk = FakeClock()
        with clk.patched():
            self.assertEqual(e.build("a1", "critic", wait=3.0).count("Task card"), 0)  # a critic polls, but the description is there at once: no sleep
        self.assertEqual(clk.sleeps, [])

    @pytest.mark.timing  # TK-1093: the old wall-clock form (1.0 s); skipped unless ALPHA_TIMING_TESTS=1
    def test_a_found_description_without_an_id_does_not_wait_wall_time(self):
        e = Env({"TK-4": card("TK-4")})
        e.child("a1", meta={"description": "just words"})
        t = time.time()
        self.assertEqual(e.build("a1", "critic", wait=3.0).count("Task card"), 0)
        self.assertLess(time.time() - t, 1.0)

    def test_a_long_parent_transcript_is_read_from_its_tail(self):
        e = Env({"TK-1": card("TK-1", "open", "- one"), "TK-99": card("TK-99", "open", "- old")})
        with open(e.parent, "w", encoding="utf-8") as f:
            f.write(json.dumps(spawn("tuOLD", "исп · TK-99 · old · v1", "old"), ensure_ascii=False) + "\n" + json.dumps(accepted("tuOLD", "agOLD")) + "\n")
            f.write(("x" * 1000 + "\n") * 2000)
            f.write(json.dumps(spawn("tu1", "крит · TK-1 · new · v1", "new"), ensure_ascii=False) + "\n" + json.dumps(accepted("tu1", "agNEW")) + "\n")
        with mock.patch.object(S, "TAIL_BYTES", 500_000):
            with mock.patch.dict(os.environ, {"CLAUDE_PROJECT_DIR": e.root}):
                self.assertIn("TK-1 [open]", S.build(e.event("agNEW", "critic"), wait=0, cfg=CFG))
                self.assertNotIn("TK-99", S.build(e.event("agOLD", "critic"), wait=0, cfg=CFG))  # outside the tail: not certain, no card


class Process(unittest.TestCase):
    """The hook as Claude Code runs it: stdin JSON in, stdout JSON out, exit 0 always."""

    def run_hook(self, payload, project, hook=HOOK, extra_env=None, cfg_args=True):
        env = {**os.environ, "CLAUDE_PROJECT_DIR": project, "SUBAGENT_START_LOG": os.path.join(tempfile.mkdtemp(), "err.log"),
               "SUBAGENT_START_ROWS": os.path.join(tempfile.mkdtemp(), "rows.jsonl"), **(extra_env or {})}
        args = [x for k, v in (("--cards", CFG["cards"]), ("--id-prefix", CFG["id_prefix"]), ("--moves-doc", CFG["moves_doc"])) for x in (k, v)] if cfg_args else []
        p = subprocess.run([sys.executable, "-S", hook, *args], input=payload if isinstance(payload, str) else json.dumps(payload), capture_output=True, text=True, encoding="utf-8", env=env, timeout=30)
        return p, env["SUBAGENT_START_LOG"]

    def test_stdout_is_the_documented_json_shape(self):
        e = Env({"TK-7": card("TK-7", "running", "- go")})
        e.child("a1", meta={"description": "крит · TK-7 · x · v1"})
        p, _ = self.run_hook(e.event("a1", "critic"), e.root)
        self.assertEqual(p.returncode, 0, p.stderr)
        out = json.loads(p.stdout)
        self.assertEqual(list(out), ["hookSpecificOutput"])
        self.assertEqual(out["hookSpecificOutput"]["hookEventName"], "SubagentStart")
        self.assertIn("TK-7 [running]", out["hookSpecificOutput"]["additionalContext"])
        self.assertLessEqual(len(out["hookSpecificOutput"]["additionalContext"].encode("utf-8")), 1500)

    def test_nothing_matches_prints_nothing(self):
        e = Env()
        e.child("a1", meta={"description": "no ids"})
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
        e.child("a1", meta={"description": "исп · TK-7 · x · v1"})
        rows = os.path.join(tempfile.mkdtemp(), "rows.jsonl")
        with mock.patch.object(S, "decide", side_effect=RuntimeError("boom")), mock.patch.object(S, "ERROR_LOG", os.path.join(tempfile.mkdtemp(), "e.log")), \
                mock.patch.object(S, "ROWS", rows), mock.patch.dict(os.environ, {"SUBAGENT_START_ROWS": rows}):
            with mock.patch.object(sys, "stdin", mock.Mock(buffer=mock.Mock(read=lambda: json.dumps(e.event("a1")).encode()))):
                self.assertEqual(S.main(), 0)
            self.assertIn("boom", open(S.ERROR_LOG, encoding="utf-8").read())
            row = json.loads(open(rows, encoding="utf-8").read())  # the failed start still has its row
            self.assertEqual((row["outcome"], row["reason"]), ("error", "RuntimeError: boom"))

    def test_off_switch(self):
        e = Env({"TK-7": card("TK-7")})
        e.child("a1", meta={"description": "исп · TK-7 · x · v1"})
        p, _ = self.run_hook(e.event("a1"), e.root, extra_env={"WORKFLOW_HOOKS": "off"})
        self.assertEqual(p.stdout, "")

    def test_an_installed_copy_is_silent_when_the_project_registers_its_own(self):
        e = Env({"TK-7": card("TK-7")})
        e.child("a1", meta={"description": "исп · TK-7 · x · v1"})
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
