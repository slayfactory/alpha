"""TK-1005 / TK-1006: the single project hook dispatcher `.claude/hooks/alpha_hooks.py` and the card gate of `tools/kb.py precommit`.
Every hook has one positive case (it blocks) and one false-positive case (the ordinary text it must let through)."""
import glob
import importlib.util
import json
import os
import re
import subprocess
import sys
import tempfile
import time
import unittest

LOG = os.path.join(tempfile.mkdtemp(), "blocks.jsonl")
os.environ["ALPHA_HOOK_LOG"] = LOG  # tests never write the owner's real block log
ORDER_DIR = tempfile.mkdtemp()
os.environ["ALPHA_ORDER_DIR"] = ORDER_DIR  # nor the owner's pending-order files
sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))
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


def soft_of(sid):
    """The warning the Stop hook left for the next turn (length / event-silent no longer block, owner 13.12); read and removed."""
    return H.soft_pop(sid)


class Coordinator(unittest.TestCase):
    def test_owner_answer_limit_and_escape(self):
        # 6ebba2faf: length warns the next turn, never blocks
        p = transcript(user("что там?"), assistant("\n".join(f"строка {i}" for i in range(12))))
        self.assertIsNone(H.on_stop({"transcript_path": p, "session_id": "len1"}))
        self.assertIn("Длинно", soft_of("len1"))
        p = transcript(user("подробно"), assistant("Подробно по запросу:\n" + "\n".join(f"с {i}" for i in range(12))))
        self.assertIsNone(H.on_stop({"transcript_path": p, "session_id": "len2"}))
        self.assertIsNone(soft_of("len2"))

    def test_soft_warning_reaches_the_next_prompt_once(self):
        p = transcript(user("что там?"), assistant("\n".join(f"строка {i}" for i in range(12))))
        H.on_stop({"transcript_path": p, "session_id": "len3"})
        out = H.on_prompt({"prompt": "дальше", "session_id": "len3"})
        self.assertIn("Прошлый ответ: Длинно", out["hookSpecificOutput"]["additionalContext"])
        self.assertIsNone(H.on_prompt({"prompt": "дальше", "session_id": "len3"}))

    def test_agent_event_tighter(self):
        p = transcript(user("<task-notification>done</task-notification>"), assistant("a\nb\nc\nd\ne"))
        self.assertIsNone(H.on_stop({"transcript_path": p, "session_id": "ev1"}))
        w = soft_of("ev1")
        self.assertIn("Длинно", w)
        self.assertIn("Без цифры", w)

    def test_agent_event_with_a_number_is_not_silenced(self):
        p = transcript(user("<task-notification>done</task-notification>"), assistant("Итог: 12 % выше."))
        self.assertIsNone(H.on_stop({"transcript_path": p, "session_id": "ev2"}))
        self.assertIsNone(soft_of("ev2"))

    def test_go_question_blocked(self):
        p = transcript(user("ок"), assistant("Протокол готов. Запускать?"))
        self.assertIn("запусти", H.on_stop({"transcript_path": p})["reason"])
        p = transcript(user("ок"), assistant("Нужны деньги на сервер. Запускать?\nOwner decision: money — аренда"))
        self.assertIsNone(H.on_stop({"transcript_path": p}))

    def test_queued_task_notification_is_agent_event(self):
        mail = {"type": "attachment", "attachment": {"type": "queued_command", "prompt": [
            {"type": "text", "text": "<task-notification>done</task-notification>"}]}}
        p = transcript(user("что там?"), mail, assistant("a\nb\nc\nd\ne"))
        self.assertIsNone(H.on_stop({"transcript_path": p, "session_id": "ev3"}))
        self.assertIn("Без цифры", soft_of("ev3"))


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
        self.assertIsNone(H.on_stop({"transcript_path": p, "session_id": "blk1"}))
        self.assertIn("12 строк в таблицах", soft_of("blk1"))

    def test_block_and_table_are_two_tables(self):
        self.assertIn("2 табл.", H.length_verdict(self.block(3) + "\n\n| a | b |\n|---|---|\n| 1 | 2 |", False))

    def test_unclosed_fence_and_blank_lines(self):
        self.assertEqual(H.measure("x\n```\na\n\nb"), (1, 1, 2))

    def test_table_inside_block_is_not_a_second_table(self):
        self.assertEqual(H.measure("```\n| a | b |\n| 1 | 2 |\n```"), (0, 1, 2))


class Prompt(unittest.TestCase):
    def test_handoff_threshold_265k_one_limit(self):  # В-280
        quiet = transcript(assistant("x", {"input_tokens": 1, "cache_read_input_tokens": 264_000}))
        self.assertIsNone(H.on_prompt({"transcript_path": quiet, "prompt": "привет"}))
        at = transcript(assistant("x", {"input_tokens": 1, "cache_read_input_tokens": 265_000}))
        ctx = H.on_prompt({"transcript_path": at, "prompt": "привет"})["hookSpecificOutput"]["additionalContext"]
        self.assertIn("265k", ctx)
        self.assertIn("python tools/order_sweep.py", ctx)  # TK-1022: the sweep for owner decisions without a card
        self.assertTrue(os.path.exists(os.path.join(os.path.dirname(HOOK), "..", "..", "tools", "order_sweep.py")))
        self.assertNotIn("hard limit", ctx)
        self.assertFalse(hasattr(H, "CTX_HARD"))

    def test_context_guard_and_checklist(self):
        p = transcript(assistant("x", {"input_tokens": 1, "cache_read_input_tokens": 270_000}))
        note = "<task-notification>\n<summary>Agent \"Critic\" finished</summary>\n<result>win rate 52 %, Sharpe 1.1, 9 stops</result></task-notification>"
        ctx = H.on_prompt({"transcript_path": p, "prompt": note})["hookSpecificOutput"]["additionalContext"]
        self.assertIn("270k", ctx)
        self.assertIn("В-264", ctx)
        self.assertIn("В-282", ctx)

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
        self.assertIn("одно время", coordinator("Срок: 8–13 часов, оценка."))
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


GOOD_BRIEF = "git merge master.\nSplit: none — 1 part, one file\nOwner (verbatim, 11.12): «ну вот постоянно складывалось в память» Thesis: x Vessel: stops Ceiling: 0,3 pp"


def spawn(kind, desc, prompt):
    return [h[0] for h in H.spawn_verdict({"subagent_type": kind, "description": desc, "prompt": prompt})]


class Spawn(unittest.TestCase):
    def test_title(self):
        self.assertEqual(spawn("executor", "TK-1006 rules", GOOD_BRIEF), ["spawn-title"])
        self.assertEqual(spawn("executor", "исп · TK-1006 · rules-audit · v1", GOOD_BRIEF), [])

    def test_owner_quote(self):
        self.assertEqual(spawn("critic", "крит · TK-1006 · rules-audit · v1", "check the audit"), ["spawn-quote"])
        self.assertEqual(spawn("critic", "крит · TK-1006 · rules-audit · v1", "check it. Owner words: n/a — own helper task"), [])
        self.assertEqual(spawn("critic", "крит · TK-1006 · rules-audit · v1", "check it. Owner: «да, давай»"), [])  # a short quote is a quote

    def test_thesis_gate_only_for_executors(self):  # В-272 / В-282: no thesis, no run; the VESSELS row is guidance
        brief = "Split: none — 1 part, one file\nOwner: «ну вот постоянно складывалось»"
        self.assertEqual(spawn("executor", "исп · TK-1 · a · v1", brief), ["spawn-thesis"])
        self.assertEqual(spawn("executor", "исп · TK-1 · a · v1", brief + " Thesis: what we see → what we do → why money comes"), [])  # no Vessel / Ceiling needed
        self.assertEqual(spawn("executor", "исп · TK-1 · a · v1", brief + " Row: n/a — code only"), [])
        self.assertEqual(spawn("verifier", "пров · TK-1 · a · v1", brief), [])

    def test_split_line_only_for_executors(self):  # В-297: the size is counted before the spawn
        base = "Owner: «ну вот постоянно складывалось» Thesis: x"
        t = "исп · TK-1 · a · v1"
        self.assertEqual(spawn("executor", t, base), ["spawn-split"])
        self.assertEqual(spawn("executor", t, base + "\nSplit: 2 of 3 by sheet"), [])
        self.assertEqual(spawn("executor", t, base + "\nSplit: none — 1 part, one file"), [])
        self.assertEqual(spawn("executor", t, base + "\nSplit: none"), ["spawn-split"])  # no reason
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


class Settings(unittest.TestCase):
    def test_pretool_matcher_is_anchored(self):
        cfg = json.load(open(os.path.join(os.path.dirname(HOOK), "..", "settings.json"), encoding="utf-8"))
        m = cfg["hooks"]["PreToolUse"][0]["matcher"]
        self.assertTrue(m.startswith("^(") and m.endswith(")$"), m)
        for t in ("Bash", "PowerShell", "Agent", "Task", "mcp__claude-artifacts__publish_version"):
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

    def test_wall_time_per_call(self):  # reported in the card; the bound only catches a regression to the 0,45 s start
        t0 = time.time()
        for _ in range(5):
            subprocess.run([sys.executable, "-S", HOOK], input=b'{"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"ls"}}',
                           capture_output=True, timeout=30)
        print("hook wall time, fast path: %d ms per call" % ((time.time() - t0) / 5 * 1000))
        self.assertLess((time.time() - t0) / 5, 1.0)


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
        for f in glob.glob(os.path.join(ORDER_DIR, "pending-order-*.json")):
            os.remove(f)

    def tearDown(self):
        if self.old_env is None:
            os.environ.pop("CLAUDE_PROJECT_DIR", None)
        else:
            os.environ["CLAUDE_PROJECT_DIR"] = self.old_env

    def prompt(self, text, sid="s1"):
        H.on_prompt({"prompt": text, "session_id": sid})

    def stop(self, reply, sid="s1", first="расскажи", **kw):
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
        self.assertEqual((r["decision"], r["reason"]), ("block", H.ORDER_BLOCK))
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
        r = self.stop("\n".join(f"строка {i}" for i in range(12)))
        self.assertIn("Длинно", r["reason"])  # a block carries every hit in one message
        self.assertIsNone(soft_of("s1"))  # ...and then there is nothing left to warn about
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
        put(os.path.join(self.root, "kb", "decision", "В-995.md"))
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
            "Algorithm: variants — a, b; measurement — c; chosen — a because d.\n\n## Weak points\n- x\n\n## Development\n- y\n")  # kb-pack: a done card also ends with development paths (RULEBOOK §4)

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
        for k in ("запусти", "номеров", "bps", "Длинно"):
            self.assertIn(k, r)
        self.assertEqual(len(r.splitlines()), 4)
        self.assertIsNone(soft_of("ah1"))

    def test_bare_id_only_in_owner_facing_text(self):
        self.assertEqual([h[0] for h in H.style_verdict("TK-5 готов, отчёт в карточке.", False)], ["bare-id"])
        self.assertEqual(H.style_verdict("Brief for the executor of TK-5: read kb/task/TK-5.md, then B-12.", False), [])
        self.assertEqual(H.style_verdict("Готово, карточка `kb/task/TK-5.md`.", False), [])

    NOTE = "<task-notification>\n<summary>%s</summary>\n<result>%s</result>\n</task-notification>"

    def test_checklist_only_for_research_results(self):
        full = H.event_check(self.NOTE % ('Agent "Critic" finished', "Sharpe 1.2, win rate 51 %, 8 stops"))
        self.assertIn("В-264", full)
        generic = H.event_check(self.NOTE % ('Agent "Fix hook" finished', "Tests 132 pass, branch x @ abc"))
        self.assertNotIn("В-264", generic)
        self.assertLess(len(generic), 300)
        self.assertIsNone(H.event_check(self.NOTE % ('Background command "pytest" completed (exit code 0)', "")))
        self.assertIsNone(H.event_check(self.NOTE % ('Monitor "x" stream ended', "Sharpe 1")))
        self.assertIsNone(H.on_prompt({"prompt": self.NOTE % ('Monitor "x" stream ended', "")}))

    # real child reports (alpha transcripts, 703 Agent results): excerpts around the Russian return words that the first TRADING_TERMS missed
    REAL_RESEARCH = [
        "(а) ПРИЧИНЫ УБЫТКОВ августа-сентября у В-104 (loss-days-2026-09-25.md): 1. Стопы — главный источник",
        "день 1: «220 долларов», «чистая прибыль… 250», «соотношение риск-профит… 1 к 6», «прибыльных сделок 26%»",
        "«Хорошая монета и хорошая формация, тогда винрейт будет достаточно хороший»",
        "Обратный каскад, когда каждый следующий перехай выше предыдущего",
        "[ASSUMPTION H1] Целевая доходность ~100%/мес... (physically in PLAN.md)",
        "KPI strip (net $/%, drawdown, Sharpe/Sortino, recovery factor, profit factor, win%, expectancy, time-in-market)",
        "слева панель, 4 плитки и капитал с просадкой; справа «Все варианты»",
    ]
    REAL_CODE = [  # screenshot-project code / tooling children
        "Expected failures (the strings I changed deliberately). Updating test_kinds.",
        "The test run is still going. I'll wait for the monitor to tell me when it finishes.",
        "RETURN, `hooks-t3` @ `1d87a1442`. Tests on the branch: 141 pass / 0 fail (86+49+6); on master: 8 fail.",
        "Проверка закончена. Ничего не запускал и не правил. Одну картинку (полностраничный снимок lifehacker) нарезал в scratchpad.",
    ]

    def test_return_words_get_the_full_checklist_and_code_children_do_not(self):
        note = "<task-notification>\n<task-id>t</task-id>\n<status>completed</status>\n<summary>Agent \"x\" finished</summary>\n" \
               "<note>A task-notification fires each time this agent stops with no live background children of its own.</note>\n<result>%s</result>\n</task-notification>"
        for r in self.REAL_RESEARCH:
            self.assertIn("В-264", H.event_check(note % r), r[:40])
        for r in self.REAL_CODE:
            self.assertNotIn("В-264", H.event_check(note % r), r[:40])  # the boilerplate «agent stops» is not a trading stop

    def test_local_cargo_refused_remote_and_text_pass(self):
        for cmd in ("cargo build --release", "cd /c/x && cargo test -p a", "cargo +nightly bench", "time cargo clippy -- -D warnings",
                    "cargo.exe run", "cargo check", "FOO=1 cargo nextest run"):
            self.assertEqual([h[0] for h in H.shell_verdict(cmd)], ["local-cargo"], cmd)
        for cmd in ("ssh root@13.140.29.171 'cd /srv/alpha && cargo build --release'", "bash tools/vps-check.sh /c/alpha all", "cargo fmt --check",
                    "cargo --version", "git commit -m 'cargo build is for Sofia'", "echo cargo test", "grep -rn 'cargo build' docs/"):
            self.assertEqual(H.shell_verdict(cmd), [], cmd)

    def test_block_log_has_the_zone(self):
        self.assertRegex(H.stamp(), r"^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d[+-]\d\d:\d\d$")

    def test_t3_spawn_tools_get_the_brief_gate(self):
        ok = "«сделай хуки» Thesis: x\nSplit: none — 1 part, one file"
        t = "mcp__t3-code__"
        self.assertEqual(H.pretool_verdict({"tool_name": t + "delegate_task", "tool_input": {"task": ok, "role": "implementation"}}), [])
        ids = lambda d: sorted(h[0] for h in H.pretool_verdict(d))
        self.assertEqual(ids({"tool_name": t + "delegate_task", "tool_input": {"task": "do it", "role": "implementation"}}),
                         ["spawn-quote", "spawn-split", "spawn-thesis"])
        self.assertEqual(ids({"tool_name": t + "delegate_task", "tool_input": {"task": "Owner words: n/a — tooling", "role": "review"}}), [])
        self.assertEqual(ids({"tool_name": t + "t3_thread_launch", "tool_input": {"title": "x", "message": "Role: executor. go"}}),
                         ["spawn-quote", "spawn-split", "spawn-thesis"])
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

    def test_agree_opener_is_the_enforced_rule(self):  # the owner's rule: first line yes / no / partly + the number, never «согласен»
        self.assertEqual([h[0] for h in H.style_verdict("Согласен: 5 из 5.", False)], [])  # a number in the line passes
        self.assertEqual([h[0] for h in H.style_verdict("Согласен, делаем.", False)], ["agree-opener"])
        self.assertEqual(H.style_verdict("Да: 5 из 5.", False), [])
        self.assertEqual(H.style_verdict("Частично: 3 из 5.", False), [])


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
        self.assertIn("ENGLISH", H.on_stop({"transcript_path": p, "session_id": "c2"})["reason"])
        p = transcript(user(self.BRIEF), assistant("\n".join(f"line {i}" for i in range(7))))
        self.assertIn("В-164", H.on_stop({"transcript_path": p, "session_id": "c3"})["reason"])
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


if __name__ == "__main__":
    unittest.main()
