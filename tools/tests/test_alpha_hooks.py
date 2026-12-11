"""TK-1005 / TK-1006: the single project hook dispatcher `.claude/hooks/alpha_hooks.py` and the card gate of `tools/kb.py precommit`.
Every hook has one positive case (it blocks) and one false-positive case (the ordinary text it must let through)."""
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
    def test_handoff_threshold_265k_one_limit(self):  # В-280
        quiet = transcript(assistant("x", {"input_tokens": 1, "cache_read_input_tokens": 264_000}))
        self.assertIsNone(H.on_prompt({"transcript_path": quiet, "prompt": "привет"}))
        at = transcript(assistant("x", {"input_tokens": 1, "cache_read_input_tokens": 265_000}))
        ctx = H.on_prompt({"transcript_path": at, "prompt": "привет"})["hookSpecificOutput"]["additionalContext"]
        self.assertIn("265k", ctx)
        self.assertNotIn("hard limit", ctx)
        self.assertFalse(hasattr(H, "CTX_HARD"))

    def test_context_guard_and_checklist(self):
        p = transcript(assistant("x", {"input_tokens": 1, "cache_read_input_tokens": 270_000}))
        ctx = H.on_prompt({"transcript_path": p, "prompt": "<task-notification>x"})["hookSpecificOutput"]["additionalContext"]
        self.assertIn("270k", ctx)
        self.assertIn("В-264", ctx)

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
        self.assertIn("never bps", coordinator("Стоп короче на 12 bps."))
        self.assertEqual(coordinator("Комиссия `1,4 bps` взята из брифа."), "")  # in backticks; no bare id outside

    def test_bare_task_id(self):
        self.assertIn("bare task", coordinator("Результат в карточке TK-895."))
        self.assertEqual(coordinator("Результат в карточке `TK-895`, решение «В-258»."), "")

    def test_utc(self):
        self.assertIn("GMT+4", coordinator("Окно закрывается в 14:00 UTC."))
        self.assertEqual(coordinator("Окно закрывается в 14:00 UTC = 18:00 GMT+4."), "")

    def test_estimate_range(self):
        self.assertIn("ONE nearest", coordinator("Срок: 8–13 часов, оценка."))
        self.assertEqual(coordinator("Новый час начинается через 6–25 минут после конца часа."), "")

    def test_agree_opener(self):
        self.assertIn("В-277", coordinator("Согласен.\nСчитаю дальше."))
        self.assertEqual(coordinator("Согласен: 12 из 40 стопов режет фильтр."), "")  # a number in line 1

    def test_auc(self):
        self.assertIn("из 100", coordinator("Модель даёт AUC 0,71."))
        self.assertEqual(coordinator("AUC 0,71: из 100 сигналов верны 12, базовая доля 9."), "")

    def test_idle_only_after_an_agent_event(self):
        self.assertIn("NO owner text", coordinator("Простой.", event=True))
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

    def test_pkill_on_srv(self):
        self.assertEqual(bash('ssh root@5.231.25.224 "pkill -f alpha"'), ["pkill-srv"])
        self.assertEqual(bash("ssh root@13.140.29.171 'pkill -f tk862_hdr.js'"), [])  # Sofia builds are not srv
        self.assertEqual(bash('git commit -m "ssh and pkill are banned on srv"'), [])

    def test_store_verify(self):
        self.assertEqual(bash("alpha breakout tick --store-verify"), ["store-verify"])
        self.assertEqual(bash("grep -rn -- --store-verify docs/"), [])
        self.assertEqual(bash('python tools/kb.py find "--store-verify"'), [])  # replay: a quoted search word is not the flag
        self.assertEqual(bash("python tools/chron.py add --text '--store-verify is banned'"), [])
        self.assertEqual(bash("ssh srv '/data/tk855/bin/alpha-live.tk885 breakout tick --store-verify'"), ["store-verify"])
        self.assertEqual(bash('python tools/chron.py add --text "run alpha --store-verify"'), [])  # quoted text, not a flag
        self.assertEqual(bash('python tools/chron.py add --text "cd x; run alpha --store-verify"'), [])
        self.assertEqual(bash("ssh srv 'cd /data/tk855; ./alpha breakout tick --store-verify'"), ["store-verify"])
        self.assertEqual(bash("systemd-run --unit=u /data/tk855/bin/alpha breakout tick --store-verify"), ["store-verify"])

    def test_ssh_poll_loop(self):
        self.assertEqual(bash("until ssh srv test -f /data/x/READY; do sleep 30; done"), ["ssh-poll"])
        self.assertEqual(bash('ssh srv "until test -f /data/x/READY; do sleep 30; done"'), [])  # the loop runs on srv

    def test_delete_protected_data(self):
        self.assertEqual(bash('ssh srv "rm -rf /data/collect/binance/2026-11"'), ["delete-data"])
        self.assertEqual(bash('ssh srv "rm -rf /data/tk968/h1/tq"'), [])  # an agent's own task output is not a dataset
        self.assertEqual(bash('ssh srv "rm -rf /box/tk902-bench"'), [])  # a throwaway dir of its own
        # replay (3 of 3 blocks were false): the path of a dataset sits in another command of the same quoted remote line
        self.assertEqual(bash("ssh srv 'cd /data/tk952; rm -rf raw1h/B; python3 o.py /data/collect/binance/data/s.jsonl 6'"), [])
        self.assertEqual(bash("ssh srv 'cd /data/tk899/a3; rm -rf fill; ls /data/p42-tk599/tick-store | wc -l'"), [])
        self.assertEqual(bash("ssh srv 'ls /data/collect/x && rm -rf /data/collect/x/old'"), ["delete-data"])
        self.assertEqual(bash('ssh srv "rm -rf /data/p42-tk599/tick-store/2026-11"'), ["delete-data"])
        self.assertEqual(bash('ssh srv "rm -rf /data/p42-tk599/scratch-run"'), [])  # not the tick store itself
        self.assertEqual(bash('ssh srv "rm -rf /data/p42-tk599/bin"'), ["delete-data"])  # the engine binary stays protected
        # a relative rm after `cd <dataset>` is a delete of the dataset (the verifier: 6df07f4b9 blocked it, 22b2e4466 let it pass)
        self.assertEqual(bash("ssh srv 'cd /data/collect && rm -rf *'"), ["delete-data"])
        self.assertEqual(bash("ssh srv 'cd /data/collect; rm -rf binance'"), ["delete-data"])
        self.assertEqual(bash("cd /data/collect && rm -rf binance"), ["delete-data"])  # cd and rm in two segments of one machine
        self.assertEqual(bash("ssh srv 'cd /data/collect/binance && cd data && find . -delete'"), ["delete-data"])
        self.assertEqual(bash("ssh srv 'cd /data/collect; cd /data/tk952; rm -rf raw1h'"), [])  # the cwd moved to an own dir
        self.assertEqual(bash("ssh srv 'cd /data/collect; rm -rf /data/tk952/raw1h'"), [])  # an absolute own path
        self.assertEqual(bash("ssh srv 'cd /data/tk899/a3; rm -rf fill; ls /data/collect/x'"), [])
        self.assertEqual(bash("cd /data/collect\nssh srv 'rm -rf raw1h'"), [])  # an ssh line is a fresh shell
        self.assertEqual(bash("rm -rf target/debug"), [])
        self.assertEqual(bash('ssh srv "rm -rf /data/collect/binance/2026-11" # Owner delete: «удали ноябрь»'), [])

    def test_ordinary_commands_pass(self):
        for c in ("ls -la", "git status", "python tools/kb.py check", "cargo fmt --check", "cat <<'EOF'\nssh pkill rm -rf /data/x\nEOF"):
            self.assertEqual(bash(c), [], c)


GOOD_BRIEF = "git merge master. Owner (verbatim, 11.12): «ну вот постоянно складывалось в память» Thesis: x Vessel: stops Ceiling: 0,3 pp"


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

    def test_vessel_row_only_for_executors(self):
        self.assertEqual(spawn("executor", "исп · TK-1 · a · v1", "Owner: «ну вот постоянно складывалось»"), ["spawn-row"])
        self.assertEqual(spawn("executor", "исп · TK-1 · a · v1", "Owner: «ну вот постоянно складывалось» Row: n/a — code only"), [])
        self.assertEqual(spawn("verifier", "пров · TK-1 · a · v1", "Owner: «ну вот постоянно складывалось»"), [])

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


class CardGate(unittest.TestCase):
    """tools/kb.py precommit: a task card that becomes done (preferences 6, 35, 45, 48; В-263)."""
    import kb as _kb

    FULL = ("---\nid: TK-1\ntype: task\nstatus: done\ntitle: t\ndate: 2026-12-11\nlinks: []\nsupersedes: []\n---\n"
            "Algorithm: variants — a, b; measurement — c; chosen — a because d.\n\n## Weak points\n- x\n")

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
        g = self.gaps(self.FULL + "Σ +120 $, Sharpe 2,1.\n")
        self.assertEqual(len(g), 1)
        self.assertIn("перехай", g[0])
        ok = "Σ +120 $, Sharpe 2,1, re-high 15 days, drawdown 40 $ (8 %), win rate 62 %, stops 3 · -90 $, small minuses 40 · -50 $.\n"
        self.assertEqual(self.gaps(self.FULL + ok), [])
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


if __name__ == "__main__":
    unittest.main()
