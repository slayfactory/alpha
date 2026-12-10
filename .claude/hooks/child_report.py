#!/usr/bin/env python3
"""Child-thread report policing (TK-982: merged child_silence.py + report_length.py). Only child threads
(BB_THREAD_ID has parent_thread_id in ~/.bb/bb.db, read-only) are checked.

PostToolUse — silence until the final report (owner 27.11: «чтобы дочерние треды вообще молчали и только когда
отдают отдавали текст»): text in the model turn that made this tool call → a hint into the context.
Stop — В-164 (owner 20.11: «и это ОБЯЗАТЕЛЬНО а не советы»): the final message is in English and ≤ 5 non-empty
lines (more only with a «Reason: …» line); otherwise the turn is returned once for a rewrite."""
import json
import os
import re
import sqlite3
import sys

DB = os.path.expanduser("~/.bb/bb.db")
LIMIT = 5
SILENCE = ("SILENCE (owner 27.11): you wrote text before this tool call. Child threads write NO text between tool calls — "
           "no narration, no progress lines. Text only in the final report (≤ 5 lines, in ENGLISH) or for a blocker.")


def is_child():
    tid = os.environ.get("BB_THREAD_ID")
    if not tid or not os.path.exists(DB):
        return False
    try:
        c = sqlite3.connect(f"file:{DB}?mode=ro", uri=True, timeout=2)
        row = c.execute("select parent_thread_id from threads where id=?", (tid,)).fetchone()
        return bool(row and row[0])
    except Exception:
        return False


def assistant_messages(path, tail):
    with open(path, "rb") as f:
        f.seek(0, os.SEEK_END)
        f.seek(max(0, f.tell() - tail))
        lines = f.read().decode("utf-8", "ignore").splitlines()
    out = []
    for line in lines:
        try:
            e = json.loads(line)
        except ValueError:
            continue
        if e.get("type") == "assistant":
            out.append(e.get("message") or {})
    return out


def spoke_before(path, tool_id):
    entries = assistant_messages(path, 200_000)
    mid = next((m.get("id") for m in reversed(entries)
                if any(c.get("id") == tool_id for c in m.get("content") or [] if isinstance(c, dict))), None)
    if not mid:
        return False
    return any(c.get("type") == "text" and c.get("text", "").strip()
               for m in entries if m.get("id") == mid for c in m.get("content") or [] if isinstance(c, dict))


def last_text(path):
    for m in reversed(assistant_messages(path, 400_000)):
        parts = [c.get("text", "") for c in m.get("content") or [] if isinstance(c, dict) and c.get("type") == "text"]
        if parts:
            return "\n".join(parts)
    return ""


def post_tool(d):
    path, tool_id = d.get("transcript_path"), d.get("tool_use_id")
    if path and tool_id and os.path.exists(path) and spoke_before(path, tool_id):
        print(json.dumps({"hookSpecificOutput": {"hookEventName": "PostToolUse", "additionalContext": SILENCE}}))


def stop(d):
    path = d.get("transcript_path")
    if d.get("stop_hook_active") or not path or not os.path.exists(path):
        return
    text = last_text(path)
    bare = re.sub(r"«[^»]*»|`[^`]*`|\[[^\]]*\]\([^)]*\)", "", text)  # owner quotes, code, links may stay Russian
    if re.search(r"[А-Яа-яЁё]{3,}", bare):
        print(json.dumps({"decision": "block", "reason": "Child threads report in ENGLISH only (AGENTS.md, owner 27.11). "
                          "Rewrite the final report in English, ≤ 5 lines; quote the owner verbatim in «…»."}))
        return
    rows = [r for r in text.splitlines() if r.strip()]
    if len(rows) <= LIMIT or any(r.lstrip("-* ").startswith(("Reason:", "Обоснование:")) for r in rows):
        return
    print(json.dumps({"decision": "block", "reason": f"В-164 MANDATORY: final message has {len(rows)} lines > {LIMIT}. "
                      "Rewrite it in ≤ 5 lines, ≤ 20 words each (status · answer+numbers · branch+SHA · kb card path · deviations); move details to the kb card. "
                      "Only if more is truly needed, add one line «Reason: …»."}))


def main():
    d = json.load(sys.stdin)
    if not is_child():
        return
    ev = d.get("hook_event_name")
    if ev == "PostToolUse":
        post_tool(d)
    elif ev == "Stop":
        stop(d)


if __name__ == "__main__":
    try:
        main()
    except Exception:
        pass
