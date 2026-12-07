#!/usr/bin/env python3
"""В-264 / В-263 checklist (owner 07.12: «ты щас был супер прав по тому что мне не нравится» + «4 категории и проверки по ним»).
Cheap by design: no subprocess, no file reads except the brief on spawn.
- UserPromptSubmit: only when the prompt carries a child result (bb message / completed) — injects the 4-cell + 7-point checklist.
- PreToolUse (Bash/PowerShell): `bb thread spawn … --prompt-file F` of a research brief (mentions alpha-research) without «В-264» → deny."""
import json, re, sys

RESULT = re.compile(r"\[bb message from thread|@thread:\S+ completed|\bDONE\b|verdict", re.I)
SPAWN = re.compile(r"\bthread\s+(?:spawn|create)\b.*?--prompt-file\s+(\"[^\"]+\"|'[^']+'|\S+)", re.I | re.S)
CHECK = ("В-264 check before reporting this result to the owner: (1) cell: true+ / false+ / true− / false−; "
         "«работает» → attack false+ (2026-only? by construction? best of how many? few trades? old engine?); "
         "«не работает» → attack false− (untested variants, opposite direction, Σ $ only, one-line story, old data). "
         "(2) stops n·$ and small losses n·$ as SEPARATE lines, per year AND month; KEY metrics (owner 08.12): перехай = max days to a new high, win rate, Sharpe, max stops in a row, max minuses in a row, minuses n, stops n, R:R; no year Σ/dd as the key. "
         "(3) search mode: best working variant first. (4) owner idea → critic before «closed». (5) ≤ 4 lines + compact table, no task ids.")
BRIEF = ("Research brief lacks «В-264»: add one line — «Rules В-263 + В-264: search mode; stops n·$ and small losses n·$ separate per "
         "year AND month, key metrics (owner 08.12): перехай = max days to a new high, win rate, Sharpe, max stops in a row, max minuses in a row, minuses n, stops n, R:R; self-check every verdict as true+/false+/true−/false− (attack false+ and false−); "
         "no one-line «doesn't work» stories». Then spawn again.")


def out(obj):
    sys.stdout.write(json.dumps(obj, ensure_ascii=False))


def main():
    try:
        d = json.load(sys.stdin)
    except Exception:
        return 0
    ev = d.get("hook_event_name") or ""
    if ev == "UserPromptSubmit":
        if RESULT.search(d.get("prompt") or ""):
            out({"hookSpecificOutput": {"hookEventName": "UserPromptSubmit", "additionalContext": CHECK}})
        return 0
    if ev == "PreToolUse" and d.get("tool_name") in ("Bash", "PowerShell"):
        m = SPAWN.search((d.get("tool_input") or {}).get("command") or "")
        if not m:
            return 0
        path = m.group(1).strip("\"'")
        store = __import__("os").environ.get("BB_THREAD_STORAGE", "")
        path = re.sub(r"^\$(?:env:)?BB_THREAD_STORAGE", lambda _: store, path)
        try:
            txt = open(path, encoding="utf-8").read()
        except Exception:
            return 0
        if "alpha-research" in txt and "В-264" not in txt:
            out({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "deny", "permissionDecisionReason": BRIEF}})
    return 0


if __name__ == "__main__":
    sys.exit(main())
