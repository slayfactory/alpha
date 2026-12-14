"""Context for a child at its start (Claude Code hook event `SubagentStart`, no matcher: every subagent).

What the event gives (Claude Code docs, hooks reference, SubagentStart): the common fields (session_id, transcript_path, cwd) + `agent_id` + `agent_type`;
NO prompt and NO description. What it accepts back: `hookSpecificOutput.additionalContext`, added to the child's context before its first prompt
(a command hook only; the hook cannot block).

WHICH TASK the child is on comes from the agent DESCRIPTION («role · AB-123 · topic · v1»): the first task id of the description, nothing else. A brief names other
cards in its context lines, so an id taken from the brief text is a guess (on real briefs the first version showed the card of an id named in the context lines). The description is
recovered only from a source that is certain for THIS agent, in this order:
  1. the child's own `<session>/subagents/agent-<id>.meta.json` (`description`, `toolUseId`);
  2. the parent transcript: the `Agent` call whose id is that `toolUseId`, or the call whose ACCEPTED result («agentId: <id>», a tool_result that is no error) names this agent;
  3. the child's own first user message equals the `prompt` of an `Agent` call of the parent transcript, and every such call has the same description.
A spawn the hooks refused, a call of the same agent type that nobody accepted, a prompt that two different descriptions share: not certain = no card (a critic still gets
the seven moves). Nothing found yet: poll for POLL_S seconds (the files are written as the child starts), then give up.

Adds (additionalContext, at most MAX_BYTES bytes of UTF-8; nothing printed when nothing matches):
  - the task card of the description's task id (only when the project names where cards live): status and its «Next» section; no card of that id = nothing, never another id;
  - for a critic / turbo-critic / verifier: the seven moves (one line each) and, when named, where they are written.
The project's conventions are arguments of the hook command (nothing project-specific in this file; an installed copy without arguments gives the moves only):
  --cards TEMPLATE      where a card lives, relative to the project, `{id}` = the task id (e.g. `<dir>/{id}.md`)
  --id-prefix PREFIX    task ids look like PREFIX-123 (default: any CAPITALS-digits id)
  --moves-doc PATH      the document that writes the seven moves out, relative to the project; named in the block when the file exists
Never raises, never blocks: a failure goes to ERROR_LOG and the child starts without the block. Installed copy and project copy are one file; an installed
copy stays silent when the project's own `.claude/settings.json` already registers this hook (no double context)."""
import json
import os
import re
import sys
import time

MAX_BYTES = 1500
POLL_S = 1.2           # the whole hook, including the wait for the files, stays far under the settings timeout (5 s)
TAIL_BYTES = 1_500_000  # the Agent call of a child that starts now is at the end of the parent transcript
MOVES_ROLES = {"critic", "turbo-critic", "verifier"}
SPAWN_TOOLS = ("Agent", "Task")
AGENT_ID = re.compile(r"\bagentId:\s*([A-Za-z0-9_-]+)")  # the text of an accepted spawn: «agentId: a2bd282e… (internal ID …)»
STATUS_RE = re.compile(r"^status:\s*(\S+)", re.M)
TITLE_RE = re.compile(r'^title:\s*"?(.*?)"?\s*$', re.M)
NEXT_RE = re.compile(r"^##\s+(?:Next|Дальше)\b[^\n]*\n+(.*?)(?=\n##\s|\Z)", re.S | re.M)
ERROR_LOG = os.environ.get("SUBAGENT_START_LOG") or os.path.join(os.path.expanduser("~"), ".claude", "subagent-start-errors.log")
MOVES = (
    "1 Speaker off the sentence: could I write it from a number I can point to?",
    "2 The question the number answers, against the question asked.",
    "3 The object, and whether the data see it at the moment of decision.",
    "4 Whose words are inside the measure: his or ours.",
    "5 What the bar could see: a no counts only where a yes was possible.",
    "6 Open the sum: parts with counts, by period; does one trade or month carry it?",
    "7 Push it the way it is not leaning: nearest-to-working variant, what was not checked.",
)


def fit(text, limit):
    """text cut to at most `limit` UTF-8 bytes, ending with an ellipsis when it was cut."""
    if len(text.encode("utf-8")) <= limit:
        return text
    cut = text
    while cut and len((cut + "…").encode("utf-8")) > limit:
        cut = cut[:-1]
    return cut.rstrip() + "…"


def role_of(agent_type):
    return (agent_type or "").split(":")[-1].strip().lower()


# ---------- the brief of the child ----------

def paths_of(inp):
    """(subagents dir, parent transcript) from the hook input; the transcript path is the parent's, or already the child's own."""
    tp = inp.get("transcript_path") or ""
    if not tp:
        return "", ""
    d = os.path.dirname(tp)
    if os.path.basename(d) == "subagents":
        return d, os.path.dirname(d) + ".jsonl"
    stem = os.path.splitext(os.path.basename(tp))[0] or str(inp.get("session_id") or "")
    return os.path.join(d, stem, "subagents"), tp


def text_of(content):
    if isinstance(content, str):
        return content
    if isinstance(content, list):
        return "\n".join(b.get("text", "") for b in content if isinstance(b, dict) and b.get("type") == "text")
    return ""


def read_json(path):
    try:
        with open(path, encoding="utf-8") as f:
            d = json.load(f)
        return d if isinstance(d, dict) else {}
    except (OSError, ValueError):
        return {}


def first_user_text(path):
    """The first user message of a transcript file (the child's brief); '' when the file or the message is not there yet."""
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            for i, line in enumerate(f):
                if i > 12:
                    break
                try:
                    d = json.loads(line)
                except ValueError:
                    continue
                if isinstance(d, dict) and d.get("type") == "user":
                    m = d.get("message")
                    return text_of(m.get("content") if isinstance(m, dict) else m)
    except OSError:
        pass
    return ""


def parent_calls(parent):
    """({tool_use id: (subagent_type, description, prompt)}, {agent id: tool_use id}) from the tail of the parent transcript: every `Agent` call, and the ACCEPTED ones
    (a tool_result that is no error and names «agentId: <id>»; a refused spawn has an error result and no agent id)."""
    try:
        size = os.path.getsize(parent)
        with open(parent, "rb") as f:
            f.seek(max(0, size - TAIL_BYTES))
            raw = f.read().decode("utf-8", "replace")
    except OSError:
        return {}, {}
    lines = raw.splitlines()
    if size > TAIL_BYTES and lines:
        lines = lines[1:]  # the first line of a tail is cut in the middle
    calls, accepted = {}, {}
    for line in lines:
        if '"tool_use"' not in line and '"tool_result"' not in line:
            continue
        try:
            d = json.loads(line)
        except ValueError:
            continue
        m = d.get("message") if isinstance(d, dict) else None
        blocks = m.get("content") if isinstance(m, dict) else None
        for b in blocks if isinstance(blocks, list) else []:
            if not isinstance(b, dict):
                continue
            if b.get("type") == "tool_use" and b.get("name") in SPAWN_TOOLS:
                i = b.get("input") if isinstance(b.get("input"), dict) else {}
                calls[b.get("id")] = (i.get("subagent_type") or "general-purpose", i.get("description") or "", i.get("prompt") or "")
            elif b.get("type") == "tool_result" and not b.get("is_error"):
                a = AGENT_ID.search(text_of(b.get("content")))
                if a:
                    accepted[a.group(1)] = b.get("tool_use_id")
    return calls, accepted


def id_pattern(cfg):
    prefix = cfg.get("id_prefix")
    return re.compile(r"\b" + (re.escape(prefix) if prefix else r"[A-Z][A-Z0-9]{1,5}") + r"-\d+\b")


def task_ids(text, cfg):
    """Task ids in the order of first appearance."""
    return list(dict.fromkeys(id_pattern(cfg).findall(text or "")))


def description_of(inp):
    """(found, description): found False = no certain source has it yet (the caller may wait); found True with '' = the agent has no description."""
    sub_dir, parent = paths_of(inp)
    if not sub_dir:
        return True, ""
    aid = str(inp.get("agent_id") or "")
    own = os.path.join(sub_dir, f"agent-{aid}")
    meta = read_json(own + ".meta.json")
    if meta.get("description"):
        return True, str(meta["description"])
    calls, accepted = parent_calls(parent)
    tid = meta.get("toolUseId") or accepted.get(aid)
    if tid in calls:
        return True, calls[tid][1]
    first = first_user_text(own + ".jsonl").strip()
    if first:
        descs = {desc for _, desc, prompt in calls.values() if prompt.strip() == first}
        if len(descs) == 1:
            return True, descs.pop()
    return False, ""


# ---------- the cards ----------

def roots(inp):
    """Directories that may hold the cards: the project, the main checkout when this is a worktree under `.claude/worktrees/`."""
    out = []
    for r in (os.environ.get("CLAUDE_PROJECT_DIR"), inp.get("cwd")):
        if not r:
            continue
        out.append(r)
        norm = r.replace("\\", "/")
        if "/.claude/worktrees/" in norm:
            out.append(norm.split("/.claude/worktrees/")[0])
    return list(dict.fromkeys(out))


def find_card(inp, tk, cfg):
    if not cfg.get("cards"):
        return None
    for r in roots(inp):
        p = os.path.join(r, *cfg["cards"].replace("{id}", tk).split("/"))
        if os.path.isfile(p):
            return p
    return None


def card_lines(path, tk, limit):
    """«ID [status] title» and «Next: ...» from a card, together at most `limit` bytes."""
    try:
        text = open(path, encoding="utf-8", errors="replace").read(80_000)
    except OSError:
        return ""
    st = STATUS_RE.search(text[:800])
    ti = TITLE_RE.search(text[:800])
    n = NEXT_RE.search(text)
    nxt = " | ".join(x.strip(" -*") for x in (n.group(1).splitlines() if n else []) if x.strip()) or "(no Next section)"
    head = f"Task card {tk} [{st.group(1) if st else 'no status'}]" + (f" {ti.group(1)}" if ti else "")
    head = fit(head, max(60, limit // 3))
    return head + "\n" + fit("Next: " + " ".join(nxt.split()), max(40, limit - len(head.encode("utf-8")) - 1))


def card_for(inp, description, cfg):
    """(id, path) of the card of the FIRST task id of the description; None when it has no id or that id has no card (never another id's card)."""
    ids = task_ids(description, cfg)
    p = find_card(inp, ids[0], cfg) if ids else None
    return (ids[0], p) if p else None


# ---------- the hook ----------

def own_copy_is_redundant(inp):
    """An installed (user-level) copy stays silent when the project registers its own copy: both would add the same block."""
    here = os.path.dirname(os.path.abspath(__file__)).replace("\\", "/").lower()
    proj = (os.environ.get("CLAUDE_PROJECT_DIR") or inp.get("cwd") or "").replace("\\", "/").rstrip("/").lower()
    if not proj or here.startswith(proj + "/"):
        return False
    try:
        return "subagent_start.py" in open(os.path.join(proj, ".claude", "settings.json"), encoding="utf-8").read()
    except OSError:
        return False


def build(inp, wait=POLL_S, cfg=None):
    """additionalContext for the child, or '' when nothing matches. cfg: the project conventions (cards, id_prefix, moves_doc)."""
    cfg = cfg or {}
    if os.environ.get("WORKFLOW_HOOKS") == "off" or own_copy_is_redundant(inp):
        return ""
    end = time.time() + wait
    while True:
        found, description = description_of(inp)
        if found or time.time() >= end:
            break
        time.sleep(0.1)
    moves = ""
    if role_of(inp.get("agent_type")) in MOVES_ROLES:
        doc = cfg.get("moves_doc") or ""
        named = doc and any(os.path.isfile(os.path.join(r, *doc.split("/"))) for r in roots(inp))
        moves = "The seven moves before you pass a claim" + (f" (written out in {doc}):\n" if named else ":\n") + "\n".join(MOVES)
    card = card_for(inp, description, cfg) if found else None
    room = MAX_BYTES - len(moves.encode("utf-8")) - (2 if moves else 0)
    parts = []
    if card and room >= 120:
        parts.append(card_lines(card[1], card[0], room))
    if moves:
        parts.append(moves)
    return fit("\n\n".join(parts), MAX_BYTES)


def log_error(e):
    try:
        os.makedirs(os.path.dirname(ERROR_LOG), exist_ok=True)
        with open(ERROR_LOG, "a", encoding="utf-8") as f:
            f.write(f"{time.strftime('%Y-%m-%d %H:%M:%S')} subagent_start: {type(e).__name__}: {e}\n")
    except OSError:
        pass


def parse_args(argv):
    """The project's conventions from the command line; unknown or valueless arguments are ignored."""
    names = {"--cards": "cards", "--id-prefix": "id_prefix", "--moves-doc": "moves_doc"}
    cfg = {}
    for i, a in enumerate(argv[:-1]):
        if a in names:
            cfg[names[a]] = argv[i + 1]
    return cfg


def main(argv=None):
    try:
        inp = json.loads(sys.stdin.buffer.read().decode("utf-8", "replace") or "{}")
        if not isinstance(inp, dict) or inp.get("hook_event_name") not in (None, "SubagentStart"):
            return 0
        ctx = build(inp, cfg=parse_args(sys.argv[1:] if argv is None else argv))
        if ctx:
            sys.stdout.write(json.dumps({"hookSpecificOutput": {"hookEventName": "SubagentStart", "additionalContext": ctx}}) + "\n")
    except Exception as e:  # a hook bug must never stop a child
        log_error(e)
    return 0


if __name__ == "__main__":
    sys.exit(main())
