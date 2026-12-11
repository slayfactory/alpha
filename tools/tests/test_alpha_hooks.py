"""TK-1005: the single project hook dispatcher `.claude/hooks/alpha_hooks.py`."""
import importlib.util
import json
import os
import tempfile
import unittest

HOOK = os.path.join(os.path.dirname(__file__), "..", "..", ".claude", "hooks", "alpha_hooks.py")
spec = importlib.util.spec_from_file_location("alpha_hooks", HOOK)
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


class Child(unittest.TestCase):
    def test_short_english_passes(self):
        self.assertIsNone(H.child_verdict("DONE\nbranch x @ abc\ncard kb/task/TK-1.md"))

    def test_russian_returned(self):
        self.assertIn("ENGLISH", H.child_verdict("Готово, всё сделано"))

    def test_owner_quote_allowed(self):
        self.assertIsNone(H.child_verdict("DONE per owner «запускай»"))

    def test_long_returned_unless_reason(self):
        six = "\n".join(f"line {i}" for i in range(6))
        self.assertIn("В-164", H.child_verdict(six))
        self.assertIsNone(H.child_verdict(six + "\nReason: full table asked"))

    def test_subagent_stop_only_our_agents(self):
        long = "\n".join(f"l{i}" for i in range(9))
        self.assertIsNone(H.on_subagent_stop({"agent_type": "Explore", "last_assistant_message": long}))
        self.assertEqual(H.on_subagent_stop({"agent_type": "executor", "last_assistant_message": long})["decision"], "block")
        self.assertIsNone(H.on_subagent_stop({"agent_type": "executor", "last_assistant_message": long, "stop_hook_active": True}))


class Coordinator(unittest.TestCase):
    def test_owner_answer_limit_and_escape(self):
        p = transcript(user("что там?"), assistant("\n".join(f"строка {i}" for i in range(12))))
        self.assertEqual(H.on_stop({"transcript_path": p})["decision"], "block")
        p = transcript(user("подробно"), assistant("Подробно по запросу:\n" + "\n".join(f"с {i}" for i in range(12))))
        self.assertIsNone(H.on_stop({"transcript_path": p}))

    def test_agent_event_tighter(self):
        p = transcript(user("<task-notification>done</task-notification>"), assistant("a\nb\nc\nd\ne"))
        self.assertEqual(H.on_stop({"transcript_path": p})["decision"], "block")

    def test_go_question_blocked(self):
        p = transcript(user("ок"), assistant("Протокол готов. Запускать?"))
        self.assertIn("LAUNCHED NOW", H.on_stop({"transcript_path": p})["reason"])
        p = transcript(user("ок"), assistant("Нужны деньги на сервер. Запускать?\nOwner decision: money — аренда"))
        self.assertIsNone(H.on_stop({"transcript_path": p}))

    def test_orca_worker_gets_child_rule(self):
        pre = "You are working inside Orca. You are a dispatched worker. Finish with one worker_done."
        p = transcript(user(pre), assistant("Готово"))
        self.assertIn("ENGLISH", H.on_stop({"transcript_path": p})["reason"])
        self.assertIsNone(H.on_prompt({"transcript_path": p, "prompt": pre}))

    def test_queued_orca_mail_is_agent_event(self):
        mail = {"type": "attachment", "attachment": {"type": "queued_command", "prompt": [
            {"type": "text", "text": "---- From: W1 (w1) (worker_done) ----\nSubject: done"}]}}
        p = transcript(user("что там?"), mail, assistant("a\nb\nc\nd\ne"))
        self.assertEqual(H.on_stop({"transcript_path": p})["decision"], "block")


class Prompt(unittest.TestCase):
    def test_context_guard_and_checklist(self):
        p = transcript(assistant("x", {"input_tokens": 1, "cache_read_input_tokens": 270_000}))
        ctx = H.on_prompt({"transcript_path": p, "prompt": "<task-notification>x"})["hookSpecificOutput"]["additionalContext"]
        self.assertIn("270k", ctx)
        self.assertIn("В-264", ctx)

    def test_quiet_below_limit(self):
        p = transcript(assistant("x", {"input_tokens": 1000}))
        self.assertIsNone(H.on_prompt({"transcript_path": p, "prompt": "привет"}))


if __name__ == "__main__":
    unittest.main()
