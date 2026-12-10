"""Coordinator Stop hook: short messages (owner 10.12 «зачем мне это знать?», 11.12 «зачем пишешь так дохуя?» →
«мы же уже обсуждали это»). A memory rule did not hold, so the length is enforced here.

Trigger = the last user-side message of the transcript:
- an agent event (`[bb system]`, `[bb message from thread:`, `watchdog:`) → at most AGENT_PROSE prose lines and one
  table of at most AGENT_ROWS rows;
- the owner's own message → at most OWNER_PROSE prose lines and OWNER_TABLES tables.
Escape (owner asked for detail in this very message — a plan, an explanation, a full list): a first line
«Подробно по запросу:» / «Detail on request:»."""
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(__file__))
from child_report import is_child, last_text  # noqa: E402

AGENT_PROSE, AGENT_ROWS = 4, 8
OWNER_PROSE, OWNER_TABLES, OWNER_ROWS = 10, 1, 10
AGENT = re.compile(r"^\s*(\[bb system\]|\[bb message from thread:|watchdog:)", re.I)
ESCAPE = re.compile(r"^\s*(Подробно по запросу|Detail on request)\s*:", re.I)


def last_user_text(path, tail=600_000):
    with open(path, "rb") as f:
        f.seek(0, os.SEEK_END)
        f.seek(max(0, f.tell() - tail))
        lines = f.read().decode("utf-8", "ignore").splitlines()
    for line in reversed(lines):
        try:
            e = json.loads(line)
        except ValueError:
            continue
        if e.get("type") != "user":
            continue
        c = (e.get("message") or {}).get("content")
        if isinstance(c, str):
            return c
        parts = [p.get("text", "") for p in c or [] if isinstance(p, dict) and p.get("type") == "text"]
        parts = [p for p in parts if p.strip() and "<system-reminder>" not in p]
        if parts:  # tool results carry no text part and are skipped
            return "\n".join(parts)
    return ""


def measure(text):
    """(prose lines, tables, table body rows) of a markdown message."""
    prose = tables = rows = 0
    in_table = False
    for raw in text.splitlines():
        s = raw.strip()
        if not s:
            in_table = False
            continue
        if s.startswith("|"):
            if not in_table:
                in_table, tables = True, tables + 1
                continue  # header row
            if re.fullmatch(r"\|[\s:|-]+\|?", s):
                continue  # separator row
            rows += 1
        else:
            in_table = False
            prose += 1
    return prose, tables, rows


def verdict(text, agent):
    if ESCAPE.search(text.strip().splitlines()[0] if text.strip() else ""):
        return None
    prose, tables, rows = measure(text)
    if agent:
        if prose <= AGENT_PROSE and tables <= 1 and rows <= AGENT_ROWS:
            return None
        return (f"Owner rule (10.12 «зачем мне это знать?», 11.12 «зачем пишешь так дохуя?» → «мы же уже обсуждали это»): "
                f"this turn answers an AGENT event, the message has {prose} prose lines, {tables} tables, {rows} table rows. "
                f"Limit: ≤ {AGENT_PROSE} prose lines and one table ≤ {AGENT_ROWS} rows. No finished critic-checked verdict "
                "(interim, FIX, restart, ETA, «не определено») → ONE line or «<линия>: без изменений». A finished result → "
                "the line it belongs to first, number first, ≤ 4 lines + one small table. No «моё чтение», no process. Rewrite.")
    if prose <= OWNER_PROSE and tables <= OWNER_TABLES and rows <= OWNER_ROWS:
        return None
    return (f"Owner rule (11.12 «зачем пишешь так дохуя?»): the answer has {prose} prose lines, {tables} tables, {rows} table "
            f"rows. Limit: ≤ {OWNER_PROSE} prose lines, {OWNER_TABLES} table ≤ {OWNER_ROWS} rows; answer the literal question in "
            "line 1. Rewrite shorter. Only if the owner asked for detail in this message (a plan, an explanation, a full "
            "list), keep it and start with the line «Подробно по запросу:».")


def main():
    data = json.load(sys.stdin)
    if data.get("stop_hook_active") or is_child():
        return
    path = data.get("transcript_path")
    if not path or not os.path.exists(path):
        return
    text = last_text(path)
    if not text:
        return
    reason = verdict(text, bool(AGENT.search(last_user_text(path))))
    if reason:
        print(json.dumps({"decision": "block", "reason": reason}, ensure_ascii=False))


if __name__ == "__main__":
    try:
        main()
    except Exception:
        pass
