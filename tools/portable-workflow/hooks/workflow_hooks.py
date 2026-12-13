"""The portable workflow hook (TK-1027, В-294): ONE process per event, installed at the user level (~/.claude/hooks) and
registered in ~/.claude/settings.json by tools/portable-workflow/install.py. The generic half of the alpha project's
`.claude/hooks/alpha_hooks.py`; the alpha-only checks (bps, task ids, Solta, cargo, Binance data, order words / kb cards) are not here.

Events:
- UserPromptSubmit - context guard: from 265k tokens a handoff is demanded (state, open items, next step), never a /clear request;
  a child result arriving (task notification) -> a short «check before reporting» into the context.
- Stop - the coordinator's answer to the owner: ≤ 5 prose lines, ≤ 1 table, ≤ 10 table rows (≤ 4 / 1 / 8 right after a child
  result); no «запускать?» for the next step of the owner's own direction; the first line is not «согласен».
- SubagentStop - our child agents (executor, verifier, critic, turbo-critic, light): the final report in English, ≤ 5 lines.
- PreToolUse (matcher Agent / Task / T3 spawn tools / Bash / PowerShell / artifact writes) - ONE handler: the spawn gate (the role is an agent file,
  the title «<роль> · [ID · ]<topic-kebab> · v<N>», the owner's words in the brief, `Split:` and `effort` of an executor, brief size, `Replan:` from v3,
  children never spawn children), the shell guard (force-push of the default branch), the artifact gate (a page only on the owner's request).
- SubagentStop also checks every numbered item of the brief is accounted for, and the six owner-rule lines of a verifier / critic record.
Escapes: «Подробно по запросу:» / «Detail on request:» (length), «Owner decision: …» / «Решение владельца: …» (go-question),
«Reason: …» (child report), «Owner words: n/a — reason» (spawn brief), «Effort: frontmatter — <run|analysis>» (executor spawn), «Owner asked: «…»» (artifact). Any failure of the hook itself = pass (never block work on a hook bug).

Silent (exit 0, nothing printed) when the project carries its own hook: `<project>/.claude/hooks/alpha_hooks.py` or its own
`workflow_hooks.py` (no double firing in alpha), when `<project>/.claude/no-workflow-hooks` exists, or when WORKFLOW_HOOKS=off."""
import sys

_RAW = None
# PreToolUse is called on every shell command: a call that cannot hit a rule leaves before json / re are imported
_TRIGGERS = ('"timeout"', '"Agent"', '"Task"', "delegate_task", "t3_thread_launch", "create_threads", "claude-artifacts", "push")
_LAND_TRIGGERS = ("git", "land", "claude/*", "claude\\\\*")
if __name__ == "__main__":
    _RAW = sys.stdin.read()
    if '"PreToolUse"' in _RAW and not any(t in _RAW for t in _TRIGGERS) \
            and not any(k in _RAW.lower() for k in _LAND_TRIGGERS):  # land_gate: a git line, the records file
        sys.exit(0)

import json
import os
import re

CTX_LIMIT = 265_000
CHILD_LINES = 5
CHILD_AGENTS = {"executor", "verifier", "critic", "turbo-critic", "light", "reader"}
CHILD_CAP = {"reader": 15, "light": 3}  # reader.md ≤ 15 lines, light.md ≤ 3; every other child CHILD_LINES
AGENT_PROSE, AGENT_ROWS = 4, 8
OWNER_PROSE, OWNER_TABLES, OWNER_ROWS = 5, 1, 10
SPAWN_TOOLS = ("Agent", "Task")
SPAWN_ROLE = {"executor": "исп", "verifier": "пров", "critic": "крит", "turbo-critic": "турбо-крит"}
SHELL_TOOLS = ("Bash", "PowerShell")
ART_WRITES = ("publish_version", "publish_files", "create_from_type", "edit_version")
_MODS = {}


def helper(name):
    """A module installed next to this hook (child_limit.py, owner_lexicon.py; the same files alpha_hooks.py loads). None when absent or broken."""
    if name not in _MODS:
        mod = None
        try:
            import importlib.util
            p = os.path.join(os.path.dirname(os.path.abspath(__file__)), name + ".py")
            if os.path.exists(p):
                spec = importlib.util.spec_from_file_location(name, p)
                mod = importlib.util.module_from_spec(spec)
                spec.loader.exec_module(mod)
        except Exception:
            mod = None
        _MODS[name] = mod
    return _MODS[name]


SC = helper("shared_checks")  # items, record lines, shell parser, default branch (shared with alpha_hooks.py)
RECORD_AGENTS = SC.RECORD_AGENTS if SC else {"verifier", "critic", "turbo-critic"}
OWN_HOOKS = ("alpha_hooks.py", "workflow_hooks.py")
BLOCK_LOG = os.environ.get("WORKFLOW_HOOK_LOG") or os.path.join(os.path.expanduser("~"), ".claude", "workflow-hook-blocks.jsonl")

# a child result: a native task notification
AGENT_EVENT = re.compile(r"^\s*<task-notification>", re.I)
# a message another agent sent into this session through T3 (`delegate_task`, `t3_thread_send`): in a session BORN from such a message
# (a delegated child) the reply to it is a child report, not an answer to the owner; a coordinator that merely received a child's
# message keeps the coordinator rules (its first prompt is the owner's)
FROM_AGENT = re.compile(r"^\s*\[T3 Code: the agent in T3 thread", re.I)
LEN_ESCAPE = re.compile(r"^\s*(Подробно по запросу|Detail on request)\s*:", re.I)
GO_ESCAPE = re.compile(r"^\s*[-*]?\s*(Owner decision|Решение владельца)\s*:", re.I | re.M)
GO_ASK = re.compile(
    r"(запуска(ть|ем|ю)\s*\?|запустить\s*\?|стартуем\s*\?|начинаем\s*\?|можно\s+запуска\w*\s*\?|"
    r"жду\s+(тво(его|й|ё)|ваш)|нужно\s+тво[её]\s*«?да|скажи\s*«?да|дай\s+(добро|го|отмашку)|"
    r"тво[её]\s+«да»|после\s+твоего\s+«?да|"
    r"(?:shall|should) i (?:proceed|go ahead|continue|launch|start|run)|launching\s*\?|(?:ok|okay|ready) to (?:launch|start|run|proceed)\s*\?|"
    r"(?:proceed|go ahead)\s*\?|want me to [^?\n]{0,100}\?)", re.I)
AGREE_OPEN = re.compile(r"^(?:да[,.]?\s*)?(?:полностью\s+)?(?:согласен|согласна|согласны|верно|ты\s+прав[а]?|вы\s+правы)\b", re.I)
SPAWN_TITLE = r" · (?:[A-Z][A-Z0-9]*-\d+ · )?[a-z0-9]+(?:-[a-z0-9]+)* · v(\d+)"

# ---------- who runs: silent where the project has its own hook ----------

def _project_dirs(d):
    """The project directory and its parents, up to but excluding the user's home: ~/.claude is the user level (this hook),
    never «a project's own hook»; a project below the home folder is not silenced by the installed copy."""
    home = os.path.realpath(os.path.expanduser("~"))
    dirs = []
    for start in (os.environ.get("CLAUDE_PROJECT_DIR"), d.get("cwd")):
        if not start:
            continue
        p = os.path.abspath(start)
        for _ in range(8):  # the session may sit in a subdirectory of the project
            if os.path.realpath(p) == home:
                break
            dirs.append(p)
            parent = os.path.dirname(p)
            if parent == p:
                break
            p = parent
    return dirs


def silent(d):
    """True when this hook must do nothing: a project hook of its own (alpha), an opt-out file, or WORKFLOW_HOOKS=off."""
    if os.environ.get("WORKFLOW_HOOKS", "").lower() == "off":
        return True
    me = os.path.realpath(__file__)
    for p in _project_dirs(d):
        if os.path.exists(os.path.join(p, ".claude", "no-workflow-hooks")):
            return True
        for name in OWN_HOOKS:
            f = os.path.join(p, ".claude", "hooks", name)
            if os.path.exists(f) and os.path.realpath(f) != me:
                return True
    return False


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


def _prompt_entries(path, tail):
    """Like _entries, but parses only the lines that can be a prompt (a `user` entry or a queued command): a transcript
    carries MBs of api-request / blob entries between a prompt and its Stop."""
    with open(path, "rb") as f:
        f.seek(0, os.SEEK_END)
        size = f.tell()
        f.seek(max(0, size - tail))
        lines = f.read().decode("utf-8", "ignore").splitlines()
    for line in lines:
        if '"user"' in line or "queued_command" in line:
            try:
                yield json.loads(line)
            except ValueError:
                continue


def last_user_text(path):
    """The last thing that reached the model from outside: a user message or a message queued mid-turn
    (stored as an `attachment` of type `queued_command`, e.g. a task notification). The window grows (0,6 → 6 → 64 MB) until a
    prompt is found: a long turn after a notification pushes it out of 600 KB (measured: 12 of 43 event stops in the screenshot
    transcripts), and the event rules then silently did not apply."""
    size = os.path.getsize(path)
    for tail in (600_000, 6_000_000, 64_000_000):
        for e in reversed(list(_prompt_entries(path, tail))):
            if e.get("type") == "user":
                t = _user_text(e)
            elif e.get("type") == "attachment" and (e.get("attachment") or {}).get("type") == "queued_command":
                t = _user_text({"message": {"content": e["attachment"].get("prompt")}})
            else:
                continue
            if t:  # tool results carry no text part
                return t
        if tail >= size:
            break
    return ""


def first_user_text(path):
    """The first real prompt of the session (the head of the file only)."""
    with open(path, "rb") as f:
        lines = f.read(300_000).decode("utf-8", "ignore").splitlines()
    for line in lines:
        if '"user"' in line:
            try:
                e = json.loads(line)
            except ValueError:
                continue
            t = _user_text(e) if e.get("type") == "user" else ""
            if t:
                return t
    return ""


def delegated_child_reply(path, last_user):
    """True when this Stop is a delegated T3 child answering the agent that sent it work."""
    return bool(FROM_AGENT.search(last_user)) and bool(FROM_AGENT.search(first_user_text(path)))


def context_tokens(path):
    for e in reversed(list(_entries(path, 400_000))):
        if e.get("subtype") == "compact_boundary":
            return 0  # context was compacted after the last counted request
        u = (e.get("message") or {}).get("usage") if isinstance(e.get("message"), dict) else None
        if u:
            return u.get("input_tokens", 0) + u.get("cache_read_input_tokens", 0) + u.get("cache_creation_input_tokens", 0)
    return 0


# ---------- rules ----------

def child_verdict(text, agent=None, items=False):
    """None - pass; a string - why the child's final report is returned. `agent` sets the line cap (reader 15, light 3); `items`: the
    brief had numbered items, so the «N: done …» lines do not count toward the cap."""
    bare = re.sub(r"«[^»]*»|`[^`]*`|\[[^\]]*\]\([^)]*\)", "", text)  # owner quotes, code, links may stay Russian
    if agent != "reader" and re.search(r"[А-Яа-яЁё]{3,}", bare):  # a reader quotes the Russian sources it summarises
        return ("Child agents report in ENGLISH only. Rewrite the final report in English, ≤ 5 lines; "
                "quote the owner verbatim in «…».")
    cap = CHILD_CAP.get(agent, CHILD_LINES)
    item_row = SC.ITEM_REPORT if SC else None
    req = SC.REQUIRED_LINE if SC else None  # «Pre-check:» / «Wall:» are required report lines, not part of the cap
    rows = [r for r in text.splitlines() if r.strip() and not (items and item_row and item_row.match(r)) and not (req and req.match(r))]
    if len(rows) <= cap or any(r.lstrip("-* ").startswith(("Reason:", "Обоснование:")) for r in rows):
        return None
    return (f"MANDATORY: the final report has {len(rows)} lines > {cap}. Rewrite in ≤ {cap} lines, ≤ 20 words each "
            "(status · answer + numbers · branch + SHA · card or file path · deviations); details go into the card / a file. "
            "Only if more is truly needed, add one line «Reason: …».")


def measure(text):
    """(prose lines, tables, table body rows) of a markdown message. A ``` block counts like a table:
    one table, every non-empty line a row, the fences themselves nothing."""
    prose = tables = rows = 0
    in_table = in_code = False
    for raw in text.splitlines():
        s = raw.strip()
        if s.startswith(("```", "~~~")):
            in_table = False
            if not in_code:
                tables += 1
            in_code = not in_code
            continue
        if in_code:
            if s:
                rows += 1
            continue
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


ASK_DETAIL = re.compile(r"подроб|расскаж|объясн|опиши|покажи|разбер|распиши|по пунктам|перечисл|детал", re.I)


def last_owner_text(path):
    """The last real owner message of the session (agent events skipped)."""
    for e in reversed(list(_entries(path, 600_000))):
        if e.get("type") == "user":
            t = _user_text(e)
            if t and not AGENT_EVENT.search(t):
                return t
    return ""


def all_owner_texts(path):
    out = []
    for e in _prompt_entries(path, 64_000_000):
        if e.get("type") == "user":
            t = _user_text(e)
            if t and not AGENT_EVENT.search(t):
                out.append(t)
    return out


def child_lexicon(text):
    """Dead-end words and /clear in a child's report: a child cannot be warned on a next prompt, so a hit is a return."""
    lx = lexicon()
    try:
        return [m for _, m in lx.owner_checks(text)] if lx else []
    except Exception:
        return []


def agent_prompts(path):
    """Everything that reached the child from outside, in order: the brief first, then the messages sent to it (SendMessage)."""
    out = []
    for e in _prompt_entries(path, 64_000_000):
        if e.get("type") == "user":
            t = _user_text(e)
        elif e.get("type") == "attachment" and (e.get("attachment") or {}).get("type") == "queued_command":
            t = _user_text({"message": {"content": e["attachment"].get("prompt")}})
        else:
            continue
        if t and not SC.NOT_BRIEF.match(t) and not (e.get("isCompactSummary") or e.get("isMeta")):
            out.append(t)
    return out


def child_checks(d, text):
    """All SubagentStop checks of one of our children -> [(id, message)]: English / line cap, dead-end words and /clear, every numbered item
    of the brief accounted for, the six owner-rule lines of a verifier / critic record."""
    agent = d.get("agent_type")
    out = []
    nums = set()
    path = d.get("agent_transcript_path")
    if SC and agent in ("executor", "light") and path and os.path.exists(path):
        nums = SC.brief_items(agent_prompts(path))
    why = child_verdict(text, agent, bool(nums))
    if why:
        out.append(("child-report", why))
    if agent != "reader":
        lx = lexicon()
        for pid, msg in (lx.owner_checks(text) if lx else []):
            out.append((pid, msg))
    if SC and nums:
        why = SC.items_verdict(text, nums)
        if why:
            out.append(("child-items", why))
    if SC and agent == "executor":
        why = SC.wall_verdict(text, "\n".join(agent_prompts(path)) if path and os.path.exists(path) else "")
        if why:
            out.append(("child-wall", why))
    if SC and agent == "executor":
        why = SC.precheck_verdict(text, d)
        if why:
            out.append(("child-precheck", why))
    if SC and agent in RECORD_AGENTS:
        why = SC.record_verdict(text, d, agent)
        if why:
            out.append(("record-lines", why))
    return out


def length_verdict(text, agent_event):
    lines = text.strip().splitlines()
    if lines and LEN_ESCAPE.search(lines[0]):
        return None
    prose, tables, rows = measure(text)
    if agent_event:
        if prose <= AGENT_PROSE and tables <= 1 and rows <= AGENT_ROWS:
            return None
        return f"Длинно: {prose} строк текста, {tables} табл., {rows} строк в таблицах > {AGENT_PROSE}/1/{AGENT_ROWS}. Короче."
    if prose <= OWNER_PROSE and tables <= OWNER_TABLES and rows <= OWNER_ROWS:
        return None
    return f"Длинно: {prose} строк текста, {tables} табл., {rows} строк в таблицах > {OWNER_PROSE}/{OWNER_TABLES}/{OWNER_ROWS}. Короче."


def status_verdict(text, last_user, path):
    """A turn woken by an agent event is silent or «Итог:» / «Owner decision:»: the owner gets no statuses (user-level CLAUDE.md)."""
    lx = lexicon()
    try:
        return lx.status_verdict(text, last_user, lambda: list(_entries(path, 1_500_000))) if lx else None
    except Exception:
        return None


def go_verdict(text):
    if GO_ESCAPE.search(text):
        return None
    tail = "\n".join(text.strip().splitlines()[-6:])
    tail = re.sub(r"«[^»]*»|`[^`]*`|\"[^\"]*\"", "", tail)  # quoted examples are not a question
    if not GO_ASK.search(tail):
        return None
    return "Не спрашивай «запускать?» — запусти. Решение владельца → строка «Owner decision: …»."


def agree_verdict(text):
    lines = [ln for ln in re.sub(r"```.*?```", "", text, flags=re.S).splitlines() if ln.strip()]
    first = re.sub(r"^[\s>*_#-]+", "", lines[0]) if lines else ""
    if AGREE_OPEN.search(first) and not re.search(r"\d", first):
        return "Первая строка — число, не «согласен»."
    return None


REPLAN_LINE = re.compile(r"^Replan:\s*\S", re.M)
EFFORT_FM = re.compile(r"^Effort:\s*(?:frontmatter|xhigh)\b", re.M | re.I)  # a research run / an analysis keeps the frontmatter xhigh
ASKED_PAGE = re.compile(r"страниц|артефакт|дашборд|сайт|слайд|презентац|\bpage\b|dashboard|artifact|\bdeck\b|slides?\b", re.I)
ART_ESCAPE = re.compile(r"Owner asked\s*:\s*«", re.I)


def spawn_effort_verdict(effort, prompt):
    """Executor effort (user-level CLAUDE.md): a code / document / config edit -> `effort: high` (or above); a research run or an analysis ->
    the frontmatter xhigh: a line «Effort: frontmatter — <run|analysis>» and no parameter that lowers it."""
    if EFFORT_FM.search(prompt):
        if effort and effort not in ("xhigh", "max"):
            return [("spawn-effort", "A run / analysis keeps the frontmatter xhigh; effort: %s lowers it, drop the parameter." % effort)]
    elif effort not in ("high", "xhigh", "max"):
        return [("spawn-effort", "An executor that edits code / docs: pass effort: high in the Agent call (now: %s). A research run or an analysis: "
                                 "the line «Effort: frontmatter — <run|analysis>» and no effort parameter." % (effort or "not set"))]
    return []


def spawn_brief_verdict(kind, prompt):
    """The checks of the brief text (the same for the Agent tool and the T3 spawn tools)."""
    out = []
    if not SC.OWNER_QUOTE.search(prompt) and not SC.OWNER_NA.search(prompt):
        out.append(("spawn-quote", "The brief carries the owner's words verbatim in «…» plus context. A task of your own: "
                                   "a line «Owner words: n/a — <reason>»."))
    if kind == "executor" and not SC.SPLIT_LINE.search(prompt):
        out.append(("spawn-split", "The executor brief has no «Split:» line - look inside the material, count the parts: "
                                   "«Split: N of M by <unit>» or «Split: none — 1 part, <reason>» (big = >= 2 independent parts, > 5 files per part, "
                                   "or > 15 min for one executor: split into up to 4 parallel executors)."))
    if kind == "executor" and SC.speed_missing(prompt):
        out.append(("spawn-speed", "A run / test-pass / measurement brief carries «Speed: <lever>» - jobs / parallel / subset / cache / cores / wall target "
                                   "(speed first, money later); a test pass names the subset (paths / -k) or -n N - the full suite runs only in land.sh; the report carries «Wall: <time>»."))
    if kind == "executor":
        why = SC.split_none_verdict(prompt)
        if why:
            out.append(("spawn-split-none", why))
    if len(prompt) > SC.BRIEF_MAX:
        out.append(("spawn-paste", "The brief is pointers to files, not a paste (> 12 KB): «Read <path>»."))
    return out


# cross-project: plugin agents («plugin:name») and the harness's built-in helpers used by skills are not workflow roles - not blocked
BUILTIN_HELPERS = {"general-purpose", "Plan", "web-fetch", "statusline-setup", "fork", "claude"}


def defined_agent(kind, d):
    """True: an agent file `<kind>.md` exists in the user's agents dir or in `.claude/agents/` of the project (its parents too): a role the owner defined is no unknown role."""
    if not isinstance(kind, str) or not re.fullmatch(r"[\w.-]+", kind):
        return False
    roots = [os.path.join(os.path.expanduser("~"), ".claude", "agents")]
    roots += [os.path.join(p, ".claude", "agents") for p in _project_dirs(d or {})]
    return any(os.path.isfile(os.path.join(r, kind + ".md")) for r in roots)


def spawn_verdict(inp, d=None):
    """[(pattern id, message)] for the Agent tool: the role of every spawn, the title and brief checks of executor / verifier / critic.
    `d` = the hook payload (cwd): a project's own agent file is a known role."""
    if not SC:
        return []
    kind = inp.get("subagent_type")
    desc, prompt = inp.get("description"), inp.get("prompt")
    if kind not in SC.SPAWN_KINDS and not (isinstance(kind, str) and (":" in kind or kind in BUILTIN_HELPERS)) and kind is not None and not defined_agent(kind, d):
        return [("spawn-role", "A child is an agent file: executor / verifier / critic / turbo-critic / reader / light; "
                               "an unknown role bypasses every spawn check (general-purpose, a plugin agent \"plugin:name\", an agent file of the project / user and no role are allowed).")]
    if kind not in SPAWN_ROLE or not isinstance(desc, str) or not isinstance(prompt, str):
        return []
    out = []
    m = re.fullmatch(SPAWN_ROLE[kind] + SPAWN_TITLE, desc.strip())
    if not m:
        out.append(("spawn-title", "The Agent description is «%s · [ID · ]<topic-kebab> · v<N>» - one topic name, the same ID and vN for the "
                                   "executor and its verifier." % SPAWN_ROLE[kind]))
    elif int(m.group(1)) >= 3 and not REPLAN_LINE.search(prompt):
        out.append(("spawn-replan", "After two attempts not a third: drop it and replan. A line «Replan: <what is wrong in the plan, what changes>»."))
    out += spawn_brief_verdict(kind, prompt)
    if kind == "executor":
        out += spawn_effort_verdict(inp.get("effort"), prompt)
    return out


def t3_spawn_verdict(tool, inp):
    """[(pattern id, message)] for the T3 spawn tools: the brief checks of an Agent spawn that need no subagent_type. The title is free text
    in T3, so no title check; the count of live children is the child limit's."""
    out = []
    for prompt, impl in SC.t3_jobs(tool, inp) if SC else []:
        if not isinstance(prompt, str) or not prompt.strip():
            continue  # an idle thread has no brief
        out += spawn_brief_verdict("executor" if impl or SC.EXECUTOR_BRIEF.search(prompt) else "other", prompt)
    seen, uniq = set(), []
    for h in out:
        if h[0] not in seen:
            seen.add(h[0])
            uniq.append(h)
    return uniq


def artifact_verdict(d):
    """A page / artifact is published only on the owner's direct request."""
    tool = (d.get("tool_name") or "").rsplit("__", 1)[-1]
    if tool not in ART_WRITES:
        return []
    if ART_ESCAPE.search(json.dumps(d.get("tool_input") or {}, ensure_ascii=False)):
        return []
    path = d.get("transcript_path")
    text = last_owner_text(path) if path and os.path.exists(path) else ""
    if not text or ASKED_PAGE.search(text):
        return []
    return [("artifact", "Text in chat; a page or an artifact only on the owner's direct request. If he asked, put «Owner asked: «his words»» "
                         "into the title or label and retry.")]


def shell_verdict(cmd, cwd=None):
    """[(pattern id, message)] - why a shell command is refused; [] - passes. Force-push of the default branch (`origin/HEAD`, else master / main)."""
    if not SC or "push" not in cmd:
        return []
    out = []
    for sg in SC.split_segments(SC.strip_heredocs(cmd)):
        if SC.verb(sg) != "git":
            continue
        sub, rest = SC.git_sub(SC.unquote_words(sg))
        if sub == "push" and SC.FORCE_PUSH.search(" " + rest) and SC.pushes_default_branch(rest, cwd):
            out.append(("force-push", "No force-push of the default branch (also no +refspec, --force-with-lease, --mirror, deleting it). "
                                      "Merge or add a commit; a rejected push = fetch, merge, push."))
    return out


def pretool_verdict(d):
    tool, inp = d.get("tool_name") or "", d.get("tool_input") or {}
    if not isinstance(inp, dict):
        return []
    if tool in SHELL_TOOLS:
        long_fg = [("long-foreground", SC.FG_MSG)] if SC and SC.long_foreground(d) else []
        return long_fg + shell_verdict(inp.get("command") or "", d.get("cwd") or os.environ.get("CLAUDE_PROJECT_DIR") or os.getcwd())
    if tool in SPAWN_TOOLS:
        return spawn_verdict(inp, d)
    if tool.startswith("mcp__claude-artifacts__"):
        return artifact_verdict(d)
    if SC and tool.startswith("mcp__t3-code__") and tool.rsplit("__", 1)[-1] in SC.T3_SPAWN:
        if d.get("agent_id"):  # present only in a subagent's payload
            return [("child-spawn", "Children do not spawn children - only the coordinator does.")]
        return t3_spawn_verdict(tool, inp)
    return []


def limiter():
    return helper("child_limit")


def lexicon():
    return helper("owner_lexicon")


def log_block(d, hits, mode="hard"):
    """One JSON line per block: the base of a count of how often each rule fires."""
    if BLOCK_LOG.lower() == "off":
        return
    try:
        import datetime
        os.makedirs(os.path.dirname(BLOCK_LOG), exist_ok=True)
        with open(BLOCK_LOG, "a", encoding="utf-8") as f:
            for pid in hits:
                f.write(json.dumps({"t": datetime.datetime.now().astimezone().isoformat(timespec="seconds"), "event": d.get("hook_event_name"), "hook": pid,
                                    "session": d.get("session_id"), "mode": mode}) + "\n")
    except Exception:
        pass


# ---------- handlers ----------

def on_prompt(d):
    ctx = []
    path = d.get("transcript_path")
    if path and os.path.exists(path):
        n = context_tokens(path)
        if n >= CTX_LIMIT:
            ctx.append(f"Context {n // 1000}k ≥ {CTX_LIMIT // 1000}k tokens. Write the handoff (state, "
                       "running work with ids, open items, next step) to the handoff file the project rules name; none → "
                       ".claude/handoff.md in the working directory, then KEEP WORKING the plan (running tasks, next steps, "
                       "the queue); only work outside the plan waits. Never ask the owner for /clear.")
    prompt = d.get("prompt") or ""
    if limiter() and (AGENT_EVENT.search(prompt) or prompt.lstrip().startswith("Delegated task ")):  # the latter: a delegate_task child's end
        limiter().on_notification(d.get("session_id"), prompt)
    if limiter():  # the owner's new input must reach the running children (В-310)
        relay = limiter().owner_prompt(d)
        if relay:
            ctx.append(relay)
    if ctx:
        return {"hookSpecificOutput": {"hookEventName": "UserPromptSubmit", "additionalContext": "\n".join(ctx)}}
    return None


def on_pretool(d):
    tool = d.get("tool_name") or ""
    hits = []
    lg = helper("land_gate")
    if lg and tool not in SPAWN_TOOLS:  # the default branch moves only via ~/.claude/bin/land.sh
        hits += lg.pretool(d)
    hits += pretool_verdict(d)
    if not hits and limiter() and tool in limiter().SPAWN_NAMES:  # a spawn that passed the brief gate: <= 4 live children, a 5th by resources
        why = limiter().spawn_gate(d)
        hits = [("child-limit", why)] if why else []
    if not hits:
        return None
    log_block(d, [h[0] for h in hits])
    return {"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "deny",
                                   "permissionDecisionReason": "\n".join(h[1] for h in hits)}}


def on_posttool(d):
    if limiter():
        limiter().on_post(d)
    return None


# owner 13.12: a reply to a child's event reaches the owner only with a measured result (a number with a unit).
def on_stop(d):
    path = d.get("transcript_path")
    if limiter():
        limiter().on_stop(d.get("session_id"))
    if not path or not os.path.exists(path) or d.get("stop_hook_active"):
        return None  # the retry after our block: never block twice
    text = d.get("last_assistant_message")
    if not isinstance(text, str):
        text = last_text(path)
    if not text:
        return None

    last_user = last_user_text(path)
    if delegated_child_reply(path, last_user):
        why = child_verdict(text)
        why = "\n".join(m for m in [why] + child_lexicon(text) if m) or None
        if why:
            log_block(d, ["child-report"])
            return {"decision": "block", "reason": why}
        return None
    event = bool(AGENT_EVENT.search(last_user))
    owner = last_owner_text(path)
    if length_verdict(text, event) and not ASK_DETAIL.search(owner):  # a length block duplicates the reply (owner 13.12): counted only
        log_block(d, ["length"], "soft")
    status = status_verdict(text, last_user, path)
    relay = None
    if limiter():  # the owner's prompt arrived while children ran: SendMessage to them or «Исполнителям: не касается — …»
        try:
            relay = limiter().relay_verdict(d.get("session_id"), None if event or not SC else SC.turn_calls(path), text)
        except Exception:
            pass
    checks = [("go-question", go_verdict(text)), ("child-relay", relay), ("agree-opener", agree_verdict(text)), ("event-status", status), ("promise", SC.promise_verdict(text) if SC else None)]
    if SC:  # an executor ended with a commit (a native notification or a T3 «Delegated task»): its verifier (or a RETURN) starts in this turn
        try:
            checks.append(("idle-verifier", SC.idle_verdict(path, last_user, text)))
        except Exception:
            pass
    lx = lexicon()
    if lx:  # the rows of the user-level CLAUDE.md: «first line», no «вы сказали» without his words, no «тупик / winner», no «критик говорит», no /clear
        try:
            hits = lx.coordinator_checks(text, None if event else owner, all_owner_texts(path) if lx.SAID.search(text) else None, rent=False)
            soft = [i for i, _ in hits if i in lx.SOFT]
            if soft:  # replayed false positives: counted in the block log only, nothing is injected (a reminder is a text rule)
                log_block(d, soft, "soft")
            checks += [(i, m) for i, m in hits if i not in lx.SOFT]
        except Exception:
            pass
    hits = [pid for pid, msg in checks if msg]
    why = "\n".join(msg for _, msg in checks if msg)
    if not why:
        return None
    log_block(d, hits)
    return {"decision": "block", "reason": why}


def on_subagent_stop(d):
    helper("land_gate") and helper("land_gate").record_verdict(d)  # a verifier's `LAND <branch> <sha>` line becomes a hook-owned record
    if limiter():
        limiter().on_subagent_stop(d)
    text = d.get("last_assistant_message")
    if not isinstance(text, str):
        path = d.get("agent_transcript_path")
        text = last_text(path) if path and os.path.exists(path) else ""
    if not d.get("stop_hook_active") and d.get("agent_type") in CHILD_AGENTS and text:
        hits = child_checks(d, text)
        if hits:
            log_block(d, [h[0] for h in hits])
            return {"decision": "block", "reason": "\n".join(h[1] for h in hits)}
    return None


HANDLERS = {"UserPromptSubmit": on_prompt, "Stop": on_stop, "SubagentStop": on_subagent_stop, "PreToolUse": on_pretool, "PostToolUse": on_posttool}


def main():
    d = json.loads(_RAW) if _RAW is not None else json.load(sys.stdin)
    fn = HANDLERS.get(d.get("hook_event_name"))
    if not fn or silent(d):
        return
    out = fn(d)
    if out:
        sys.stdout.write(json.dumps(out))  # ASCII-escaped: no console encoding can break the Russian text


if __name__ == "__main__":
    try:
        main()
    except Exception:
        pass
