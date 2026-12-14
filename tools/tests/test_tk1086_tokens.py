"""TK-1086: tests of tools/p42/tk1086/tokens_breakdown.py (the transcript token breakdown).
Run: python tools/tests/test_tk1086_tokens.py. A synthetic transcript in a temp folder; no real transcript is read."""
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "p42" / "tk1086"))
import tokens_breakdown as tb  # noqa: E402


def usage(inp, cc, cr, out, think=0):
    return {"input_tokens": inp, "cache_creation_input_tokens": cc, "cache_read_input_tokens": cr, "output_tokens": out,
            "output_tokens_details": {"thinking_tokens": think},
            "cache_creation": {"ephemeral_1h_input_tokens": cc, "ephemeral_5m_input_tokens": 0}}


def asst(mid, u, content, ts):
    return {"type": "assistant", "timestamp": ts, "message": {"id": mid, "model": "claude-sonnet-5-5", "usage": u, "content": content}}


def tuse(tid, cmd):
    return {"type": "tool_use", "id": tid, "name": "Bash", "input": {"command": cmd}}


def tres(tid, text, err=False):
    return {"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": tid, "content": text, "is_error": err}]}}


class Synthetic(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.mkdtemp()
        self.path = os.path.join(self.dir, "agent-x.jsonl")
        rows = [
            {"type": "user", "message": {"content": "brief text " * 20}},
            # one API message split over two entries with the same usage: must count once
            asst("A", usage(2, 1000, 0, 50, 10), [{"type": "thinking", "thinking": "t" * 40}], "2026-12-13T10:00:00Z"),
            asst("A", usage(2, 1000, 0, 50, 10), [tuse("t1", "git diff | head -50")], "2026-12-13T10:00:01Z"),
            tres("t1", "x" * 800),
            asst("B", usage(2, 400, 1000, 20), [tuse("t2", "cat pkg/mod.py")], "2026-12-13T10:00:05Z"),
            tres("t2", "boom hook says no", True),
            asst("C", usage(2, 100, 1400, 10), [{"type": "text", "text": "done"}], "2026-12-13T10:00:09Z"),
        ]
        with open(self.path, "w", encoding="utf8") as fh:
            for r in rows:
                fh.write(json.dumps(r) + "\n")
        self.tr = tb.scan(self.path, "2026-12-01T00:00:00Z")
        tb.attribute(self.tr, 0.45, {})

    def test_message_counted_once(self):
        self.assertEqual(len(self.tr["calls"]), 3)
        self.assertEqual(self.tr["calls"][0]["out"], 50)

    def test_decompose_reconciles_with_billed_units(self):
        U, T, items = tb.decompose(self.tr)
        billed = tb.actual_units(self.tr["calls"])
        self.assertAlmostEqual(sum(U.values()), billed, places=6)
        self.assertGreater(U["in:tool_result:Bash"], 0)
        self.assertGreater(U["out:thinking"], 0)

    def test_error_and_hook_class_and_paths(self):
        res = self.tr["results"]
        self.assertTrue(res["t2"]["is_error"] and res["t2"]["hook"])
        self.assertFalse(res["t1"]["is_error"])
        info = {x["id"]: x["info"] for x in self.tr["tool_uses"]}
        self.assertTrue(info["t1"]["limited"])
        self.assertEqual(info["t2"]["reads"], ["pkg/mod.py"])

    def test_usd_price_of_one_call_per_model(self):
        # list prices of the Anthropic pricing page, USD per million tokens (see PRICES in tokens_breakdown.py)
        base = {"inp": 1000000, "cc1": 1000000, "cc5": 1000000, "cr": 1000000, "out": 1000000}
        self.assertAlmostEqual(tb.units_of(dict(base, model="claude-sonnet-5-5")), 2.0 + 4.0 + 2.5 + 0.10 + 10.0)
        self.assertAlmostEqual(tb.units_of(dict(base, model="claude-opus-5-5")), 4.0 + 8.0 + 5.0 + 0.20 + 20.0)
        self.assertAlmostEqual(tb.units_of(dict(base, model="claude-fable-5-2")), 8.0 + 16.0 + 10.0 + 0.20 + 40.0)
        # Haiku 5.5: a prompt over 100k tokens is priced higher (input + cache read + cache write count as prompt)
        small = {"inp": 10, "cc1": 0, "cc5": 0, "cr": 50000, "out": 0, "model": "claude-haiku-5-5"}
        big = dict(small, cr=200000)
        self.assertAlmostEqual(tb.units_of(small), (10 * 0.10 + 50000 * 0.01) / 1e6)
        self.assertAlmostEqual(tb.units_of(big), (10 * 0.50 + 200000 * 0.05) / 1e6)

    def test_unknown_model_is_flagged_not_silent(self):
        tb.UNPRICED.clear()
        tb.units_of({"inp": 1, "cc1": 0, "cc5": 0, "cr": 0, "out": 0, "model": "claude-new-9"})
        self.assertIn("claude-new-9", tb.UNPRICED)

    def test_legacy_meter_is_one_price_for_every_model(self):
        tb.METER["name"] = "legacy"
        try:
            c = {"inp": 1, "cc1": 10, "cc5": 0, "cr": 100, "out": 2, "model": "claude-fable-5-2"}
            self.assertAlmostEqual(tb.units_of(c), 1 + 10 * 2.0 + 100 * 0.1 + 2 * 5.0)
        finally:
            tb.METER["name"] = "usd"


def fake(is_sub, calls_ts, finished=None, aid="a"):
    return {"is_sub": is_sub, "aid": aid, "meta": ({"finished": finished} if finished is not None else {}),
            "calls": [{"ts": t} for t in calls_ts]}


class Window(unittest.TestCase):
    """state at the cut: a rerun later must give the same set whatever the live meta.json says"""
    SINCE, UNTIL = "2026-12-14T00:00:00Z", "2026-12-14T10:30:00Z"

    def sel(self, trs):
        return tb.select_window(trs, self.SINCE, self.UNTIL)

    def test_child_finished_before_the_cut_counts(self):
        k = fake(True, ["2026-12-14T10:00:00Z", "2026-12-14T10:10:00Z"], finished=True)
        self.assertEqual(self.sel([k])["kids"], [k])

    def test_child_running_at_the_cut_is_open_even_if_finished_now(self):
        late = fake(True, ["2026-12-14T10:20:00Z", "2026-12-14T10:40:00Z"], finished=True)  # last call after the cut
        r1 = self.sel([late])
        self.assertEqual((r1["kids"], r1["open_at_cut"]), ([], [late]))
        late["meta"] = {}  # the live flag changes: the answer must not
        r2 = self.sel([late])
        self.assertEqual((r2["kids"], r2["open_at_cut"]), ([], [late]))

    def test_child_without_finished_flag_is_open(self):
        k = fake(True, ["2026-12-14T10:00:00Z", "2026-12-14T10:10:00Z"])
        self.assertEqual(self.sel([k])["open_at_cut"], [k])

    def test_started_after_the_cut_or_before_the_window_is_out(self):
        after = fake(True, ["2026-12-14T10:35:00Z", "2026-12-14T10:50:00Z"], finished=True)
        before = fake(True, ["2026-12-13T23:00:00Z", "2026-12-14T00:10:00Z"], finished=True)
        r = self.sel([after, before])
        self.assertEqual((r["kids"], r["open_at_cut"], r["co"]), ([], [], []))

    def test_coordinator_calls_are_cut_at_the_cut(self):
        c = fake(False, ["2026-12-14T10:00:00Z", "2026-12-14T10:29:59Z", "2026-12-14T10:30:00Z", "2026-12-14T11:00:00Z"])
        out = tb.cut_coordinator([c], self.SINCE, self.UNTIL)
        self.assertEqual(len(out), 1)
        self.assertEqual([x["ts"] for x in out[0]["calls"]], ["2026-12-14T10:00:00Z", "2026-12-14T10:29:59Z"])
        self.assertEqual(self.sel(out)["co"], out)

    def test_coordinator_that_began_before_since_is_cut_call_by_call_at_since(self):
        """TK-1093: it used to drop out whole (first call < since), so a late-start window had no coordinator and the report exited 1."""
        c = fake(False, ["2026-12-13T23:00:00Z", "2026-12-13T23:59:59Z", "2026-12-14T00:00:00Z", "2026-12-14T05:00:00Z"])
        c["tool_uses"] = [dict(name="Bash", call=1, id="u1"), dict(name="Bash", call=3, id="u3")]
        c["spawns"] = [dict(id="s1", call=0, chars=5), dict(id="s3", call=3, chars=7)]
        out = tb.cut_coordinator([c], self.SINCE, self.UNTIL)
        self.assertEqual([x["ts"] for x in out[0]["calls"]], ["2026-12-14T00:00:00Z", "2026-12-14T05:00:00Z"])
        self.assertEqual(out[0]["dropped_before"], 2)
        self.assertEqual([(x["id"], x["call"]) for x in out[0]["tool_uses"]], [("u3", 1)])  # the index points at the same call after the shift
        self.assertEqual([(x["id"], x["call"]) for x in out[0]["spawns"]], [("s3", 1)])
        self.assertEqual(self.sel(out)["co"], out)

    def test_coordinator_with_no_call_in_the_window_is_gone(self):
        c = fake(False, ["2026-12-13T22:00:00Z", "2026-12-13T23:00:00Z"])
        c["tool_uses"], c["spawns"] = [], []
        self.assertEqual(tb.cut_coordinator([c], self.SINCE, self.UNTIL), [])


class LateStartReport(unittest.TestCase):
    """TK-1093: the report on a synthetic folder whose coordinator began BEFORE `since` (the real failure: exit 1 on --since 2026-12-14T03:57:00Z).
    The coordinator calls are at 03:00, 03:30, 04:00, 04:30, 05:00; one child (executor, finished) works 04:10-04:20."""
    TOOL = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "p42", "tk1086", "tokens_report.py")

    def setUp(self):
        self.root = tempfile.mkdtemp()
        co = [{"type": "user", "message": {"content": "start"}}]
        for i, hh in enumerate(["03:00", "03:30", "04:00", "04:30", "05:00"]):
            content = [tuse("t%d" % i, "ls")] if i < 4 else [{"type": "text", "text": "done"}]
            if i == 1:
                content.append({"type": "tool_use", "id": "ag1", "name": "Agent", "input": {"prompt": "p" * 30, "description": "TK-9 early"}})
            co.append(asst("C%d" % i, usage(2, 100, 1000 * (i + 1), 20), content, "2026-12-14T%s:00Z" % hh))
            if i < 4:
                co.append(tres("t%d" % i, "x" * 400))
        self.write(os.path.join(self.root, "co1.jsonl"), co)
        sub = os.path.join(self.root, "co1", "subagents")
        os.makedirs(sub)
        kid = [{"type": "user", "message": {"content": "brief of TK-9"}}]
        for i, mm in enumerate(["04:10", "04:15", "04:20"]):
            kid.append(asst("K%d" % i, usage(2, 100, 500 * (i + 1), 10), [tuse("k%d" % i, "cat a.py")] if i < 2 else [{"type": "text", "text": "ok"}], "2026-12-14T%s:00Z" % mm))
            if i < 2:
                kid.append(tres("k%d" % i, "y" * 300))
        self.write(os.path.join(sub, "agent-k.jsonl"), kid)
        with open(os.path.join(sub, "agent-k.meta.json"), "w", encoding="utf8") as fh:
            json.dump({"agentType": "executor", "description": "TK-9 job", "finished": True}, fh)

    @staticmethod
    def write(path, rows):
        with open(path, "w", encoding="utf8") as fh:
            for r in rows:
                fh.write(json.dumps(r) + "\n")

    def run_report(self, since, until="2026-12-14T09:25:00Z"):
        out = tempfile.mkdtemp()
        p = subprocess.run([sys.executable, "-I", "-X", "utf8", self.TOOL, "--root", self.root, "--since", since, "--scan-since", "2026-12-14T00:00:00Z", "--until", until, "--out", out],
                           capture_output=True, text=True, encoding="utf8", timeout=120)
        return p, out

    def test_window_that_starts_after_the_first_coordinator_call(self):
        p, out = self.run_report("2026-12-14T03:57:00Z")
        self.assertEqual(p.returncode, 0, p.stderr[-600:])
        self.assertIn("Coordinator calls 3;", p.stdout)  # 04:00, 04:30, 05:00 (the calls at 03:00 and 03:30 are outside)
        self.assertIn("carried_in:", p.stdout)  # the context built before the window is its own bucket, not «system + tools»
        self.assertTrue(os.path.exists(os.path.join(out, "tables.md")))

    def test_window_from_the_start_keeps_all_five_calls(self):
        p, _ = self.run_report("2026-12-14T00:00:00Z")
        self.assertEqual(p.returncode, 0, p.stderr[-600:])
        self.assertIn("Coordinator calls 5;", p.stdout)
        self.assertNotIn("carried_in:", p.stdout)

    def test_window_after_the_last_coordinator_call_prints_none(self):
        p, _ = self.run_report("2026-12-14T06:00:00Z")
        self.assertEqual(p.returncode, 0, p.stderr[-600:])
        self.assertIn("none", p.stdout)
        self.assertNotIn("Traceback", p.stderr)

    def test_window_between_children_has_the_coordinator_and_none_for_children(self):
        p, _ = self.run_report("2026-12-14T04:25:00Z", "2026-12-14T09:25:00Z")  # the child ended 04:20: before the window
        self.assertEqual(p.returncode, 0, p.stderr[-600:])
        self.assertIn("Coordinator calls 2;", p.stdout)
        self.assertIn("none: no child finished in the window", p.stdout)


class Helpers(unittest.TestCase):
    def test_bash_info(self):
        heads, limited, redirect, hdoc, reads, searches = tb.bash_info("cd /x && sed -n '1,40p' pkg/mod.py")
        self.assertEqual(reads, ["pkg/mod.py"])
        self.assertIn("sed", heads)
        _, _, _, hdoc, _, _ = tb.bash_info("cat > kb/task/TK-1.md <<'EOF'\nhello\nEOF")
        self.assertEqual(hdoc[1], "file-doc")
        _, _, _, hdoc, _, _ = tb.bash_info("python - <<'EOF'\nprint(1)\nEOF")
        self.assertEqual(hdoc[1], "script")

    def test_err_class(self):
        self.assertEqual(tb.err_class("PreToolUse:Bash hook error: blocked"), "hook")
        self.assertEqual(tb.err_class("File does not exist."), "no such file")

    def test_spearman(self):
        self.assertAlmostEqual(tb.spearman([1, 2, 3, 4, 5], [10, 20, 30, 40, 50]), 1.0)
        self.assertAlmostEqual(tb.spearman([1, 2, 3, 4, 5], [5, 4, 3, 2, 1]), -1.0)


if __name__ == "__main__":
    unittest.main()
