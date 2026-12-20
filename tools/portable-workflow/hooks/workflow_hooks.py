"""The portable workflow hook (TK-1027, В-294): ONE process per event, installed at the user level (~/.claude/hooks) and
registered in ~/.claude/settings.json by tools/portable-workflow/install.py. The generic half of a project hook (the project hook it came out of
imports this module); the project-only checks (a trading project's bps, task ids, Solta, cargo, Binance data, order words / kb cards) are not here.

Events:
- SessionStart - the coordinator's state (live worktrees + LAND records, last landings, newest handoff file) so no hand-written handoff is needed;
- UserPromptSubmit - context guard: a handoff is demanded from 265k tokens in the main chat and in a child (a short handoff file, replaced, ≤ 20 KB; the main chat then asks the owner for /clear in one line, a child never does);
  a child result arriving (task notification) -> a short «check before reporting» into the context.
- Stop - the coordinator's answer to the owner: ≤ 5 prose lines, ≤ 20 words a line, ≤ 80 words in all, ≤ 1 table, ≤ 10 table rows (≤ 4 / 1 / 8 right after a child
  result); no «запускать?» for the next step of the owner's own direction; the first line is not «согласен».
- SubagentStop - our child agents (executor, verifier, critic, turbo-critic, light): the final report in English, ≤ 5 lines.
- PreToolUse (matcher Agent / Task / T3 spawn tools / Bash / PowerShell / artifact writes) - ONE handler: the spawn gate (the role is an agent file,
  the title «<роль> · [ID · ]<topic-kebab> · v<N>», the owner's words in the brief, `Type:` / `Split:` / `Speed:` and `effort` of an executor (effort by Type), brief size, `Replan:` from v3,
  children never spawn children), the shell guard (force-push of the default branch), the artifact gate (a page only on the owner's request).
- SubagentStop also checks every numbered item of the brief is accounted for, and the two always-required owner-rule lines (`Scope vs owner words`, `Speed first`) of a verifier / critic record; `Wall:` only of a `Type: run` brief or one whose `Speed:` names a lever, `Pre-check:` only of `Type: edit | run`.
Escapes: «Подробно по запросу:» / «Detail on request:» (length), «Owner decision: …» / «Решение владельца: …» (go-question),
«Reason: …» (child report), «Owner words: n/a — reason» (spawn brief), «Owner asked: «…»» (artifact). Any failure of the hook itself = pass (never block work on a hook bug).

Silent (exit 0, nothing printed) when the project carries its own hook: it declares it with the marker file `<project>/.claude/workflow-project-hook`
(exactly one line: the repo-relative path of its hook file, which must exist inside the project; a wrong marker silences nothing; no project name is known here), or it carries its own `.claude/hooks/workflow_hooks.py` (no double firing),
when `<project>/.claude/no-workflow-hooks` exists, or when WORKFLOW_HOOKS=off.

ONE source (TK-1063): a project entry (the hook the marker names) imports this module, sets the PROJECT block below (messages, strictness, its
land gate) and appends its own checks to the *_EXT lists, then calls `main(raw, standalone=False)`. A rule that is not project-specific is written once, here."""
import sys

_RAW = None
# PreToolUse is called on every shell command: a call that cannot hit a rule leaves before json / re are imported
_TRIGGERS = ('"agent_id"', "handoff.md", '"timeout"', '"Agent"', '"Task"', "delegate_task", "t3_thread_launch", "create_threads", "claude-artifacts", "push", "send_to_user")
_LAND_TRIGGERS = ("git", "land", "claude/*", "claude\\\\*", "delegate-", "delegate_")  # the last two: the role records of delegated children (land_gate RECORDS_NAME, TK-1120)
if __name__ == "__main__":
    _RAW = sys.stdin.read()
    if '"PreToolUse"' in _RAW and not any(t in _RAW for t in _TRIGGERS) \
            and not any(k in _RAW.lower() for k in _LAND_TRIGGERS):  # land_gate: a git line, the records file
        sys.exit(0)

import json
import os
import re

CTX_LIMIT = 265_000  # the main chat (the coordinator): В-327, owner 16.12 «окей главный чат тогда делаем на 300к.», then «раз клир выгоднее и можно срезать передачу то давай срезать передачу.» + «либо я делаю клир тоже на 265к»; was 400_000 (В-325), 265_000 (В-280)
HANDOFF_MAX = 20 * 1024  # bytes (~5k tokens): the handoff file is REPLACED, never appended (В-327)
CLEAR_LINE = "Контекст 265k: передача записана, можно /clear"  # the one line the main chat ends the turn with
CTX_LIMIT_CHILD = 265_000  # a child agent / a delegated child session: unchanged, owner 15.12 «сброс контекста у дочерних - по прежнему 265к»
CHILD_LINES = 5
CHILD_AGENTS = {"executor", "verifier", "critic", "turbo-critic", "light", "reader"}
CHILD_CAP = {"reader": 15, "light": 3}  # reader.md ≤ 15 lines, light.md ≤ 3; every other child CHILD_LINES
AGENT_PROSE, AGENT_ROWS = 4, 8
OWNER_PROSE, OWNER_TABLES, OWNER_ROWS = 5, 1, 10
OWNER_LINE_WORDS, OWNER_WORDS = 20, 80  # owner 16.12 «по воркфлоу ты должен не оч много концентрированно говорить»: words per prose line / in all (В-327)
WORDS_SKIP = re.compile(r"^\s*(?:[-*•]\s+)?(Исполнителям|Простой|Verifier later)\s*:", re.I)  # the lines the word count leaves out, as the escapes
SPAWN_TOOLS = ("Agent", "Task")
SPAWN_ROLE = {"executor": "исп", "verifier": "пров", "critic": "крит", "turbo-critic": "турбо-крит"}
SHELL_TOOLS = ("Bash", "PowerShell")
ART_WRITES = ("publish_version", "publish_files", "create_from_type", "edit_version")
_MODS = {}

# ---------- PROJECT block: a project entry (the hook its marker names) overrides these; an installed copy keeps the defaults ----------
LOG_ENV, LOG_NAME = "WORKFLOW_HOOK_LOG", "workflow-hook-blocks.jsonl"  # the block log: env var, file under ~/.claude
CHILD_TAG = ""  # prefix of the «final report too long» message (a project puts its decision id)
CHILD_LABELS = ("не посчитано", "измерено", "модель", "догадка")  # the owner's number labels (user-level rule «Numbers only measured, labelled …», alpha Core 10): a word of the rule, not prose, so the English-only check lets them stand (TK-1092)
STRICT_ROLES = False  # True: only the agent files of SC.SPAWN_KINDS may be spawned; False: plugin / built-in / project agents pass too
FORCE_PUSH_ANY = False  # True: a force-push of any branch is refused; False: of the default branch
RENT = False  # the lexicon's «no rent / hire» row (a trading project)
HANDOFF_TO = "the handoff file the project rules name; none → .claude/handoff.md in the working directory"
HANDOFF_NOTE = ""  # appended to the handoff request
SHELL_EXT, BRIEF_EXT, STOP_EXT, STYLE_EXT, PROMPT_EXT, PRETOOL_EXT, SUBAGENT_EXT, SESSION_EXT, CHILD_EXT = [], [], [], [], [], [], [], [], []
LAND_RECORDS = None  # the verifier-record file (a path or a function returning it) the SessionStart state reads; None → session_state.RECORDS (a project with its own land gate names its file)
# SHELL_EXT(cmd, cwd) -> hits · BRIEF_EXT(kind, prompt) -> hits · STOP_EXT(d, text, may_block) -> hit | None (every Stop, also the retry)
# STYLE_EXT(text, agent_event) -> hits (a coordinator reply) · PRETOOL_EXT(d) -> hits (any tool) · PROMPT_EXT(d), SUBAGENT_EXT(d) -> None;
# CHILD_EXT(d, text) -> hits (the final report of a child, SubagentStop and the Stop of a delegated child: a project's own record line / content rule; a hit blocks like `child_checks`);
# SESSION_EXT(root) -> lines added to the SessionStart state (root = the main worktree);
# a hit is (pattern id, message). A project with its own land gate sets `_MODS["land_gate"] = None` (this module's one is then off) and registers its own.


def helper(name):
    """A module installed next to this hook (child_limit.py, owner_lexicon.py; the same files a project hook loads). None when absent or broken."""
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


SC = helper("shared_checks")  # items, record lines, shell parser, default branch (shared with a project hook)
RECORD_AGENTS = SC.RECORD_AGENTS if SC else {"verifier", "critic", "turbo-critic"}
PROJECT_HOOK_MARK = os.path.join(".claude", "workflow-project-hook")  # the contract: a project that runs its own hook declares it here (exactly one line: the repo-relative path of that hook file, which must exist)
OWN_HOOKS = ("workflow_hooks.py",)  # a project's own copy of this very hook (never ours: the realpath is compared)

# a child result: a native task notification
AGENT_EVENT = re.compile(r"^\s*<task-notification>", re.I)
# a message another agent sent into this session through T3 (`delegate_task`, `t3_thread_send`): in a session BORN from such a message
# (a delegated child) the reply to it is a child report, not an answer to the owner; a coordinator that merely received a child's
# message keeps the coordinator rules (its first prompt is the owner's)
FROM_AGENT = re.compile(r"^\s*\[T3 Code: the agent in T3 thread", re.I)
# a turn that is neither an agent's nor the owner's message: a background task's notification, this hook's own refusal fed back, a harness reminder, a T3
# system line that is not an agent's message. A delegated child answers such a turn as it answers the message that started its run (TK-1057, 19.12: a verifier that
# waited for CI ended on a notification, its LAND line was read by the coordinator rules and never recorded)
NOT_AGENT_TURN = re.compile(r"^\s*(?:<task-notification>|Stop hook feedback:|<system-reminder>|\[T3 Code:(?! the agent in T3 thread))", re.I)
CLOSING_MAX = 60  # a closing line after send_to_user: at most one line of this many characters
LEN_ESCAPE = re.compile(r"^\s*(Подробно по запросу|Detail on request)\s*:", re.I)
GO_ESCAPE = re.compile(r"^\s*[-*]?\s*(Owner decision|Решение владельца)\s*:", re.I | re.M)
GO_ASK = re.compile(
    r"(запуска(ть|ем|ю)\s*\?|запустить\s*\?|стартуем\s*\?|начинаем\s*\?|можно\s+запуска\w*\s*\?|"
    r"жду\s+(тво(его|й|ё)|ваш)|нужно\s+тво[её]\s*«?да|скажи\s*«?да|дай\s+(добро|го|отмашку)|"
    r"тво[её]\s+«да»|после\s+твоего\s+«?да|"
    r"(?:shall|should) i (?:proceed|go ahead|continue|launch|start|run)|launching\s*\?|(?:ok|okay|ready) to (?:launch|start|run|proceed)\s*\?|"
    r"(?:proceed|go ahead)\s*\?|want me to [^?\n]{0,100}\?)", re.I)
AGREE_OPEN = re.compile(r"^(?:да[,.]?\s*)?(?:полностью\s+)?(?:согласен|согласна|согласны|верно|ты\s+прав[а]?|вы\s+правы)\b", re.I)
SPAWN_TITLE = r" · (?:[A-Z][A-Z0-9]*-\d+ · )?[a-z0-9]+(?:-[a-z0-9]+)* · v(\d+)"  # the part after the role; a project may require its id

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


def project_hook(p):
    """The hook file a project declares with its marker `<p>/.claude/workflow-project-hook`, as a path joined to `p`; None when there is no valid declaration: no marker, an unreadable one, anything but exactly
    one non-blank line, an absolute path (a drive or a leading slash / backslash too), a `..` component. Whether the file exists is for the caller."""
    try:
        with open(os.path.join(p, PROJECT_HOOK_MARK), encoding="utf-8-sig", errors="replace") as f:
            lines = [ln.strip() for ln in f.read().splitlines() if ln.strip()]
    except OSError:
        return None
    if len(lines) != 1:
        return None
    rel = lines[0]
    if os.path.isabs(rel) or os.path.splitdrive(rel)[0] or rel[0] in "/\\" or ".." in rel.replace("\\", "/").split("/"):
        return None
    return os.path.join(p, rel)


def silent(d):
    """True when this hook must do nothing: the project declares a hook of its own (the marker names a file that exists inside the project), an opt-out file, or WORKFLOW_HOOKS=off.
    A wrong marker (missing, empty, several lines, absolute, `..`, a file that is not there) silences nothing: a project that lost its own hook must not be left with none."""
    if os.environ.get("WORKFLOW_HOOKS", "").lower() == "off":
        return True
    me = os.path.realpath(__file__)
    for p in _project_dirs(d):
        if os.path.exists(os.path.join(p, ".claude", "no-workflow-hooks")):
            return True
        own = project_hook(p)
        if own and os.path.isfile(own) and os.path.realpath(own) != me:  # the declared file being THIS hook is no «other» hook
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


def _run_entries(path, tail):
    """Like _prompt_entries, plus the assistant entries."""
    with open(path, "rb") as f:
        f.seek(0, os.SEEK_END)
        size = f.tell()
        f.seek(max(0, size - tail))
        lines = f.read().decode("utf-8", "ignore").splitlines()
    for line in lines:
        if '"user"' in line or "queued_command" in line or '"assistant"' in line:
            try:
                yield json.loads(line)
            except ValueError:
                continue


def _prompt_text(e):
    """The text of a prompt entry (a user message, or a message queued mid-turn: an `attachment` of type `queued_command`, e.g. a task notification); '' for any other entry
    and for a tool result (no text part)."""
    if e.get("type") == "user":
        return _user_text(e)
    if e.get("type") == "attachment" and (e.get("attachment") or {}).get("type") == "queued_command":
        return _user_text({"message": {"content": e["attachment"].get("prompt")}})
    return ""


def last_user_text(path, skip=None):
    """The last thing that reached the model from outside: a user message or a message queued mid-turn
    (stored as an `attachment` of type `queued_command`, e.g. a task notification). The window grows (0,6 → 6 → 64 MB) until a
    prompt is found: a long turn after a notification pushes it out of 600 KB (measured: 12 of 43 event stops in the screenshot
    transcripts), and the event rules then silently did not apply. skip=<regex>: the last prompt whose text does NOT match it (NOT_AGENT_TURN: who started this run)."""
    size = os.path.getsize(path)
    for tail in (600_000, 6_000_000, 64_000_000):
        for e in reversed(list(_prompt_entries(path, tail))):
            t = _prompt_text(e)
            if t and not (skip and skip.search(t)):
                return t
        if tail >= size:
            break
    return ""


def run_text(path):
    """The text of every assistant message of the FINAL run: since the last prompt that is not a NOT_AGENT_TURN (one agent / owner message starts a run; notifications,
    hook feedback and nudges inside it do not end it), oldest first. A verifier's `LAND <branch> <sha>` line may stand in an earlier message of the run, with a plain summary
    after it or a refusal and a retry between. '' when there is none."""
    size = os.path.getsize(path)
    texts = []
    for tail in (600_000, 6_000_000, 64_000_000):
        texts = []
        for e in reversed(list(_run_entries(path, tail))):
            if e.get("type") == "assistant":
                parts = [c.get("text", "") for c in (e.get("message") or {}).get("content") or [] if isinstance(c, dict) and c.get("type") == "text"]
                if any(p.strip() for p in parts):
                    texts.append("\n".join(parts))
                continue
            t = _prompt_text(e)
            if t and not NOT_AGENT_TURN.search(t):
                return "\n".join(reversed(texts))  # the start of the run is seen
        if tail >= size:
            break
    return "\n".join(reversed(texts))  # the start is beyond the window (or the file has none): what the window holds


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

def child_language(text, agent=None):
    """None - pass; a string - why the report is returned: the prose is not English. The owner's language rule (В-151), NOT a form check: it still
    BLOCKS (В-314 leaves it untouched). The number labels of CHILD_LABELS (whole words, any case) stay: 6 of 6 refusals of 14.12 were on them (TK-1092)."""
    bare = re.sub(r"«[^»]*»|`[^`]*`|\[[^\]]*\]\([^)]*\)", "", text)  # owner quotes, code, links may stay Russian
    if CHILD_LABELS:
        cyr = "А-Яа-яЁё"
        bare = re.sub(r"(?<![%s])(?:%s)(?![%s])" % (cyr, "|".join(r"\s+".join(map(re.escape, w.split())) for w in CHILD_LABELS), cyr), "", bare, flags=re.I)
    if agent != "reader" and re.search(r"[А-Яа-яЁё]{3,}", bare):  # a reader quotes the Russian sources it summarises
        return ("Child agents report in ENGLISH only. Rewrite the final report in English, ≤ 5 lines; "
                "quote the owner verbatim in «…».")
    return None


def child_verdict(text, agent=None, items=False):
    """None - pass; a string - why the child's final report is over its line cap (a FORM check, only counted: В-314). `agent` sets the line cap
    (reader 15, light 3); `items`: the brief had numbered items, so the «N: done …» lines do not count toward the cap."""
    cap = CHILD_CAP.get(agent, CHILD_LINES)
    item_row = SC.ITEM_REPORT if SC else None
    req = SC.REQUIRED_LINE if SC else None  # «Pre-check:» / «Wall:» are required report lines, not part of the cap
    rows = [r for r in text.splitlines() if r.strip() and not (items and item_row and item_row.match(r)) and not (req and req.match(r))]
    if len(rows) <= cap or any(r.lstrip("-* ").startswith(("Reason:", "Обоснование:")) for r in rows):
        return None
    return (f"{CHILD_TAG}MANDATORY: the final report has {len(rows)} lines > {cap}. Rewrite in ≤ {cap} lines, ≤ 20 words each "
            "(status · answer + numbers · branch + SHA · card or file path · deviations); details go into the card / a file. "
            "Only if more is truly needed, add one line «Reason: …».")


def word_stats(text):
    """(words in all, words of the longest line) over the prose lines of a message: tables and ``` blocks are not counted, nor the lines of WORDS_SKIP."""
    total = longest = 0
    in_code = False
    for raw in text.splitlines():
        s = raw.strip()
        if s.startswith(("```", "~~~")):
            in_code = not in_code
            continue
        if in_code or not s or s.startswith("|") or WORDS_SKIP.match(s):
            continue
        n = len(re.sub(r"^(?:[-*•]|\d+[.)]|#+)\s+", "", s).split())
        total += n
        longest = max(longest, n)
    return total, longest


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


def child_counts(d, text):
    """The FORM checks of a child's final report -> [(id, message)] that are only COUNTED (block-log row, mode «count»), never returned (owner 14.12,
    В-314: «форма отчета детей - мне все равно главное экономия токенов и эффективность решения задач»): the line cap, the `Wall:` and
    `Pre-check:` lines. The English language is no form check: `child_language`, it blocks. A machine reads none of them; 44 of 50 children were refused on them, ≥ 58 of 66 refusals changed wording only (TK-1073)."""
    agent = d.get("agent_type")
    out = []
    nums = set()
    path = d.get("agent_transcript_path")
    if SC and agent in ("executor", "light") and path and os.path.exists(path):
        nums = SC.brief_items(agent_prompts(path))
    why = child_verdict(text, agent, bool(nums))
    if why:
        out.append(("child-report", why))
    if SC and agent == "executor":
        brief = "\n".join(agent_prompts(path)) if path and os.path.exists(path) else ""
        why = SC.wall_verdict(text, brief)
        if why:
            out.append(("child-wall", why))
        why = SC.slow_verdict(text, brief)
        if why:
            out.append(("child-slow", why))
        why = SC.precheck_verdict(text, d, brief)
        if why:
            out.append(("child-precheck", why))
    return out


def child_checks(d, text, final=True):
    """The SubagentStop checks of one of our children that still BLOCK -> [(id, message)]: what a machine reads or a content rule - the English language
    of the prose (В-151), dead-end words and /clear, every numbered item of the brief accounted for, the owner-rule lines of a verifier / critic record (`Scope vs owner words`, `Speed first`,
    `False positive:` / `False negative:`). The form checks are `child_counts`. final=False (an interim turn of a delegated child, TK-1120): only the language and
    the dead-end words, no item / record check."""
    agent = d.get("agent_type")
    out = []
    nums = set()
    path = d.get("agent_transcript_path")
    if SC and agent in ("executor", "light") and path and os.path.exists(path):
        nums = SC.brief_items(agent_prompts(path))
    why = child_language(text, agent)
    if why:
        out.append(("child-language", why))
    if agent != "reader":
        lx = lexicon()
        for pid, msg in (lx.owner_checks(text) if lx else []):
            out.append((pid, msg))
    if SC and nums and final:
        why = SC.items_verdict(text, nums)
        if why:
            out.append(("child-items", why))
    if SC and final and agent in RECORD_AGENTS:
        why = SC.record_verdict(text, d, agent)
        if why:
            out.append(("record-lines", why))
    if final:
        for fn in CHILD_EXT:  # a project's own checks of the final report (alpha: the critic's «Drop basis:» line)
            out += fn(d, text)
    return out


def length_verdict(text, agent_event, reply=None):
    lines = (reply or text).strip().splitlines()  # reply: the whole reply of the turn (a message sent through the tool + the closing) holds the escape
    if lines and LEN_ESCAPE.search(lines[0]):
        return None
    prose, tables, rows = measure(text)
    if agent_event:
        if not (prose <= AGENT_PROSE and tables <= 1 and rows <= AGENT_ROWS):
            return f"Длинно: {prose} строк текста, {tables} табл., {rows} строк в таблицах > {AGENT_PROSE}/1/{AGENT_ROWS}. Короче."
    elif not (prose <= OWNER_PROSE and tables <= OWNER_TABLES and rows <= OWNER_ROWS):
        return f"Длинно: {prose} строк текста, {tables} табл., {rows} строк в таблицах > {OWNER_PROSE}/{OWNER_TABLES}/{OWNER_ROWS}. Короче."
    total, longest = word_stats(text)  # every owner reply, also the one after a child result (В-327)
    if total > OWNER_WORDS or longest > OWNER_LINE_WORDS:
        return f"Длинно: {total} слов / строка {longest} слов — сожми до тезисов"
    return None


def status_verdict(text, last_user, path, reply=None):
    """The measure of a status after an agent event (not silent, no «Итог:» / «Owner decision:»): a message, which `reply_checks` only COUNTS (owner 14.12:
    «Итог» stays for money / direction / risk / the irreversible, it is not demanded)."""
    lx = lexicon()
    try:
        if reply and lx and lx.FINAL_MARK.search(reply):  # «Итог:» may stand in the message sent through the tool
            return None
        return lx.status_verdict(text, last_user, lambda: list(_entries(path, 1_500_000))) if lx else None
    except Exception:
        return None


def go_verdict(text, reply=None):
    if GO_ESCAPE.search(reply or text):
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
ASKED_PAGE = re.compile(r"страниц|артефакт|дашборд|сайт|слайд|презентац|\bpage\b|dashboard|artifact|\bdeck\b|slides?\b", re.I)
ART_ESCAPE = re.compile(r"Owner asked\s*:\s*«", re.I)


def spawn_effort_verdict(effort, prompt, delegate=False):
    """Executor effort (В-315: xhigh is the default, high only when the task has no complex computation): the agent file's frontmatter is xhigh, so
    no parameter / xhigh / max always passes. run -> `high` lowers it = denied. edit -> `high` is accepted for documents, cards, config, hooks, text and
    refused when the brief names computing code (SC.computing_hit); below high is refused. read -> no rule. No / bad Type line -> the Type message
    of the brief check, nothing here. delegate=True (TK-1120): `effort` is `target.options.effort` of delegate_task - the same rule, the messages name that field,
    and NO value is refused for edit / run (no frontmatter fallback for a delegate child)."""
    t = SC.brief_type(prompt)
    if delegate and effort in (None, "") and t in ("edit", "run"):  # a delegate child loads no agent file: no value = the provider's default, not the frontmatter xhigh
        return [("spawn-effort", "A delegate child loads no agent file, so no effort value is no xhigh: set target.options.effort to xhigh "
                                 "(Type: edit without computing code may say high; Type: run keeps xhigh).")]
    if effort in (None, "", "xhigh", "max"):
        return []
    field = "target.options.effort" if delegate else "effort"
    fix = "set %s to xhigh" % field if delegate else "drop the parameter"
    if t == "run":
        return [("spawn-effort", "Type: run keeps xhigh; %s: %s lowers it, %s." % (field, effort, fix))]
    if t == "edit":
        if effort != "high":
            return [("spawn-effort", "Type: edit - %s: high at the lowest; %s for the default xhigh (now: %s)." % (field, fix, effort))]
        hit = SC.computing_hit(prompt)
        if hit:
            return [("spawn-effort", "The brief names computing code («%s»): %s: high is for documents, cards, config, hooks and text - %s, "
                                     "xhigh applies (В-315)." % (hit, field, fix))]
    return []


def spawn_brief_verdict(kind, prompt):
    """The checks of the brief text (the same for the Agent tool and the T3 spawn tools)."""
    out = []
    if not SC.OWNER_QUOTE.search(prompt) and not SC.OWNER_NA.search(prompt):
        out.append(("spawn-quote", "The brief carries the owner's words verbatim in «…» plus context. A task of your own: "
                                   "a line «Owner words: n/a — <reason>»."))
    if kind == "executor" and not SC.brief_type(prompt):
        out.append(("spawn-type", SC.TYPE_MSG))
    if kind == "executor" and not SC.SPLIT_LINE.search(prompt):
        out.append(("spawn-split", "The executor brief has no «Split:» line - look inside the material, count the parts: "
                                   "«Split: N of M by <unit>» or «Split: none — 1 part, <reason>» (big = >= 2 independent parts, > 5 files per part, "
                                   "or > 15 min for one executor: split into up to 4 parallel executors)."))
    if kind == "executor" and SC.speed_missing(prompt):
        out.append(("spawn-speed", "The executor brief carries «Speed: <lever>» - jobs / parallel / subset / cache / cores / wall target, or «Speed: n/a — <reason>» "
                                   "(speed first, money later); a test pass names the subset (paths / -k) or -n N - the full suite runs only in land.sh; a named lever = the report carries «Wall: <time>»."))
    if kind == "executor" and not SC.speed_missing(prompt) and SC.speed_base_missing(prompt):  # TK-1098: speed is an axiom - a measured base, not a bare lever
        out.append(("spawn-speed-base", SC.SPEED_BASE_MSG))
    if kind == "executor":
        why = SC.split_none_verdict(prompt)
        if why:
            out.append(("spawn-split-none", why))
    if len(prompt) > SC.BRIEF_MAX:
        out.append(("spawn-paste", "The brief is pointers to files, not a paste (> 12 KB): «Read <path>»."))
    for fn in BRIEF_EXT:
        out += fn(kind, prompt)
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
    unknown = kind not in SC.SPAWN_KINDS if STRICT_ROLES else (kind not in SC.SPAWN_KINDS and not (isinstance(kind, str) and (":" in kind or kind in BUILTIN_HELPERS))
                                                                 and kind is not None and not defined_agent(kind, d))
    if unknown:
        return [("spawn-role", "A child is an agent file: executor / verifier / critic / turbo-critic / reader / light; "
                               "an unknown role bypasses every spawn check" + ("." if STRICT_ROLES else " (general-purpose, a plugin agent \"plugin:name\", an agent file of the project / user and no role are allowed)."))]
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


CHILD_MSG = ("A delegate_task child brief starts with one line «Child: executor | verifier | critic | turbo-critic | reader | light» "
             "(the hooks of the child's own session read it: its report is checked as the report of that role).")
ISOLATION_MSG = ("A delegate executor with Type: edit | run needs isolation: \"worktree\" (it writes in its own checkout; \"shared\" or no value lets it write in the "
                 "coordinator's tree).")


def t3_spawn_verdict(tool, inp):
    """[(pattern id, message)] for the T3 spawn tools: the brief checks of an Agent spawn. The title is free text in T3, so no title check; the count of
    live children is the child limit's. delegate_task (TK-1120, the default child): the brief's first line `Child: <role>` names the role (as the
    Agent's subagent_type does), the effort rule reads `target.options.effort`, an executor of Type edit / run needs `isolation: "worktree"`."""
    out = []
    delegate = tool.rsplit("__", 1)[-1] == "delegate_task"
    for prompt, impl in SC.t3_jobs(tool, inp) if SC else []:
        if not isinstance(prompt, str) or not prompt.strip():
            continue  # an idle thread has no brief
        role = SC.brief_child(prompt) if delegate else None
        if delegate and not role:
            out.append(("spawn-child", CHILD_MSG))
        kind = role or ("executor" if impl or SC.EXECUTOR_BRIEF.search(prompt) else "other")
        out += spawn_brief_verdict(kind, prompt)
        if delegate and kind == "executor":
            target = inp.get("target") if isinstance(inp.get("target"), dict) else {}
            opts = target.get("options") if isinstance(target.get("options"), dict) else {}
            out += spawn_effort_verdict(opts.get("effort"), prompt, delegate=True)
            if SC.brief_type(prompt) in ("edit", "run") and inp.get("isolation") != "worktree":
                out.append(("spawn-isolation", ISOLATION_MSG))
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
    """[(pattern id, message)] - why a shell command is refused; [] - passes. Force-push of the default branch (`origin/HEAD`, else master / main;
    FORCE_PUSH_ANY: of any branch), then the project's SHELL_EXT checks."""
    out = []
    if SC and "push" in cmd:
        for sg in SC.split_segments(SC.strip_heredocs(cmd)):
            if SC.verb(sg) != "git":
                continue
            sub, rest = SC.git_sub(SC.unquote_words(sg))
            if sub == "push" and SC.FORCE_PUSH.search(" " + rest) and (FORCE_PUSH_ANY or SC.pushes_default_branch(rest, cwd)):
                out.append(("force-push", "No force-push%s (also no +refspec, --force-with-lease, --mirror, deleting it). "
                                          "Merge or add a commit; a rejected push = fetch, merge, push." % ("" if FORCE_PUSH_ANY else " of the default branch")))
    for fn in SHELL_EXT:
        out += fn(cmd, cwd)
    return out


FORM_IDS = ("length", "event-status", "first-line")  # the «form of an answer» rules: waived for a closing after a substantial answer sent through the tool
SUBSTANTIAL = 40  # a message of at least this many characters, which passed the full reply checks, is the answer of the turn


SHOWN_NOTE = "Текст уже показан владельцу — не повторяй его; допиши одной короткой строкой только это:"  # TK-1098: prefix of every Stop refusal of shown text
SHOWN_COUNT = ("time-label", "time-range")  # TK-1098: ids that are only counted when the text is already shown (Stop); the PreToolUse check on send_to_user still refuses them


def reply_checks(d, text, path, last_user, owner, event, hard_length=False, reply=None, form=True, quiet=False, shown=False):
    """The text checks of a coordinator reply: ONE list for the Stop hook (the reply already shown) and for the PreToolUse hook on send_to_user (before it is
    shown). [(pattern id, message)], empty messages dropped. hard_length: the length counts as a block (Stop only logs it: a block there duplicates the answer).
    reply: the whole reply of the turn (the messages sent through the tool + the closing): the escapes («Подробно по запросу:», «Owner decision:», «Итог:») are read
    there, the content rules run on `text`. form=False: the form rules (FORM_IDS) are waived. quiet: no soft log lines. shown: the owner has already seen `text`
    (Stop): the SHOWN_COUNT rules are counted in the block log, never returned (a refusal of shown text only makes a duplicate, В-317)."""
    checks = []
    if form and length_verdict(text, event, reply) and not ASK_DETAIL.search(owner):
        if hard_length:
            checks.append(("length", length_verdict(text, event, reply)))
        elif not quiet:
            log_block(d, ["length"], "soft", text)
    if form and not quiet and status_verdict(text, last_user, path, reply):  # a turn that only answers an event: «Итог:» is no longer demanded (owner 14.12: «Что ты 5 раз написал итог это так и надо?»), counted
        log_block(d, ["event-status"], "count", text)
    checks += [("go-question", go_verdict(text, reply)), ("agree-opener", agree_verdict(text)),
               ("promise", SC.promise_verdict(text) if SC else None)]
    lx = lexicon()
    if lx:  # the rows of the user-level CLAUDE.md: «first line», no «вы сказали» without his words, no «тупик / winner», no «критик говорит», no /clear
        try:
            hits = lx.coordinator_checks(text, None if event else owner, all_owner_texts(path) if lx.SAID.search(text) else None, rent=RENT)
            soft = [i for i, _ in hits if i in lx.SOFT]
            if soft and not quiet:  # replayed false positives: counted in the block log only, nothing is injected (a reminder is a text rule)
                log_block(d, soft, "soft", text)
            if shown:
                counted = [i for i, _ in hits if i in SHOWN_COUNT]
                if counted and not quiet:
                    log_block(d, counted, "count", text)
                hits = [h for h in hits if h[0] not in SHOWN_COUNT]
            checks += [(i, m) for i, m in hits if i not in lx.SOFT]
        except Exception:
            pass
    for fn in STYLE_EXT:
        checks += fn(text, event)
    return [c for c in checks if c[1] and (form or c[0] not in FORM_IDS)]


def turn_reply(d, text, path):
    """(the reply of this turn as ONE text, the messages delivered through send_to_user): what the owner got, in order, the closing text last.
    Every rule that looks for an escape or a marker line reads this, so nothing is said twice."""
    sent = []
    if SC:
        try:
            sent = SC.turn_sent(path)
        except Exception:
            pass
    return "\n".join(sent + [text or ""]).strip(), sent


PROBE_FILE = "send-to-user-probe.json"


def probe_send(d):
    """The first send_to_user call leaves one JSON record next to the block log (the payload shape: keys, types, the start of the message), once:
    the live proof that the matcher routes the tool here and what `tool_input` holds."""
    path = block_log()
    if path.lower() == "off":
        return
    probe = os.path.join(os.path.dirname(path), PROBE_FILE)
    try:
        if os.path.exists(probe):
            return
        inp = d.get("tool_input")
        rec = {"t": stamp(), "tool_name": d.get("tool_name"), "event": d.get("hook_event_name"), "payload_keys": sorted(d),
               "input_type": type(inp).__name__, "input_keys": sorted(inp) if isinstance(inp, dict) else None,
               "input_types": {k: type(v).__name__ for k, v in inp.items()} if isinstance(inp, dict) else None,
               "message_start": (SC.message_text(inp) or "")[:80], "has_agent_id": bool(d.get("agent_id"))}
        os.makedirs(os.path.dirname(probe), exist_ok=True)
        with open(probe, "w", encoding="utf-8") as f:
            f.write(json.dumps(rec, ensure_ascii=False) + "\n")
    except Exception:
        pass


def send_verdict(d):
    """PreToolUse on send_to_user (the coordinator only): the Stop hook's reply checks on `message`, before the owner sees it. A subagent / a delegated
    child's call and a payload without a text pass."""
    probe_send(d)
    if d.get("agent_id") or not SC:
        return []
    text = SC.message_text(d.get("tool_input"))
    path = d.get("transcript_path")
    if not text or not text.strip() or not path or not os.path.exists(path):
        return []
    try:
        last_user = last_user_text(path)
        if delegated_child_reply(path, last_user):
            return []
        event = bool(AGENT_EVENT.search(last_user))
        return reply_checks(d, text, path, last_user, last_owner_text(path), event, hard_length=True)
    except Exception:
        return []


def pretool_verdict(d):
    tool, inp = d.get("tool_name") or "", d.get("tool_input") or {}
    if not isinstance(inp, dict):
        return []
    hits = []
    if tool in SHELL_TOOLS:
        hits += ([("long-foreground", SC.FG_MSG)] if SC and SC.long_foreground(d) else []) + shell_verdict(inp.get("command") or "", d.get("cwd") or os.environ.get("CLAUDE_PROJECT_DIR") or os.getcwd())
    elif tool in SPAWN_TOOLS:
        hits += [("child-spawn", CHILD_SPAWN_MSG)] if delegate_role(d) else spawn_verdict(inp, d)
    elif tool.startswith("mcp__claude-artifacts__"):
        hits += artifact_verdict(d)
    elif SC and tool.startswith("mcp__t3-code__") and tool.rsplit("__", 1)[-1] in SC.T3_SPAWN:
        # a subagent's payload carries agent_id (a coordinator started with --agent only has agent_type)
        hits += [("child-spawn", CHILD_SPAWN_MSG)] if d.get("agent_id") or delegate_role(d) else t3_spawn_verdict(tool, inp)
    elif SC and tool == SC.SEND_TOOL:
        hits += send_verdict(d)
    return hits + [h for fn in PRETOOL_EXT for h in fn(d)]


def limiter():
    return helper("child_limit")


def lexicon():
    return helper("owner_lexicon")


def load_check():
    return helper("load_check")


def delegated_session(d):
    """A session BORN from another agent's message (a delegated T3 child): the load check never reaches it."""
    path = d.get("transcript_path")
    return bool(path and os.path.exists(path) and FROM_AGENT.search(first_user_text(path) or ""))


def load_line(d, end):
    """The load line (a spawn that passed the gates: end False; the end of a child: end True) or None: no `.claude/workflow-load-host`, the check off, a child's own call, any failure.
    The measure is ONE ssh call with a hard timeout (load_check.py); it never blocks. At the end of a child the line waits for the coordinator's next event (on_prompt / on_posttool)."""
    lc = load_check()
    sid = d.get("session_id")
    if not lc or not sid or (not end and d.get("agent_id")):
        return None
    try:
        cfg = lc.read_cfg(_project_dirs(d))
        if not cfg or delegated_session(d):
            return None
        live = lambda: lc.live_count(limiter(), sid, d.get("agent_id") if end else None)
        return lc.at_child_end(sid, cfg, live) if end else lc.at_spawn(sid, cfg, live)
    except Exception:
        return None


def stamp():
    """Local time with its zone («2026-12-13T21:05:09+04:00»)."""
    import datetime
    return datetime.datetime.now().astimezone().isoformat(timespec="seconds")


def block_log():
    """The block log path, read at call time (a test or a wrapper sets the env var later); «off» = no log."""
    return os.environ.get(LOG_ENV) or os.path.join(os.path.expanduser("~"), ".claude", LOG_NAME)


REAL_SESSION = re.compile(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}", re.I)  # a Claude Code session id
TEXT_MAX = 2000  # the refused text kept next to the hook id
_SECRET_NAME = r"[\w.-]*(?:KEY|SECRET|TOKEN|PASSWORD|PASSWD|AUTH)[\w.-]*"
_SECRET_VALUE = r"""(?:"[^"]*(?:"|$)|'[^']*(?:'|$)|\S+)"""
MASKS = [  # (pattern, replacement): the refused text is logged, a secret in it never (project rule: secrets are named, never printed)
    (re.compile(r"(authorization\s*[:=]\s*)[^\s\"'\r\n]+(?:[ \t]+[^\s\"'\r\n]+)?", re.I), r"\1***"),  # Authorization: Bearer abc / Basic abc
    (re.compile(r"(\bx-[\w-]*(?:key|secret|token|auth|password|passwd)[\w-]*\s*:\s*)[^\s\"'\r\n]+", re.I), r"\1***"),  # -H "X-Api-Key: abc"
    (re.compile(r"(\bbearer\s+)[\w.~+/=-]+", re.I), r"\1***"),
    (re.compile(r"(\b" + _SECRET_NAME + r"=)" + _SECRET_VALUE, re.I), r"\1***"),  # NAME=value and --name=value
    (re.compile(r"(--" + _SECRET_NAME + r"[ \t]+)(?!-)" + _SECRET_VALUE, re.I), r"\1***"),  # --name value
    (re.compile(r"(\b[a-z][a-z0-9+.-]*://[^\s:/@\"']+):[^\s/@\"']+@", re.I), r"\1:***@"),  # scheme://user:pass@host
]


def mask_secrets(text):
    """`text` with the value of a secret assignment / flag / header / URL password replaced by «***»; the rest stays readable."""
    for rx, rep in MASKS:
        text = rx.sub(rep, text)
    return text


# TK-1092 v2: the text of a refused shell command is kept only when it carries no word that can stand next to a secret. A list of secret FORMS (six more patterns in v1) lost to the verifier's
# probes: PowerShell assignments, `-Headers`, `setx`, a bare `NAME=value`. The word list is the other way round: a doubt stores the program heads only, as TK-1074 did.
# TK-1092 v3: the verifier's mask2.py found 13 option names with no secret-like word (`--pw`, `--psk`, `--api`, `--login`, `--private`, `--mnemonic`, `--seed`, `--sig`, `--hmac`, `-k`, `-d`,
# an `echo v | base64` inside `ssh`): they join the list. A SHAPE rule («no option that may carry a value») was measured and NOT chosen: 4 of 13 plain rows (`git push --force origin master`,
# `git branch -f master x`, `git log --format=%H`, a `grep -n`) read as «option + value», so it would erase the rows this log exists for. The list stays a list: an option name it has not met leaks.
SECRET_ISH = re.compile(
    r"key|secret|token|pass|auth|bearer|cred|sign|cookie|pwd|header|env:|setx|securestring|environment"               # a name or a verb of a secret
    r"|base64|mnemonic|seed|hmac|psk|private|login"                                                          # names of secret material (v3)
    r"|<<|@['\"]"                                                                                          # a heredoc / here-string / `<<<` body is free text
    r"|://[^\s/@]*@"                                                                                       # scheme://user[:pass]@host (a token as the user name too)
    r"|(?<![\w-])--(?:pw|api|user|sig|data|body|form|otp|totp|jwt|oauth|salt|nonce|wallet|phrase|recovery|pin)\b"  # long options that carry a value of that kind (v3)
    r"|(?<![\w-])-[putdk]|(?<![\w-])(?-i:-[HF])"                                                         # -p / -u / -t / -d / -k (a value may be attached: -pSECRET), curl -H / -F
    r"|\b(?:echo|printf)\b[^|;&\n]*\||\bssh\b"                                                            # a word piped on, a remote command in quotes (v3)
    r"|(?<![\w-])[A-Za-z_][\w.]*\s*=",                                                                   # NAME=value, NAME = value, $k = 'v' (a long option --x=y has no such word)
    re.I)


def shell_text(cmd):
    """The command of a refused shell call as the block log keeps it: the whole text (TK-1074 `MASKS` as a second layer, `TEXT_MAX`) when `SECRET_ISH` finds nothing in it, else ""
    (the row then carries `shell.heads` / `len` / `tool_use_id` only). The guarded file name `land-token` is a name, not a secret: it is left out of the scan (not when `=` follows: `LAND_TOKEN=v`).
    NOT closed: a secret typed as a bare word that is not piped (`echo v > f`) and an option name the list has not met; the same text stands in the transcript (kb/task/TK-1092.md)."""
    if not isinstance(cmd, str) or SECRET_ISH.search(re.sub(r"land[-_]token(?!\w*\s*=)", "", cmd, flags=re.I)):
        return ""
    return mask_secrets(cmd)


def judged_text(d):
    """(kind, text) the PreToolUse hook judged: «shell» = the command of a shell call, «prose» = the message of a send_to_user call, the brief of a spawn.
    Never the environment."""
    inp = d.get("tool_input")
    if not isinstance(inp, dict):
        return "prose", ""
    if (d.get("tool_name") or "") in SHELL_TOOLS and isinstance(inp.get("command"), str):
        return "shell", inp["command"]
    t = SC.message_text(inp) if SC else None
    if t is None:
        for k in ("command", "prompt", "task", "brief", "message"):
            if isinstance(inp.get(k), str):
                return ("shell" if k == "command" else "prose"), inp[k]
    return "prose", t or ""


SUBCOMMAND_TOOLS = {"git", "ssh", "systemctl", "docker", "gh", "cargo", "npm", "pip", "kubectl", "journalctl", "loginctl"}
_HEAD, _SUB = re.compile(r"[A-Za-z][\w.+-]{0,40}"), re.compile(r"[a-z][a-z0-9-]{0,24}")
SHELL_SEGMENTS_MAX = 30


def cut_open_heredoc(cmd):
    """The command up to the end of the line that opens a heredoc / here-string with no closing line: its body is free text (it may hold a secret) and
    is no program, so it is never read as segments."""
    for m in re.finditer(r"<<(?!<)-?\s*(['\"]?)(\w+)\1|@(['\"])[ \t]*(?=\n)", cmd):
        word, quote = m.group(2), m.group(3)
        closed = re.search(r"\n[ \t]*" + re.escape(word) + r"[ \t]*(?=\n|$)", cmd[m.end():]) if word else cmd.find("\n" + quote + "@", m.end()) >= 0
        if not closed:
            nxt = cmd.find("\n", m.end())
            return cmd if nxt < 0 else cmd[:nxt]
    return cmd


def shell_shape(cmd):
    """What a log row may say about a refused shell command: {heads: [«program» or «program sub» of each segment], len}. No argument value, no quoted
    string, no assignment (a secret can stand in any of them: a list of secret forms always loses one, so the class is closed instead): a refused
    command is found by its session id, time and tool_use_id in the transcript."""
    heads = []
    try:
        for seg in SC.split_segments(SC.strip_heredocs(cut_open_heredoc(cmd)))[:SHELL_SEGMENTS_MAX]:
            toks = seg.split()
            k = 0
            while k < len(toks) and (toks[k].lower() in SC.WRAPPERS or re.match(r"[\w.-]+=", toks[k])):  # sudo / time ... and NAME=value
                k += 1
            head = os.path.basename(toks[k].replace("\\", "/")) if k < len(toks) else ""
            if not _HEAD.fullmatch(head):
                heads.append("?")  # $env:K = 'v', "quoted", (subshell) ...: said as unknown, never copied
                continue
            sub = ""
            if head.lower() in SUBCOMMAND_TOOLS:
                if head.lower() == "git":
                    cand = SC.git_sub(" ".join(toks[k:]))[0]
                else:
                    cand = toks[k + 1] if k + 1 < len(toks) else ""
                sub = cand if _SUB.fullmatch(cand) else ""
            heads.append((head + " " + sub).strip())
    except Exception:
        heads = ["?"]
    return {"heads": heads, "len": len(cmd)}


def log_block(d, hits, mode="hard", text=None):
    """One JSON line per block: the base of a count of how often each rule fires and whether it was right: `text` = what the hook judged (the reply, the
    report, the brief; the payload text only, cut to TEXT_MAX, masked as a second layer; a shell command is stored as `shell_text` (the whole text, or nothing when a secret-ish word stands in it) beside its program heads). mode «soft» / «count» = counted, nothing returned («count»: a report-form check moved from block to count, В-314). The default (live) log takes
    only a real session id: a test or a hand probe with a made-up id writes nothing there (an explicit WORKFLOW_HOOK_LOG path takes every row)."""
    path = block_log()
    if path.lower() == "off":
        return
    if not os.environ.get(LOG_ENV) and not REAL_SESSION.fullmatch(str(d.get("session_id") or "")):
        return
    try:
        shell = None
        if text is None:
            kind, text = judged_text(d)
            if kind == "shell":  # TK-1092 v2: the command text stays unless a secret-ish word stands in it (`shell_text`); heads, length and the pointer to the transcript stay always
                shell = dict(shell_shape(text), tool_use_id=d.get("tool_use_id"), tool=d.get("tool_name"))
                text = shell_text(text)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "a", encoding="utf-8") as f:
            for pid in hits:
                row = {"t": stamp(), "event": d.get("hook_event_name"), "hook": pid, "session": d.get("session_id"), "mode": mode,
                       "text": mask_secrets(text or "")[:TEXT_MAX]}
                if shell:
                    row["shell"] = shell
                f.write(json.dumps(row, ensure_ascii=False) + "\n")
    except Exception:
        pass


# ---------- a delegated child session (TK-1120) ----------
# `mcp__t3-code__delegate_task` is the default child: it survives the coordinator's /clear (a native Agent child dies with it). Its session is a full
# Claude Code session of the project (loads the rules, runs UserPromptSubmit / Stop / PreToolUse as ANY session) and its payloads carry NO `agent_id`, so
# the hooks cannot tell it from the coordinator. The brief's first line `Child: <role>` does (SC.prompt_child): the first prompt of the session names the
# role, `delegate_role` records it once (a JSON file per session) and every later hook call of the session reads it.
DELEGATE_STATE_ENV = "WORKFLOW_DELEGATE_STATE"  # a directory: one `<session_id>.json` per delegated child session (tests point it at a temp dir)
DELEGATE_KEEP_DAYS = 7
CHILD_SPAWN_MSG = "Children do not spawn children - only the coordinator does."
# A delegated child's Stop fires at EVERY end of its turn, also when it only waits for background work (a native subagent's SubagentStop fires once, at its end):
# a message with this line is no final report - nothing is checked (the refusal names the line).
WAITING = re.compile(r"(?im)^[\s>*_-]*Waiting[\s*_]*:[\s*_]*\S")
WAITING_HINT = "If this turn only waits for background work (not the final report), end it with one line «Waiting: <what>»."


def delegate_state_path(sid):
    base = os.environ.get(DELEGATE_STATE_ENV) or os.path.join(os.path.expanduser("~"), ".claude", "delegate-children")
    return os.path.join(base, re.sub(r"[^\w.-]", "_", str(sid)) + ".json")


def delegate_remember(path, sid, role):
    """The record of a delegated child session {session, role, t}; files older than DELEGATE_KEEP_DAYS leave with it (the rare path). Never raises."""
    try:
        import time
        now = time.time()
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8") as f:
            json.dump({"session": sid, "role": role, "t": now}, f)
        with os.scandir(os.path.dirname(path)) as it:
            for e in list(it):
                if e.name.endswith(".json") and now - e.stat().st_mtime > DELEGATE_KEEP_DAYS * 86400:
                    os.remove(e.path)
    except Exception:
        pass


def delegate_role(d, verify=False):
    """The role of a delegated child session (SC.CHILD_ROLES) or None (the coordinator, a native subagent, a T3 thread without a `Child:` line). The record
    of the session first; none -> the session's first prompt: the transcript head when the transcript file exists, the prompt of this very event only while
    the file does not exist yet (the first UserPromptSubmit): a `[T3 Code: the agent in T3 thread …]` message with a `Child: <role>` line near its top is
    recorded and answered. verify=True (the Stop of a child: the role selects the checks and a verifier's LAND row): the record is NOT trusted alone - the role is
    re-derived from the transcript head and must be the same, else the answer is the transcript's (a forged or stale record gives a coordinator no child role and no
    LAND row). The record file is writable by the session itself (the land gate refuses the commands that name it, a text rule) and so is the transcript
    (not guarded): this check raises the bar, it is no proof. Never raises (a failure = None = the coordinator rules)."""
    sid = d.get("session_id")
    if not sid or d.get("agent_id") or not SC:
        return None
    try:
        path = delegate_state_path(sid)
        rec = None
        try:
            with open(path, encoding="utf-8") as f:
                rec = (json.load(f) or {}).get("role")
            if rec not in CHILD_AGENTS:
                rec = None
        except (OSError, ValueError, AttributeError):
            pass
        if rec and not verify:
            return rec
        tp = d.get("transcript_path")
        first = (first_user_text(tp) or "") if tp and os.path.exists(tp) else (d.get("prompt") or "")
        role = SC.prompt_child(first) if FROM_AGENT.search(first) else None
        if role in CHILD_AGENTS:
            if role != rec:
                delegate_remember(path, sid, role)
            return role
    except Exception:
        pass
    return None


def subagent_records(d):
    """The records a child's end writes: a verifier's `LAND <branch> <sha>` line becomes a hook-owned record (the land gate's function), then the project's
    SUBAGENT_EXT. ONE place for the native SubagentStop and the Stop of a delegated child (TK-1120): the payload `d` carries agent_type + the text."""
    lg = helper("land_gate")
    if lg:
        lg.record_verdict(d)
    for fn in SUBAGENT_EXT:
        fn(d)


def delegate_stop(d, role, text, path, active):
    """Stop of a delegated child session (TK-1120): its last message is the final report to the coordinator, so the report rules of SubagentStop apply
    (child_counts counted, child_checks returned: English, every brief item accounted for, the record lines of a verifier / critic) and a verifier's
    `LAND <branch> <sha>` is recorded by the same function. The coordinator's rules (owner-reply length and opener, go-question, idle-server line, owner order,
    relay, idle verifier) are not run. The caller sends here only a reply to a message an AGENT sent: when the OWNER types into the child's thread, the reply is an
    answer to him and keeps the owner rules (as for any delegated session)."""
    dd = dict(d, agent_type=role, agent_transcript_path=path, last_assistant_message=text or "")
    waiting = bool(text and WAITING.search(text))  # an interim turn: no verdict is written, no report shape is asked; the language / dead-end words still are
    if not waiting:
        try:
            if role == "verifier":
                dd["run_assistant_text"] = run_text(path)  # a LAND line may stand in an earlier message of the run than the last (TK-1057)
            subagent_records(dd)
        except Exception:
            pass
    if active or not text:
        return None
    if waiting:
        hits = child_checks(dd, text, final=False)
        if hits:
            log_block(d, [h[0] for h in hits], text=text)
            return {"decision": "block", "reason": "\n".join(h[1] for h in hits)}
        return None
    counted = child_counts(dd, text)
    if counted:
        log_block(d, [h[0] for h in counted], "count", text)
    hits = child_checks(dd, text)
    if hits:
        log_block(d, [h[0] for h in hits], text=text)
        return {"decision": "block", "reason": "\n".join([h[1] for h in hits] + [WAITING_HINT])}
    return None


# ---------- handlers ----------

def is_child_prompt(d):
    """A child session: a payload with agent_id (whether UserPromptSubmit ever carries it is unconfirmed; PreToolUse does), or a delegated T3 child, whose
    FIRST prompt starts «[T3 Code: the agent in T3 thread» (FROM_AGENT, as in delegated_child_reply). Not the «Delegated task … [completed]» notice: that is what
    the COORDINATOR receives when a child ends. Its limit is CTX_LIMIT_CHILD."""
    if d.get("agent_id"):
        return True
    path = d.get("transcript_path")
    first = first_user_text(path) if path and os.path.exists(path) else ""
    return bool(FROM_AGENT.search(first or d.get("prompt") or ""))


def on_prompt(d):
    ctx = []
    delegate_role(d)  # TK-1120: the first prompt of a delegated child (a `Child: <role>` line) is recorded here, once; later hooks of the session read the record
    path = d.get("transcript_path")
    if path and os.path.exists(path):
        n = context_tokens(path)
        child = is_child_prompt(d)
        limit = CTX_LIMIT_CHILD if child else CTX_LIMIT
        if n >= limit and child:
            ctx.append(f"Context {n // 1000}k ≥ {limit // 1000}k tokens. Write the handoff (state, running work with ids, open items, next step) to "
                       f"{HANDOFF_TO}, then KEEP WORKING the plan (running tasks, next steps, the queue); only work outside the plan waits. "
                       f"Never ask the owner for /clear.{HANDOFF_NOTE}")
        elif n >= limit:  # the main chat (В-327): a short handoff, then the owner clears (cheaper than a compact; the auto-compact stays the fallback when he is away)
            ctx.append(f"Context {n // 1000}k ≥ {limit // 1000}k tokens. Write the SHORT handoff (state, running work with ids, open items, next step) to "
                       f"{HANDOFF_TO}: REPLACE the file, never append, at most {HANDOFF_MAX // 1024} KB (~5k tokens); older blocks go to .claude/handoff-archive/. "
                       f"Launch what the plan needs first, then end the turn with ONE line to the owner: «{CLEAR_LINE}».{HANDOFF_NOTE}")
    prompt = d.get("prompt") or ""
    if limiter() and (AGENT_EVENT.search(prompt) or prompt.lstrip().startswith("Delegated task ")):  # the latter: a delegate_task child's end
        limiter().on_notification(d.get("session_id"), prompt)
    if limiter():  # the owner's new input must reach the running children (В-310)
        relay = limiter().owner_prompt(d)
        if relay:
            ctx.append(relay)
    lc = load_check()
    if lc and not d.get("agent_id"):  # the load line of a child that ended (a task notification starts the coordinator's turn)
        try:
            line = lc.take_pending(d.get("session_id"))
            if line:
                ctx.append(line)
        except Exception:
            pass
    for fn in PROMPT_EXT:
        fn(d)
    if ctx:
        return {"hookSpecificOutput": {"hookEventName": "UserPromptSubmit", "additionalContext": "\n".join(ctx)}}
    return None


CTX_STATE_ENV = "WORKFLOW_CTX_STATE"  # a directory: one empty file per child agent_id that already got the context note (tests point it at a temp dir)


def child_transcript(d):
    """The transcript of a native subagent (payload with agent_id): `agent_transcript_path` when the payload has it, else
    <dir of transcript_path>/<session>/subagents/agent-<agent_id>.jsonl (the layout of Claude Code). None when neither exists: the coordinator's own
    transcript is never used for a child (it would give the coordinator's count)."""
    aid = d.get("agent_id")
    if not aid:
        return None
    cands = [d.get("agent_transcript_path")]
    tp = d.get("transcript_path")
    if tp:
        cands.append(os.path.join(os.path.splitext(tp)[0], "subagents", "agent-%s.jsonl" % aid))
    return next((c for c in cands if c and os.path.exists(c)), None)


def child_context_note(d):
    """PreToolUse of a native subagent (a payload with agent_id; it never gets UserPromptSubmit, so on_prompt cannot see it): once per agent_id, when
    its own context reaches CTX_LIMIT_CHILD, a line telling it to commit, save its state and «Next» into its card and end with the context report. None
    below the limit, on a second call (the state file is checked BEFORE the transcript is read), without agent_id or without a readable transcript.
    Never raises."""
    try:
        aid = d.get("agent_id")
        if not aid:
            return None
        base = os.environ.get(CTX_STATE_ENV) or os.path.join(os.path.expanduser("~"), ".claude", "ctx-child-fired")
        mark = os.path.join(base, re.sub(r"[^\w.-]", "_", str(aid)))
        if os.path.exists(mark):
            return None  # already told: once per child, not on every tool call
        path = child_transcript(d)
        if not path:
            return None
        n = context_tokens(path)
        if n < CTX_LIMIT_CHILD:
            return None
        os.makedirs(base, exist_ok=True)
        try:
            os.close(os.open(mark, os.O_CREAT | os.O_EXCL | os.O_WRONLY))
        except FileExistsError:
            return None
        k = CTX_LIMIT_CHILD // 1000
        return (f"Context {n // 1000}k ≥ {k}k tokens. Stop new work now: commit what is done, write your state and «Next» (what is left, the exact next step) "
                f"into your kb card `kb/task/TK-NNN.md`, then end with the final report. Its open items say «not done: context {k}k, resume from card»; "
                f"the coordinator then starts a fresh child from the card. Do not continue the task in this context.")
    except Exception:
        return None


HANDOFF_FILE = re.compile(r"(?:^|[/\\])\.claude[/\\]handoff\.md$")


def handoff_size_note(d):
    """PreToolUse on Write / Edit / MultiEdit of `.claude/handoff.md` (В-327; a PostToolUse hook would start Python after every Write / Edit, this one only on a
    call that names the file): a note when the file would pass HANDOFF_MAX after the call. Write: the new content; Edit: the file size plus the change.
    None otherwise. Never raises."""
    try:
        tool, inp = d.get("tool_name") or "", d.get("tool_input") or {}
        path = inp.get("file_path") or ""
        if tool not in ("Write", "Edit", "MultiEdit") or not HANDOFF_FILE.search(path.replace("\\", "/").replace("//", "/")):
            return None
        enc = lambda x: len((x or "").encode("utf-8"))
        if tool == "Write":
            size = enc(inp.get("content"))
        else:
            full = path if os.path.isabs(path) else os.path.join(d.get("cwd") or os.getcwd(), path)
            size = os.path.getsize(full) if os.path.exists(full) else 0
            for e in (inp.get("edits") or [inp] if tool == "MultiEdit" else [inp]):
                size += enc(e.get("new_string")) - enc(e.get("old_string"))
        if size <= HANDOFF_MAX:
            return None
        return (f"The handoff file would be {size // 1024} KB > {HANDOFF_MAX // 1024} KB (~5k tokens). It is REPLACED, never appended: move the old blocks to "
                f".claude/handoff-archive/ and keep only the state, running work with ids, open items and the next step.")
    except Exception:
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
        hits = [(limiter().BUSY_ID if why == limiter().BUSY_LINE else "child-limit", why)] if why else []
    if not hits:
        ctx = load_line(d, False) if limiter() and tool in limiter().SPAWN_NAMES else None  # (a) a child is being spawned: the load line, the idle flag is answered
        note = child_context_note(d) or handoff_size_note(d)  # a native subagent over CTX_LIMIT_CHILD (once) / a handoff file over HANDOFF_MAX
        if note:
            ctx = (ctx + "\n" + note) if ctx else note
        return {"hookSpecificOutput": {"hookEventName": "PreToolUse", "additionalContext": ctx}} if ctx else None
    log_block(d, [h[0] for h in hits])
    return {"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "deny",
                                   "permissionDecisionReason": "\n".join(h[1] for h in hits)}}


BLIND_ID = "plain-reply-blind"  # block-log pattern id: a coordinator turn over the closing limit where the transcript head has no tool list (TK-1081)
BLIND_DAYS = 3


def blind_lines(days=BLIND_DAYS):
    """SessionStart: one line when `plain-reply-blind` rows stand in the block log for the last `days` days (the check could not see send_to_user on those
    turns: the transcript format may have changed); nothing when there are none. Never raises."""
    try:
        import datetime
        path = block_log()
        if path.lower() == "off" or not os.path.exists(path):
            return []
        cut = datetime.datetime.now().astimezone() - datetime.timedelta(days=days)
        n = 0
        with open(path, encoding="utf-8", errors="ignore") as f:
            for ln in f:
                if BLIND_ID not in ln:
                    continue
                try:
                    r = json.loads(ln)
                    t = datetime.datetime.fromisoformat(r["t"])
                except (ValueError, KeyError, TypeError):
                    continue
                if r.get("hook") == BLIND_ID and (t if t.tzinfo else t.astimezone()) >= cut:
                    n += 1
        if not n:
            return []
        return [f"BLIND SPOT: the plain-reply check could not see the send_to_user tool list in the transcript head on {n} turn(s) in the last {days} days "
                f"({BLIND_ID} rows in {os.path.basename(path)}): the transcript format may have changed; see shared_checks.send_tool_state, kb/task/TK-1081.md"]
    except Exception:
        return []


def on_session_start(d):
    """SessionStart (startup / resume / compact / clear): the coordinator's state from git, the land records and the project's own section; never blocks."""
    ss = helper("session_state")
    if not ss:
        return None
    try:
        records = LAND_RECORDS() if callable(LAND_RECORDS) else LAND_RECORDS
    except Exception as e:
        ss.log_error(f"records: {type(e).__name__}: {e}")
        records = None
    return ss.session_start(d, records, lambda root: blind_lines() + [ln for fn in SESSION_EXT for ln in fn(root)])


def on_posttool(d):
    if limiter():
        limiter().on_post(d)
    lc = load_check()
    if lc and not d.get("agent_id"):  # the load line of a child that ended (SubagentStop cannot carry context): the next event of the coordinator delivers it
        try:
            line = lc.take_pending(d.get("session_id"))
            if line:
                return {"hookSpecificOutput": {"hookEventName": "PostToolUse", "additionalContext": line}}
        except Exception:
            pass
    return None


def on_posttool_failure(d):
    """A failed or refused spawn call leaves no child: its slot is freed (child_limit.on_post_failure)."""
    if limiter():
        limiter().on_post_failure(d)
    return None


# owner 13.12: a reply to a child's event reaches the owner only with a measured result (a number with a unit).
def on_stop(d):
    path = d.get("transcript_path")
    if limiter():
        limiter().on_stop(d.get("session_id"))
    if not path or not os.path.exists(path):
        return None
    text = d.get("last_assistant_message")
    if not isinstance(text, str):
        text = last_text(path)
    active = bool(d.get("stop_hook_active"))  # the retry after our block: never block twice (the project's checks still run: they clear a satisfied state)
    role = delegate_role(d, verify=True)  # the record is re-checked against the transcript head: the role selects the checks and a verifier's LAND row
    if role and FROM_AGENT.search(last_user_text(path, NOT_AGENT_TURN)):  # a delegated child (`Child: <role>` brief, TK-1120) answering an agent: the report rules, never the coordinator's; a notification, a hook refusal or a nudge is not a speaker (TK-1057): the run's own start decides
        return delegate_stop(d, role, text, path, active)
    reply, sent = turn_reply(d, text, path)  # the markers («Не решение:», «Owner decision:», «Исполнителям: не касается», «Verifier later:», «Итог:») may stand in a message sent through the tool
    ext = [h for h in (fn(d, reply, not active) for fn in STOP_EXT) if h]
    if active or not text:
        if not ext or active:
            return None
        log_block(d, [pid for pid, _ in ext], text=reply)
        return {"decision": "block", "reason": "\n".join(m for _, m in ext)}

    last_user = last_user_text(path)
    if delegated_child_reply(path, last_user):
        if child_verdict(text):
            log_block(d, ["child-report"], "count", text)  # the form of a report is counted, not returned (В-314)
        why = "\n".join(m for m in [child_language(text)] + child_lexicon(text) if m) or None
        if why:
            log_block(d, ["child-language" if child_language(text) else "child-lexicon"], text=text)
            return {"decision": "block", "reason": why}
        return None
    event = bool(AGENT_EVENT.search(last_user))
    owner = last_owner_text(path)
    # the answer already went through send_to_user (each message was checked there, before the owner saw it): the closing text is still checked by the
    # content rules; the form rules (first line, length, «Итог:») are waived when a substantial message was delivered and the closing is one short line
    short = len(text.strip().splitlines()) <= 1 and len(text.strip()) <= CLOSING_MAX
    form = not (short and any(len(m.strip()) >= SUBSTANTIAL and not reply_checks(d, m, path, last_user, owner, event, hard_length=True, quiet=True) for m in sent))
    relay = None
    if limiter():  # the owner's prompt arrived while children ran: SendMessage to them or «Исполнителям: не касается — …»
        try:
            relay = limiter().relay_verdict(d.get("session_id"), None if event or not SC else SC.turn_calls(path), reply)
        except Exception:
            pass
    if SC and not short and not d.get("agent_id"):  # a closing over one line while send_to_user exists (TK-1081, В-317: counted, never refused); a delegated child reports to its sender, not to the owner
        try:
            if not FROM_AGENT.search(first_user_text(path)):
                plain, blind = SC.plain_reply_check(path, text, sent, CLOSING_MAX)
                if plain:  # В-317 (owner 14.12): plain text is allowed again; every refusal of shown text is a duplicate in his chat. One count row per long plain reply, no refusal
                    log_block(d, ["plain-reply"], "count", text)
                if blind:  # the transcript head names no tool list at all: the check cannot see the tool. Counted, one row per turn, never silent (SessionStart names it)
                    log_block(d, [BLIND_ID], "count", text)
        except Exception:
            pass
    idle = None
    if load_check() and not d.get("agent_id"):  # a child ended while the machine had room: the next link or «Простой: <причина>»; once, children never see it (their reports returned above)
        try:
            idle = load_check().stop_verdict(d.get("session_id"), reply)
        except Exception:
            pass
    checks = ext + [("child-relay", relay), ("load-idle", idle)] + reply_checks(d, text, path, last_user, owner, event, reply=reply, form=form, shown=True)
    if SC:  # an executor ended with a commit (a native notification or a T3 «Delegated task»): its verifier (or a RETURN) starts in this turn
        try:
            checks.append(("idle-verifier", SC.idle_verdict(path, last_user, reply, d.get("cwd"), limiter().thread_map(d.get("session_id")) if limiter() else None)))  # a skipped verifier stays a refusal (the work would wait); the message says the text is shown
        except Exception:
            pass
    checks = [c for i, c in enumerate(checks) if c[1] and c[0] not in {x[0] for x in checks[:i] if x[1]}]  # one line per pattern id (a project's style check may repeat a base one)
    if not checks:
        return None
    why = "\n".join(msg for _, msg in checks)
    if "уже показан" not in why:  # TK-1098: the text is already in the owner's chat; the retry carries only the missing line, never the text again (no duplicate)
        why = SHOWN_NOTE + "\n" + why
    log_block(d, [pid for pid, _ in checks], text=text)
    return {"decision": "block", "reason": why}


def on_subagent_stop(d):
    subagent_records(d)  # a verifier's `LAND <branch> <sha>` line becomes a hook-owned record
    if limiter():
        limiter().on_subagent_stop(d)
    text = d.get("last_assistant_message")
    if not isinstance(text, str):
        path = d.get("agent_transcript_path")
        text = last_text(path) if path and os.path.exists(path) else ""
    if not d.get("stop_hook_active") and d.get("agent_type") in CHILD_AGENTS and text:
        counted = child_counts(d, text)
        if counted:
            log_block(d, [h[0] for h in counted], "count", text)
        hits = child_checks(d, text)
        if hits:
            log_block(d, [h[0] for h in hits], text=text)
            return {"decision": "block", "reason": "\n".join(h[1] for h in hits)}
    load_line(d, True)  # (b) the end of one link: sample the machine, keep the line for the coordinator, arm the idle flag when there is room
    return None


HANDLERS = {"UserPromptSubmit": on_prompt, "Stop": on_stop, "SubagentStop": on_subagent_stop, "PreToolUse": on_pretool, "PostToolUse": on_posttool, "PostToolUseFailure": on_posttool_failure, "SessionStart": on_session_start}


def main(raw=None, standalone=True):
    """One event: `raw` = the stdin text (read here when None). standalone=False: a project entry that is not silenced by its own hook files."""
    d = json.loads(raw if raw is not None else _RAW if _RAW is not None else sys.stdin.read())
    fn = HANDLERS.get(d.get("hook_event_name"))
    if not fn or (standalone and silent(d)):
        return
    out = fn(d)
    if out:
        sys.stdout.write(json.dumps(out))  # ASCII-escaped: no console encoding can break the Russian text


if __name__ == "__main__":
    try:
        main()
    except Exception:
        pass
