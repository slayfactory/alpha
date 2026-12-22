"""TK-1005 / TK-1006: the single project hook dispatcher `.claude/hooks/alpha_hooks.py` and the card gate of `tools/kb.py precommit`.
Every hook has one positive case (it blocks) and one false-positive case (the ordinary text it must let through)."""
import builtins
import glob
import importlib.util
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile
import time
import unittest
from unittest import mock

import pytest

LOG = os.path.join(tempfile.mkdtemp(), "blocks.jsonl")
os.environ["ALPHA_HOOK_LOG"] = LOG  # tests never write the owner's real block log
ORDER_DIR = tempfile.mkdtemp()
os.environ["ALPHA_ORDER_DIR"] = ORDER_DIR  # nor the owner's pending-order files
sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fakeclock import FakeClock  # noqa: E402  (tools/tests/fakeclock.py)

REAL_SLEEP = time.sleep  # the real one: FakeClock patches `time.sleep` inside a measured block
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


def logged(fn, *a, **kw):
    """(the result of fn, [(hook, mode)] of the block-log rows it wrote): a COUNTED check leaves a row and returns nothing."""
    size = os.path.getsize(LOG) if os.path.exists(LOG) else 0
    r = fn(*a, **kw)
    rows = []
    if os.path.exists(LOG):
        with open(LOG, "rb") as f:
            f.seek(size)
            rows = [json.loads(x) for x in f.read().decode("utf-8").splitlines() if x.strip()]
    return r, [(x["hook"], x["mode"]) for x in rows]


class Child(unittest.TestCase):
    def test_short_english_passes(self):
        self.assertIsNone(H.child_verdict("DONE\nbranch x @ abc\ncard kb/task/TK-1.md"))

    def test_russian_returned(self):
        self.assertIn("ENGLISH", H.child_language("Готово, всё сделано"))

    def test_owner_quote_allowed(self):
        self.assertIsNone(H.child_verdict("DONE per owner «запускай»"))

    def test_long_returned_unless_reason(self):
        six = "\n".join(f"line {i}" for i in range(6))
        self.assertIn("В-164", H.child_verdict(six))
        self.assertIsNone(H.child_verdict(six + "\nReason: full table asked"))

    def test_subagent_stop_only_our_agents(self):
        long = "\n".join(f"l{i}" for i in range(9))
        self.assertIsNone(H.on_subagent_stop({"agent_type": "Explore", "last_assistant_message": long}))
        self.assertEqual(logged(H.on_subagent_stop, {"session_id": "cs1", "agent_type": "executor", "last_assistant_message": long}), (None, [("child-report", "count")]))  # В-314: counted
        self.assertEqual(logged(H.on_subagent_stop, {"agent_type": "executor", "last_assistant_message": long, "stop_hook_active": True})[0], None)
        self.assertEqual(H.on_subagent_stop({"agent_type": "verifier", "last_assistant_message": long})["decision"], "block")  # the record lines are machine-read


class Coordinator(unittest.TestCase):
    @staticmethod
    def soft_ids():
        with open(LOG, encoding="utf-8") as f:
            return [json.loads(x)["hook"] for x in f if x.strip() and json.loads(x).get("mode") == "soft"]

    def test_long_reply_is_counted_never_returned_nor_injected(self):  # owner 13.12 «нахуя это?»: a length block duplicates the reply
        p = transcript(user("что там?"), assistant("\n".join(f"строка {i}" for i in range(12))))
        self.assertIsNone(H.on_stop({"transcript_path": p, "session_id": "len1"}))
        self.assertIn("length", self.soft_ids())
        self.assertIsNone(H.on_prompt({"prompt": "дальше", "session_id": "len1"}))  # nothing is injected afterwards
        p = transcript(user("подробно"), assistant("Подробно по запросу:\n" + "\n".join(f"с {i}" for i in range(12))))
        self.assertIsNone(H.on_stop({"transcript_path": p, "session_id": "len2"}))

    def test_event_turn_is_silent_or_final(self):  # owner 13.12: 5 of 6 messages after agent events were status
        ev = "<task-notification>done</task-notification>"
        status = "Orca убрана, но пока только в отдельной ветке: в master ничего не слито.\n\n- Файлы alpha переписаны.\n- Проверка идёт."
        r, rows = logged(H.on_stop, {"transcript_path": transcript(user(ev), assistant(status)), "session_id": "ev1"})
        self.assertEqual((r, rows), (None, [("plain-reply-blind", "count"), ("event-status", "count")]))  # owner 14.12: «Итог:» is not demanded, the status is counted; the fixture has no tool list: the plain-reply check is blind and counts it (TK-1081 v2)
        for ok in ("Принято.", "Итог: слито, 3 файла.\nВетка x.", "Решение за ним.\nOwner decision: деньги — аренда", "- **Итог:** слито"):
            self.assertIsNone(H.on_stop({"transcript_path": transcript(user(ev), assistant(ok)), "session_id": "ev2"}), ok)
        self.assertEqual(logged(H.on_stop, {"transcript_path": transcript(user(ev), assistant("x" * 61)), "session_id": "ev3"}), (None, [("plain-reply-blind", "count"), ("event-status", "count")]))
        self.assertEqual(logged(H.on_stop, {"transcript_path": transcript(user(ev), assistant("x" * 60)), "session_id": "ev3"}), (None, []))  # one line of 60: passes
        d = "Delegated task done [completed]"  # a delegate_task child's end
        self.assertEqual(logged(H.on_stop, {"transcript_path": transcript(user(d), assistant("Готово, влито.\nЕщё строка.")), "session_id": "ev4"}), (None, [("plain-reply-blind", "count"), ("event-status", "count")]))
        # an owner turn is not an event turn
        self.assertIsNone(H.on_stop({"transcript_path": transcript(user("что там?"), assistant("Готово, влито.\nЕщё строка.")), "session_id": "ev5"}))

    def test_go_question_blocked(self):
        p = transcript(user("ок"), assistant("Протокол готов. Запускать?"))
        self.assertIn("запусти", H.on_stop({"transcript_path": p})["reason"])
        p = transcript(user("ок"), assistant("Нужны деньги на сервер. Запускать?\nOwner decision: money — аренда"))
        self.assertIsNone(H.on_stop({"transcript_path": p}))

    def test_queued_task_notification_is_agent_event(self):
        mail = {"type": "attachment", "attachment": {"type": "queued_command", "prompt": [
            {"type": "text", "text": "<task-notification>done</task-notification>"}]}}
        p = transcript(user("что там?"), assistant("Смотрю."), mail, assistant("a\nb\nc\nd\ne"))  # the owner's turn ended before the event
        r, rows = logged(H.on_stop, {"transcript_path": p, "session_id": "ev3"})
        self.assertEqual((r, ("event-status", "count") in rows), (None, True))
        # the owner's turn is still running (a tool step before the event, or no answer yet): the reply answers him
        tool_use = {"type": "assistant", "message": {"content": [{"type": "tool_use", "name": "Bash", "input": {}}]}}
        tool_result = {"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "t", "content": "ok"}]}}
        for entries in ((user("что там?"), tool_use, tool_result, mail), (user("что там?"), mail)):
            p = transcript(*entries, assistant("a\nb\nc\nd\ne"))
            self.assertIsNone(H.on_stop({"transcript_path": p, "session_id": "ev6"}), entries)

    def test_final_marks_accept_markdown_bold(self):
        ev = "<task-notification>done</task-notification>"
        for ok in ("**Итог**: слито.\nВетка x.", "**Итог:** слито.\nВетка x.", "- **Owner decision:** деньги\nВетка x.", "Итог: слито.\nВетка x."):
            self.assertIsNone(H.on_stop({"transcript_path": transcript(user(ev), assistant(ok)), "session_id": "ev7"}), ok)
        self.assertEqual(logged(H.on_stop, {"transcript_path": transcript(user(ev), assistant("Итого слито.\nВетка x.")), "session_id": "ev8"}), (None, [("plain-reply-blind", "count"), ("event-status", "count")]))  # «Итого» is no mark: counted


class CodeBlock(unittest.TestCase):
    """TK-1009: a ``` block is counted like a table (one block <= 10 rows), not as prose lines."""
    @staticmethod
    def block(n):
        return "```\n" + "\n".join(f"row {i}" for i in range(n)) + "\n```"

    def test_block_counted_as_one_table(self):
        self.assertEqual(H.measure("Line one\n" + self.block(8)), (1, 1, 8))

    def test_block_within_limit_passes_before_it_was_prose(self):
        p = transcript(user("что там?"), assistant("Готово.\n" + self.block(8)))
        self.assertIsNone(H.on_stop({"transcript_path": p}))

    def test_long_block_blocked_by_rows(self):
        p = transcript(user("что там?"), assistant("Готово.\n" + self.block(12)))
        self.assertIsNone(H.on_stop({"transcript_path": p, "session_id": "blk1"}))  # counted in the block log, not returned

    def test_block_and_table_are_two_tables(self):
        self.assertIn("2 табл.", H.length_verdict(self.block(3) + "\n\n| a | b |\n|---|---|\n| 1 | 2 |", False))

    def test_unclosed_fence_and_blank_lines(self):
        self.assertEqual(H.measure("x\n```\na\n\nb"), (1, 1, 2))

    def test_table_inside_block_is_not_a_second_table(self):
        self.assertEqual(H.measure("```\n| a | b |\n| 1 | 2 |\n```"), (0, 1, 2))


class Prompt(unittest.TestCase):
    def setUp(self):  # the guard's own behaviour is tested with the switch on (В-366)
        p = mock.patch.object(H.W, "CTX_MAIN_GUARD", True)
        p.start()
        self.addCleanup(p.stop)

    def test_main_chat_guard_off_children_stay(self):  # В-366
        big = assistant("x", {"input_tokens": 1, "cache_read_input_tokens": 300_000})
        with mock.patch.object(H.W, "CTX_MAIN_GUARD", False):
            self.assertIsNone(H.on_prompt({"transcript_path": transcript(big), "prompt": "привет"}))
            ctx = H.on_prompt({"transcript_path": transcript(big), "prompt": "x", "agent_id": "a1"})["hookSpecificOutput"]["additionalContext"]
            self.assertIn("300k ≥ 265k", ctx)

    def test_handoff_threshold_265k_one_limit(self):  # В-327 (was 300k, 400k В-325, 265k В-280)
        quiet = transcript(assistant("x", {"input_tokens": 1, "cache_read_input_tokens": 250_000}))
        self.assertIsNone(H.on_prompt({"transcript_path": quiet, "prompt": "привет"}))  # 250k passes silently
        edge = transcript(assistant("x", {"input_tokens": 1, "cache_read_input_tokens": 264_000}))
        self.assertIsNone(H.on_prompt({"transcript_path": edge, "prompt": "привет"}))
        at = transcript(assistant("x", {"input_tokens": 1, "cache_read_input_tokens": 265_000}))
        ctx = H.on_prompt({"transcript_path": at, "prompt": "привет"})["hookSpecificOutput"]["additionalContext"]
        self.assertIn("265k", ctx)
        self.assertIn("Контекст 265k: передача записана, можно /clear", ctx)  # the main chat asks for the clear in one line
        self.assertIn("REPLACE", ctx)
        self.assertIn("20 KB", ctx)
        self.assertIn("python tools/order_sweep.py", ctx)  # TK-1022: the sweep for owner decisions without a card
        self.assertTrue(os.path.exists(os.path.join(os.path.dirname(HOOK), "..", "..", "tools", "order_sweep.py")))
        self.assertNotIn("hard limit", ctx)
        self.assertFalse(hasattr(H, "CTX_HARD"))

    def test_child_limit_stays_265k(self):  # В-327: the main chat is at 265k too, but only the main chat asks for /clear
        big = assistant("x", {"input_tokens": 1, "cache_read_input_tokens": 270_000})
        self.assertEqual((H.W.CTX_LIMIT, H.W.CTX_LIMIT_CHILD), (265_000, 265_000))
        main = H.on_prompt({"transcript_path": transcript(big), "prompt": "привет"})["hookSpecificOutput"]["additionalContext"]
        self.assertIn("можно /clear", main)  # the main chat: the clear line
        child = "[T3 Code: the agent in T3 thread x]\nDelegated task y (z) in child thread t [running]:\nделай"  # the real first prompt of a delegated child
        ctx = H.on_prompt({"transcript_path": transcript(user(child), big), "prompt": "дальше"})["hookSpecificOutput"]["additionalContext"]
        self.assertIn("270k ≥ 265k", ctx)
        self.assertNotIn("можно /clear", ctx)  # a child never asks the owner for a clear
        ctx = H.on_prompt({"transcript_path": transcript(big), "prompt": "x", "agent_id": "a1"})["hookSpecificOutput"]["additionalContext"]
        self.assertIn("270k ≥ 265k", ctx)
        notice = "Delegated task y (z) in child thread t [completed]:\nDONE"  # what the COORDINATOR receives: the main-chat limit and line
        self.assertIn("можно /clear", H.on_prompt({"transcript_path": transcript(user("привет"), big), "prompt": notice})["hookSpecificOutput"]["additionalContext"])

    def test_context_guard_without_checklist(self):
        p = transcript(assistant("x", {"input_tokens": 1, "cache_read_input_tokens": 410_000}))
        note = "<task-notification>\n<summary>Agent \"Critic\" finished</summary>\n<result>win rate 52 %, Sharpe 1.1, 9 stops</result></task-notification>"
        ctx = H.on_prompt({"transcript_path": p, "prompt": note})["hookSpecificOutput"]["additionalContext"]
        self.assertIn("410k", ctx)
        self.assertNotIn("В-264", ctx)  # the child-result checklist is gone: injected guidance is a text rule (owner 13.12)

    def test_quiet_below_limit(self):
        p = transcript(assistant("x", {"input_tokens": 1000}))
        self.assertIsNone(H.on_prompt({"transcript_path": p, "prompt": "привет"}))


def coordinator(text, event=False):
    """The reasons the Stop hook gives a coordinator message; [] when it passes."""
    first = "<task-notification>done</task-notification>" if event else "что там?"
    r = H.on_stop({"transcript_path": transcript(user(first), assistant(text))})
    return r["reason"] if r else ""


class Style(unittest.TestCase):
    """Stop, coordinator turns: preferences 4 / 5 / 29. The false-positive cases are real phrases of the week's replay."""

    def test_bps(self):
        self.assertIn("Без bps", coordinator("Стоп короче на 12 bps."))
        self.assertEqual(coordinator("Комиссия `1,4 bps` взята из брифа."), "")  # in backticks; no bare id outside

    def test_bare_task_id(self):
        self.assertIn("голых номеров", coordinator("Результат в карточке TK-895."))
        self.assertEqual(coordinator("Результат в карточке `TK-895`, решение «В-258»."), "")

    def test_utc(self):
        self.assertIn("GMT+4", coordinator("Окно закрывается в 14:00 UTC."))
        self.assertEqual(coordinator("Окно закрывается в 14:00 UTC = 18:00 GMT+4."), "")

    def test_estimate_range(self):
        self.assertIn("time-range", [h[0] for h in H.lexicon().coordinator_checks("Срок: 8–13 часов, оценка.")])
        self.assertEqual(coordinator("Срок: 8–13 часов, оценка."), "")  # TK-1098: the text is already shown at Stop: counted, never refused (В-317)
        self.assertEqual(coordinator("Новый час начинается через 6–25 минут после конца часа."), "")

    def test_agree_opener(self):
        self.assertIn("не «согласен»", coordinator("Согласен.\nСчитаю дальше."))
        self.assertEqual(coordinator("Согласен: 12 из 40 стопов режет фильтр."), "")  # a number in line 1

    def test_auc(self):
        self.assertIn("из 100", coordinator("Модель даёт AUC 0,71."))
        self.assertEqual(coordinator("AUC 0,71: из 100 сигналов верны 12, базовая доля 9."), "")

    def test_idle_only_after_an_agent_event(self):
        self.assertIn("только результат", coordinator("Простой.", event=True))
        self.assertEqual(coordinator("Простой.", event=False), "")
        self.assertEqual(coordinator("Простой: сервер занят чужим прогоном.", event=True), "")  # the escape line of the load check is no status: the two Stop paths never double-refuse

    def test_dropped_patterns_stay_quiet(self):  # replay: 308 false blocks a week (rules audit, critic)
        self.assertEqual(coordinator("Фильтр стоит на ступени 3, перехай 15 дней, прибыль держится на 4 стопах."), "")


def bash(cmd):
    return [h[0] for h in H.shell_verdict(cmd)]


class Shell(unittest.TestCase):
    def test_force_push(self):
        self.assertEqual(bash("git push --force origin feat"), ["force-push"])
        self.assertEqual(bash("git push origin feat && git commit -m 'never git push --force'"), [])
        self.assertEqual(bash("git add -f tools/push.sh"), [])  # replay: -f of `add` and a file named push.sh are not a force-push
        self.assertEqual(bash("git -C wt add -f tools/push.sh && git commit -m x"), [])
        self.assertEqual(bash("git -C wt push -q -f origin archive/x"), ["force-push"])
        self.assertEqual(bash("git push origin +main"), ["force-push"])
        self.assertEqual(bash("git push --force-with-lease"), ["force-push"])
        for c in ("git push -fu origin x", "git push -uf origin x", 'git push origin "+main"', "git push origin +HEAD:master"):
            self.assertEqual(bash(c), ["force-push"], c)
        for c in ("git push -u origin x", "git push --follow-tags origin main", "git push origin HEAD:master"):
            self.assertEqual(bash(c), [], c)

    def test_local_browser(self):
        self.assertEqual(bash("npx playwright test"), ["local-browser"])
        self.assertEqual(bash('ssh sofia "npx playwright test"'), [])

    def test_forbidden_host(self):
        self.assertEqual(bash("ssh -i k root@139.99.91.22 uptime"), ["forbidden-host"])
        self.assertEqual(bash("grep -rn 139.99.91.22 docs/"), [])

    def test_sofia_owner_services(self):  # В-154
        for c in ("ssh -i k root@13.140.29.171 'docker stop solta-web'",
                  'ssh root@13.140.29.171 "cd /opt/solta && docker compose down"',
                  "ssh root@13.140.29.171 docker system prune -af",
                  "ssh root@13.140.29.171 'systemctl restart solta-bot'",
                  "ssh root@13.140.29.171 'systemctl stop docker'",
                  "ssh root@13.140.29.171 'service docker restart'",
                  "ssh root@13.140.29.171 'cd /opt/solta && docker compose up -d --force-recreate'",
                  "ssh root@13.140.29.171 'docker-compose up -d --force-recreate'",
                  "ssh root@13.140.29.171 'docker compose -f /opt/solta/dc.yml down'",
                  "ssh root@13.140.29.171 'docker container rm solta-web'"):
            self.assertEqual(bash(c), ["sofia-owner-services"], c)
        for c in ("ssh root@13.140.29.171 'docker ps -a'",  # reading is fine
                  "ssh root@13.140.29.171 'docker logs --tail 50 solta-web'",
                  "ssh root@13.140.29.171 'systemctl status solta-bot'",
                  "ssh root@13.140.29.171 'docker exec solta-web cat /app/update.log'",  # verifier: «update» as an argument
                  "ssh root@13.140.29.171 'docker exec solta-web tail -n 5 /var/log/restart.log'",
                  "ssh root@13.140.29.171 'systemctl status docker'",
                  "ssh root@13.140.29.171 'docker compose ps'",
                  "ssh root@13.140.29.171 'docker compose up -d'",
                  "ssh root@5.231.25.224 'docker stop x'",  # srv is not Sofia
                  'git commit -m "never docker stop on Sofia 13.140.29.171"',
                  "grep -rn docker docs/"):
            self.assertEqual(bash(c), [], c)

    def test_pkill_on_srv(self):
        self.assertEqual(bash('ssh root@5.231.25.224 "pkill -f alpha"'), ["pkill-srv"])
        self.assertEqual(bash("ssh root@13.140.29.171 'pkill -f tk862_hdr.js'"), [])  # Sofia builds are not srv
        self.assertEqual(bash('git commit -m "ssh and pkill are banned on srv"'), [])

    def test_store_verify(self):
        # text rule: the flag anywhere in the command text blocks (the verifier's misses: systemd-run inside ssh quotes, ./alpha, cargo)
        for c in ("alpha breakout tick --store-verify",
                  "ssh srv '/data/tk855/bin/alpha-live.tk885 breakout tick --store-verify'",
                  "ssh srv 'cd /data/tk855; ./alpha breakout tick --store-verify'",
                  "ssh srv 'systemd-run --unit=u -p MemoryMax=40G /data/tk855/bin/alpha breakout tick --store-verify'",
                  "systemd-run --unit=u /data/tk855/bin/alpha breakout tick --store-verify",
                  'ssh srv "nohup bash -c \'/data/tk855/bin/alpha tick --store-verify\' &"',
                  ):
            self.assertEqual(bash(c), ["store-verify"], c)
        self.assertEqual(sorted(bash("cargo run --release -- tick --store-verify")), ["local-cargo", "store-verify"])  # both rules apply
        # text arguments of chron.py / kb.py / git commit / gh, a quoted search word, text-only programs
        for c in ('python tools/chron.py add --text "run alpha --store-verify"',
                  'python tools/chron.py add --text "cd x; run alpha --store-verify"',
                  "python tools/chron.py add --text '--store-verify is banned'",
                  'python tools/kb.py find "--store-verify"',
                  'git commit -m "docs: no --store-verify on the tick store"',
                  'gh pr create --body "never alpha --store-verify"',
                  "grep -rn -- --store-verify docs/"):
            self.assertEqual(bash(c), [], c)

    def test_ssh_poll_loop(self):
        self.assertEqual(bash("until ssh srv test -f /data/x/READY; do sleep 30; done"), ["ssh-poll"])
        self.assertEqual(bash('ssh srv "until test -f /data/x/READY; do sleep 30; done"'), [])  # the loop runs on srv

    def test_delete_protected_data(self):
        # text rule: a delete verb and a raw-dataset token anywhere in the command (ssh quotes, pipes, cd included)
        for c in ('ssh srv "rm -rf /data/collect/binance/2026-11"',
                  "ssh srv 'cd /data/collect && rm -rf *'",  # 6df07f4b9 blocked, 22b2e4466 let it pass
                  "ssh srv 'cd /data/collect; rm -rf binance'",
                  "cd /data/collect && rm -rf binance",
                  "ssh srv 'cd /data/collect/binance && cd data && find . -delete'",
                  "ssh srv 'find /data/collect -name x | xargs rm -rf'",  # the verifier's later misses
                  "find /data/collect -name '*.zip' | xargs rm -rf",
                  "ssh srv 'cd /data && rm -rf collect'",
                  "ssh srv 'cd /data/tk1 && rm -rf ../collect'",
                  "ssh srv 'cd /data && rm -rf collect/binance'",
                  'ssh srv "rm -rf /data/p42-tk599/bin"',
                  'ssh srv "rm -rf /data/p42-tk599/tick-store/2026-11"',
                  "ssh srv 'cd /data/p42-tk599 && rm -rf tick-store'",
                  "ssh srv 'cd /data && find tick-store -name x -delete'",
                  'ssh srv "rm -rf /data/liq-vendor/x"',
                  "ssh srv 'rm -rf /data/bnws/old'",
                  "ssh -p 23 u677479@u677479.your-storagebox.de rm -r old",
                  "rsync -a --delete /tmp/x/ /box/srv-cold/y/",
                  'python3 -c "import shutil; shutil.rmtree(\'/data/collect/x\')"',
                  "ssh srv 'ls /data/collect/x && rm -rf /data/collect/x/old'"):
            self.assertEqual(bash(c), ["delete-data"], c)
        # own outputs: no dataset token, or no delete verb
        for c in ('ssh srv "rm -rf /data/tk968/h1/tq"',
                  'ssh srv "rm -rf /box/tk902-bench"',
                  "ssh srv 'cd /data/tk952; rm -rf raw1h/BTCUSDT-2026-12-07; python3 o.py j.json ours-npz raw1b out.jsonl'",
                  "ssh srv 'cd /data/tk899/a3; rm -rf fill; mkdir fill; ls /data/tk899/a3 | wc -l'",
                  "ssh srv 'cd /data/p42-tk700; rm -rf out'",
                  "ssh srv 'ls /data/collect/x; wc -l /data/p42-tk599/tick-store/x'",
                  "ssh srv 'tail -3 /data/collect/binance/log'",
                  "ssh srv 'cd /data/tk1; rm -f z.zip; echo tick-store ok'",  # replay: a bare name far from the rm
                  "ssh srv 'systemctl status collector-prune-binance-delete.timer; ls /data/collect/binance/data/'",  # `-delete.timer` is a unit
                  "ssh srv 'journalctl -u x | grep raw-delete-v1; ls /data/collect'",
                  "rm -rf target/debug",
                  'grep -rn "rm -rf /data/collect" docs/',
                  'git commit -m "guard: no rm -rf of /data/collect or tick-store"',
                  'python tools/chron.py add --text "rm -rf /data/collect was refused"',
                  'ssh srv "rm -rf /data/collect/binance/2026-11" # Owner delete: «удали ноябрь»'):
            self.assertEqual(bash(c), [], c)
        # known false positive of a text rule (replay: tk952 x2, tk899 x1 a week): an own cleanup and a READ of a dataset in one line
        self.assertEqual(bash("ssh srv 'cd /data/tk952; rm -rf raw1h/B; python3 o.py /data/collect/binance/data/s.jsonl 6'"), ["delete-data"])

    def test_ordinary_commands_pass(self):
        for c in ("ls -la", "git status", "python tools/kb.py check", "cargo fmt --check", "cat <<'EOF'\nssh pkill rm -rf /data/x\nEOF"):
            self.assertEqual(bash(c), [], c)


GOOD_BRIEF = "git merge master.\nType: edit\nSplit: none — 1 part, one file\nSpeed: n/a — one file\nOwner (verbatim, 11.12): «ну вот постоянно складывалось в память»"


def spawn(kind, desc, prompt, effort="high"):  # TK-1067: the base reads the Type line: edit / run = effort high (В-357)
    return [h[0] for h in H.spawn_verdict({"subagent_type": kind, "description": desc, "prompt": prompt, "effort": effort})]


class Spawn(unittest.TestCase):
    def test_title(self):
        self.assertEqual(spawn("executor", "TK-1006 rules", GOOD_BRIEF), ["spawn-title"])
        self.assertEqual(spawn("executor", "исп · TK-1006 · rules-audit · v1", GOOD_BRIEF), [])

    def test_owner_quote(self):
        self.assertEqual(spawn("critic", "крит · TK-1006 · rules-audit · v1", "check the audit"), ["spawn-quote"])
        self.assertEqual(spawn("critic", "крит · TK-1006 · rules-audit · v1", "check it. Owner words: n/a — own helper task"), [])
        self.assertEqual(spawn("critic", "крит · TK-1006 · rules-audit · v1", "check it. Owner: «да, давай»"), [])  # a short quote is a quote

    def test_thesis_gate_only_for_type_run(self):  # В-272 / В-282: no thesis, no run; the VESSELS row is guidance; edit / read carry none (TK-1067)
        brief = "Type: run\nDrops: none\nSplit: none — 1 part, one file\nSpeed: base 40 s full pass (measured); lever: parallel jobs\nOwner: «ну вот постоянно складывалось»"
        self.assertEqual(spawn("executor", "исп · TK-1 · a · v1", brief, effort=None), ["spawn-thesis"])
        self.assertEqual(spawn("executor", "исп · TK-1 · a · v1", brief + "\nThesis: what we see → what we do → why money comes", effort=None), [])  # no Vessel / Ceiling needed
        self.assertEqual(spawn("executor", "исп · TK-1 · a · v1", brief + " Thesis: x", effort=None), ["spawn-thesis"])  # not a line of its own
        self.assertEqual(spawn("executor", "исп · TK-1 · a · v1", brief.replace("run", "edit")), [])  # a code edit: no thesis
        self.assertEqual(spawn("executor", "исп · TK-1 · a · v1", brief.replace("run", "read"), effort=None), [])  # a read: no thesis, no effort rule
        self.assertEqual(spawn("executor", "исп · TK-1 · a · v1", brief.replace("run", "edit"), effort=None), [])  # an edit: the frontmatter is high, no parameter needed (В-357)
        self.assertEqual(spawn("verifier", "пров · TK-1 · a · v1", brief), [])

    def test_drops_line_for_type_run(self):  # В-350: no condition of ours drops trades unless its basis is stated; a run brief says «Drops: none» or points to the «Drop basis» table
        brief = "Type: run\nThesis: what we see → what we do → why money comes\nSplit: none — 1 part, one file\nSpeed: base 40 s full pass (measured); lever: parallel jobs\nOwner: «ну вот постоянно складывалось»"
        t = "исп · TK-1 · a · v1"
        self.assertEqual(spawn("executor", t, brief, effort=None), ["spawn-drops"])
        self.assertEqual(spawn("executor", t, brief + "\nDrops: none", effort=None), [])
        self.assertEqual(spawn("executor", t, brief + "\nDrops: Drop basis table, kb/task/TK-1125/retune/SPEC.md §7", effort=None), [])
        self.assertEqual(spawn("executor", t, brief + "\nDrops: see the spec", effort=None), ["spawn-drops"])  # a pointer names the «Drop basis» table
        for bad in ("Drops: Drop basis", "Drops: the Drop basis table", "Drops: and/or", "Drops: § later", "Drops: PS-", "Drops: see SPEC"):  # no pointer: no path / § N / PS-N
            self.assertEqual(spawn("executor", t, brief + "\n" + bad, effort=None), ["spawn-drops"], bad)
        for ok in ("Drops: PS-1428", "Drops: Drop basis § 7", "Drops: Drop basis §1.6", "Drops: SPEC.md", "Drops: kb/task/TK-1125/retune/SPEC.md §7", "Drops: none — nothing is removed"):
            self.assertEqual(spawn("executor", t, brief + "\n" + ok, effort=None), [], ok)
        self.assertEqual(spawn("executor", t, brief + " Drops: none", effort=None), ["spawn-drops"])  # not a line of its own
        self.assertEqual(spawn("executor", t, brief + "\nDrops:", effort=None), ["spawn-drops"])  # empty
        self.assertEqual(spawn("critic", "крит · TK-1 · a · v1", brief), ["spawn-drops"])  # a critic brief of a run carries it too
        self.assertEqual(spawn("critic", "крит · TK-1 · a · v1", brief + "\nDrops: none"), [])
        self.assertEqual(spawn("turbo-critic", "турбо-крит · TK-1 · a · v1", brief), ["spawn-drops"])
        self.assertEqual(spawn("executor", t, brief.replace("run", "edit")), [])  # edit / read: no drops line
        self.assertEqual(spawn("executor", t, brief.replace("run", "read"), effort=None), [])
        self.assertEqual(spawn("critic", "крит · TK-1 · a · v1", "check the audit. Owner: «да, давай»"), [])  # a critic brief without a Type line
        for kind, title in (("verifier", "пров · TK-1 · a · v1"), ("reader", "чит · TK-1 · a · v1"), ("light", "light · TK-1 · a · v1")):  # only executor / critic briefs carry the line
            self.assertNotIn("spawn-drops", spawn(kind, title, brief), kind)
        for typ in ("edit", "read"):  # a Type: edit | read brief is never refused for a missing Drops line, any role
            for kind, title in (("executor", "исп · TK-1 · a · v1"), ("critic", "крит · TK-1 · a · v1"), ("turbo-critic", "турбо-крит · TK-1 · a · v1")):
                self.assertNotIn("spawn-drops", spawn(kind, title, brief.replace("run", typ), effort=None), (kind, typ))

    def test_split_line_only_for_executors(self):  # В-297: the size is counted before the spawn
        base = "Type: edit\nSpeed: n/a — x\nOwner: «ну вот постоянно складывалось»"
        t = "исп · TK-1 · a · v1"
        self.assertEqual(spawn("executor", t, base), ["spawn-split"])
        self.assertEqual(spawn("executor", t, base + "\nSplit: 2 of 3 by sheet"), [])
        self.assertEqual(spawn("executor", t, base + "\nSplit: none — 1 part, one file"), [])
        self.assertEqual(spawn("executor", t, base + "\nSplit: none"), ["spawn-split"])  # no reason
        self.assertEqual(spawn("executor", t, base + "\nSplit: 2 of 2 by file"), [])  # В-306: a small task may go to 2 executors under low load, never forced
        self.assertEqual(spawn("executor", t, base + "\nSplit: 2 of 3"), ["spawn-split"])  # no unit
        self.assertEqual(spawn("executor", t, base + " Split: 2 of 3 by sheet"), ["spawn-split"])  # not a line of its own
        self.assertEqual(spawn("verifier", "пров · TK-1 · a · v1", "Owner: «да»"), [])
        self.assertEqual(spawn("critic", "крит · TK-1 · a · v1", "Owner: «да»"), [])

    def test_other_agents_and_missing_fields_pass(self):
        self.assertEqual(spawn("Explore", "look", "find x"), [])
        self.assertEqual(H.spawn_verdict({"subagent_type": "executor"}), [])  # fail open


def art(tool, owner_text, tool_input=None):
    p = transcript(user(owner_text))
    return [h[0] for h in H.artifact_verdict({"tool_name": tool, "transcript_path": p, "tool_input": tool_input or {}})]


class SendToUser(unittest.TestCase):
    """The alpha style checks (bare task ids, bps, UTC) run on the send_to_user text BEFORE the owner sees it (the same list as Stop)."""
    def pre(self, text, **extra):
        d = {"hook_event_name": "PreToolUse", "tool_name": "mcp__t3-code__send_to_user", "tool_input": {"message": text}, "session_id": "au",
             "transcript_path": transcript(user("Привет"))}
        d.update(extra)
        return H.on_pretool(d)

    def test_alpha_style_is_denied_before_shown(self):
        for text, word in (("Готово: TK-1070 сделан, 3 файла.", "номеров"), ("Спред 5 bps, 3 файла.", "bps"), ("Старт в 12:00 UTC, 3 файла.", "GMT+4")):
            r = self.pre(text)
            self.assertEqual(r["hookSpecificOutput"]["permissionDecision"], "deny", text)
            self.assertIn(word, r["hookSpecificOutput"]["permissionDecisionReason"])
        self.assertIsNone(self.pre("Готово: `TK-1070`, 3 файла."))
        self.assertIsNone(self.pre("Готово: TK-1070 сделан, 3 файла.", agent_id="a1"))  # a subagent's call is untouched

    def test_process_does_not_exit_early_on_the_tool(self):
        d = {"hook_event_name": "PreToolUse", "tool_name": "mcp__t3-code__send_to_user", "tool_input": {"message": "Готово: TK-1070 сделан, 3 файла."},
             "session_id": "au2", "transcript_path": transcript(user("Привет"))}
        p = subprocess.run([sys.executable, "-S", HOOK], input=json.dumps(d), capture_output=True, text=True, timeout=30,
                           env={**os.environ, "CLAUDE_PROJECT_DIR": os.path.dirname(os.path.dirname(os.path.dirname(HOOK)))})
        self.assertEqual(json.loads(p.stdout)["hookSpecificOutput"]["permissionDecision"], "deny", p.stderr)

    def test_stop_does_not_refuse_a_long_plain_closing_when_the_tool_is_listed(self):  # TK-1081 / В-317: the alpha entry runs the base Stop check (one codebase); counted, never refused
        text = "Да: 5 из 5, прогон закончен.\nДальше — проверка."
        listing = {"type": "api-request-shape", "shape": {"tools": [{"name": "mcp__t3-code__send_to_user"}]}}
        for tools, refused in (([listing], False), ([], False)):
            d = {"hook_event_name": "Stop", "session_id": "au3", "transcript_path": transcript(*tools, user("Привет"), assistant(text)), "last_assistant_message": text}
            p = subprocess.run([sys.executable, "-S", HOOK], input=json.dumps(d), capture_output=True, text=True, timeout=30,
                               env={**os.environ, "CLAUDE_PROJECT_DIR": os.path.dirname(os.path.dirname(os.path.dirname(HOOK)))})
            self.assertEqual(bool(p.stdout.strip()), refused, p.stderr)
            if refused:
                self.assertIn("send_to_user", json.loads(p.stdout)["reason"])


class Settings(unittest.TestCase):
    def test_pretool_matcher_is_anchored(self):
        cfg = json.load(open(os.path.join(os.path.dirname(HOOK), "..", "settings.json"), encoding="utf-8"))
        m = cfg["hooks"]["PreToolUse"][0]["matcher"]
        self.assertTrue(m.startswith("^(") and m.endswith(")$"), m)
        for t in ("Bash", "PowerShell", "Agent", "Task", "mcp__claude-artifacts__publish_version", "mcp__t3-code__send_to_user"):
            self.assertTrue(re.search(m, t), t)
        for t in ("BashOutput", "TaskStop", "TaskOutput", "mcp__claude-artifacts__read_artifact", "Read"):
            self.assertFalse(re.search(m, t), t)


class Artifact(unittest.TestCase):
    def test_unasked_publish_blocked(self):
        self.assertEqual(art("mcp__claude-artifacts__publish_version", "ок, считай дальше"), ["artifact"])

    def test_asked_page_passes(self):
        self.assertEqual(art("mcp__claude-artifacts__publish_version", "сделай страницу с графиком"), [])
        self.assertEqual(art("mcp__claude-artifacts__publish_version", "ок", {"label": "Owner asked: «страница»"}), [])

    def test_read_tools_and_agent_events(self):
        self.assertEqual(art("mcp__claude-artifacts__guide", "ок"), [])
        p = transcript(user("сделай дашборд"), user("<task-notification>done</task-notification>"))
        self.assertEqual(H.artifact_verdict({"tool_name": "mcp__claude-artifacts__publish_files", "transcript_path": p}), [])


class PreToolUse(unittest.TestCase):
    def test_deny_format_and_log(self):
        r = H.on_pretool({"hook_event_name": "PreToolUse", "tool_name": "Bash", "session_id": "s1",
                          "tool_input": {"command": "git push -f origin x"}})
        self.assertEqual(r["hookSpecificOutput"]["permissionDecision"], "deny")
        self.assertIn("force-push", open(LOG, encoding="utf-8").read())

    def test_fails_open(self):
        self.assertIsNone(H.on_pretool({"tool_name": "Bash", "tool_input": "not a dict"}))
        self.assertIsNone(H.on_pretool({"tool_name": "Read", "tool_input": {"file_path": "x"}}))
        self.assertIsNone(H.on_pretool({}))

    def test_script_run_blocks_and_stays_quiet(self):
        hook = HOOK

        def run(raw):
            return subprocess.run([sys.executable, "-S", hook], input=raw.encode("utf-8"), capture_output=True,
                                  env=dict(os.environ, ALPHA_HOOK_LOG=LOG), timeout=30)
        ev = lambda cmd: json.dumps({"hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_input": {"command": cmd}})
        out = run(ev("git push --force"))
        self.assertEqual(json.loads(out.stdout)["hookSpecificOutput"]["permissionDecision"], "deny")
        self.assertEqual(run(ev("ls -la")).stdout, b"")  # the fast path
        bad = run("{not json")
        self.assertEqual((bad.returncode, bad.stdout), (0, b""))  # a broken event never blocks

    @pytest.mark.timing  # TK-1093: seconds are not a landing gate; the landing set holds the import-set count (ImportSet below)
    def test_wall_time_per_call(self):  # reported in the card; the bound only catches a regression to the 0,45 s start
        t0 = time.time()
        for _ in range(5):
            subprocess.run([sys.executable, "-S", HOOK], input=b'{"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"ls"}}',
                           capture_output=True, timeout=30)
        print("hook wall time, fast path: %d ms per call" % ((time.time() - t0) / 5 * 1000))
        self.assertLess((time.time() - t0) / 5, 1.0)


class TrunkGateRouting(unittest.TestCase):
    """TK-1085 item 5: the real entry (`python -S alpha_hooks.py`, stdin JSON) leaves before the land gate unless the payload holds a word of `_ALPHA_TRIGGERS`; `fetch` and the
    landing token file (`land-token`, `land_token`) were not in it, so `git fetch -u ...` on the trunk checkout and a command or edit naming the token never reached the gate."""

    @classmethod
    def setUpClass(cls):
        cls.d = tempfile.mkdtemp()
        env = dict(os.environ, GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@t", GIT_COMMITTER_NAME="t", GIT_COMMITTER_EMAIL="t@t")
        for a in (("init", "-q", "-b", "master"), ("commit", "-q", "--allow-empty", "-m", "init"), ("branch", "feature-x")):
            subprocess.run(["git", *a], cwd=cls.d, check=True, capture_output=True, env=env)
        cls.env = env

    def real(self, tool, tool_input, cwd=None):
        p = {"hook_event_name": "PreToolUse", "tool_name": tool, "tool_input": tool_input, "cwd": cwd or self.d}
        r = subprocess.run([sys.executable, "-S", HOOK], input=json.dumps(p).encode("utf-8"), capture_output=True, timeout=60,
                           env=dict(self.env, ALPHA_HOOK_LOG=LOG, ALPHA_ORDER_DIR=ORDER_DIR))
        self.assertEqual(r.returncode, 0, r.stderr.decode("utf-8", "replace"))
        return json.loads(r.stdout) if r.stdout.strip() else None

    def denied(self, cmd, cwd=None):
        out = self.real("Bash", {"command": cmd}, cwd)
        self.assertIsNotNone(out, cmd)
        self.assertEqual(out["hookSpecificOutput"]["permissionDecision"], "deny", cmd)
        self.assertEqual(out["hookSpecificOutput"]["permissionDecisionReason"].count("\n"), 0, cmd)
        return out["hookSpecificOutput"]["permissionDecisionReason"]

    def test_the_trigger_words_are_in_the_early_exit_list(self):
        for w in ("fetch", "land-token", "land_token"):
            self.assertIn(w, H._ALPHA_TRIGGERS)

    def test_fetch_update_head_ok_on_the_trunk_checkout_is_denied_by_the_real_entry(self):
        for cmd in ("git fetch -u origin master:master", "git fetch --update-head-ok origin +master:master", "git fetch --update-head-ok . feature-x:master", "git fetch -fu . feature-x:master",
                    "git fetch --update-head origin master", "env X=1 git fetch -u . feature-x:master", "bash -c 'git fetch -u . feature-x:master'"):
            self.assertIn("land.sh", self.denied(cmd), cmd)
        self.assertIn("land.sh", self.denied("git -C %s fetch -u . feature-x:master" % self.d, tempfile.gettempdir()))
        self.assertIn("land.sh", self.denied("GIT.EXE fetch -u . feature-x:master"))

    def test_other_fetches_pass_the_real_entry(self):
        for cmd in ("git fetch", "git fetch origin", "git fetch --prune", "git fetch --all", "git fetch origin +master:master", "git fetch --unshallow", "git fetch --update-shallow origin",
                    "curl -s http://localhost/fetch", "echo fetch"):
            self.assertIsNone(self.real("Bash", {"command": cmd}), cmd)
        env = self.env
        subprocess.run(["git", "checkout", "-q", "feature-x"], cwd=self.d, check=True, capture_output=True, env=env)
        try:
            for cmd in ("git fetch -u origin master:feature-x", "git fetch --update-head-ok origin"):        # on a topic branch the flag is the topic's own business
                self.assertIsNone(self.real("Bash", {"command": cmd}), cmd)
        finally:
            subprocess.run(["git", "checkout", "-q", "master"], cwd=self.d, check=True, capture_output=True, env=env)

    def test_the_landing_token_is_denied_by_the_real_entry(self):
        for cmd in ("echo 1 2 > .git/land-token", "echo 1 2 > .git/LAND-TOKEN", "echo 1 2 > .git/land_token", "rm -f .git/land-token", "printf x > \"$(git rev-parse --git-common-dir)/land-token\"",
                    "bash -c 'echo x > .git/land-token'", "Set-Content .git\\land-token 'x'", "cp x /r/.git/land_token"):
            self.assertIn("land.sh", self.denied(cmd), cmd)
        for tool, key in (("Write", "file_path"), ("Edit", "file_path"), ("MultiEdit", "file_path"), ("NotebookEdit", "notebook_path")):
            out = self.real(tool, {key: "C:/r/.git/land-token"})
            self.assertEqual(out["hookSpecificOutput"]["permissionDecision"], "deny", tool)
            out = self.real(tool, {key: "C:/r/.git/land_token"})
            self.assertEqual(out["hookSpecificOutput"]["permissionDecision"], "deny", tool)

    def test_ordinary_commands_and_edits_pass_the_real_entry(self):
        for cmd in ("git status", "ls .git", "git log --oneline", "git diff"):
            self.assertIsNone(self.real("Bash", {"command": cmd}), cmd)
        for path in ("C:/x/tools/portable-workflow/bin/land_lib.sh", "C:/x/kb/task/TK-1085.md"):
            self.assertIsNone(self.real("Edit", {"file_path": path}), path)


class LongForeground(unittest.TestCase):
    """TK-1058: the coordinator's foreground shell call over 2 min is blocked (the owner's messages cannot arrive meanwhile)."""
    def ids(self, tool="Bash", **kw):
        inp = {"command": "ls"}
        inp.update(kw.pop("inp", {}))
        return [h[0] for h in H.pretool_verdict({"tool_name": tool, "tool_input": inp, **kw})]

    def test_blocked(self):
        self.assertEqual(self.ids(inp={"timeout": 620000}), ["long-foreground"])
        self.assertEqual(self.ids("PowerShell", inp={"timeout": 120001, "run_in_background": False}), ["long-foreground"])

    def test_background_allowed(self):
        self.assertEqual(self.ids(inp={"timeout": 620000, "run_in_background": True}), [])

    def test_two_minutes_or_less_allowed(self):
        self.assertEqual(self.ids(inp={"timeout": 120000}), [])
        self.assertEqual(self.ids(), [])

    def test_subagent_allowed(self):
        self.assertEqual(self.ids(inp={"timeout": 620000}, agent_id="a1", agent_type="executor"), [])

    def test_script_run_denies_with_the_message(self):  # through the early-exit trigger list, as Claude Code runs it
        raw = json.dumps({"hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_input": {"command": "ls", "timeout": 620000}})
        out = subprocess.run([sys.executable, "-S", HOOK], input=raw.encode("utf-8"), capture_output=True, env=dict(os.environ, ALPHA_HOOK_LOG=LOG), timeout=30)
        r = json.loads(out.stdout)["hookSpecificOutput"]
        self.assertEqual((r["permissionDecision"], r["permissionDecisionReason"]), ("deny", "Дольше 2 мин — только run_in_background, иначе владелец ждёт молча."))


class PythonPass(unittest.TestCase):
    """В-339 / В-367: a pass over raw market data or a worker pool in Python is refused where it is written, a small script is not."""
    def hits(self, tool, **inp):
        return [h[0] for h in H.python_pass_pretool({"tool_name": tool, "tool_input": inp})]

    def test_passes_are_refused(self):
        head = "import numpy as np\n"
        for body in ("S = '/data/p42-tk599/tick-store'\n", "from multiprocessing import Pool\n", "import numba\n", "a = np.fromfile(f)\n",
                     "k = 'orderbook'\n", "z = 'BTCUSDT-aggTrades-2026-12-01.zip'\n", "g = np.load('grid.npy')\n"):
            self.assertEqual(self.hits("Write", file_path="C:\\x\\tools\\p42\\tk1\\scan.py", content=head + body), ["python-pass"], body)
            self.assertEqual(self.hits("Bash", command="ssh h 'cat > /data/x/scan.py <<\"E\"\n" + head + body + "E\npython /data/x/scan.py'"), ["python-pass"], body)
        self.assertEqual(self.hits("Bash", command="python -c 'import numba; print(1)'"), ["python-pass"])
        self.assertEqual(self.hits("Bash", command="python -c 'x=1; import numba'"), ["python-pass"])
        self.assertEqual(self.hits("Edit", file_path="/x/a.py", old_string="x", new_string="from multiprocessing import Pool"), ["python-pass"])

    def test_glue_text_and_rust_pass(self):
        table = "import pandas as pd\nprint(pd.read_csv('cells.tsv').usd.sum())\n"
        self.assertEqual(self.hits("Write", file_path="/x/a.py", content=table), [])
        self.assertEqual(self.hits("Write", file_path="/x/a.py", content="# Glue: starts the Rust binary on the store, computes nothing\nimport sys\nS = 'tick-store'\n"), [])
        self.assertEqual(self.hits("Write", file_path="/x/a.py", content="# Glue: driver\nimport sys\nS = 'tick-store'\n"), ["python-pass"])  # a reason of one word is no reason
        self.assertEqual(self.hits("Write", file_path="/x/src/wickentry/book.rs", content="use orderbook::x; // import tick-store"), [])
        self.assertEqual(self.hits("Write", file_path="/x/tools/tests/test_a.py", content="import numba"), [])
        self.assertEqual(self.hits("Write", file_path="/x/notes.md", content="import multiprocessing"), [])
        for cmd in ("ssh h 'alpha-wickentry retune run --store /data/p42-tk599/tick-store'", "grep -rn multiprocessing tools/p42/a.py", "git log -- tools/orderbook.py",
                    "python tools/kb.py find tick-store", "git commit -m \"$(cat <<'E'\nscan.py out\nfrom now on no tick-store in it\nimport of orderbook files dropped\nE\n)\"", "ssh h 'cat > /tmp/a.py <<E\n" + table + "E\npython /tmp/a.py'"):
            self.assertEqual(self.hits("Bash", command=cmd), [], cmd)

    def test_process_does_not_exit_early(self):  # the word list of the early exit holds the markers
        for tool, inp in (("Write", {"file_path": "/x/a.py", "content": "from multiprocessing import Pool\n"}), ("Bash", {"command": "python - <<'E'\nimport numba\nE"})):
            raw = json.dumps({"hook_event_name": "PreToolUse", "tool_name": tool, "tool_input": inp})
            out = subprocess.run([sys.executable, "-S", HOOK], input=raw.encode("utf-8"), capture_output=True, env=dict(os.environ, ALPHA_HOOK_LOG=LOG), timeout=30)
            self.assertEqual(json.loads(out.stdout)["hookSpecificOutput"]["permissionDecision"], "deny", tool)


class OutputCap(unittest.TestCase):
    """TK-1087: `bashOutputMaxChars` 11000 keeps only the head of a FAILED command's output (measured), so a foreground pytest / cargo /
    vps-check / land.sh must write to a file; `pytest -q <one file> | tail` and a background run are fine."""
    def ids(self, cmd, tool="Bash", **kw):
        inp = {"command": cmd}
        inp.update(kw.pop("inp", {}))
        return [h[0] for h in H.pretool_verdict({"tool_name": tool, "tool_input": inp, **kw}) if h[0] == "output-cap"]

    def test_refused_without_a_redirect_to_a_file(self):
        for c in ("pytest -n auto tools/tests/a.py tools/tests/b.py", "python -m pytest tools/tests/a.py", "pytest -q tools/tests/a.py",
                  "pytest -q tools/tests/a.py tools/tests/b.py | tail -20",  # two files: not the short form
                  "pytest tools/tests/a.py | tail -20",  # not quiet
                  "pytest -q tools/tests/a.py | head -20",  # not tail
                  "bash land.sh worktree-x TK-1", "./land.sh worktree-x", "bash land.sh --full worktree-x", "cd wt && bash tools/vps-check.sh wt test fill",
                  "CHECK_HOST=srv bash tools/vps-check.sh wt all", "cargo test --release", "timeout 600 pytest tools/tests/a.py tools/tests/b.py",
                  "pytest tools/tests/a.py tools/tests/b.py 2>&1", "pytest tools/tests/a.py tools/tests/b.py 2>/dev/null",
                  "pytest tools/tests/a.py tools/tests/b.py > /dev/null 2>&1", "pytest tools/tests/a.py tools/tests/b.py 2> err.log",
                  "(pytest tools/tests/a.py tools/tests/b.py) &"):
            self.assertEqual(self.ids(c), ["output-cap"], c)

    def test_passes_with_a_redirect_the_short_form_or_background(self):
        for c in ("pytest -n auto tools/tests/a.py tools/tests/b.py > f.log 2>&1; echo \"exit=$?\"; tail -n 30 f.log",
                  "python -m pytest tools/tests/a.py >> f.log 2>&1", "pytest tools/tests/a.py &> f.log; tail f.log",
                  "bash land.sh worktree-x TK-1 > l.log 2>&1; tail -n 30 l.log", "bash tools/vps-check.sh wt test fill 1> v.log; tail v.log",
                  "pytest -q tools/tests/a.py | tail -20", "python -m pytest -q -x tools/tests/a.py::T::test_x | tail -n 5",
                  "cd wt && pytest -qq tools/tests/a.py | tail", "(python -m pytest -n auto tools/tests/a.py tools/tests/b.py > f.log 2>&1) &"):
            self.assertEqual(self.ids(c), [], c)

    def test_text_commands_and_cheap_cargo_pass(self):  # a command that only NAMES the runner is not a run
        for c in ("bash land.sh --check worktree-x TK-1", "bash land.sh --full --check worktree-x", "bash land.sh --sweep", "bash land.sh --sweep --apply",
                  "bash land.sh --cleanup --apply --tag", "./land.sh --check worktree-x",  # TK-1087 v3: the short dry runs of land.sh need no redirect
                  "git commit -m 'run pytest and land.sh'", "cat land.sh | head -20", "grep -n pytest land.sh", "sed -n 1,20p tools/vps-check.sh",
                  "git diff -- land.sh", "cargo fmt --check", "cargo --version", "ls", "echo pytest", "ssh root@5.231.25.224 'cd /x && pytest -q a.py'"):
            self.assertEqual(self.ids(c), [], c)

    def test_background_run_is_allowed(self):
        self.assertEqual(self.ids("pytest -n auto tools/tests/a.py tools/tests/b.py", inp={"run_in_background": True}), [])
        self.assertEqual(self.ids("pytest -n auto tools/tests/a.py tools/tests/b.py", inp={"run_in_background": False}), ["output-cap"])

    def test_powershell_and_children_are_covered(self):
        self.assertEqual(self.ids("pytest tools/tests/a.py tools/tests/b.py", tool="PowerShell"), ["output-cap"])
        self.assertEqual(self.ids("pytest tools/tests/a.py tools/tests/b.py *> f.log", tool="PowerShell"), [])
        self.assertEqual(self.ids("pytest tools/tests/a.py tools/tests/b.py", agent_id="a1", agent_type="executor"), ["output-cap"])
        self.assertEqual(self.ids("pytest tools/tests/a.py", tool="Read"), [])

    def test_script_run_denies_with_one_line(self):  # through the early-exit trigger list, as Claude Code runs it
        def run(cmd):
            raw = json.dumps({"hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_input": {"command": cmd}})
            return subprocess.run([sys.executable, "-S", HOOK], input=raw.encode("utf-8"), capture_output=True, env=dict(os.environ, ALPHA_HOOK_LOG=LOG), timeout=30)
        r = json.loads(run("pytest tools/tests/a.py tools/tests/b.py").stdout)["hookSpecificOutput"]
        self.assertEqual(r["permissionDecision"], "deny")
        self.assertIn("must write to a file", r["permissionDecisionReason"])
        self.assertEqual(len(r["permissionDecisionReason"].strip().splitlines()), 1)
        self.assertEqual(run("pytest tools/tests/a.py tools/tests/b.py > f.log 2>&1; tail f.log").stdout, b"")
        self.assertEqual(run("ls").stdout, b"")  # the fast path stays


def put(path, text="x"):
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)


class OwnerOrder(unittest.TestCase):
    """TK-1022: an order word in the owner's message must end as a decision card or a «Не решение: …» line."""
    ORDER = "с этого момента без таблиц в ответах"

    def setUp(self):
        self.root = tempfile.mkdtemp()
        os.makedirs(os.path.join(self.root, "kb", "decision"))
        self.old_env = os.environ.get("CLAUDE_PROJECT_DIR")
        os.environ["CLAUDE_PROJECT_DIR"] = self.root
        self.old_dir = os.environ.get("ALPHA_ORDER_DIR")
        os.environ["ALPHA_ORDER_DIR"] = ORDER_DIR  # test_land.py / test_child_limit.py overwrite it at import (collection): the hook reads it per call
        for f in glob.glob(os.path.join(ORDER_DIR, "pending-order-*.json")):
            os.remove(f)

    def tearDown(self):
        if self.old_dir is None:
            os.environ.pop("ALPHA_ORDER_DIR", None)
        else:
            os.environ["ALPHA_ORDER_DIR"] = self.old_dir
        if self.old_env is None:
            os.environ.pop("CLAUDE_PROJECT_DIR", None)
        else:
            os.environ["CLAUDE_PROJECT_DIR"] = self.old_env

    def prompt(self, text, sid="s1"):
        H.on_prompt({"prompt": text, "session_id": sid})

    def stop(self, reply, sid="s1", first="что там?", **kw):
        p = transcript(user(first), assistant(reply))
        return H.on_stop(dict({"transcript_path": p, "session_id": sid}, **kw))

    def pending(self):
        out = {}
        for f in glob.glob(os.path.join(ORDER_DIR, "pending-order-*.json")):
            with open(f, encoding="utf-8") as fh:
                st = json.load(fh)
            out[st["session"]] = st
        return out

    def test_hits(self):
        for t in ("впредь без таблиц", "Никогда не запускай arb-live", "отныне отчёт короче", "запрещаю трогать коллектор",
                  "с этого момента сайт не нужен", "выключаем арбитраж", "включаем лайт по умолчанию", "больше не пиши так",
                  "новое правило: ответ в 5 строк", "правило такое — число первым", "нужно ласт мант всегда держать в базе"):
            self.assertTrue(H.order_hit(t), t)

    def test_no_hits(self):
        for t in ("ты всегда так делаешь?", "почему никогда не работало", "как всегда зафреймил данные", "ты всё правильно понял",
                  "а что за правило такое что за сетап", "в «всегда» нет смысла", "если токены уйдут и больше не будут тратиться",
                  "условие что свеча никогда не назад", "ты говоришь выключаем торги ночью", "всегда ли так?", "привет", "",
                  "| a | b |\n|---|---|\nпо умолчанию 5", "Stop hook feedback:\nвсегда", "<task-notification>всегда</task-notification>"):
            self.assertIsNone(H.order_hit(t), t)
        self.assertIsNone(H.order_hit("впредь " + "слово " * 600))  # pasted material

    def test_prompt_remembers_order_only_for_the_owner(self):
        self.prompt("привет")
        self.prompt("<task-notification>впредь так</task-notification>")
        self.assertEqual(self.pending(), {})
        self.prompt(self.ORDER)
        st = self.pending()["s1"]
        self.assertEqual(st["quote"], self.ORDER)
        self.assertTrue(st["time"] and st["t"] > 0)
        self.assertIsNone(H.on_prompt({"prompt": self.ORDER}))  # no session id: nothing to key the state on
        self.assertEqual(list(self.pending()), ["s1"])

    def test_first_unmet_order_keeps_its_time(self):
        self.prompt(self.ORDER)
        t0 = self.pending()["s1"]["t"]
        self.prompt("впредь числа в долларах")
        self.assertEqual((self.pending()["s1"]["t"], self.pending()["s1"]["quote"]), (t0, "впредь числа в долларах"))

    def test_stop_blocks_until_card_or_escape(self):
        self.prompt(self.ORDER)
        r = self.stop("Принято.")
        self.assertEqual((r["decision"], r["reason"]), ("block", H.SHOWN_NOTE + "\n" + H.ORDER_BLOCK))  # TK-1098: a Stop refusal of shown text says so
        self.assertIn("Приказ владельца не записан", r["reason"])
        self.assertIn("owner-order", open(LOG, encoding="utf-8").read())
        self.assertIn("s1", self.pending())  # still pending: the next turn blocks again
        self.assertIsNone(self.stop("Принято.", stop_hook_active=True))  # one block per stop chain, never a loop
        self.assertIn("s1", self.pending())

    def test_escape_line_clears(self):
        self.prompt(self.ORDER)
        self.assertIsNone(self.stop("Принято.\nНе решение: разовая просьба по формату"))
        self.assertEqual(self.pending(), {})
        self.prompt(self.ORDER)
        self.assertEqual(self.stop("Не решение:").get("decision"), "block")  # an empty reason is no escape

    def test_escape_line_in_the_message_sent_through_the_tool_clears(self):
        send = {"type": "assistant", "message": {"content": [{"type": "tool_use", "id": "s1", "name": "mcp__t3-code__send_to_user",
                                                                "input": {"message": "Принял, формат другой.\nНе решение: разовая просьба по формату"}}]}}
        done = {"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "s1", "content": "sent"}]}}
        self.prompt(self.ORDER)
        p = transcript(user("что там?"), send, done, assistant("Принято."))
        self.assertIsNone(H.on_stop({"transcript_path": p, "session_id": "s1", "last_assistant_message": "Принято."}))  # the marker is not repeated in the closing
        self.assertEqual(self.pending(), {})
        self.prompt(self.ORDER)  # a denied call delivered nothing: the marker does not count
        done["message"]["content"][0]["is_error"] = True
        p = transcript(user("что там?"), send, done, assistant("Принято."))
        self.assertEqual(H.on_stop({"transcript_path": p, "session_id": "s1", "last_assistant_message": "Принято."}).get("decision"), "block")

    def test_card_clears(self):
        self.prompt(self.ORDER)
        time.sleep(0.05)
        put(os.path.join(self.root, "kb", "decision", "В-999.md"))
        self.assertIsNone(self.stop("Записал."))
        self.assertEqual(self.pending(), {})

    def test_card_older_than_the_order_does_not_count(self):
        put(os.path.join(self.root, "kb", "decision", "В-998.md"))
        time.sleep(0.05)
        self.prompt(self.ORDER)
        self.assertEqual(self.stop("Принято.")["decision"], "block")

    def test_changed_card_in_a_worktree_counts(self):
        self.prompt(self.ORDER)
        time.sleep(0.05)
        wt = os.path.join(self.root, ".claude", "worktrees", "agent-1", "kb", "decision")
        os.makedirs(wt)
        put(os.path.join(wt, "В-997.md"))
        self.assertIsNone(self.stop("Записал."))

    def test_satisfied_on_the_retry_after_a_block(self):
        self.prompt(self.ORDER)
        self.assertEqual(self.stop("Принято.")["decision"], "block")
        time.sleep(0.05)
        put(os.path.join(self.root, "kb", "decision", "В-996.md"))
        self.assertIsNone(self.stop("Записал.", stop_hook_active=True))
        self.assertEqual(self.pending(), {})

    def test_other_session_and_no_pending_pass(self):
        self.assertIsNone(self.stop("Принято."))
        self.prompt(self.ORDER, sid="other")
        self.assertIsNone(self.stop("Принято.", sid="s1"))
        self.assertEqual(self.stop("Принято.", sid="other")["decision"], "block")

    def test_reason_joins_the_other_stop_rules(self):
        self.prompt(self.ORDER)
        r = self.stop("3 bps\n" + "\n".join(f"строка {i}" for i in range(12)))
        self.assertIn("bps", r["reason"])  # a block carries every hit in one message
        self.assertIn("Приказ владельца не записан", r["reason"])

    def test_old_orders_expire_and_a_broken_file_fails_open(self):
        old = os.path.join(ORDER_DIR, "pending-order-old.json")
        put(old, json.dumps({"session": "old", "quote": "x", "time": "t", "t": time.time() - 4 * 86400}))
        os.utime(old, (time.time() - 4 * 86400, time.time() - 4 * 86400))
        self.prompt(self.ORDER, sid="s2")
        self.assertEqual(list(self.pending()), ["s2"])  # the other session's file, older than 3 days, is gone
        put(os.path.join(ORDER_DIR, "pending-order-s1.json"), "{not json")
        self.assertIsNone(self.stop("Принято."))
        self.prompt(self.ORDER)  # overwrites the broken file
        self.assertIn("s1", self.pending())
        put(os.path.join(ORDER_DIR, "pending-order-s3.json"), json.dumps({"session": "s3", "quote": "x", "time": "t", "t": time.time() - 4 * 86400}))
        self.assertIsNone(self.stop("Принято.", sid="s3"))  # an expired order never blocks
        self.assertNotIn("s3", self.pending())

    def test_state_is_one_file_per_session(self):
        self.prompt(self.ORDER, sid="a/b:1")
        self.prompt("впредь числа в долларах", sid="s2")
        names = sorted(os.path.basename(f) for f in glob.glob(os.path.join(ORDER_DIR, "pending-order-*.json")))
        self.assertEqual(names, ["pending-order-a_b_1.json", "pending-order-s2.json"])
        self.assertEqual(self.stop("Принято.", sid="a/b:1")["decision"], "block")
        card = os.path.join(self.root, "kb", "decision", "В-995.md")
        put(card)
        # a file's mtime comes from the kernel's coarse clock (a tick of 4-10 ms), `t` of the order from time.time(): in a warm worker (xdist, srv) the card written
        # right after the prompt has an mtime BEFORE `t` and does not count (3 of 6 xdist runs failed on srv before this line, 0 of 10 after). The card is dated explicitly, no sleep.
        os.utime(card, (time.time() + 60, time.time() + 60))
        self.assertIsNone(self.stop("Записал.", sid="a/b:1"))  # satisfied: only its own file goes
        self.assertEqual(list(self.pending()), ["s2"])

    def make_repo(self):
        """A fake repo layout: main checkout with .git dir and two registered worktrees; the coordinator's own tree (grouper)
        is a worktree outside the repo dir. Returns (main, grouper, child, fresh); every .git file is 1 h old except
        `fresh` (created now)."""
        base = tempfile.mkdtemp()
        main, grouper, child, fresh = (os.path.join(base, n) for n in ("main", "grouper", "child", "fresh"))
        old = time.time() - 3600
        for r in (main, grouper, child, fresh):
            os.makedirs(os.path.join(r, "kb", "decision"))
            put(os.path.join(r, "kb", "decision", "В-1.md"))  # the checkout wrote it
            os.utime(os.path.join(r, "kb", "decision", "В-1.md"), (old, old))
        os.makedirs(os.path.join(main, ".git"))
        for name, r in (("grouper", grouper), ("child", child), ("fresh", fresh)):
            os.makedirs(os.path.join(main, ".git", "worktrees", name))
            put(os.path.join(main, ".git", "worktrees", name, "gitdir"), os.path.join(r, ".git").replace("\\", "/") + "\n")
            put(os.path.join(r, ".git"), "gitdir: " + os.path.join(main, ".git", "worktrees", name).replace("\\", "/") + "\n")
            if r is not fresh:
                os.utime(os.path.join(r, ".git"), (old, old))
        os.environ["CLAUDE_PROJECT_DIR"] = grouper
        return main, grouper, child, fresh

    def test_card_in_the_main_checkout_or_a_child_worktree_satisfies(self):
        for where in (0, 1):
            main, grouper, child, fresh = self.make_repo()
            self.prompt(self.ORDER)
            time.sleep(0.05)
            self.assertEqual(self.stop("Принято.")["decision"], "block")  # no card anywhere yet: the old cards do not count
            put(os.path.join((main, child)[where], "kb", "decision", "В-994.md"))
            self.assertIsNone(self.stop("Записал.", stop_hook_active=True), where)
            self.assertEqual(self.pending(), {}, where)

    def test_fresh_worktree_checkout_is_not_a_decision(self):
        main, grouper, child, fresh = self.make_repo()
        self.prompt(self.ORDER)
        time.sleep(0.05)
        put(os.path.join(fresh, "kb", "decision", "В-1.md"))  # the checkout of a worktree created after the order rewrites every card
        put(os.path.join(fresh, "kb", "decision", "В-2.md"))
        self.assertEqual(self.stop("Запустил исполнителя.")["decision"], "block")
        os.utime(os.path.join(fresh, ".git"), (time.time() - 3600, time.time() - 3600))  # the same files, a worktree an hour old
        self.assertIsNone(self.stop("Записал.", stop_hook_active=True))

    def test_stale_worktree_registration_is_skipped(self):
        main, grouper, child, fresh = self.make_repo()
        import shutil
        shutil.rmtree(child)  # a removed worktree still registered in .git/worktrees
        self.prompt(self.ORDER)
        self.assertEqual(self.stop("Принято.")["decision"], "block")

    @pytest.mark.timing  # TK-1093: out of the landing set (see test_wall_time_per_call)
    def test_wall_time(self):  # reported in the card: the hook runs every turn
        env = dict(os.environ, ALPHA_ORDER_DIR=ORDER_DIR)
        ev = json.dumps({"hook_event_name": "UserPromptSubmit", "session_id": "s1", "prompt": "привет, как дела по задаче"})
        t0 = time.time()
        for _ in range(5):
            subprocess.run([sys.executable, "-S", HOOK], input=ev.encode("utf-8"), capture_output=True, env=env, timeout=30)
        print("UserPromptSubmit wall time: %d ms per call" % ((time.time() - t0) / 5 * 1000))
        self.assertLess((time.time() - t0) / 5, 1.0)


class CardGate(unittest.TestCase):
    """tools/kb.py precommit: a task card that becomes done (preferences 6, 35, 45, 48; В-263)."""
    import kb as _kb

    FULL = ("---\nid: TK-1\ntype: task\nstatus: done\ntitle: t\ndate: 2026-12-11\nlinks: []\nsupersedes: []\n---\n"
            "Algorithm: variants — a, b; measurement — c; chosen — a because d.\n\n## State\nok\n\n## Weak points\n- x\n\n## Development\n- y\n")  # kb-pack: a done card also ends with development paths (RULEBOOK §4)

    # the run-card shape of kb-pack (RULEBOOK §2 / §5): data sheet, without top 3, monthly rows, robustness, deposit; this test class is about the key metrics
    SHAPE = "\n## Data\nsheet\nwithout top 3: 1\n2026-01 1 %\n2026-02 2 %\n2026-03 3 %\n## Robustness\nok, deposit 100\n"

    def gaps(self, text, was_done=False):
        return self._kb.card_gaps(text, was_done)

    def test_done_card_without_algorithm_or_weak_points(self):
        g = self.gaps(self.FULL.replace("Algorithm: variants", "Note: variants").replace("## Weak points", "## Next"))
        self.assertEqual(len(g), 2)
        self.assertEqual(self.gaps(self.FULL), [])

    def test_infra_card_escape_and_not_new_done(self):
        self.assertEqual(self.gaps(self.FULL.replace("variants — a, b; measurement — c; chosen — a because d.", "n/a — infra only")), [])
        self.assertEqual(self.gaps(self.FULL.replace("## Weak points", "## Next"), was_done=True), [])  # done before: not touched
        self.assertEqual(self.gaps(self.FULL.replace("status: done", "status: running").replace("Algorithm", "Note")), [])

    def test_run_card_needs_key_metrics(self):
        g = self.gaps(self.FULL + self.SHAPE + "Σ +120 $, Sharpe 2,1.\n")
        self.assertEqual(len(g), 1)
        self.assertIn("перехай", g[0])
        ok = "Σ +120 $, Sharpe 2,1, re-high 15 days, drawdown 40 $ (8 %), win rate 62 %, stops 3 · -90 $, small minuses 40 · -50 $.\n"
        self.assertEqual(self.gaps(self.FULL + self.SHAPE + ok), [])
        self.assertEqual(self.gaps(self.FULL + "Σ quoted from another run.\nMetrics: n/a — no run in this card\n"), [])

    def test_precommit_in_a_git_repo(self):
        with tempfile.TemporaryDirectory() as tmp:
            run = lambda *a: subprocess.run(["git", "-C", tmp] + list(a), capture_output=True, check=True)
            run("init", "-q")
            run("config", "user.email", "t@t")
            run("config", "user.name", "t")
            os.makedirs(os.path.join(tmp, "kb", "task"))
            open(os.path.join(tmp, "kb", "kb.toml"), "w", encoding="utf-8").write('title = "T"\n[check]\norphans = "off"\n')
            card = os.path.join(tmp, "kb", "task", "TK-1.md")
            open(card, "w", encoding="utf-8", newline="\n").write(self.FULL.replace("Algorithm: variants", "Note: variants"))
            run("add", "kb")
            self.assertEqual(self._kb.main(["--kb", os.path.join(tmp, "kb"), "precommit"]), 1)
            open(card, "w", encoding="utf-8", newline="\n").write(self.FULL)
            run("add", "kb")
            self.assertEqual(self._kb.main(["--kb", os.path.join(tmp, "kb"), "precommit"]), 0)




class AuditBites(unittest.TestCase):
    """Live e2e + critic audit (13.12): English go-questions, every hit in one block, ids only for the owner, a checklist only for research
    results, a zoned block log, the T3 spawn tools under the brief gate."""
    def test_english_go_questions_blocked(self):
        for q in ("Launching?", "Shall I proceed?", "Want me to run the full pass on Sofia?", "Should I go ahead?", "Ready to launch?"):
            self.assertIn("запусти", H.go_verdict("Done.\n" + q), q)
        self.assertIsNone(H.go_verdict("Want me to run?\nOwner decision: money"))
        self.assertIsNone(H.go_verdict("The service is launching. I proceed with the plan."))

    def test_stop_reports_every_hit_in_one_message(self):
        text = "TK-5 готов, запас 3 bps.\n" + "\n".join(f"строка {i}" for i in range(7)) + "\nЗапускать?"
        r = H.on_stop({"transcript_path": transcript(user("что там?"), assistant(text)), "session_id": "ah1"})["reason"]
        for k in ("запусти", "номеров", "bps"):
            self.assertIn(k, r)
        self.assertEqual(len(r.splitlines()), 4)  # the «уже показан — не повторяй» line (TK-1098) + one line per hit

    def test_bare_id_only_in_owner_facing_text(self):
        self.assertEqual([h[0] for h in H.style_verdict("TK-5 готов, отчёт в карточке.", False)], ["bare-id"])
        self.assertEqual(H.style_verdict("Brief for the executor of TK-5: read kb/task/TK-5.md, then B-12.", False), [])
        self.assertEqual(H.style_verdict("Готово, карточка `kb/task/TK-5.md`.", False), [])

    NOTE = "<task-notification>\n<summary>%s</summary>\n<result>%s</result>\n</task-notification>"

    def test_no_checklist_is_injected_for_any_child_result(self):  # before: 20+ lines of reminder per result (measured, see the commit)
        self.assertIsNone(H.on_prompt({"prompt": self.NOTE % ('Agent "Critic" finished', "Sharpe 1.2, win rate 51 %, 8 stops")}))
        self.assertIsNone(H.on_prompt({"prompt": self.NOTE % ('Agent "Fix hook" finished', "Tests 132 pass, branch x @ abc")}))
        self.assertFalse(hasattr(H, "event_check"))

    def test_local_cargo_refused_remote_and_text_pass(self):
        for cmd in ("cargo build --release", "cd /c/x && cargo test -p a", "cargo +nightly bench", "time cargo clippy -- -D warnings",
                    "cargo.exe run", "cargo check", "FOO=1 cargo nextest run"):
            self.assertEqual([h[0] for h in H.shell_verdict(cmd)], ["local-cargo"], cmd)
        for cmd in ("ssh root@13.140.29.171 'cd /srv/alpha && cargo build --release'", "bash tools/vps-check.sh /c/alpha all", "cargo fmt --check",
                    "cargo --version", "git commit -m 'cargo build is for Sofia'", "echo cargo test", "grep -rn 'cargo build' docs/"):
            self.assertEqual(H.shell_verdict(cmd), [], cmd)

    def test_local_cargo_message_names_the_ci_gate_not_vps_check(self):  # В-355: the gate is GitHub CI of the pushed branch
        msg = H.shell_verdict("cargo test --release")[0][1]
        self.assertIn("gh run list --branch", msg)
        self.assertNotIn("vps-check", msg)
        self.assertNotIn("Sofia", msg)

    def test_block_log_has_the_zone(self):
        self.assertRegex(H.stamp(), r"^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d[+-]\d\d:\d\d$")

    def test_t3_spawn_tools_get_the_brief_gate(self):
        ok = "«сделай хуки»\nType: edit\nSplit: none — 1 part, one file\nSpeed: n/a — x"
        t = "mcp__t3-code__"
        self.assertEqual(H.pretool_verdict({"tool_name": t + "delegate_task", "tool_input": {"task": "Child: executor\n" + ok, "role": "implementation", "isolation": "worktree", "target": {"options": {"effort": "high"}}}}), [])  # TK-1120
        ids = lambda d: sorted(h[0] for h in H.pretool_verdict(d))
        self.assertEqual(ids({"tool_name": t + "delegate_task", "tool_input": {"task": "do it", "role": "implementation"}}),
                         ["spawn-child", "spawn-quote", "spawn-speed", "spawn-split", "spawn-type"])
        self.assertEqual(ids({"tool_name": t + "delegate_task", "tool_input": {"task": "Child: critic\nOwner words: n/a — tooling", "role": "review"}}), [])
        self.assertEqual(ids({"tool_name": t + "delegate_task", "tool_input": {"task": "Owner words: n/a — tooling", "role": "review"}}), ["spawn-child"])
        self.assertEqual(ids({"tool_name": t + "t3_thread_launch", "tool_input": {"title": "x", "message": "Role: executor. go"}}),
                         ["spawn-quote", "spawn-speed", "spawn-split", "spawn-type"])
        self.assertEqual(ids({"tool_name": t + "t3_thread_launch", "tool_input": {"title": "idle"}}), [])
        self.assertEqual(ids({"tool_name": t + "create_threads", "tool_input": {"threads": [{"prompt": ok}, {"prompt": "no quote"}]}}), ["spawn-quote"])
        self.assertEqual(ids({"tool_name": t + "t3_thread_read", "tool_input": {"threadId": "x"}}), [])

    def test_matcher_covers_the_t3_spawn_tools(self):
        with open(os.path.join(os.path.dirname(HOOK), "..", "settings.json"), encoding="utf-8") as f:
            pre = json.load(f)["hooks"]["PreToolUse"]
        m = [g["matcher"] for g in pre if "alpha_hooks" in g["hooks"][0]["command"]][0]
        for tool in ("mcp__t3-code__delegate_task", "mcp__t3-code__t3_thread_launch", "mcp__t3-code__create_threads", "Agent", "Bash"):
            self.assertRegex(tool, m)
        self.assertNotRegex("mcp__t3-code__t3_thread_read", m)

    def test_promise_ban_is_a_check_for_the_coordinator(self):  # В-307: a verbal promise of future behaviour is returned, a normal report passes
        self.assertEqual([h[0] for h in H.style_verdict("Да: 5 из 5.\nВпредь буду проверять.", False)], ["promise"])
        self.assertEqual([h[0] for h in H.style_verdict("Да: 5 из 5.\nЗапомню это.", False)], ["promise"])
        self.assertEqual(H.style_verdict("Да: 5 из 5.\nБуду ждать результата прогона.", False), [])
        self.assertEqual(H.style_verdict("Да: 5 из 5.\nПравило: «впредь так не делать».", False), [])

    def test_agree_opener_is_the_enforced_rule(self):  # the owner's rule: first line yes / no / partly + the number, never «согласен»
        self.assertEqual([h[0] for h in H.style_verdict("Согласен: 5 из 5.", False)], [])  # a number in the line passes
        self.assertEqual([h[0] for h in H.style_verdict("Согласен, делаем.", False)], ["agree-opener"])
        self.assertEqual(H.style_verdict("Да: 5 из 5.", False), [])
        self.assertEqual(H.style_verdict("Частично: 3 из 5.", False), [])


class LexiconPack(unittest.TestCase):
    """Rows 1 9 13 14 15 67 68 of the text-only inventory. Replayed over the newest 50 alpha transcripts (2 352 Russian replies) before
    enabling: /clear and hashes are hard, the rest (false positives measured) are counted in the block log only, nothing is injected."""
    def stop(self, reply, owner="что там?", sid="lx"):
        return H.on_stop({"transcript_path": transcript(user(owner), assistant(reply)), "session_id": sid})

    def test_clear_blocked_hard_negation_in_quotes_passes(self):
        self.assertIn("/clear", self.stop("Контекст на пределе. Сделай /clear, продолжу с журнала.")["reason"])
        self.assertIsNone(self.stop("Готово: 3 файла."))
        self.assertIsNone(self.stop("Готово: 3 файла, владельца не прошу «/clear»."))
        self.assertIsNone(self.stop("Готово: путь `/clear/x`, 3 файла."))

    def test_the_clear_line_of_the_context_limit_passes_only_as_that_line(self):  # В-327
        self.assertIsNone(self.stop("Контекст 265k: передача записана, можно /clear"))
        self.assertIsNone(self.stop("Готово: 3 файла.\nКонтекст 265k: передача записана, можно /clear"))
        self.assertIn("/clear", self.stop("Контекст на пределе, сделай /clear")["reason"])  # any other ask stays refused
        lx = H.W.lexicon()
        self.assertEqual(lx.owner_checks("Контекст 265k: передача записана, можно /clear"), [("ask-clear", lx.owner_checks("x /clear")[0][1])])  # a child report / default: still refused

    def test_hash_blocked_hard_ids_and_quoted_pass(self):
        self.assertIn("хэш", self.stop("Влито в master (3931aa52), 3 файла.")["reason"])
        self.assertIn("хэш", self.stop("Коммит cb82c1f, 3 файла.")["reason"])
        self.assertIsNone(self.stop("Влито в master `3931aa52`, 3 файла."))
        self.assertIsNone(self.stop("Влито, 20261213 и deadbeef, 3 файла."))  # digits only / letters only are not a hash

    def test_average_word_blocked_hard_parts_and_quoted_pass(self):
        self.assertIn("в среднем", self.stop("В среднем +3,2 % в месяц, 3 файла.")["reason"])
        self.assertIn("в среднем", self.stop("Средний месяц +3 %, 3 файла.")["reason"])
        self.assertIsNone(self.stop("По месяцам: 8 из 16 ≥ +3 %, 3 файла."))
        self.assertIsNone(self.stop("Владелец: «в среднем» не писать, 3 файла."))
        self.assertIn("в среднем", self.stop("Усреднённый месяц +3 %, 3 файла.")["reason"])
        self.assertIn("в среднем", self.stop("Усреднённо +3 % в месяц, 3 файла.")["reason"])
        self.assertIn("в среднем", self.stop("Речь о среднем значении +3 %, 3 файла.")["reason"])
        self.assertIn("в среднем", self.stop("Средне за месяц +3 %, 3 файла.")["reason"])
        self.assertIsNone(self.stop("Средняя линия канала выше, 3 файла."))
        self.assertIsNone(self.stop("Среднесрочный план готов, 3 файла."))
        self.assertIsNone(self.stop("Посредник ответил, 3 файла."))
        self.assertIsNone(self.stop("Средство найдено, 3 файла."))
        self.assertIn("в среднем", self.stop("Усреднённый результат +3 %, 3 файла.")["reason"])
        self.assertIn("в среднем", self.stop("Average +3 % в месяц, 3 файла.")["reason"])
        self.assertIsNone(self.stop("Скользящая средняя 20 периодов, 3 файла."))
        self.assertIsNone(self.stop("Средняя скользящая выше цены, 3 файла."))
        self.assertIsNone(self.stop("Усреднение позиции закрыто, 3 файла."))
        self.assertIsNone(self.stop("Усреднить вход не будем, 3 файла."))
        self.assertIsNone(self.stop("Усреднять вход нельзя, 3 файла."))
        self.assertIsNone(self.stop("Average True Range вырос, 3 файла."))
        self.assertIsNone(self.stop("Moving average пересечена, 3 файла."))

    def test_soft_rows_are_logged_never_injected_nor_blocked(self):
        open(LOG, "w").close() if os.path.exists(LOG) else None
        for reply in ("Победитель найден: вариант B, 3 файла.", "Критик говорит, что линия работает: 3 файла.", "Нужна аренда сервера, 3 файла."):
            self.assertIsNone(self.stop(reply, sid="sf"))
        self.assertIsNone(H.on_prompt({"prompt": "дальше", "session_id": "sf"}))
        with open(LOG, encoding="utf-8") as f:
            rows = [json.loads(x) for x in f if x.strip()]
        soft = {r["hook"] for r in rows if r.get("mode") == "soft"}
        self.assertTrue({"dead-end", "critic-says", "rent"} <= soft, soft)
        self.assertIsNone(self.stop("Аренду не берём, 3 файла."))  # a refusal is not a proposal

    def test_first_line_is_a_soft_row_with_the_yes_no_gate(self):
        lx = H.lexicon()
        ids = lambda reply, owner: [h[0] for h in lx.coordinator_checks(reply, owner)]
        self.assertEqual(ids("Закоммичено и запушено.", "коммит сделал?"), ["first-line"])
        self.assertEqual(ids("Да: 2 коммита.", "коммит сделал?"), [])
        self.assertEqual(ids("Закоммичено и запушено.", "почему так долго?"), [])  # a why-question has no yes / no line
        self.assertEqual(ids("Закоммичено и запушено.", "<task-notification>done</task-notification>"), [])
        self.assertEqual(ids("Закоммичено. Нужна ли ветка?", "коммит сделал?"), [])  # a question to him
        self.assertIn("first-line", lx.SOFT)

    def test_said_quote_must_be_verbatim_from_the_owner(self):
        lx = H.lexicon()
        own = ["давай сначала оптимизацию, потом настройку"]
        self.assertIsNone(lx.said_hit("Ты сказал «сначала оптимизацию», делаю.", own))
        self.assertIsNone(lx.said_hit("Как ты просил: «сначала … потом настройку».", own))
        self.assertIn("не найдена", lx.said_hit("Ты сказал «удалить всё», делаю.", own))
        self.assertIn("дословно", lx.said_hit("Сделал, как ты сказал.", own))
        self.assertIsNone(lx.said_hit("Сделал, 3 файла.", own))

    def test_children_are_blocked_hard_on_dead_end_and_clear(self):
        for text in ("DONE: dead end, no money.", "DONE: the winner is B.", "DONE. Ask the owner for /clear."):
            r = H.on_subagent_stop({"agent_type": "executor", "last_assistant_message": text})
            self.assertEqual(r["decision"], "block", text)
        self.assertIsNone(H.on_subagent_stop({"agent_type": "executor", "last_assistant_message": "DONE: 3 files, branch x @ abc1234\nPre-check: pytest 3 passed\nWall: 2 s"}))
        self.assertIsNone(H.on_subagent_stop({"agent_type": "reader", "last_assistant_message": "Cell L-294: winner +216 $"}))  # a reader quotes the sources


def spawn_inp(kind, desc, prompt, **kw):
    return dict({"subagent_type": kind, "description": desc, "prompt": prompt, "effort": "high"}, **kw)  # TK-1063: effort high unless a test says otherwise


class SpawnPack(unittest.TestCase):
    """Rows 3 17 31-33 79 80 125: replayed over the 345 spawns since 06.12 (see the commit message for the counts)."""
    T = "исп · TK-1 · a · v1"
    BASE = "Split: none — 1 part, one file\nOwner: «ну вот»"  # + a Type / Speed line per test

    def ids(self, **kw):
        return [h[0] for h in H.spawn_verdict(spawn_inp(**kw))]

    def test_role_must_be_an_agent_file(self):
        self.assertEqual(self.ids(kind="general-purpose", desc="x", prompt="y"), ["spawn-role"])
        self.assertEqual(self.ids(kind=None, desc="x", prompt="y"), ["spawn-role"])
        for k in ("reader", "light", "Explore", "claude-code-guide"):
            self.assertEqual(self.ids(kind=k, desc="x", prompt="y"), [], k)

    EDIT = BASE + "\nType: edit\nSpeed: n/a — one file"
    RUN = BASE + "\nType: run\nDrops: none\nThesis: x\nSpeed: base 40 s full pass (measured); lever: parallel jobs"  # TK-1098: a run brief carries a measured base

    def test_effort_high_never_above(self):
        for brief in (self.EDIT, self.RUN, self.EDIT + "\nFiles: src/breakout/tick/mod.rs"):  # В-357: high for every brief, computing code too
            self.assertNotIn("spawn-effort", self.ids(kind="executor", desc=self.T, prompt=brief, effort="high"))
            self.assertNotIn("spawn-effort", self.ids(kind="executor", desc=self.T, prompt=brief, effort=None))  # frontmatter high
            for e in ("xhigh", "max"):
                self.assertIn("spawn-effort", self.ids(kind="executor", desc=self.T, prompt=brief, effort=e), e)

    def test_run_brief_needs_critic_fee_window(self):
        run = self.RUN + "\nrun it strictly."
        self.assertEqual(self.ids(kind="executor", desc=self.T, prompt=run, effort=None), ["spawn-critic", "spawn-fee", "spawn-window"])
        rev = os.path.join(tempfile.mkdtemp(), "tk1-critic.md")
        with open(rev, "w", encoding="utf-8") as f:
            f.write("PASS on the protocol")
        ok = run + f"\nCritic: {rev}\nFee: 3 bps taker\nWindow: 2025-06-28 → end of data"
        self.assertEqual(self.ids(kind="executor", desc=self.T, prompt=ok, effort=None), [])
        with open(rev, "w", encoding="utf-8") as f:
            f.write("FIX: the window is wrong")
        self.assertIn("spawn-critic", self.ids(kind="executor", desc=self.T, prompt=ok, effort=None))
        na = run + "\nCritic: n/a — rerun of frozen P-42\nFee: x\nWindow: 2025-09-01 → end. Reason: the feed starts then"
        self.assertEqual(self.ids(kind="executor", desc=self.T, prompt=na, effort=None), [])
        short = na.replace(" Reason: the feed starts then", "")
        self.assertIn("spawn-window", self.ids(kind="executor", desc=self.T, prompt=short, effort=None))
        code = self.EDIT + "\nrun it strictly."  # the registered-run checks are inside a Type: run brief only
        self.assertEqual(self.ids(kind="executor", desc=self.T, prompt=code, effort="high"), [])

    def test_no_deadline_rule(self):  # TK-1067: nothing read DEADLINE (no timeout, no report check) - the line is neither required nor checked
        self.assertEqual(self.ids(kind="executor", desc=self.T, prompt=self.EDIT), [])
        self.assertEqual(self.ids(kind="executor", desc=self.T, prompt="DEADLINE soon\n" + self.EDIT), [])

    def test_brief_is_pointers_not_a_paste(self):
        self.assertIn("spawn-paste", self.ids(kind="verifier", desc="пров · TK-1 · a · v1", prompt="«да» " + "x" * 12_001))
        self.assertIn("spawn-paste", self.ids(kind="verifier", desc="пров · TK-1 · a · v1", prompt="«да» THE MAIN ORDER (В-277) ..."))
        self.assertEqual(self.ids(kind="verifier", desc="пров · TK-1 · a · v1", prompt="«да» " + "x" * 11_000), [])

    def test_third_version_needs_a_replan(self):
        t3 = "исп · TK-1 · a · v3"
        self.assertEqual(self.ids(kind="executor", desc=t3, prompt=self.EDIT), ["spawn-replan"])
        self.assertEqual(self.ids(kind="executor", desc=t3, prompt=self.EDIT + "\nReplan: the cell grid was wrong"), [])
        self.assertEqual(self.ids(kind="executor", desc="исп · TK-1 · a · v2", prompt=self.EDIT), [])

    def test_a_child_cannot_start_children(self):
        d = {"tool_name": "mcp__t3-code__delegate_task", "tool_input": {"task": "x", "role": "review"}, "agent_id": "a1", "agent_type": "executor"}
        self.assertEqual([h[0] for h in H.pretool_verdict(d)], ["child-spawn"])
        d.pop("agent_id")  # a coordinator started with --agent has agent_type but no agent_id
        self.assertNotIn("child-spawn", [h[0] for h in H.pretool_verdict(d)])

    def test_agent_files_forbid_the_t3_tools(self):
        for f in glob.glob(os.path.join(os.path.dirname(HOOK), "..", "agents", "*.md")):
            with open(f, encoding="utf-8") as fh:
                head = fh.read().split("---")[1]
            if re.search(r"^tools:", head, re.M):  # an allow-list (reader): the T3 tools are not on it
                self.assertNotIn("mcp__t3-code", head, f)
            else:
                self.assertRegex(head, r"disallowedTools:[^\n]*mcp__t3-code\b", f)


class IdleFixes(unittest.TestCase):
    """The alpha hook carries the same two idle fixes as the portable one (tested in depth in test_workflow_hooks.py)."""
    EV = ('<task-notification>\n<task-id>a111</task-id>\n<status>completed</status>\n<summary>Agent "исп · drop-orca · v1" finished</summary>\n'
          '<result>Done.\nBranch x @ `83469a2b0`.\nPre-check: pytest 5 passed</result>\n</task-notification>')

    def stop(self, *turn, sid="idle"):
        p = transcript(user("сделай"), assistant("Запускаю."), user(self.EV), *turn, assistant("Итог: принято."))
        return H.on_stop({"transcript_path": p, "session_id": sid, "last_assistant_message": "Итог: принято."})

    def test_report_with_a_sha_waits_for_a_verifier_no_more(self):
        self.assertIn("запусти проверяющего сейчас", self.stop(sid="i1")["reason"])
        v = {"type": "assistant", "message": {"content": [{"type": "tool_use", "id": "t", "name": "Agent",
             "input": {"subagent_type": "verifier", "description": "пров · drop-orca · v1", "prompt": "x"}}]}}
        self.assertIsNone(self.stop(v, sid="i2"))

    def test_executor_report_with_a_sha_needs_the_precheck_line(self):
        r, rows = logged(H.on_subagent_stop, {"agent_type": "executor", "last_assistant_message": "DONE\nbranch x @ abc1234\nWall: 2 s"})
        self.assertEqual((r, rows), (None, [("child-precheck", "count")]))  # counted, the report passes (В-314)
        self.assertIsNone(H.on_subagent_stop({"agent_type": "executor", "last_assistant_message": "DONE\nbranch x @ abc1234\nPre-check: pytest → 5 passed\nWall: 2 s"}))


class ChildReports(unittest.TestCase):
    """Rows 23 and the new SubagentStop checks: per-agent caps, the two always-required owner-rule lines, numbered items accounted."""
    def stop(self, agent, text, pre=True, **kw):
        if pre and agent == "executor" and "Pre-check" not in text:
            text += "\nPre-check: pytest 3 passed\nWall: 2 s"  # a report with a commit carries the line (tested apart)
        return H.on_subagent_stop(dict({"agent_type": agent, "last_assistant_message": text}, **kw))

    def test_reader_15_light_3(self):
        fifteen = "\n".join(f"a.py:{i} x" for i in range(15))
        self.assertIsNone(self.stop("reader", fifteen))
        self.assertEqual(logged(self.stop, "reader", fifteen + "\nmore a.py:99"), (None, [("child-report", "count")]))
        self.assertIsNone(self.stop("reader", "Ячейка L-294: победитель +216 $, `a.py:1`"))  # a reader may quote Russian sources
        self.assertIsNone(self.stop("light", "done\nb\nc"))
        self.assertEqual(logged(self.stop, "light", "done\nb\nc\nd"), (None, [("child-report", "count")]))

    def record(self, missing=(), axes=True):
        ax = "\n- False positive: last quarter 62 %, best month 31 %, top-10 trades 18 %\n- False negative: n/a — code review, no variants" if axes else ""
        return "PASS\n" + "\n".join(f"- {n}: n/a" for n in H.RECORD_LINES if n not in missing) + ax + "\n- Drop basis: n/a — a code review, nothing drops a trade"  # В-350: a critic record always carries it

    def test_critic_record_needs_the_drop_basis_line(self):  # В-350, alpha only: a number or «n/a — reason» in the report or the record it names; a verifier needs none
        rec = os.path.join(tempfile.mkdtemp(), "tk2-critic.md")
        ax = "PASS\n" + "\n".join(f"- {n}: n/a" for n in H.RECORD_LINES) + "\n- False positive: n/a — x\n- False negative: n/a — x"
        for agent in ("critic", "turbo-critic"):
            for body, bad in ((ax, True), (ax + "\nDrop basis: 3 conditions, 2 checked as detectors, 1 only label", False),
                              (ax + "\nDrop basis: n/a — a code review, nothing drops a trade", False), (ax + "\n**Drop basis:** 0 conditions", False),
                              (ax + "\nDrop basis: none", True), (ax + "\nDrop basis: n/a", True), (ax + "\nDrop basis: see В-350", True),
                              (ax + "\nDrop basis: N conditions, M checked as detectors, K only label", True),
                              (ax + "\nthe Drop basis is later", True)):
                with open(rec, "w", encoding="utf-8") as f:
                    f.write(body)
                r = self.stop(agent, f"PASS · {rec}")
                if bad:
                    self.assertIn("Drop basis", r["reason"], (agent, body))
                    self.assertEqual(len(r["reason"].splitlines()), 1)
                else:
                    self.assertIsNone(r, (agent, body))
            self.assertIsNone(self.stop(agent, ax.replace("PASS\n", "PASS\nDrop basis: 1 conditions, 1 checked as detectors, 0 only label\n")))  # the report itself may carry it
        with open(rec, "w", encoding="utf-8") as f:
            f.write(ax)
        self.assertIsNone(self.stop("verifier", f"LAND x\nReason: r\n{ax}"))  # a verifier has no such line
        self.assertIsNone(self.stop("executor", "DONE: 3 files @ abc1234"))

    def test_critic_axes_lines(self):  # В-309: both lines, with a number or n/a — reason; verifier / executor need none
        rec = os.path.join(tempfile.mkdtemp(), "tk2-critic.md")
        for agent in ("critic", "turbo-critic"):
            for body, bad in ((self.record(axes=False), True), (self.record() + "\nFalse positive: n/a — x", False),
                              (self.record(axes=False) + "\nFalse positive: 40 %", True),
                              (self.record(axes=False) + "\nFalse positive: 40 %\nFalse negative: just worse", True),
                              (self.record(axes=False) + "\nFalse positive: 40 %\nFalse negative: n/a — one variant", False),
                              (self.record(axes=False) + "\nFalse positive: 40 %\nFalse negative: n/a", True),
                              (self.record(axes=False) + "\nFalse positive: 40 %\nFalse negative: n/a —", True),
                              (self.record(axes=False) + "\nFalse positive: n/a -  \nFalse negative: 12 %", True),
                              (self.record(axes=False) + "\nFalse positive: see TK-1060\nFalse negative: 12 %", True),
                              (self.record(axes=False) + "\nFalse positive: В-309, S-147, H-12\nFalse negative: 12 %", True),
                              (self.record(axes=False) + "\nFalse positive: 40 % (TK-1060)\nFalse negative: 12 %", False)):
                with open(rec, "w", encoding="utf-8") as f:
                    f.write(body)
                r = self.stop(agent, f"PASS · {rec}")
                if bad:
                    self.assertIn("Нет осей критика", r["reason"], (agent, body))
                    self.assertEqual(len(r["reason"].splitlines()), 1)
                else:
                    self.assertIsNone(r, (agent, body))
        with open(rec, "w", encoding="utf-8") as f:
            f.write(self.record(axes=False))
        self.assertIsNone(self.stop("verifier", f"LAND x\nReason: r\n{self.record(axes=False)}"))

    def test_two_lines_in_the_report_or_the_record(self):  # TK-1067: Scope vs owner words + Speed first; the others only as a finding
        for agent in ("verifier", "critic", "turbo-critic"):
            r = self.stop(agent, "PASS · record x.md")
            self.assertEqual(r["decision"], "block", agent)
            self.assertIn("Scope vs owner words", r["reason"])
            self.assertEqual(len(r["reason"].splitlines()), 1 if agent == "verifier" else 2)  # a critic also lacks «Drop basis:» (В-350, alpha's own hit: a second line)
        self.assertEqual(tuple(H.RECORD_LINES), ("Scope vs owner words", "Speed first"))
        rec = os.path.join(tempfile.mkdtemp(), "tk1-critic.md")
        with open(rec, "w", encoding="utf-8") as f:
            f.write(self.record())
        self.assertIsNone(self.stop("critic", f"PASS · {rec}"))
        with open(rec, "w", encoding="utf-8") as f:
            f.write(self.record(missing=("Speed first",)))
        r = self.stop("critic", f"PASS · {rec}")["reason"]
        self.assertIn("Speed first", r)
        self.assertNotIn("Scope vs owner words", r)
        self.assertNotIn("Page only what asked", r)  # not demanded
        self.assertIsNone(self.stop("verifier", "LAND\nReason: the lines\n" + self.record()))  # in the report itself (over 5 lines needs a Reason)
        self.assertIsNone(self.stop("executor", "DONE branch x @ abc1234"))  # executors have no record lines

    def agent_file(self, *prompts):
        entries = [user(prompts[0])] + [user(p) for p in prompts[1:]]
        return transcript(*entries, assistant("x"))

    def test_numbered_items_must_be_accounted(self):
        f = self.agent_file("Do:\n1. fix a\n2. fix b\n3. fix c\n")
        r = self.stop("executor", "DONE branch x @ abc1234", agent_transcript_path=f)
        self.assertEqual(r["decision"], "block")
        self.assertIn("Missing: 1, 2, 3", r["reason"])
        self.assertIsNone(self.stop("executor", "1: done abc1234\n2: not done: no file\n3: done abc1235\nbranch x", agent_transcript_path=f))
        self.assertIsNone(self.stop("executor", "1–3: done abc1234\nbranch x", agent_transcript_path=f))  # the compact form
        r = self.stop("executor", "1–2: done abc1234", agent_transcript_path=f)
        self.assertIn("Missing: 3", r["reason"])

    def test_all_n_done_and_compaction_summary(self):
        f = self.agent_file("Do:\n1. fix a\n2. fix b\n3. fix c")
        self.assertIsNone(self.stop("executor", "All 3 items done abc1234", agent_transcript_path=f))
        self.assertIn("Missing", self.stop("executor", "All 2 items done abc1234", agent_transcript_path=f)["reason"])  # N must match the brief
        f = self.agent_file("Fix the thing.", "This session is being continued from a previous conversation.\n1. a\n2. b\n3. c")
        self.assertIsNone(self.stop("executor", "DONE branch x @ abc1234", agent_transcript_path=f))  # a summary is no brief

    def test_items_added_later_by_message_count(self):
        f = self.agent_file("Do:\n1. fix a\n2. fix b", "Also:\n3. fix c\n4. fix d")
        r = self.stop("executor", "1–2: done abc1234", agent_transcript_path=f)
        self.assertIn("Missing: 3, 4", r["reason"])

    def test_no_list_no_items(self):
        f = self.agent_file("Fix the thing. Step 1. only one point here\n1. alone")
        self.assertIsNone(self.stop("executor", "DONE branch x @ abc1234", agent_transcript_path=f))
        self.assertIsNone(self.stop("light", "done", agent_transcript_path=self.agent_file("no list")))

    def test_item_lines_do_not_count_toward_the_five_line_cap(self):
        f = self.agent_file("1. a\n2. b\n3. c\n4. d\n5. e\n6. f")
        rep = "\n".join(f"{n}: done abc1234" for n in range(1, 7)) + "\nbranch x @ abc1234\ncard kb/task/TK-1.md"
        self.assertIsNone(self.stop("executor", rep, agent_transcript_path=f))


class T3Harness(unittest.TestCase):
    """The T3 shapes found replaying real transcripts (screenshot / alpha, 13.12): a long turn after a notification, a delegated child,
    messages that agents (not the owner) sent."""
    BRIEF = "[T3 Code: the agent in T3 thread \"abc\" sent this message, not the user.]\n\nDo it."
    NOTE = {"type": "attachment", "attachment": {"type": "queued_command", "prompt": "<task-notification>done</task-notification>"}}

    def test_event_flag_survives_a_long_turn(self):
        filler = {"type": "api-request-blob", "data": "x" * 20_000}
        p = transcript(user("что там?"), self.NOTE, *[filler] * 70, assistant("a\nb"))  # ~1.4 MB between the notification and the stop
        self.assertTrue(H.AGENT_EVENT.search(H.last_user_text(p)))

    def test_last_user_text_finds_a_far_prompt_and_empty_file_is_empty(self):
        filler = {"type": "api-request-blob", "data": "y" * 20_000}
        p = transcript(user("первое"), *[filler] * 400)  # 8 MB, no later prompt
        self.assertEqual(H.last_user_text(p), "первое")
        self.assertEqual(H.last_user_text(transcript(filler)), "")

    def test_delegated_child_reply_gets_child_rules_not_coordinator_rules(self):
        eng = "DONE TK-5 branch x @ abc, slip +2 bps\ncard kb/task/TK-5.md"
        p = transcript(user(self.BRIEF), assistant(eng))
        self.assertIsNone(H.on_stop({"transcript_path": p, "session_id": "c1"}))  # bare id and bps are fine in a child report
        p = transcript(user(self.BRIEF), assistant("Готово, всё сделано"))
        r, rows = logged(H.on_stop, {"transcript_path": p, "session_id": "c2"})  # the language still blocks (В-151)
        self.assertEqual((r["decision"], rows), ("block", [("child-language", "hard")]))
        p = transcript(user(self.BRIEF), assistant("\n".join(f"line {i}" for i in range(7))))
        self.assertEqual(logged(H.on_stop, {"transcript_path": p, "session_id": "c3"}), (None, [("child-report", "count")]))
        self.assertIsNone(H.on_stop({"transcript_path": p, "session_id": "c3", "stop_hook_active": True}))

    def test_coordinator_that_received_a_child_message_keeps_coordinator_rules(self):
        p = transcript(user("запусти"), user(self.BRIEF), assistant("TK-5 готов."))
        self.assertIn("номеров", H.on_stop({"transcript_path": p, "session_id": "c4"})["reason"])
        p = transcript(user(self.BRIEF), user("а теперь по-русски"), assistant("TK-5 готов."))  # the owner talks in the child thread
        self.assertIn("номеров", H.on_stop({"transcript_path": p, "session_id": "c5"})["reason"])

    def test_agent_sent_messages_are_not_owner_orders(self):
        for msg in (self.BRIEF + " Всегда пиши по-английски.", "Another Claude session sent a message:\n<cross-session-message from=\"x\">\nСчёт всегда был 0.",
                    "<cross-session-message from=\"x\">\nпо умолчанию выключены"):
            self.assertIsNone(H.order_hit(msg), msg[:40])
        self.assertIsNotNone(H.order_hit("с этого момента без таблиц"))

    def test_turbo_critic_is_a_child_agent(self):
        long = "\n".join(f"l{i}" for i in range(9))
        self.assertEqual(H.on_subagent_stop({"agent_type": "turbo-critic", "last_assistant_message": long})["decision"], "block")


class SpeedTimeSplit(unittest.TestCase):
    """Owner 13.12: a time estimate is one number with no label; a run brief names a speed lever; a report carries Wall; Split: none is not for many parts."""
    def ids(self, reply):
        return [h[0] for h in H.lexicon().coordinator_checks(reply)] if H.lexicon() else []

    def test_time_estimates(self):
        self.assertIn("time-label", self.ids("Займёт ~20 минут (догадка), 3 файла."))
        self.assertIn("time-range", self.ids("Займёт 20–30 минут, 3 файла."))
        self.assertNotIn("time-label", self.ids("Займёт 15 минут, 3 файла."))
        self.assertEqual([i for i in self.ids("Прогон 463 сек, измерено, 3 файла.") if i.startswith("time")], [])

    def test_brief_speed_and_split_none(self):
        def ids(prompt):
            return [h[0] for h in H.spawn_brief_verdict("executor", prompt)]
        base = "Owner words: «x»\nType: edit\n"
        self.assertIn("spawn-speed", ids(base + "Split: none — 1 part\nrun pytest"))
        self.assertNotIn("spawn-speed", ids(base + "Split: none — 1 part\nrun pytest\nSpeed: pytest -n 4, subset"))
        self.assertIn("spawn-speed", ids(base + "Split: none — 1 part\nrun pytest\nSpeed: pytest, parallel jobs"))  # a test pass names a subset / -n N
        self.assertNotIn("spawn-speed", ids(base + "Split: none — 1 part\nrun pytest\nSpeed: tools/tests/test_a.py only"))
        base += "Speed: n/a — x\n"
        many = base + "Split: none — one task\n1. a/x.py\n2. b/y.py\n3. c/z.py"
        self.assertIn("spawn-split-none", ids(many))
        self.assertNotIn("spawn-split-none", ids(many.replace("none — one task", "none — chain: each needs the previous")))
        self.assertNotIn("spawn-split-none", ids(base + "Split: none — x\nFiles a/1.py a/2.py a/3.py a/4.py a/5.py a/6.py"))
        self.assertNotIn("spawn-split-none", ids(base + "Split: none — x\n1. a/x.py\n2. b/y.py\nPoll every 5 minutes."))

    def test_time_range_units(self):
        for t in ("Сделаю за 10–15 минут.", "Срок 2–3 h."):
            self.assertIn("time-range", [h[0] for h in H.lexicon().coordinator_checks(t)], t)
            self.assertEqual(coordinator(t), "", t)  # TK-1098: counted at Stop, refused only before the owner sees it (send_to_user)

    def test_broken_shared_checks_fails_closed(self):
        import shutil
        with tempfile.TemporaryDirectory() as tmp:
            hook = os.path.join(tmp, "alpha_hooks.py")
            shutil.copy(HOOK, hook)  # no shared_checks next to it, none in tools/portable-workflow/hooks of the parent dirs
            def run(ev):
                r = subprocess.run([sys.executable, "-S", hook], input=json.dumps(ev).encode("utf-8"), capture_output=True, timeout=30)
                return r.returncode, r.stdout.decode("utf-8")
            code, out = run({"hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_input": {"command": "git push --force origin master"}})
            self.assertEqual(code, 0)
            self.assertIn("deny", out)
            self.assertIn("shared_checks", json.loads(out)["hookSpecificOutput"]["permissionDecisionReason"])
            self.assertEqual(run({"hook_event_name": "Stop", "last_assistant_message": "x"}), (0, ""))


class OneSource(unittest.TestCase):
    """TK-1063: alpha_hooks.py is an entry over the portable modules; nothing is defined in both, every event runs on a sample payload."""
    PW = os.path.join(os.path.dirname(HOOK), "..", "..", "tools", "portable-workflow", "hooks")

    @staticmethod
    def top_names(path):
        import ast
        out = {}
        for n in ast.parse(open(path, encoding="utf-8").read()).body:
            if isinstance(n, (ast.FunctionDef, ast.ClassDef)):
                out[n.name] = None
            elif isinstance(n, ast.Assign) and not ast.unparse(n.value).startswith("W."):  # `SC = W.SC` is an alias, not a second definition
                out.update({x.id: None for t in n.targets for x in ast.walk(t) if isinstance(x, ast.Name)})
        return out

    def test_no_name_defined_in_both(self):
        mine = self.top_names(HOOK)
        for mod in sorted(glob.glob(os.path.join(self.PW, "*.py"))):
            self.assertEqual(sorted(set(mine) & set(self.top_names(mod))), [], os.path.basename(mod))

    def run_event(self, payload, hook=HOOK):
        r = subprocess.run([sys.executable, "-S", hook], input=json.dumps(payload).encode("utf-8"), capture_output=True, timeout=30,
                           env=dict(os.environ, ALPHA_HOOK_LOG=LOG, ALPHA_ORDER_DIR=ORDER_DIR))
        return r.returncode, r.stdout.decode("utf-8"), r.stderr.decode("utf-8")

    def test_every_event_runs_on_a_sample(self):
        p = transcript(user("что там?"), assistant("Да: 5 из 5."))
        sample = (
            ({"hook_event_name": "UserPromptSubmit", "prompt": "дальше", "session_id": "smoke1", "transcript_path": p}, ""),
            ({"hook_event_name": "Stop", "transcript_path": p, "session_id": "smoke2", "last_assistant_message": "Согласен.\nСчитаю дальше."}, "не «согласен»"),
            ({"hook_event_name": "SubagentStop", "agent_type": "verifier", "session_id": "smoke3", "last_assistant_message": "\n".join("l%d" % i for i in range(9))}, "Record lacks"),
            ({"hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_input": {"command": "git push --force origin x"}}, "No force-push"),
            ({"hook_event_name": "PostToolUse", "tool_name": "Bash", "session_id": "smoke4", "tool_input": {"command": "ls"}, "tool_response": "ok"}, ""),
        )
        for payload, expect in sample:
            code, out, err = self.run_event(payload)
            self.assertEqual((code, err), (0, ""), payload["hook_event_name"])
            reply = json.loads(out) if out else {}
            reason = reply.get("reason") or reply.get("hookSpecificOutput", {}).get("permissionDecisionReason", "")
            self.assertIn(expect, reason, payload["hook_event_name"])
            if not expect:
                self.assertEqual(out, "", payload["hook_event_name"])

    def test_broken_import_is_one_loud_line_and_never_blocks(self):
        import shutil
        with tempfile.TemporaryDirectory() as tmp:
            hook = os.path.join(tmp, "alpha_hooks.py")
            shutil.copy(HOOK, hook)  # no base next to it, none in tools/portable-workflow/hooks of the parent dirs
            for ev in ("UserPromptSubmit", "Stop", "SubagentStop", "PostToolUse"):
                code, out, err = self.run_event({"hook_event_name": ev, "last_assistant_message": "x"}, hook)
                self.assertEqual((code, out), (0, ""), ev)
                self.assertEqual(len(err.strip().splitlines()), 1, ev)
                self.assertIn("HOOK BROKEN", err)
            code, out, err = self.run_event({"hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_input": {"command": "ls -la"}}, hook)
            self.assertEqual((code, out), (0, ""))  # a line that holds no guarded word leaves before the import


# ---------- TK-1079: native child cap, SessionStart state, untracked handoff ----------
ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))


class NativeCapAndSessionStart(unittest.TestCase):
    def settings(self):
        return json.load(open(os.path.join(ROOT, ".claude", "settings.json"), encoding="utf-8"))

    def test_native_cap_and_depth_in_project_settings(self):
        env = self.settings()["env"]
        self.assertEqual(env["CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS"], "5")  # «4 - все дети + 1 плавающий»: the hook still judges the +1 by RAM / CPU
        self.assertEqual(env["CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH"], "1")

    def test_session_start_registered_for_every_start_kind(self):
        entry = self.settings()["hooks"]["SessionStart"][0]
        self.assertEqual(entry["matcher"], "startup|resume|compact|clear")
        self.assertIn("alpha_hooks.py", entry["hooks"][0]["command"])
        self.assertIn("SessionStart", H.W.HANDLERS)

    @mock.patch.object(H.W, "CTX_MAIN_GUARD", True)
    def test_handoff_demand_points_at_an_untracked_ignored_file(self):
        self.assertEqual(H.W.HANDOFF_TO, ".claude/handoff.md")
        for name in (".claude/handoff.md", ".claude/handoff-2026-12-14.md"):
            r = subprocess.run(["git", "check-ignore", "-q", name], cwd=ROOT)
            self.assertEqual(r.returncode, 0, name + " must be gitignored")
        at = transcript(assistant("x", {"input_tokens": 1, "cache_read_input_tokens": 300_000}))
        ctx = H.on_prompt({"transcript_path": at, "prompt": "привет"})["hookSpecificOutput"]["additionalContext"]
        self.assertIn(".claude/handoff.md", ctx)
        self.assertNotIn("coord-handoff", ctx)

    def test_open_cards_lists_running_and_open_with_the_next_line(self):
        root = tempfile.mkdtemp()
        os.makedirs(os.path.join(root, "kb", "task"))

        def card(n, status, body):
            open(os.path.join(root, "kb", "task", f"TK-{n}.md"), "w", encoding="utf-8").write(f"---\nid: TK-{n}\nstatus: {status}\n---\n\n## State\n\nx\n\n{body}")
        card(1, "running", "## Next\n\n1. LAND the branch\n2. later\n\n## Other\nz\n")
        card(2, "open", "## Дальше\n- ask the owner\n")
        card(3, "done", "## Next\nnothing\n")
        card(4, "running", "## State2\nno next here\n")
        lines = H.open_cards(root)
        self.assertEqual(lines[0], "Open task cards (status running / open): 3")
        text = "\n".join(lines)
        self.assertIn("TK-1 [running] Next: 1. LAND the branch", text)
        self.assertNotIn("2. later", text)
        self.assertIn("TK-2 [open] Next: ask the owner", text)
        self.assertIn("TK-4 [running] Next: (no Next section)", text)
        self.assertNotIn("TK-3", text)

    def test_session_start_end_to_end_in_the_real_repo_under_two_seconds(self):
        """The content asserts of SessionStart in the real repo (a landing-set test); the 2.0 s bound is the separate `timing` test below (TK-1093)."""
        p = subprocess.run([sys.executable, "-S", HOOK], input=json.dumps({"hook_event_name": "SessionStart", "source": "startup", "cwd": ROOT}),
                           capture_output=True, text=True, encoding="utf-8", timeout=120)
        self.assertEqual(p.returncode, 0, p.stderr)
        h = json.loads(p.stdout)["hookSpecificOutput"]
        self.assertEqual(h["hookEventName"], "SessionStart")
        self.assertLessEqual(len(h["additionalContext"].splitlines()), 60)
        self.assertIn("Open task cards", h["additionalContext"])
        self.assertIn("landings on", h["additionalContext"])

    @pytest.mark.timing  # TK-1093: out of the landing set; one 2.0 s bound lost a landing after 27 min (land-1085.log)
    def test_session_start_wall_time_under_two_seconds(self):
        """The bound is on the MINIMUM wall time of 3 runs (TK-1085 v3): one wall-clock run against 2.0 s failed under full-suite load (2.64 s; alone 1.34 s). A hook that is slow
        stays slow in all three runs and fails; one load spike does not. Run by hand: `ALPHA_TIMING_TESTS=1 python -m pytest tools/tests/test_alpha_hooks.py -m timing`."""
        walls = []
        for _ in range(3):
            t = time.time()
            p = subprocess.run([sys.executable, "-S", HOOK], input=json.dumps({"hook_event_name": "SessionStart", "source": "startup", "cwd": ROOT}),
                               capture_output=True, text=True, encoding="utf-8", timeout=20)
            walls.append(time.time() - t)
            self.assertEqual(p.returncode, 0, p.stderr)
        self.assertLess(min(walls), 2.0, "SessionStart wall times of 3 runs: %s" % ", ".join("%.2f s" % w for w in walls))

    def test_records_file_is_the_gate_own(self):
        sys.path.insert(0, os.path.dirname(HOOK))
        import land_gate
        self.assertEqual(os.path.abspath(H.land_records()), os.path.abspath(land_gate.RECORDS))


class ImportSet(unittest.TestCase):
    """TK-1093: how the hooks' speed is guarded in the landing set - by a COUNT, not by seconds. A hook process is slow because of the modules it imports (the 0,45 s start);
    `-X importtime` lists them, so a regression shows as a module that must not be there, whatever the load of the machine. The wall-clock bounds are the `timing` tests
    (skipped unless ALPHA_TIMING_TESTS=1). Every shell command passes the PreToolUse hook: its fast path must leave before json / re / os / subprocess are imported."""
    FAST_PATH_FORBIDDEN = {"json", "re", "os", "subprocess", "importlib", "glob", "threading", "locale", "datetime", "land_gate", "workflow_hooks"}
    HEAVY = {"asyncio", "ssl", "socket", "http", "urllib", "email", "ctypes", "concurrent", "multiprocessing", "sqlite3", "decimal", "unittest", "pytest", "numpy", "pandas",
             "requests", "yaml", "tempfile", "shutil", "random", "hashlib", "zipfile", "tarfile", "xml", "pickle", "logging", "argparse", "typing", "dataclasses"}

    def modules(self, event, **kw):
        p = subprocess.run([sys.executable, "-S", "-X", "importtime", HOOK], input=json.dumps(event).encode("utf-8"), capture_output=True, timeout=120, **kw)
        self.assertEqual(p.returncode, 0, p.stderr[-400:])
        names = set()
        for line in p.stderr.decode("utf-8", "replace").splitlines():
            if line.startswith("import time:") and "imported package" not in line:
                names.add(line.split("|")[-1].strip().split(".")[0])
        self.assertIn("encodings", names)  # the parse found the importtime rows
        return names

    def test_fast_path_imports_nothing_that_costs(self):
        got = self.modules({"hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_input": {"command": "ls"}})
        self.assertEqual(got & self.FAST_PATH_FORBIDDEN, set(), "the PreToolUse fast path imported modules before leaving")

    def test_user_prompt_submit_imports_no_heavy_module(self):
        env = dict(os.environ, ALPHA_ORDER_DIR=ORDER_DIR)
        got = self.modules({"hook_event_name": "UserPromptSubmit", "session_id": "s1", "prompt": "привет, как дела по задаче"}, env=env)
        self.assertEqual(got & self.HEAVY, set())
        self.assertLessEqual(len(got), 70, sorted(got))  # 53 on 14.12 (PC, Python 3.11): a count, the module set grows only on purpose

    def test_session_start_imports_no_heavy_module(self):
        got = self.modules({"hook_event_name": "SessionStart", "source": "startup", "cwd": ROOT})
        self.assertEqual(got & self.HEAVY, set())
        self.assertLessEqual(len(got), 70, sorted(got))  # 57 on 14.12

    def test_the_guard_sees_a_regression(self):  # a hook that imports json before leaving is caught: the parse and the forbidden set bite
        src = open(HOOK, encoding="utf-8").read()
        d = tempfile.mkdtemp()
        slow = os.path.join(d, "alpha_hooks.py")
        with open(slow, "w", encoding="utf-8") as f:
            f.write("import json\n" + src)  # the fast path leaves before _HERE is used
        p = subprocess.run([sys.executable, "-S", "-X", "importtime", slow], input=b'{"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"ls"}}',
                           capture_output=True, timeout=120)
        names = {l.split("|")[-1].strip().split(".")[0] for l in p.stderr.decode("utf-8", "replace").splitlines() if l.startswith("import time:")}
        self.assertTrue(names & self.FAST_PATH_FORBIDDEN)


# TK-1093 v3: the hook's cost is what it DOES, so the landing set counts what it does. UserPromptSubmit: regular expressions compiled (129 distinct patterns, measured
# 14.12: most of its 353 ms per call). SessionStart: git processes started and card files opened.
COMPILE_DRIVER = r"""
import io, os, re, runpy, sys
hook, event, inject = sys.argv[1], sys.argv[2], sys.argv[3]
keys, real = set(), re._compile
def counted(pattern, flags=0):
    keys.add((pattern if isinstance(pattern, (str, bytes)) else id(pattern), int(flags)))
    return real(pattern, flags)
re._compile = counted
if inject:
    exec(inject)
sys.stdin = io.TextIOWrapper(io.BytesIO(event.encode("utf-8")), encoding="utf-8")
sys.argv = [hook]
try:
    runpy.run_path(hook, run_name="__main__")
except SystemExit:
    pass
sys.stderr.write("COMPILED %d\n" % len(keys))
"""


class CompileCount(unittest.TestCase):
    """UserPromptSubmit runs every turn; its time is mostly regular expressions compiled at import (129 distinct patterns on 14.12, 130 `re.compile` calls). The count
    is the distinct patterns that reach `re._compile` while the hook runs, the same on a loaded and an idle machine. Ceiling 150 = today + 16 %."""
    CEILING = 150
    EVENT = json.dumps({"hook_event_name": "UserPromptSubmit", "session_id": "s1", "prompt": "привет, как дела по задаче"}, ensure_ascii=False)

    def compiled(self, inject="", event=None):
        env = dict(os.environ, ALPHA_ORDER_DIR=ORDER_DIR)
        p = subprocess.run([sys.executable, "-S", "-c", COMPILE_DRIVER, os.path.abspath(HOOK), event or self.EVENT, inject], capture_output=True, timeout=120, env=env)
        rows = [l for l in p.stderr.decode("utf-8", "replace").splitlines() if l.startswith("COMPILED ")]
        self.assertEqual(len(rows), 1, p.stderr[-400:])
        return int(rows[0].split()[1])

    def test_user_prompt_submit_compiles_no_more_patterns_than_the_ceiling(self):
        n = self.compiled()
        self.assertGreater(n, 50, "the counter sees the hook's patterns (129 on 14.12)")
        self.assertLessEqual(n, self.CEILING, "UserPromptSubmit compiles %d regular expressions (ceiling %d): precompile less, or import less" % (n, self.CEILING))

    def test_the_fast_path_compiles_nothing(self):
        self.assertEqual(self.compiled(event='{"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"ls"}}'), 0)

    def test_the_guard_sees_an_injected_extra_compile(self):  # negative control: 60 more patterns in the run must break the ceiling
        n = self.compiled(inject="for i in range(60): re.compile('injected-%d-[a-z]+' % i)")
        self.assertGreater(n, self.CEILING)


class SessionStartCost(unittest.TestCase):
    """SessionStart in-process on a small synthetic repo with alpha's own section (`SESSION_EXT` holds `open_cards`). Counted: git processes (`subprocess.run`) and
    files opened. Adding worktrees must add no git process and no file open; adding cards must add exactly one open per card (`open_cards` reads each `kb/task/TK-*.md`
    once, so the cost is linear in the cards, slope 1: 451 cards, 0.25 s on 14.12; the slope is the thing to keep at 1). The negative controls inject a git call per
    worktree, a second scan of every card, a file read per worktree, a scan of the cards in every worktree, a pathlib second scan and a git call per card: each must
    break the guard. v4: the cards are COMMITTED in main before each `git worktree add`, so every worktree carries them as the real repo does (47 worktrees, 451
    cards); opens are counted through `builtins.open` AND `io.open` (pathlib uses `io.open`), directory scans through `os.scandir` (glob, pathlib and os.walk use it)."""

    @classmethod
    def git(cls, cwd, *args):
        return subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@t", *args], cwd=cwd, capture_output=True, text=True, timeout=60)

    @classmethod
    def add_cards(cls, n, first):
        for i in range(first, first + n):
            status = ("open", "running", "done")[i % 3]
            with open(os.path.join(cls.main, "kb", "task", "TK-%d.md" % (9000 + i)), "w", encoding="utf-8") as f:
                f.write("---\nid: TK-%d\ntype: task\nstatus: %s\ntitle: \"t\"\n---\n\n## Next\n\n- step %d\n" % (9000 + i, status, i))
        cls.cards = first + n
        cls.git(cls.main, "add", "kb/task")  # the cards are tracked: a worktree made after this carries them (TK-1093 v4)
        cls.git(cls.main, "commit", "-q", "-m", "cards up to %d" % cls.cards)

    @classmethod
    def add_worktrees(cls, n):
        for i in range(n):
            wt = os.path.join(cls.base, "wt%d" % len(cls.wts))
            cls.git(cls.main, "worktree", "add", "-q", "-b", "topic%d" % len(cls.wts), wt)
            with open(os.path.join(wt, "f.txt"), "w") as f:
                f.write("x\n")
            cls.git(wt, "add", ".")
            cls.git(wt, "commit", "-q", "-m", "work")
            cls.wts.append(wt)

    @classmethod
    def measure(cls, inject=None):
        """(git processes, card-file opens, other opens, distinct card files, directories scanned) of one on_session_start"""
        real_run, real_open, real_scandir = subprocess.run, builtins.open, os.scandir
        runs, opens, scans = [], [], []
        cards_dir = os.path.normcase(os.path.realpath(os.path.join(cls.main, "kb", "task")))  # realpath: git prints the long path, a temp dir may be a short 8.3 name

        def run(*a, **k):
            runs.append(a[0][:2] if a else "?")
            # session_state passes `timeout=clock.left()` (what is left of 1.6 s) to EVERY git process, a REAL timeout the fake clock does not move: on srv under 60 parallel
            # workers the first `git worktree list` outlasted it, was skipped and the run counted 1 git process instead of 3 (measured 14.12). The count is of the processes the code
            # starts, so the measured run gives them no timeout.
            k.pop("timeout", None)
            return real_run(*a, **k)

        def op(f, *a, **k):
            if isinstance(f, (str, bytes, os.PathLike)):
                opens.append(os.path.normcase(os.path.realpath(os.fsdecode(f))))
            return real_open(f, *a, **k)

        def scandir(path=".", *a, **k):
            scans.append(os.fspath(path))
            return real_scandir(path, *a, **k)
        if inject:
            H.W.SESSION_EXT.append(inject)
        try:
            # session_state gives the git calls a wall budget (1.6 s) and SKIPS them when it is spent: on a loaded machine the counts would drop. The clock is
            # fake here (a read adds 1 microsecond), so the budget never runs out and the counts do not depend on the load.
            with mock.patch("subprocess.run", run), mock.patch("builtins.open", op), mock.patch("io.open", op), mock.patch("os.scandir", scandir), FakeClock().patched():  # pathlib opens through io.open
                out = H.W.on_session_start({"hook_event_name": "SessionStart", "source": "startup", "cwd": cls.main})
        finally:
            if inject:
                H.W.SESSION_EXT.remove(inject)
        assert out and "Open task cards" in out["hookSpecificOutput"]["additionalContext"], "the alpha section is part of the run"
        cards = [p for p in opens if p.startswith(cards_dir)]
        return len(runs), len(cards), len(opens) - len(cards), len(set(cards)), len(scans)

    @classmethod
    def setUpClass(cls):
        cls.base = tempfile.mkdtemp()
        cls.main = os.path.join(cls.base, "main")
        os.makedirs(os.path.join(cls.main, "kb", "task"))
        cls.git(cls.main, "init", "-q", "-b", "master")
        with open(os.path.join(cls.main, "a.txt"), "w") as f:
            f.write("a\n")
        cls.git(cls.main, "add", ".")
        cls.git(cls.main, "commit", "-q", "-m", "first")
        cls.wts, cls.cards = [], 0
        cls.injects = {
            "clean": None,
            "git call per worktree": lambda root: [subprocess.run(["git", "status", "-s"], cwd=w, capture_output=True) for w in cls.wts] and [],
            "second scan of every card": lambda root: [open(p, encoding="utf-8").read() for p in glob.glob(os.path.join(root, "kb", "task", "TK-*.md"))] and [],
            "file read per worktree": lambda root: [open(os.path.join(w, "f.txt")).read() for w in cls.wts] and [],
            "scan of the cards in every worktree": lambda root: [open(p, encoding="utf-8").read() for w in cls.wts for p in glob.glob(os.path.join(w, "kb", "task", "TK-*.md"))] and [],
            "pathlib second scan of every card": lambda root: [pathlib.Path(p).read_text(encoding="utf-8") for p in glob.glob(os.path.join(root, "kb", "task", "TK-*.md"))] and [],
            "slow machine (2 s of real time inside the run)": lambda root: REAL_SLEEP(2.0) or [],
            "git call per card": lambda root: [subprocess.run(["git", "--version"], cwd=root, capture_output=True) for p in glob.glob(os.path.join(root, "kb", "task", "TK-*.md"))] and [],
        }
        cls.add_cards(3, 0)  # repo A: 3 cards, 1 worktree; repo B: 15 cards, 4 worktrees (the real repo: 451 and 47)
        cls.add_worktrees(1)
        cls.cards_a, cls.before = cls.cards, {k: cls.measure(v) for k, v in cls.injects.items()}
        cls.add_cards(12, cls.cards)
        cls.add_worktrees(3)
        cls.cards_b, cls.after = cls.cards, {k: cls.measure(v) for k, v in cls.injects.items()}

    def violations(self, name):
        (r0, c0, o0, u0, d0), (r1, c1, o1, u1, d1) = self.before[name], self.after[name]
        v = []
        if r1 != r0:
            v.append("git processes grew with worktrees and cards: %d -> %d" % (r0, r1))
        if r1 > 3:
            v.append("more than 3 git processes (worktree list, subjects of all heads, landings): %d" % r1)
        if (c0, c1) != (self.cards_a, self.cards_b) or (u0, u1) != (c0, c1):
            v.append("card opens are not one per card: %d of %d cards, then %d of %d" % (c0, self.cards_a, c1, self.cards_b))
        if o1 != o0:
            v.append("other files opened grew with worktrees and cards: %d -> %d" % (o0, o1))
        if d1 != d0:
            v.append("directories scanned grew with worktrees and cards: %d -> %d" % (d0, d1))
        return v

    def test_git_processes_and_file_opens_stay_flat_in_worktrees_and_linear_in_cards(self):
        self.assertEqual(self.violations("clean"), [])
        self.assertEqual(self.before["clean"][1], 3)  # the counter sees the card scan: 3 cards, 3 opens
        self.assertEqual(self.after["clean"][1], 15)

    def test_the_guard_sees_an_extra_git_call_per_worktree(self):
        self.assertTrue([m for m in self.violations("git call per worktree") if m.startswith("git processes grew")])

    def test_the_guard_sees_a_second_scan_of_the_cards(self):
        self.assertTrue([m for m in self.violations("second scan of every card") if m.startswith("card opens")])

    def test_the_guard_sees_a_file_read_per_worktree(self):
        self.assertTrue([m for m in self.violations("file read per worktree") if m.startswith("other files")])

    def test_a_slow_machine_does_not_change_the_counts(self):  # 2 real seconds inside the run, more than the 1.6 s git budget: the counts must not move
        self.assertEqual(self.violations("slow machine (2 s of real time inside the run)"), [])
        self.assertEqual(self.before["slow machine (2 s of real time inside the run)"], self.before["clean"])
        self.assertEqual(self.after["slow machine (2 s of real time inside the run)"], self.after["clean"])

    def test_the_worktrees_carry_the_cards(self):  # v4: the synthetic worktrees are like the real ones, a scan across them has something to read
        n = [len(glob.glob(os.path.join(w, "kb", "task", "TK-*.md"))) for w in self.wts]
        self.assertEqual(n, [3, 15, 15, 15])

    def test_the_guard_sees_a_scan_of_the_cards_in_every_worktree(self):  # the verifier's probe PerWorktreeCards
        v = self.violations("scan of the cards in every worktree")
        self.assertTrue([m for m in v if m.startswith("other files")], v)
        self.assertTrue([m for m in v if m.startswith("directories scanned")], v)

    def test_the_guard_sees_a_pathlib_second_scan(self):  # the verifier's probe PathlibSecondScan: pathlib opens through io.open
        v = self.violations("pathlib second scan of every card")
        self.assertTrue([m for m in v if m.startswith("card opens")], v)

    def test_the_guard_sees_a_git_call_per_card(self):  # the verifier's probe GitPerCard
        v = self.violations("git call per card")
        self.assertTrue([m for m in v if m.startswith("git processes grew")], v)


# ---------- TK-1120: a delegate_task child is a session with the project's hooks: the brief's first line `Child: <role>` finds it ----------
class DelegateChild(unittest.TestCase):
    """The alpha entry: the spawn gate with alpha's brief rules, and the child session as a PROCESS (the hook Claude Code runs): detection at the first prompt,
    the report rules at Stop, the verifier's LAND record in alpha's own records file, the coordinator-only rules (style, owner order) off."""
    T3 = "mcp__t3-code__"
    HEAD = '[T3 Code: the agent in T3 thread "abc" sent this message, not the user.]\n\nAct as the implementation sub-agent for this task.\n\n'
    ITEMS = "Owner words: «x»\n1. add the flag\n2. test it\nType: edit\nSplit: none — 1 part, one file\nSpeed: n/a — one file"
    RUN = ("Type: run\nDrops: none\nThesis: what we see → what we do → why money comes\nOwner words: «прогони»\nSplit: none — 1 part, one run\n"
           "Speed: base 40 s full pass (measured); lever: parallel jobs")

    def setUp(self):
        self.state, self.home, self.orders = tempfile.mkdtemp(), tempfile.mkdtemp(), tempfile.mkdtemp()
        self.sid = "dca-" + os.path.basename(self.state)
        env = mock.patch.dict(os.environ, {"WORKFLOW_DELEGATE_STATE": self.state, "CHILD_LIMIT_DIR": self.home, "ALPHA_ORDER_DIR": self.orders})
        env.start()
        self.addCleanup(env.stop)

    def proc(self, payload):
        env = dict(os.environ, ALPHA_HOOK_LOG=LOG, HOME=self.home, USERPROFILE=self.home, CLAUDE_PROJECT_DIR=self.home)
        p = subprocess.run([sys.executable, "-S", HOOK], input=json.dumps(payload).encode("utf-8"), capture_output=True, env=env, timeout=30)
        return p.stdout.decode("utf-8").strip()

    def ids(self, inp, tool="delegate_task", **kw):
        return sorted(h[0] for h in H.pretool_verdict({"tool_name": self.T3 + tool, "tool_input": inp, **kw}))

    def write(self, *entries):
        path = os.path.join(tempfile.mkdtemp(), "child.jsonl")
        with open(path, "w", encoding="utf-8") as f:
            for e in entries:
                f.write(json.dumps(e, ensure_ascii=False) + "\n")
        return path

    def test_process_the_role_records_are_guarded_like_alphas_land_records(self):  # the verifier's repro: a session writes its own record file with role verifier
        rec = "C:/Users/x/.claude/delegate-children/abc.json"
        denied = lambda payload: json.loads(self.proc(payload) or "{}").get("hookSpecificOutput", {}).get("permissionDecision")
        self.assertEqual(denied({"hook_event_name": "PreToolUse", "tool_name": "Write", "tool_input": {"file_path": rec, "content": "{}"}, "cwd": self.home}), "deny")
        self.assertEqual(denied({"hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_input": {"command": "echo x > ~/.claude/delegate-children/abc.json"}, "cwd": self.home}), "deny")
        self.assertEqual(denied({"hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_input": {"command": "cat ~/.claude/delegate-children/abc.json"}, "cwd": self.home}), None)  # a plain read

    def test_the_spawn_gate_runs_alpha_rules_by_the_child_line(self):
        gate = lambda task, **kw: self.ids({"task": task, "role": "implementation", "isolation": "worktree", "target": {"options": {"effort": "high"}}, **kw})
        self.assertEqual(self.ids({"task": "Child: executor\n" + self.RUN, "role": "implementation", "isolation": "worktree"}), ["spawn-effort"])  # no effort value: no frontmatter fallback
        self.assertEqual(gate("Child: executor\n" + self.RUN), [])
        self.assertEqual(gate("Child: executor\n" + self.RUN.replace("Thesis: what we see → what we do → why money comes\n", "")), ["spawn-thesis"])  # alpha's run brief rule reads the Child role
        self.assertEqual(gate("Child: executor\n" + self.RUN.replace("Drops: none\n", "")), ["spawn-drops"])  # В-350: the same rule through delegate_task
        self.assertEqual(gate("Child: executor\n" + self.RUN, target={"options": {"effort": "xhigh"}}), ["spawn-effort"])
        self.assertEqual(gate("Child: executor\n" + self.RUN, isolation="shared"), ["spawn-isolation"])
        self.assertEqual(gate(self.RUN), ["spawn-child"])
        self.assertEqual(gate("Child: critic\n" + self.RUN.replace("Type: run\n", "")), [])  # a critic needs no Type / Thesis / worktree

    def test_an_alpha_stop_extension_is_the_coordinators(self):  # the pending owner order (TK-1022) never reaches a delegated child
        os.makedirs(os.path.join(self.home, "kb", "decision"))
        order = {"session": "x", "quote": "с этого момента без таблиц", "time": "2026-12-16T10:00:00", "t": time.time() + 600}  # newer than the directory made above: no card has appeared since
        coord, child = "coord-" + self.sid, self.sid
        for sid in (coord, child):
            H.order_save(H.order_state_path(sid), order)
        env = mock.patch.dict(os.environ, {"CLAUDE_PROJECT_DIR": self.home})
        env.start()
        self.addCleanup(env.stop)
        r = H.on_stop({"transcript_path": transcript(user("что там?"), assistant("Принято.")), "session_id": coord})
        self.assertEqual(r["decision"], "block")  # the coordinator is asked for the decision card
        brief = self.HEAD + "Child: executor\n" + self.ITEMS
        done = "1–2: done abc1234\nbranch x @ abc1234\nPre-check: n/a — x\nWall: n/a"
        self.assertIsNone(H.on_stop({"transcript_path": transcript(user(brief), assistant(done)), "session_id": child, "last_assistant_message": done}))
        self.assertTrue(os.path.exists(H.order_state_path(child)))  # untouched: not the child's duty

    def test_process_the_first_prompt_records_and_stop_checks_the_report(self):
        tp = os.path.join(tempfile.mkdtemp(), "child.jsonl")
        prompt = self.HEAD + "Child: executor\n" + self.ITEMS
        self.assertEqual(self.proc({"hook_event_name": "UserPromptSubmit", "session_id": self.sid, "transcript_path": tp, "prompt": prompt}), "")
        self.assertEqual(json.load(open(os.path.join(self.state, self.sid + ".json"), encoding="utf-8"))["role"], "executor")
        # a report with the style a coordinator is refused for (bps, a bare id, UTC) and one item missing: only the item is returned
        report = "DONE TK-5 slip +2 bps at 12:00 UTC\n1: done abc1234\nPre-check: n/a — x\nWall: n/a"
        tp = self.write(user(prompt), assistant(report))
        out = json.loads(self.proc({"hook_event_name": "Stop", "session_id": self.sid, "transcript_path": tp, "last_assistant_message": report}))
        self.assertEqual(out["decision"], "block")
        self.assertIn("Missing: 2", out["reason"])
        self.assertNotIn("bps", out["reason"])
        good = report.replace("1: done abc1234", "1–2: done abc1234")
        self.assertEqual(self.proc({"hook_event_name": "Stop", "session_id": self.sid, "transcript_path": tp, "last_assistant_message": good}), "")
        ru = "Готово, всё сделано"
        out = json.loads(self.proc({"hook_event_name": "Stop", "session_id": self.sid, "transcript_path": self.write(user(prompt), assistant(ru)), "last_assistant_message": ru}))
        self.assertIn("ENGLISH", out["reason"])
        # the same child asks for a spawn: refused by the record
        out = json.loads(self.proc({"hook_event_name": "PreToolUse", "session_id": self.sid, "tool_name": self.T3 + "delegate_task",
                                    "tool_input": {"task": "Child: executor\n" + self.RUN, "role": "implementation", "isolation": "worktree"}}))
        self.assertIn("Children do not spawn", out["hookSpecificOutput"]["permissionDecisionReason"])
        out = json.loads(self.proc({"hook_event_name": "PreToolUse", "session_id": self.sid, "tool_name": "Agent",
                                    "tool_input": {"subagent_type": "executor", "description": "исп · TK-1 · a · v1", "prompt": GOOD_BRIEF}}))
        self.assertIn("Children do not spawn", out["hookSpecificOutput"]["permissionDecisionReason"])

    def test_process_a_verifier_child_lands_in_alphas_own_records(self):
        prompt = self.HEAD + "Child: verifier\nOwner words: «x»\ncheck it"
        rec = os.path.join(tempfile.mkdtemp(), "tk1-verifier-2026-12-16.md")
        open(rec, "w", encoding="utf-8").write("Verdict: LAND\n- Scope vs owner words: n/a\n- Speed first: n/a\n")
        report = "LAND feat-y 0123456789abcdef\nrecord " + rec
        self.assertEqual(self.proc({"hook_event_name": "Stop", "session_id": self.sid, "cwd": self.home, "last_assistant_message": report,
                                    "transcript_path": self.write(user(prompt), assistant(report))}), "")
        rows = [json.loads(x) for x in open(os.path.join(self.home, ".claude", "alpha-" + "land-records.jsonl"), encoding="utf-8")]
        self.assertEqual([(r["verdict"], r["branch"], r["sha"], r["agent_id"]) for r in rows], [("LAND", "feat-y", "0123456789abcdef", self.sid)])
        self.assertFalse(os.path.exists(os.path.join(self.home, ".claude", "land-records.jsonl")))  # not the portable file
        bare = "LAND feat-y 0123456789abcdef"  # the report lacks the record lines: returned like a native verifier's
        out = json.loads(self.proc({"hook_event_name": "Stop", "session_id": self.sid + "-2", "cwd": self.home, "last_assistant_message": bare,
                                    "transcript_path": self.write(user(prompt), assistant(bare))}))
        self.assertIn("Scope vs owner words", out["reason"])


if __name__ == "__main__":
    unittest.main()
