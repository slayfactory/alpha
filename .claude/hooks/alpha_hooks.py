"""All project hooks in one process per event (TK-1005, В-279: Orca, tokens and latency). Replaces 8 scripts
(TK-982 and earlier): every hook was its own Python start, ~0,5 s each on Windows, 6–7 per Bash call.

Events (`.claude/settings.json`):
- UserPromptSubmit — context guard (В-161, 260k); a child result arriving → the В-264 checklist into the context.
- Stop — coordinator: message length (owner 10.12 «зачем мне это знать?», 11.12 «зачем пишешь так дохуя?») and no
  «Запускать?» for a step of the owner's own order (AGENTS.md Permission 27.11). An Orca worker session (its first
  message is a dispatch preamble with worker_done) gets the child rule instead.
- SubagentStop — our child agents (executor, verifier, critic, light): final report in English, ≤ 5 lines (В-164).
Escapes: «Подробно по запросу:» / «Detail on request:» (length), «Owner decision: …» (go-question), «Reason: …» (child).
Any failure of the hook itself = pass (never block work on a hook bug)."""
import json
import os
import re
import sys

CTX_LIMIT, CTX_HARD = 260_000, 265_000
CHILD_LINES = 5
CHILD_AGENTS = {"executor", "verifier", "critic", "light"}
AGENT_PROSE, AGENT_ROWS = 4, 8
OWNER_PROSE, OWNER_TABLES, OWNER_ROWS = 5, 1, 10  # preferences 4: the answer ≤ 5 lines, a table only for a result

# a child result: a native task notification, an Orca mail header «From: … (worker_done)», old bb events
AGENT_EVENT = re.compile(r"^\s*(<task-notification>|\[bb system\]|\[bb message from thread:|watchdog:)|\(worker_done\)", re.I)
WORKER_PREAMBLE = re.compile(r"You are a dispatched worker")  # the first message of an Orca worker session
LEN_ESCAPE = re.compile(r"^\s*(Подробно по запросу|Detail on request)\s*:", re.I)
GO_ESCAPE = re.compile(r"^\s*[-*]?\s*(Owner decision|Решение владельца)\s*:", re.I | re.M)
GO_ASK = re.compile(
    r"(запуска(ть|ем|ю)\s*\?|запустить\s*\?|стартуем\s*\?|начинаем\s*\?|можно\s+запуска\w*\s*\?|"
    r"жду\s+(тво(его|й|ё)|ваш)|нужно\s+тво[её]\s*«?да|скажи\s*«?да|дай\s+(добро|го|отмашку)|"
    r"тво[её]\s+«да»|после\s+твоего\s+«?да|shall i (launch|start|run)|should i (launch|start|run))", re.I)

CHECK = ("В-264 check before reporting this child result to the owner: (1) cell true+ / false+ / true− / false−; "
         "«работает» → attack false+ (one period? by construction? best of how many? few trades?); «не работает» → attack "
         "false− (untested variants, opposite direction, Σ $ only, one-line story). (2) stops n·$ and small minuses n·$ as "
         "separate lines by month; key metrics: перехай, win rate, Sharpe, stops / minuses n and in a row, R:R. "
         "(3) best working variant first. (4) owner idea → critic before «closed». (5) ≤ 4 lines + compact table, no task ids.")


# ---------- transcript reading ----------

def _entries(path, tail):
    with open(path, "rb") as f:
        f.seek(0, os.SEEK_END)
        f.seek(max(0, f.tell() - tail))
        lines = f.read().decode("utf-8", "ignore").splitlines()
    for line in lines:
        try:
            yield json.loads(line)
        except ValueError:
            continue


def last_text(path):
    msgs = [e.get("message") or {} for e in _entries(path, 400_000) if e.get("type") == "assistant"]
    for m in reversed(msgs):
        parts = [c.get("text", "") for c in m.get("content") or [] if isinstance(c, dict) and c.get("type") == "text"]
        if parts:
            return "\n".join(parts)
    return ""


def _user_text(e):
    c = (e.get("message") or {}).get("content")
    if isinstance(c, str):
        return c
    parts = [p.get("text", "") for p in c or [] if isinstance(p, dict) and p.get("type") == "text"]
    return "\n".join(p for p in parts if p.strip() and "<system-reminder>" not in p)


def last_user_text(path):
    """The last thing that reached the model from outside: a user message or a message queued mid-turn
    (stored as an `attachment` of type `queued_command`, e.g. an Orca worker_done mail)."""
    for e in reversed(list(_entries(path, 600_000))):
        if e.get("type") == "user":
            t = _user_text(e)
        elif e.get("type") == "attachment" and (e.get("attachment") or {}).get("type") == "queued_command":
            t = _user_text({"message": {"content": e["attachment"].get("prompt")}})
        else:
            continue
        if t:  # tool results carry no text part
            return t
    return ""


def first_user_text(path):
    with open(path, "rb") as f:
        lines = f.read(300_000).decode("utf-8", "ignore").splitlines()
    for line in lines:
        try:
            e = json.loads(line)
        except ValueError:
            continue
        if e.get("type") == "user":
            t = _user_text(e)
            if t:
                return t
    return ""


def context_tokens(path):
    for e in reversed(list(_entries(path, 400_000))):
        u = (e.get("message") or {}).get("usage") if isinstance(e.get("message"), dict) else None
        if u:
            return u.get("input_tokens", 0) + u.get("cache_read_input_tokens", 0) + u.get("cache_creation_input_tokens", 0)
    return 0


# ---------- rules ----------

def child_verdict(text):
    """None — pass; a string — why the child's final report is returned."""
    bare = re.sub(r"«[^»]*»|`[^`]*`|\[[^\]]*\]\([^)]*\)", "", text)  # owner quotes, code, links may stay Russian
    if re.search(r"[А-Яа-яЁё]{3,}", bare):
        return ("Child agents report in ENGLISH only (AGENTS.md, owner 27.11). Rewrite the final report in English, "
                "≤ 5 lines; quote the owner verbatim in «…».")
    rows = [r for r in text.splitlines() if r.strip()]
    if len(rows) <= CHILD_LINES or any(r.lstrip("-* ").startswith(("Reason:", "Обоснование:")) for r in rows):
        return None
    return (f"В-164 MANDATORY: final report has {len(rows)} lines > {CHILD_LINES}. Rewrite in ≤ 5 lines, ≤ 20 words each "
            "(status · answer+numbers · branch+SHA · kb card path · deviations); details go into the kb card. "
            "Only if more is truly needed, add one line «Reason: …».")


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
            if not re.fullmatch(r"\|[\s:|-]+\|?", s):
                rows += 1
        else:
            in_table = False
            prose += 1
    return prose, tables, rows


def length_verdict(text, agent):
    lines = text.strip().splitlines()
    if lines and LEN_ESCAPE.search(lines[0]):
        return None
    prose, tables, rows = measure(text)
    if agent:
        if prose <= AGENT_PROSE and tables <= 1 and rows <= AGENT_ROWS:
            return None
        return (f"Owner rule (10.12 «зачем мне это знать?», 11.12 «зачем пишешь так дохуя?»): this turn answers an AGENT "
                f"event, the message has {prose} prose lines, {tables} tables, {rows} rows. Limit ≤ {AGENT_PROSE} prose "
                f"lines and one table ≤ {AGENT_ROWS} rows. No finished checked result → ONE line. A result → its line first, "
                "number first. No process. Rewrite.")
    if prose <= OWNER_PROSE and tables <= OWNER_TABLES and rows <= OWNER_ROWS:
        return None
    return (f"Owner rule (11.12 «зачем пишешь так дохуя?»): the answer has {prose} prose lines, {tables} tables, {rows} rows. "
            f"Limit ≤ {OWNER_PROSE} prose lines, {OWNER_TABLES} table ≤ {OWNER_ROWS} rows; the literal question in line 1. "
            "Rewrite shorter. Only if the owner asked for detail in this message, start with «Подробно по запросу:».")


def go_verdict(text):
    if GO_ESCAPE.search(text):
        return None
    tail = "\n".join(text.strip().splitlines()[-6:])
    tail = re.sub(r"«[^»]*»|`[^`]*`|\"[^\"]*\"", "", tail)  # quoted examples are not a question
    if not GO_ASK.search(tail):
        return None
    return ("Owner rule (AGENTS.md Permission 27.11; owner 10.12 «так было уже милион раз буквально»): you ended by asking "
            "for a go. A step of the owner's own order (protocol, critic, run, verifier, merge after PASS, the next task "
            "from a result) is LAUNCHED NOW, not asked. Launch it, then rewrite as «запущено: …». Only for a new direction / "
            "money / risk / irreversible keep the question and add «Owner decision: <which> — <why>».")


# ---------- events ----------

def on_prompt(d):
    ctx = []
    path = d.get("transcript_path")
    if path and os.path.exists(path):
        n = context_tokens(path)
        if n >= CTX_LIMIT:
            ctx.append(f"Context {n // 1000}k ≥ {CTX_LIMIT // 1000}k tokens. Stop starting new work: write the handoff "
                       f"(state, open items, next step) to docs/plan/coord-handoff.md now (hard limit {CTX_HARD // 1000}k).")
    prompt = d.get("prompt") or ""
    if AGENT_EVENT.search(prompt) and not WORKER_PREAMBLE.search(prompt):
        ctx.append(CHECK)
    if ctx:
        return {"hookSpecificOutput": {"hookEventName": "UserPromptSubmit", "additionalContext": "\n".join(ctx)}}
    return None


def on_stop(d):
    path = d.get("transcript_path")
    if d.get("stop_hook_active") or not path or not os.path.exists(path):
        return None
    text = d.get("last_assistant_message")
    if not isinstance(text, str):
        text = last_text(path)
    if not text:
        return None
    if WORKER_PREAMBLE.search(first_user_text(path)):  # an Orca worker session = a child
        why = child_verdict(text)
    else:
        why = length_verdict(text, bool(AGENT_EVENT.search(last_user_text(path)))) or go_verdict(text)
    return {"decision": "block", "reason": why} if why else None


def on_subagent_stop(d):
    if d.get("stop_hook_active") or d.get("agent_type") not in CHILD_AGENTS:
        return None
    text = d.get("last_assistant_message")
    if not isinstance(text, str):
        path = d.get("agent_transcript_path")
        text = last_text(path) if path and os.path.exists(path) else ""
    why = child_verdict(text) if text else None
    return {"decision": "block", "reason": why} if why else None


HANDLERS = {"UserPromptSubmit": on_prompt, "Stop": on_stop, "SubagentStop": on_subagent_stop}


def main():
    d = json.load(sys.stdin)
    fn = HANDLERS.get(d.get("hook_event_name"))
    out = fn(d) if fn else None
    if out:
        sys.stdout.write(json.dumps(out, ensure_ascii=False))


if __name__ == "__main__":
    try:
        main()
    except Exception:
        pass
