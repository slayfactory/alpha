"""TK-1086: tests of tools/p42/tk1086/tokens_breakdown.py (the transcript token breakdown).
Run: python tools/tests/test_tk1086_tokens.py. A synthetic transcript in a temp folder; no real transcript is read."""
import json
import os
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
    return {"type": "assistant", "timestamp": ts, "message": {"id": mid, "model": "m1", "usage": u, "content": content}}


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
            asst("B", usage(2, 400, 1000, 20), [tuse("t2", "cat tools/kb.py")], "2026-12-13T10:00:05Z"),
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
        self.assertEqual(info["t2"]["reads"], ["tools/kb.py"])

    def test_units_weights(self):
        c = {"inp": 1, "cc1": 10, "cc5": 0, "cr": 100, "out": 2}
        self.assertAlmostEqual(tb.units_of(c), 1 + 10 * 2.0 + 100 * 0.1 + 2 * 5.0)


class Helpers(unittest.TestCase):
    def test_bash_info(self):
        heads, limited, redirect, hdoc, reads, searches = tb.bash_info("cd /x && sed -n '1,40p' tools/kb.py")
        self.assertEqual(reads, ["tools/kb.py"])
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
