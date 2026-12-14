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
the seven moves). Nothing found yet: a critic / turbo-critic / verifier with `--cards` polls for POLL_S seconds (their card exists before they start and the files are written
as the child starts), then gives up; every other start looks ONCE and never waits (TK-1090 v2: the output cannot depend on the description when no `--cards` is given — the moves
need only the agent type — and an executor's card does not exist yet, its spawn result lands 7-28 s after the call).

Adds (additionalContext, at most MAX_BYTES bytes of UTF-8; nothing printed when nothing matches):
  - the task card of the description's task id (only when the project names where cards live): status and its «Next» section; no card of that id = nothing, never another id;
  - for a critic / turbo-critic / verifier: the seven moves (one line each) and, when named, where they are written.
The project's conventions are arguments of the hook command (nothing project-specific in this file; an installed copy without arguments gives the moves only):
  --cards TEMPLATE      where a card lives, relative to the project, `{id}` = the task id (e.g. `<dir>/{id}.md`)
  --id-prefix PREFIX    task ids look like PREFIX-123 (default: any CAPITALS-digits id)
  --moves-doc PATH      the document that writes the seven moves out, relative to the project; named in the block when the file exists
TK-1090 (turbo-critic v2: the card reached 0 of 11 children). Read from the real transcripts: (1) the card of a NEW task lives only in the executor's
worktree until the landing, so for a verifier / critic of that task and for the executor itself the trunk has no file: 12 of the 13 children that started between 14:21 and 17:18 on
14.12 (after the hook went live) had no card on the trunk when they started (only the turbo-critic's TK-1073 had one) → `find_card` also looks in `<root>/.claude/worktrees/*/`
for the SAME id, by a fixed order (the worktree the brief names, then the trunk, then the only worktree copy; several candidates = silent, reason `ambiguous`, never the newest file); (2) the child's meta.json and transcript are created 0.2-0.4 s AFTER the hook's result is stamped (4 of 4 live children), and the
parent's «agentId:» result lands 1.1-1.5 s after the call (the hooks' own durationMs: 4 of 6 hooks used the whole 1.2 s window) → the window is POLL_S = 2.5 s, counted
from the start of the process, paid only by a critic / turbo-critic / verifier with `--cards` that found nothing, and the parent transcript is re-read only when it grew. What is NOT known: the turbo-critic's TK-1073 had a card on the trunk and still got none
(the result existed 1.1 s before its hook ended): nothing here can tell a lagging flush from another cause → every start writes ONE row to ROWS (`SUBAGENT_START_ROWS` or
`~/.claude/subagent-start-rows.jsonl`): outcome matched / silent, the reason, the source of the description, the milliseconds waited, how many unanswered spawns of this
agent type stand in the parent transcript and which id the single one would give (`guess`; join with meta.json by agent_id to see how often a guess would have been right),
the keys of the real input. The file is capped (ROWS_MAX_BYTES: the newest ROWS_KEEP rows stay). A start with no row = the hook was killed or never ran (count children minus rows). The installed copy that stays silent for a project copy writes none.
Never raises, never blocks: a failure goes to ERROR_LOG and the child starts without the block. Installed copy and project copy are one file; an installed
copy stays silent when the project's own `.claude/settings.json` already registers this hook (no double context)."""
import datetime
import glob
import json
import os
import re
import sys
import time

MAX_BYTES = 1500
POLL_S = 2.5           # the whole wait, counted from the start of the process, stays under the settings timeout (5 s)
TAIL_BYTES = 1_500_000  # the Agent call of a child that starts now is at the end of the parent transcript
MOVES_ROLES = {"critic", "turbo-critic", "verifier"}
WAIT_ROLES = MOVES_ROLES  # the roles whose task card exists before they start (the executor writes it in its worktree first): only they poll for the description
SPAWN_TOOLS = ("Agent", "Task")
AGENT_ID = re.compile(r"\bagentId:\s*([A-Za-z0-9_-]+)")  # the text of an accepted spawn: «agentId: a2bd282e… (internal ID …)»
STATUS_RE = re.compile(r"^status:\s*(\S+)", re.M)
TITLE_RE = re.compile(r'^title:\s*"?(.*?)"?\s*$', re.M)
NEXT_RE = re.compile(r"^##\s+(?:Next|Дальше)\b[^\n]*\n+(.*?)(?=\n##\s|\Z)", re.S | re.M)
ERROR_LOG = os.environ.get("SUBAGENT_START_LOG") or os.path.join(os.path.expanduser("~"), ".claude", "subagent-start-errors.log")
ROWS_MAX_BYTES = 500_000  # past this size the rows file keeps only its newest ROWS_KEEP lines (a row is about 0.7 KB)
ROWS_KEEP = 500
ROWS = os.environ.get("SUBAGENT_START_ROWS") or os.path.join(os.path.expanduser("~"), ".claude", "subagent-start-rows.jsonl")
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


def now_iso():
    return datetime.datetime.now().astimezone().isoformat(timespec="seconds")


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


_SCAN = {}  # (path, size) -> scan: the parent transcript is parsed again only when it grew


def scan_parent(parent):
    """(calls, accepted, answered) from the tail of the parent transcript. calls: {tool_use id: (subagent_type, description, prompt)} of every `Agent` call;
    accepted: {agent id: tool_use id} of the ACCEPTED ones (a tool_result that is no error and names «agentId: <id>»; a refused spawn has an error result and no
    agent id); answered: every tool_use id that has any result (the others are pending)."""
    try:
        size = os.path.getsize(parent)
        key = (parent, size)
        if key in _SCAN:
            return _SCAN[key]
        with open(parent, "rb") as f:
            f.seek(max(0, size - TAIL_BYTES))
            raw = f.read().decode("utf-8", "replace")
    except OSError:
        return {}, {}, set()
    lines = raw.splitlines()
    if size > TAIL_BYTES and lines:
        lines = lines[1:]  # the first line of a tail is cut in the middle
    calls, accepted, answered = {}, {}, set()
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
            elif b.get("type") == "tool_result":
                answered.add(b.get("tool_use_id"))
                if not b.get("is_error"):
                    a = AGENT_ID.search(text_of(b.get("content")))
                    if a:
                        accepted[a.group(1)] = b.get("tool_use_id")
    _SCAN.clear()
    _SCAN[key] = (calls, accepted, answered)
    return _SCAN[key]


def parent_calls(parent):
    """({tool_use id: (subagent_type, description, prompt)}, {agent id: tool_use id}): `scan_parent` without the answered set."""
    calls, accepted, _ = scan_parent(parent)
    return calls, accepted


def id_pattern(cfg):
    prefix = cfg.get("id_prefix")
    return re.compile(r"\b" + (re.escape(prefix) if prefix else r"[A-Z][A-Z0-9]{1,5}") + r"-\d+\b")


def task_ids(text, cfg):
    """Task ids in the order of first appearance."""
    return list(dict.fromkeys(id_pattern(cfg).findall(text or "")))


def resolve(inp):
    """(found, description, src): found False = no certain source has it yet (the caller may wait); found True with '' = the agent has no description.
    src: meta | meta_call | parent_result | first_user | no_transcript_path | none."""
    sub_dir, parent = paths_of(inp)
    if not sub_dir:
        return True, "", "no_transcript_path"
    aid = str(inp.get("agent_id") or "")
    own = os.path.join(sub_dir, f"agent-{aid}")
    meta = read_json(own + ".meta.json")
    if meta.get("description"):
        return True, str(meta["description"]), "meta"
    calls, accepted = parent_calls(parent)
    tid = meta.get("toolUseId") or accepted.get(aid)
    if tid in calls:
        return True, calls[tid][1], "meta_call" if meta.get("toolUseId") else "parent_result"
    first = first_user_text(own + ".jsonl").strip()
    if first:
        descs = {desc for _, desc, prompt in calls.values() if prompt.strip() == first}
        if len(descs) == 1:
            return True, descs.pop(), "first_user"
    return False, "", "none"


def pending_of(inp, cfg):
    """(n, guess): how many spawns of this agent type have no result yet in the parent transcript, and the task id of the description when it is exactly one.
    A DIAGNOSTIC for the row, never a source of a card: another call that nobody answered (a hung or interrupted one) would make the guess wrong."""
    _, parent = paths_of(inp)
    if not parent:
        return 0, ""
    calls, _, answered = scan_parent(parent)
    want = (inp.get("agent_type") or "general-purpose")
    pend = [c for tid, c in calls.items() if tid not in answered and c[0] == want]
    ids = task_ids(pend[0][1], cfg) if len(pend) == 1 else []
    return len(pend), (ids[0] if ids else "")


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


WORKTREE_NAME = re.compile(r"\.claude[\\/]+worktrees[\\/]+([\w.-]+)")
WORKTREE_BRANCH = re.compile(r"\bworktree-(agent-[A-Za-z0-9]+)")  # the branch of an isolated agent worktree: `worktree-agent-<id>` lives in `.claude/worktrees/agent-<id>`


def brief_of(inp):
    """The brief of this child: its own first user message when the file exists, else the `prompt` of the `Agent` call that is certain for it (meta toolUseId or the
    accepted result); '' when nothing is certain."""
    sub_dir, parent = paths_of(inp)
    if not sub_dir:
        return ""
    aid = str(inp.get("agent_id") or "")
    own = os.path.join(sub_dir, f"agent-{aid}")
    first = first_user_text(own + ".jsonl").strip()
    if first:
        return first
    calls, accepted = parent_calls(parent)
    tid = read_json(own + ".meta.json").get("toolUseId") or accepted.get(aid)
    return calls[tid][2] if tid in calls else ""


def worktree_dir(path):
    """The name of the worktree folder a file lives in (`.../.claude/worktrees/<name>/...`), '' when it is in none."""
    m = re.search(r"/\.claude/worktrees/([^/]+)/", path.replace("\\", "/"))
    return m.group(1) if m else ""


def same_text(paths):
    """True when every file has the same bytes (line endings aside); False when one cannot be read."""
    try:
        return len({open(p, "rb").read().replace(b"\r\n", b"\n") for p in paths}) == 1
    except OSError:
        return False


def find_card(inp, tk, cfg, brief=lambda: ""):
    """(path, how, n): the card file of this id, chosen by a FIXED order, never by file time:
      1. the worktree the brief names (`.claude/worktrees/<name>` or the branch `worktree-agent-<id>`) when exactly that one holds the card; when several named
         worktrees hold it and the copies are IDENTICAL (after a merge of master every worktree has the same file), the first of them by path ("named_worktree_same");
         when they differ, step 2 decides (TK-1090 v3: a brief naming two worktrees got no card although the trunk had one);
      2. the trunk (a root that is no worktree) when exactly one file there;
      3. the only worktree copy (a NEW task's card exists only in its executor's worktree until the landing, TK-1090).
    More than one candidate at a step that nothing before it settled = (None, "ambiguous", n): silent, the row says so. No tree has it = (None, "none", 0). `brief()` is read only when a worktree holds the card."""
    if not cfg.get("cards"):
        return None, "none", 0
    rel = cfg["cards"].replace("{id}", tk).split("/")
    trunk, wts = {}, {}
    for r in roots(inp):
        direct = os.path.join(r, *rel)
        if os.path.isfile(direct):
            (wts if "/.claude/worktrees/" in r.replace("\\", "/") else trunk)[os.path.normcase(os.path.realpath(direct))] = direct
        for p in glob.glob(os.path.join(glob.escape(r), ".claude", "worktrees", "*", *rel)):
            if os.path.isfile(p):
                wts[os.path.normcase(os.path.realpath(p))] = p
    trunk, wts = list(trunk.values()), list(wts.values())
    if wts:
        text = brief() or ""
        names = set(WORKTREE_NAME.findall(text)) | set(WORKTREE_BRANCH.findall(text))
        named = [p for p in wts if worktree_dir(p) in names]
        if len(named) == 1:
            return named[0], "named_worktree", 1
        if len(named) > 1 and same_text(named):
            return sorted(named)[0], "named_worktree_same", len(named)
    if trunk:
        return (trunk[0], "trunk", 1) if len(trunk) == 1 else (None, "ambiguous", len(trunk))
    if wts:
        return (wts[0], "worktree", 1) if len(wts) == 1 else (None, "ambiguous", len(wts))
    return None, "none", 0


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


def decide(inp, wait=POLL_S, cfg=None, t0=None):
    """(additionalContext for the child or '', the row of this start or None). cfg: the project conventions (cards, id_prefix, moves_doc).
    t0: when the process started (the wait is counted from it). No row for a copy that stays silent because the project registers its own (that one writes it)."""
    cfg = cfg or {}
    t0 = t0 or time.time()
    row = {"t": now_iso(), "agent_id": str(inp.get("agent_id") or ""), "agent_type": str(inp.get("agent_type") or ""),
           "session": str(inp.get("session_id") or "")[:8], "keys": sorted(str(k) for k in inp), "cwd": str(inp.get("cwd") or ""),
           "outcome": "silent", "reason": "", "src": "", "waited_ms": 0, "desc_id": "", "card": "", "moves": False, "pending": 0, "guess": "", "bytes": 0}
    if os.environ.get("WORKFLOW_HOOKS") == "off":
        row["reason"] = "off"
        return "", row
    if own_copy_is_redundant(inp):
        return "", None
    role = role_of(inp.get("agent_type"))
    cards = bool(cfg.get("cards"))
    polls = cards and role in WAIT_ROLES  # only then can the wait change the output; the moves need the agent type alone
    row["wait"] = "poll" if polls else "none:role" if cards else "none:no_cards_arg"
    found, description, src = False, "", ""
    end, t_wait = t0 + wait, time.time()
    while cards:  # no `--cards`: the description decides nothing, it is not even read
        found, description, src = resolve(inp)
        if found or not polls or time.time() >= end:
            break
        time.sleep(0.1)
    row["waited_ms"] = int((time.time() - t_wait) * 1000)
    row["src"] = src
    moves = ""
    if role in MOVES_ROLES:
        doc = cfg.get("moves_doc") or ""
        named = doc and any(os.path.isfile(os.path.join(r, *doc.split("/"))) for r in roots(inp))
        moves = "The seven moves before you pass a claim" + (f" (written out in {doc}):\n" if named else ":\n") + "\n".join(MOVES)
    row["moves"] = bool(moves)
    ids = task_ids(description, cfg) if found else []
    row["desc_id"] = ids[0] if ids else ""
    path, how, n = find_card(inp, ids[0], cfg, lambda: brief_of(inp)) if ids else (None, "none", 0)
    room = MAX_BYTES - len(moves.encode("utf-8")) - (2 if moves else 0)
    parts = []
    if not cards:
        row["reason"] = "no_cards_arg"
    elif not found:
        row["reason"] = "no_description"
        row["pending"], row["guess"] = pending_of(inp, cfg)
    elif src == "no_transcript_path":
        row["reason"] = "no_transcript_path"
    elif not ids:
        row["reason"] = "no_task_id"
    elif how == "ambiguous":
        row["reason"], row["candidates"] = "ambiguous", n
    elif not path:
        row["reason"] = "no_card_file"
    elif room < 120:
        row["reason"] = "no_room"
    else:
        parts.append(card_lines(path, ids[0], room))
        row["outcome"], row["reason"] = "matched", "card"
        row["card"] = how
    if moves:
        parts.append(moves)
    out = fit("\n\n".join(parts), MAX_BYTES)
    row["bytes"] = len(out.encode("utf-8"))
    return out, row


def build(inp, wait=POLL_S, cfg=None):
    """additionalContext for the child, or '' when nothing matches."""
    return decide(inp, wait, cfg)[0]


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


def log_row(row):
    """One JSON line per start in ROWS. Not written from a test run unless the test points SUBAGENT_START_ROWS at its own file (the count must stay clean)."""
    if not row or (os.environ.get("PYTEST_CURRENT_TEST") and not os.environ.get("SUBAGENT_START_ROWS")):
        return
    try:
        os.makedirs(os.path.dirname(ROWS), exist_ok=True)
        with open(ROWS, "a", encoding="utf-8") as f:
            f.write(json.dumps(row, ensure_ascii=False) + "\n")
        if os.path.getsize(ROWS) > ROWS_MAX_BYTES:  # the file never grows without bound: the newest ROWS_KEEP rows stay (a row appended during the swap may be lost: rare, and the count is about days)
            with open(ROWS, encoding="utf-8", errors="replace") as f:
                keep = f.read().splitlines()[-ROWS_KEEP:]
            tmp = f"{ROWS}.{os.getpid()}.tmp"
            with open(tmp, "w", encoding="utf-8") as f:
                f.write("\n".join(keep) + "\n")
            os.replace(tmp, ROWS)
    except OSError:
        pass


def main(argv=None):
    t0 = time.time()
    row = None
    try:
        inp = json.loads(sys.stdin.buffer.read().decode("utf-8", "replace") or "{}")
        if not isinstance(inp, dict) or inp.get("hook_event_name") not in (None, "SubagentStart"):
            return 0
        ctx, row = decide(inp, cfg=parse_args(sys.argv[1:] if argv is None else argv), t0=t0)
        if ctx:
            sys.stdout.write(json.dumps({"hookSpecificOutput": {"hookEventName": "SubagentStart", "additionalContext": ctx}}) + "\n")
            sys.stdout.flush()
    except Exception as e:  # a hook bug must never stop a child
        log_error(e)
        row = {"t": now_iso(), "outcome": "error", "reason": f"{type(e).__name__}: {e}"[:120]}
    if row:
        row["hook_ms"] = int((time.time() - t0) * 1000)
        log_row(row)
    return 0


if __name__ == "__main__":
    sys.exit(main())
