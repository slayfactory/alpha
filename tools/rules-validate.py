"""Weekly validation of the rule system (TK-1006, rules audit 11.12): did the rules stop getting lost?

Three counts over the session transcripts of the last N days (one Python process, read only):
  1. owner repeats — owner messages that scold a repeat («сколько раз», «я же говорил», «опять», «приказ»…). A proxy of the
     outcome itself: the rebuild works when the share falls week over week.
  2. hook replay and live blocks — the style checks over the coordinator's text messages and the shell guard over every
     Bash / PowerShell command of the window (patterns of `.claude/hooks/alpha_hooks.py`), plus the live block log
     `~/.claude/alpha-hook-blocks.jsonl`. A pattern that fires on ordinary text is read from its first examples and dropped.
  3. loading rate per tier — in how many sessions a memory body, the digest-tier skills, preferences.md were opened by a tool.

Run: PYTHONUTF8=1 python tools/rules-validate.py [--days 7] [--examples 2]
"""
import argparse
import collections
import datetime
import importlib.util
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("alpha_hooks", os.path.join(HERE, "..", ".claude", "hooks", "alpha_hooks.py"))
H = importlib.util.module_from_spec(spec)
spec.loader.exec_module(H)

REPEAT = re.compile(r"сколько раз|в который раз|я же (?:говорил|писал|просил|приказ)|не первый раз|мил+ион раз|уже (?:говорил|писал|просил)|"
                    r"\bопять\b|как я (?:уже )?говорил|запиши (?:в )?приказ", re.I)
SKILLS = ("alpha-research", "poteto-mode")


def russian(text):
    """Owner-facing messages are Russian; an English message is a child's report or a note (≥ 30 % Cyrillic letters)."""
    cyr = len(re.findall(r"[А-Яа-яЁё]", text))
    return cyr >= 12 and cyr >= 0.3 * len(re.findall(r"[A-Za-zА-Яа-яЁё]", text))


def files(root, cutoff):
    for proj in sorted(os.listdir(root)):
        if "alpha" not in proj.lower():
            continue
        for d, _, fs in os.walk(os.path.join(root, proj)):
            for f in fs:
                p = os.path.join(d, f)
                if f.endswith(".jsonl") and os.stat(p).st_mtime >= cutoff:
                    yield p


def entries(path, since):
    with open(path, encoding="utf-8", errors="ignore") as fh:
        for line in fh:
            try:
                e = json.loads(line)
            except ValueError:
                continue
            if (e.get("timestamp") or "9") >= since:
                yield e


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--days", type=int, default=7)
    ap.add_argument("--examples", type=int, default=2)
    ap.add_argument("--root", default=os.path.join(os.path.expanduser("~"), ".claude", "projects"))
    a = ap.parse_args()
    now = datetime.datetime.now(datetime.timezone.utc)
    since = (now - datetime.timedelta(days=a.days)).strftime("%Y-%m-%dT%H:%M:%S")
    cutoff = (now - datetime.timedelta(days=a.days + 1)).timestamp()

    sessions = coord = 0
    owner_msgs = owner_rep = 0
    msgs = 0
    style = collections.Counter()
    style_ex = collections.defaultdict(list)
    cmds = slow = 0
    shell = collections.Counter()
    shell_ex = collections.defaultdict(list)
    tier = collections.Counter()
    for path in files(a.root, cutoff):
        es = list(entries(path, since))
        if not es:
            continue
        sessions += 1
        first = next((H._user_text(e) for e in es if e.get("type") == "user" and H._user_text(e)), "")
        worker = bool(H.WORKER_PREAMBLE.search(first)) or os.sep + "subagents" + os.sep in path
        if not worker:
            coord += 1
        opened = set()
        last_user = ""
        for e in es:
            m = e.get("message") if isinstance(e.get("message"), dict) else {}
            if e.get("type") == "user":
                t = H._user_text(e)
                if t:
                    last_user = t
                    if not worker and not H.AGENT_EVENT.search(t) and not t.lstrip().startswith("<"):
                        owner_msgs += 1
                        owner_rep += bool(REPEAT.search(t))
            elif e.get("type") == "assistant":
                for c in m.get("content") or []:
                    if not isinstance(c, dict):
                        continue
                    if c.get("type") == "text" and not worker and russian(c.get("text") or ""):  # owner-facing = mostly Russian
                        msgs += 1
                        for pid, _ in H.style_verdict(c["text"], bool(H.AGENT_EVENT.search(last_user))):
                            style[pid] += 1
                            if len(style_ex[pid]) < a.examples:
                                style_ex[pid].append(c["text"][:90].replace("\n", " "))
                    elif c.get("type") == "tool_use":
                        name, inp = c.get("name"), c.get("input") or {}
                        if name in H.SHELL_TOOLS:
                            cmd = inp.get("command") or ""
                            cmds += 1
                            slow += any(t in cmd for t in H._TRIGGERS)
                            for pid, _ in H.shell_verdict(cmd):
                                shell[pid] += 1
                                if len(shell_ex[pid]) < a.examples:
                                    shell_ex[pid].append(cmd[:110].replace("\n", " "))
                        elif name == "Read":
                            fp = str(inp.get("file_path") or "").replace("\\", "/")
                            if "/memory/" in fp and not fp.endswith("/MEMORY.md"):
                                opened.add("memory body")
                            elif fp.endswith(".claude/preferences.md"):
                                opened.add("preferences.md")
                            elif fp.endswith("references/owner-rules.md"):
                                opened.add("skill owner-rules.md")
                        elif name == "Skill" and str(inp.get("skill") or "") in SKILLS:
                            opened.add("skill " + inp["skill"])
        for t in opened:
            tier[t] += 1
        if worker:
            tier["(worker or subagent sessions)"] += 1

    print("window: last %d days from %s UTC; %d session files (%d coordinator-type, %d worker / subagent)" % (
        a.days, since, sessions, coord, sessions - coord))
    print("\n1. owner repeats (proxy regex): %d of %d owner messages = %.1f %%" % (owner_rep, owner_msgs, 100.0 * owner_rep / max(owner_msgs, 1)))
    print("\n2. hook replay (what the hooks would have blocked), measured:")
    print("   Stop style checks over %d coordinator messages:" % msgs)
    for pid, n in style.most_common():
        print("     %-15s %4d  (%.1f %%)  e.g. %s" % (pid, n, 100.0 * n / max(msgs, 1), " | ".join(style_ex[pid])))
    print("   shell guard over %d commands; %d (%.0f %%) reach the slow path:" % (cmds, slow, 100.0 * slow / max(cmds, 1)))
    for pid, n in shell.most_common():
        print("     %-15s %4d  e.g. %s" % (pid, n, " | ".join(shell_ex[pid])))
    live = collections.Counter()
    log = H.BLOCK_LOG
    if os.path.exists(log):
        for line in open(log, encoding="utf-8", errors="ignore"):
            try:
                r = json.loads(line)
            except ValueError:
                continue
            if r.get("t", "") >= since:
                live[r.get("hook")] += 1
    print("   live blocks in %s: %s" % (log, dict(live) or "none yet"))
    print("\n3. loading rate per tier (sessions that opened it by a tool call, of %d):" % sessions)
    for t in ("memory body", "skill alpha-research", "skill poteto-mode", "skill owner-rules.md", "preferences.md"):
        print("   %-22s %3d" % (t, tier[t]))
    return 0


if __name__ == "__main__":
    sys.exit(main())
