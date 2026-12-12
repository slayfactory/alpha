"""TK-1022: tools/order_sweep.py keeps the owner's own messages and nothing else."""
import json
import os
import subprocess
import sys
import tempfile
import time
import unittest

TOOLS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
sys.path.insert(0, TOOLS)
import order_sweep as S  # noqa: E402


def write(path, text):
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)


def user(text, ts="2026-12-12T10:00:00Z", **kw):
    return dict({"type": "user", "timestamp": ts, "message": {"content": text}}, **kw)


def parts(*texts, ts="2026-12-12T10:00:00Z"):
    return {"type": "user", "timestamp": ts, "message": {"content": [{"type": "text", "text": t} for t in texts]}}


def jsonl(entries):
    f = tempfile.NamedTemporaryFile("w", suffix=".jsonl", delete=False, encoding="utf-8")
    f.write("\n".join(json.dumps(e, ensure_ascii=False) for e in entries) + "\n")
    f.close()
    return f.name


class Filter(unittest.TestCase):
    def test_only_the_owner_survives(self):
        p = jsonl([
            user("впредь без таблиц"),
            {"type": "user", "timestamp": "2026-12-12T10:01:00Z",
             "message": {"content": [{"type": "tool_result", "tool_use_id": "x", "content": "ok"}]}},  # a tool result: no text part
            parts("<system-reminder>reminder</system-reminder>"),
            user("Stop hook feedback:\nДлинно: 12 строк"),
            user("<task-notification><task-id>1</task-id></task-notification>"),
            user("──── From: W1 (w1) (worker_done) ────\nSubject: done"),
            user("[Request interrupted by user]"),
            user("[Image: source: C:\\x.png]"),
            user("Base directory for this skill: x"),
            user("This session is being continued from a previous conversation"),
            user("You are the executor «исп · TK-1»"),
            user("reply", isSidechain=True),
            user("meta", isMeta=True),
            {"type": "assistant", "message": {"content": [{"type": "text", "text": "ответ"}]}},
            user("| a | b |\n|---|---|\n| 1 | 2 |"),  # pasted table
            user("слово " * 700),  # pasted material
            user("да"),
            user("да"),  # an immediate repeat is one turn
            user("[Image #1] вот здесь убери это"),
            {"type": "attachment", "timestamp": "2026-12-12T10:05:00Z", "attachment": {"type": "queued_command", "prompt": "дополнение, пока ты работал"}},
            {"type": "attachment", "timestamp": "2026-12-12T10:06:00Z", "attachment": {"type": "queued_command", "prompt": [
                {"type": "text", "text": "──── From: W2 (w2) (worker_done) ────\nSubject: x"}]}},
        ])
        turns, seen = S.owner_turns(p)
        self.assertEqual([t for _, t, _ in turns], ["впредь без таблиц", "да", "[Image #1] вот здесь убери это", "дополнение, пока ты работал"])
        self.assertEqual(seen, 16)  # user entries that were looked at (side-chain / meta ones are not counted)

    def test_numbering_width_and_since(self):
        turns = [(S.datetime.datetime(2026, 12, 11, 23, 0).astimezone(), "старое", ""),
                 (S.datetime.datetime(2026, 12, 12, 9, 5).astimezone(), "слово " * 80, ""),
                 (S.datetime.datetime(2026, 12, 12, 9, 6).astimezone(), "новое\nв две\nстроки", "")]
        lines = S.render(turns, "2026-12-12", 200)
        self.assertEqual(len(lines), 2)
        self.assertTrue(lines[0].startswith("1. 12.12 09:05 | слово"))
        self.assertTrue(lines[0].endswith("…") and len(lines[0].split(" | ", 1)[1]) <= 200)
        self.assertTrue(lines[1].startswith("2. 12.12 09:06 | новое в две строки"))
        self.assertEqual(len(S.render(turns, None, 200)), 3)
        self.assertEqual(len(S.render(turns, "2026-12-13", 200)), 0)

    def test_short_reply_shows_the_question_it_answers(self):
        p = jsonl([{"type": "assistant", "message": {"content": [{"type": "text", "text": "План готов.\nУбрать сайт совсем?"}]}},
                   user("да"),
                   user("а теперь длинное сообщение владельца, которое понятно и без вопроса"),
                   {"type": "assistant", "message": {"content": [{"type": "text", "text": "Слово " * 100}]}},
                   user("делай")])
        lines = S.render(S.owner_turns(p)[0], None, 200)
        self.assertTrue(lines[0].endswith("да ← после: Убрать сайт совсем?"), lines[0])
        self.assertTrue(lines[1].endswith("понятно и без вопроса"), lines[1])
        self.assertTrue(lines[2].split(" | ", 1)[1].startswith("делай ← после: ") and len(lines[2].split(" | ", 1)[1]) <= 200, lines[2])

    def test_local_time_not_utc(self):
        p = jsonl([user("после полуночи", ts="2026-12-11T23:30:00Z")])
        ts = S.owner_turns(p)[0][0][0]
        self.assertEqual(ts, S.datetime.datetime(2026, 12, 11, 23, 30, tzinfo=S.datetime.timezone.utc))
        self.assertIsNotNone(ts.utcoffset())


class Defaults(unittest.TestCase):
    def test_newest_card_by_date_then_number(self):
        root = tempfile.mkdtemp()
        os.makedirs(os.path.join(root, "kb", "decision"))
        for cid, d in (("В-9", "2026-12-10"), ("В-281", "2026-12-11"), ("В-80", "2026-12-11"), ("В-300", "2026-12-09")):
            write(os.path.join(root, "kb", "decision", cid + ".md"), f"---\nid: {cid}\ndate: {d}\n---\nx")
        self.assertEqual(S.newest_card(root), ("2026-12-11", "В-281"))
        self.assertEqual(S.newest_card(tempfile.mkdtemp()), (None, None))

    def test_newest_transcript_across_the_two_dirs(self):
        base = tempfile.mkdtemp()
        for d in S.DIRS:
            os.makedirs(os.path.join(base, d))
        a = os.path.join(base, S.DIRS[0], "a.jsonl")
        b = os.path.join(base, S.DIRS[1], "b.jsonl")
        write(a, "{}")
        write(b, "{}")
        os.utime(a, (time.time() - 100, time.time() - 100))
        self.assertEqual(S.newest_transcript(S.DIRS, base), b)
        self.assertIsNone(S.newest_transcript(S.DIRS, tempfile.mkdtemp()))

    def test_cli_prints_header_and_numbered_lines(self):
        p = jsonl([user("всегда в долларах"), user("ок", ts="2000-01-01T00:00:00Z")])
        out = subprocess.run([sys.executable, os.path.join(TOOLS, "order_sweep.py"), p, "--since", "2026-12-01"],
                             capture_output=True, timeout=60, encoding="utf-8")
        lines = out.stdout.strip().splitlines()
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertTrue(lines[0].startswith("order_sweep:") and "1 owner messages kept" in lines[0], lines[0])
        self.assertTrue(lines[1].startswith("1. 12.12 ") and lines[1].endswith("| всегда в долларах"), lines[1])


if __name__ == "__main__":
    unittest.main()
