"""All project hooks in one process per event (TK-1005, В-279: tokens and latency). Replaces 8 scripts
(TK-982 and earlier): every hook was its own Python start, ~0,5 s each on Windows, 6–7 per Bash call.
TK-1006 (rules audit 11.12) adds the checks that code can do better than memory: the PreToolUse handler and the style
checks of the coordinator's Stop.

Events (`.claude/settings.json`; the command runs `python -S` — no site import, 0,45 → 0,09 s on this PC):
- UserPromptSubmit — context guard (В-280, the handoff at 265k); the child limit; no reminder text is injected (owner 13.12: a reminder is a text rule);
  an order word in the owner's message («всегда», «впредь», «запрещаю» …) → a pending order in ~/.alpha/pending-order-<session_id>.json (TK-1022).
- Stop — coordinator: message length (owner 10.12 «зачем мне это знать?», 11.12 «зачем пишешь так дохуя?»), no
  «Запускать?» for a step of the owner's own order (poteto-mode SKILL «Who decides what»), and the style checks of preferences 4 /
  5 / 29: no bps, no bare task ids, no bare UTC, no estimate ranges, no «Согласен» opener, no AUC as a percent, no
  «Простой» after an agent event. A pending order with no new / changed file under kb/decision/ and no «Не решение: …» line → blocked
  with one line (a decision said in chat must become a card; TK-1022).
- SubagentStop — our child agents (executor, verifier, critic, turbo-critic, light, reader): final report in English (a reader quotes sources), ≤ 5 lines
  (reader 15, light 3; В-164), no «dead end / winner» and no /clear, the six owner-rule lines in a verifier / critic record, every numbered item of
  the brief accounted for («N: done <SHA> | not done: <why>»).
- The owner lexicon (tools/portable-workflow/hooks/owner_lexicon.py, shared with the portable hook): /clear and commit hashes return the reply;
  first line / «ты сказал» / «тупик, winner» / «критик говорит» / rent are false-positive-prone (replay), so they are counted in the block log
  (mode «soft») and nothing is injected. Length > limit is counted the same way (a block duplicates the reply, owner 13.12).
- PreToolUse (matchers Bash, PowerShell, Agent, artifact writes) — ONE handler: the shell guard (force-push, local
  browser automation, forbidden host, Sofia owner services (В-154), pkill on srv, --store-verify, ssh+sleep polling, recursive delete of protected
  data), the spawn gate (title «role · TK-N · topic · vN», an owner quote in the brief, «Thesis:» of an executor — no thesis, no run;
  the VESSELS row is guidance and never blocks a spawn, В-282), the artifact gate (a page only on the owner's request). Blocks are logged to ~/.claude/alpha-hook-blocks.jsonl.
- PostToolUse (Agent, Task, delegate_task) + the child limit (В-302, tools/portable-workflow/hooks/child_limit.py): ≤ 4 live children, a 5th only
at ≥ 4 GB free RAM and CPU < 70 % (3 s sample), a 6th never; a child leaves on PostToolUse / SubagentStop / its task notification / expiry.
Escapes: «Подробно по запросу:» / «Detail on request:» (length), «Owner decision: …» (go-question), «Reason: …» (child),
ids and bps in `backticks` or «…» (style), «Owner words: n/a — reason» / «Row: n/a — reason» (spawn), «Owner delete: «…»»
(delete), «Owner asked: «…»» (artifact), «Не решение: reason» (a pending owner order). Any failure of the hook itself = pass (never block work on a hook bug)."""
import sys

_RAW = None
# PreToolUse is called on every shell command: a call that cannot hit a rule leaves before json / re are imported
_TRIGGERS = ("kill", "store-verify", "push", "headless", "playwright", "puppeteer", "139.99", "docker", "solta", "sleep", "storagebox", "u677479", "/box/",
             "collect", "tick-store", "liq-vendor", "/data/bnws", "/data/bbws", "/data/health", "/data/p42", "/data/srv-cold", '"Agent"', '"Task"',
             "claude-artifacts", "delegate_task", "t3_thread_launch", "create_threads", "cargo", "merge", "pull", "reset", "update-ref", "branch -", "checkout", "switch", "commit", "cherry-pick", "rebase", "revert", "alpha-land", "alpha_land", "HOME", "USERPROFILE", " am ", "land.sh")  # every pattern below needs one of these words; `ssh`, `rm` alone are not enough
if __name__ == "__main__":
    _RAW = sys.stdin.read()
    if '"PreToolUse"' in _RAW and not any(t.lower() in _RAW.lower() for t in _TRIGGERS):  # case-insensitive: `GIT.EXE`, `ALPHA_LAND_RECORDS`
        sys.exit(0)

import json
import os
import re

CTX_LIMIT = 265_000  # В-280 (owner 11.12): one threshold — the handoff; replaces В-161's 260k handoff / 265k clear
CHILD_LINES = 5
CHILD_AGENTS = {"executor", "verifier", "critic", "turbo-critic", "light", "reader"}  # = the files of .claude/agents/
CHILD_CAP = {"reader": 15, "light": 3}  # reader.md ≤ 15 lines, light.md ≤ 3; every other child CHILD_LINES
RECORD_AGENTS = {"verifier", "critic", "turbo-critic"}  # their record carries the six owner-rule lines (verifier.md / critic.md)
RECORD_LINES = ("Scope vs owner words", "One remark ≠ rule", "Common part not blocked", "Owner task not waiting", "Page only what asked",
                "Repeated directive → agent file")
AGENT_PROSE, AGENT_ROWS = 4, 8
OWNER_PROSE, OWNER_TABLES, OWNER_ROWS = 5, 1, 10  # preferences 4: the answer ≤ 5 lines, a table only for a result

# a child result: a native task notification
AGENT_EVENT = re.compile(r"^\s*<task-notification>", re.I)
# a message another agent sent into this session through T3 (`delegate_task`, `t3_thread_send`): in a session BORN from such a message
# (a delegated child) the reply to it is a child report (English, ≤ 5 lines), not an answer to the owner; a coordinator that merely
# received a child's message keeps the coordinator rules (its first prompt is the owner's)
FROM_AGENT = re.compile(r"^\s*\[T3 Code: the agent in T3 thread", re.I)
LEN_ESCAPE = re.compile(r"^\s*(Подробно по запросу|Detail on request)\s*:", re.I)
GO_ESCAPE = re.compile(r"^\s*[-*]?\s*(Owner decision|Решение владельца)\s*:", re.I | re.M)
GO_ASK = re.compile(
    r"(запуска(ть|ем|ю)\s*\?|запустить\s*\?|стартуем\s*\?|начинаем\s*\?|можно\s+запуска\w*\s*\?|"
    r"жду\s+(тво(его|й|ё)|ваш)|нужно\s+тво[её]\s*«?да|скажи\s*«?да|дай\s+(добро|го|отмашку)|"
    r"тво[её]\s+«да»|после\s+твоего\s+«?да|"
    r"(?:shall|should) i (?:proceed|go ahead|continue|launch|start|run)|launching\s*\?|(?:ok|okay|ready) to (?:launch|start|run|proceed)\s*\?|"
    r"(?:proceed|go ahead)\s*\?|want me to [^?\n]{0,100}\?)", re.I)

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
    """None — pass; a string — why the child's final report is returned. `agent` sets the line cap (reader 15, light 3); `items`: the
    brief had numbered items, so the «N: done …» lines do not count toward the cap."""
    bare = re.sub(r"«[^»]*»|`[^`]*`|\[[^\]]*\]\([^)]*\)", "", text)  # owner quotes, code, links may stay Russian
    if agent != "reader" and re.search(r"[А-Яа-яЁё]{3,}", bare):  # a reader quotes the Russian sources it summarises
        return ("Child agents report in ENGLISH only (AGENTS.md, owner 27.11). Rewrite the final report in English, "
                "≤ 5 lines; quote the owner verbatim in «…».")
    cap = CHILD_CAP.get(agent, CHILD_LINES)
    rows = [r for r in text.splitlines() if r.strip() and not (items and ITEM_REPORT.match(r))]
    if len(rows) <= cap or any(r.lstrip("-* ").startswith(("Reason:", "Обоснование:")) for r in rows):
        return None
    return (f"В-164 MANDATORY: final report has {len(rows)} lines > {cap}. Rewrite in ≤ {cap} lines, ≤ 20 words each "
            "(status · answer+numbers · branch+SHA · kb card path · deviations); details go into the kb card. "
            "Only if more is truly needed, add one line «Reason: …».")


def measure(text):
    """(prose lines, tables, table body rows) of a markdown message. A ``` block counts like a table:
    one table, every non-empty line a row, the fences themselves nothing (TK-1009)."""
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


ASK_DETAIL = re.compile(r"подроб|расскаж|объясн|опиши|покажи|разбер|распиши|по пунктам|перечисл|детал", re.I)  # replay: 31 of 718 long replies


def length_verdict(text, agent):
    lines = text.strip().splitlines()
    if lines and LEN_ESCAPE.search(lines[0]):
        return None
    prose, tables, rows = measure(text)
    if agent:
        if prose <= AGENT_PROSE and tables <= 1 and rows <= AGENT_ROWS:
            return None
        return f"Длинно: {prose} строк текста, {tables} табл., {rows} строк в таблицах > {AGENT_PROSE}/1/{AGENT_ROWS}. Короче."
    if prose <= OWNER_PROSE and tables <= OWNER_TABLES and rows <= OWNER_ROWS:
        return None
    return f"Длинно: {prose} строк текста, {tables} табл., {rows} строк в таблицах > {OWNER_PROSE}/{OWNER_TABLES}/{OWNER_ROWS}. Короче."


def status_verdict(text, last_user, path):
    """Owner 13.12: a turn woken by an agent event is silent or «Итог:» / «Owner decision:» (owner_lexicon.status_verdict; the transcript is read only when it can fire)."""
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


# ---------- coordinator style (preferences 4 / 5 / 29; audit rows O02 O05 O12 O13 M04 E01 E38) ----------
# Replayed over the week's 1 548 coordinator messages before enabling (docs/findings/rules-audit-2026-12-11.md):
# the three patterns that fired on ordinary words («стоит», «дн», «держится на N стопах») are NOT here.

BPS = re.compile(r"\bbps?\b", re.I)
OWNER_FACING = re.compile(r"[А-Яа-яЁё]{3,}")  # a reply the owner reads is Russian
BARE_ID = re.compile(r"\b(?:TK|G)-\d+|(?<![\wА-Яа-яЁё])[ВB]-\d+")
UTC = re.compile(r"\bUTC\b|\b\d{1,2}:\d{2}\s?Z\b")
ESTIMATE_LINE = re.compile(r"оценк|срок|ждат|ждём|ждем", re.I)
ESTIMATE_RANGE = re.compile(r"\d+\s*[–—-]\s*\d+\s*(?:мин|час|ч\b|h\b|min)", re.I)
AGREE_OPEN = re.compile(r"^(?:да[,.]?\s*)?(?:полностью\s+)?(?:согласен|согласна|согласны|верно|ты\s+прав[а]?|вы\s+правы)\b", re.I)
AUC = re.compile(r"\bAUC\b|угадыва\w*[^.\n]{0,60}\d+\s*%", re.I)
IDLE_FIRST = re.compile(r"^\W*Простой\b", re.I)
IDLE_PHRASE = re.compile(r"ещё идёт|еще идёт|\bwaiting:|\b(?:critic|критик)\s+PASS\b", re.I)


def bare_text(text):
    """The message without code, owner quotes and links: what the owner reads as our own words."""
    t = re.sub(r"```.*?```", "", text, flags=re.S)
    return re.sub(r"«[^»]*»|`[^`]*`|\[[^\]]*\]\([^)]*\)", "", t)


def style_verdict(text, agent_event):
    """[(pattern id, message)] — why the coordinator's message is returned; [] — passes."""
    bare = bare_text(text)
    lines = [ln for ln in bare.splitlines() if ln.strip()]
    out = []
    if BPS.search(bare):
        out.append(("bps", "Без bps — $ и %."))
    if BARE_ID.search(bare) and OWNER_FACING.search(bare):  # English text (a brief for a child, a file) needs the ids
        out.append(("bare-id", "Без голых номеров задач — словами."))
    if any(UTC.search(ln) and "GMT+4" not in ln for ln in lines):
        out.append(("utc", "Время в GMT+4, не UTC."))
    if any(ESTIMATE_RANGE.search(ln) and ESTIMATE_LINE.search(ln) for ln in lines):
        out.append(("estimate-range", "Срок — одно время, без диапазона."))
    first = re.sub(r"^[\s>*_#-]+", "", lines[0]) if lines else ""
    if AGREE_OPEN.search(first) and not re.search(r"\d", first):
        out.append(("agree-opener", "Первая строка — число, не «согласен»."))
    if AUC.search(bare) and "из 100" not in bare:
        out.append(("auc", "Модель — «из 100 сигналов верны N», не AUC."))
    if agent_event and (IDLE_FIRST.search(first) or IDLE_PHRASE.search(bare)):
        out.append(("idle", "Без «ещё идёт» — только результат."))
    return out


# ---------- PreToolUse: one handler for the shell, the spawn and the artifact tools (TK-1006) ----------

SHELL_TOOLS = ("Bash", "PowerShell")
SPAWN_TOOLS = ("Agent", "Task")
ART_WRITES = ("publish_version", "publish_files", "create_from_type", "edit_version")
SPAWN_ROLE = {"executor": "исп", "verifier": "пров", "critic": "крит"}  # preferences 17
BLOCK_LOG = os.environ.get("ALPHA_HOOK_LOG") or os.path.join(os.path.expanduser("~"), ".claude", "alpha-hook-blocks.jsonl")

# read-only / text verbs: a flag or a word in their arguments is text, not an action
TEXTUAL = {"git", "gh", "grep", "rg", "echo", "printf", "cat", "sed", "awk", "head", "tail", "ls", "less", "diff", "wc",
           "sort", "uniq", "cut", "tee", "type", "get-content", "select-string", "write-output", "write-host", "set-content",
           "add-content", "tr", "stat", "file", "basename", "dirname"}
WRAPPERS = {"sudo", "time", "nohup", "exec", "env", "command", "builtin", "nice", "then", "do", "else", "{", "(", "!"}
HEREDOC = re.compile(r"<<-?\s*(['\"]?)(\w+)\1([^\n]*)\n.*?\n[ \t]*\2[ \t]*(?=\n|$)", re.S)
PS_HERE = re.compile(r"@(['\"]).*?\1@", re.S)
QUOTED = re.compile(r"\"(?:\\.|[^\"\\])*\"|'[^']*'")
FORCE_PUSH = re.compile(r"(?:^|\s)(?:--force\S*|-[a-zA-Z]*f[a-zA-Z]*|\+\S+)(?=\s|$)")  # -f, -fu, -uf, --force*, +refspec
BROWSER = re.compile(r"(?:^|[;&|(]\s*)(?:npx\s+(?:-y\s+)?|npm\s+exec\s+|python3?\s+-m\s+)?(?:playwright|puppeteer)\b|--headless\b")
CARGO_LOCAL = ("build", "run", "test", "bench", "check", "clippy", "doc", "rustc", "nextest", "install")  # `cargo fmt` / `metadata` / `--version` are cheap
FORBIDDEN_HOST = re.compile(r"139\.99\.91\.22")
# В-154: Solta and docker services on VPS Sofia are the owner's.
# in an ssh command to Sofia: a mutating docker SUBCOMMAND (the verb right after `docker [container|image|system|volume|network|compose]`,
# so `docker exec c cat /app/update.log` passes), `compose up --force-recreate`, or systemctl / service stop / disable / restart of solta or
# docker. Reading (docker ps, logs, inspect, compose ps) passes.
SOFIA_OWNER = re.compile(r"\bdocker(?:-compose)?\s+(?:(?:container|image|system|volume|network|compose)\s+)?"
                         r"(?:stop|rm|kill|restart|rmi|pause|update|prune|down)(?![\w./-])|"
                         r"\bdocker(?:\s+compose|-compose)\b(?:\s+-{1,2}[\w-]+(?:[= ][^\s-]\S*)?)*\s+(?:stop|rm|kill|restart|pause|down)(?![\w./-])|"
                         r"\bdocker(?:\s+compose|-compose)\b[^;&|\n]*?\sup\b[^;&|\n]*--force-recreate|"
                         r"\b(?:systemctl|service)\b(?=[^;&|\n]*(?<![\w-])(?:stop|disable|restart|mask|kill)(?![\w-]))[^;&|\n]*(?:solta|docker)", re.I)
KILL_BY_NAME = re.compile(r"(?:^|[\s;&|(\"'])(?:pkill|killall)\b")
POLL_LOOP = re.compile(r"\b(?:while|until)\b(.*?)\bdone\b", re.S)
# The delete and store-verify guards are a TEXT rule, not a parser (three verifier RETURNs found a gap in every parse of the shell line):
# the whole command text (ssh quotes, pipes, cd included) holds a delete verb AND a raw-dataset token anywhere → refuse. A safety net,
# not proof: it passes a delete built from variables or a heredoc body, and it refuses an own cleanup that shares a line with a read of a
# dataset (cost: one turn; split the line). Raw datasets only (kb/machine/srv.md, storage-box.md); the agents' own /data/tkNNN outputs are not.
DELETE_VERB = re.compile(r"(?:^|[\s;&|(\"'`])(?:rm|unlink|Remove-Item)\s|rmtree\b|os\.(?:remove|unlink)\b|(?<![\w-])-delete(?![\w.-])|"
                         r"(?<![\w-])--delete(?:-(?:before|during|after|delay|excluded))?(?![\w.])|\bxargs\s+rm\b")
PROTECTED = re.compile(r"(?<![\w.:/-])(?:/data/(?:bnws|bbws|collect|health|p42-tk599|p42-live|srv-cold|liq-vendor)\b|/box/)\S*|"
                       r"(?<![\w./-])collect/|u677479|your-storagebox")
# a bare dataset name only as an argument of rm / find (`cd /data && rm -rf collect`, `rm -rf ../collect`, `find tick-store -delete`);
# anywhere in the text it matched 5 of 12 replay hits on unrelated long commands
BARE_ARG = re.compile(r"(?:^|[\s;&|(\"'])(?:rm|rmtree|find|unlink)\b[^;&|\n]*?(?<![\w-])"
                      r"(?:collect|tick-store|liq-vendor|p42-tk599|p42-live|bnws|bbws|srv-cold)(?![\w-])")
MSG_ARG = re.compile(r"(?:^|\s)(?:--text|--body|-m)(?:\s+|=)(\"(?:\\.|[^\"\\])*\"|'[^']*')")  # chron.py / kb.py / git commit text
FLAG_ALONE = re.compile(r"[\"']--store-verify[\"']")  # a quoted search word: kb.py find "--store-verify"
STORE_FLAG = re.compile(r"(?<![\w-])--store-verify\b")
GIT_ARG2 = ("-C", "-c", "--git-dir", "--work-tree", "--namespace", "--exec-path")
SCRATCH = re.compile(r"(?i)(?:^|[-_./])(?:tmp|test|bench|scratch|smoke)(?![A-Za-z])")  # an agent's own throwaway dir on the box
DELETE_ESCAPE = re.compile(r"Owner delete\s*:\s*«[^»]{3,}»", re.I)
OWNER_QUOTE = re.compile(r"«[^»]+»")
OWNER_NA = re.compile(r"Owner words\s*:\s*n/a\b", re.I)
ROW_NA = re.compile(r"\bRow\s*:\s*n/a\b", re.I)
RUN_BRIEF = re.compile(r"(--prereg|engine run|on srv|run it strictly|registered run)", re.I)  # В-305: a run brief
RUN_STRICT = re.compile(r"run it strictly|registered run", re.I)  # a brief that orders a registered run (replayed: RUN_BRIEF alone matched «no engine run», «on srv» of code briefs)
SPEED_LINE = re.compile(r"^Speed: .+", re.M)  # owner 13.12 «скорость не цель а аксиома»
SPLIT_LINE = re.compile(r"^Split: (?:\d+ of \d+ by .+|none — .+)", re.M)  # В-297: the size of the task is counted before the spawn
ASKED_PAGE = re.compile(r"страниц|артефакт|дашборд|сайт|слайд|презентац|\bpage\b|dashboard|artifact|\bdeck\b|slides?\b", re.I)
ART_ESCAPE = re.compile(r"Owner asked\s*:\s*«", re.I)


def strip_heredocs(cmd):
    return PS_HERE.sub("@''@", HEREDOC.sub(r"<<\2\3", cmd))


def split_segments(cmd):
    """Split a command line at unquoted ; | & and newlines. Quoted text (an ssh remote command) stays inside its segment."""
    segs, cur, q, i = [], [], None, 0
    while i < len(cmd):
        c = cmd[i]
        if q:
            cur.append(c)
            if c == "\\" and q == '"' and i + 1 < len(cmd):
                i += 1
                cur.append(cmd[i])
            elif c == q:
                q = None
        elif c in "\"'":
            q = c
            cur.append(c)
        elif c in ";|&\n":
            segs.append("".join(cur))
            cur = []
        else:
            cur.append(c)
        i += 1
    segs.append("".join(cur))
    return [s.strip() for s in segs if s.strip()]


def git_sub(plain):
    """(subcommand, the words after it) of a `git [-C x] [-c k=v] <sub> …` segment — `git add -f tools/push.sh` is `add`, not a push."""
    toks = plain.split()
    i = 1
    while i < len(toks) and toks[i].startswith("-"):
        i += 2 if toks[i] in GIT_ARG2 else 1
    return (toks[i], " ".join(toks[i + 1:])) if i < len(toks) else ("", "")


def unquote_words(sg):
    """Quoted strings of one word lose their quotes (`"+main"` is a refspec); quoted text with spaces (a message) is blanked."""
    return QUOTED.sub(lambda m: m.group(0)[1:-1] if " " not in m.group(0) else '""', sg)


def deletes_dataset(text):
    """A delete verb and a raw-dataset token anywhere in the text (/box/ tokens named tmp / test / bench are the agents' own)."""
    if not DELETE_VERB.search(text):
        return False
    if BARE_ARG.search(text):
        return True
    return any(not (m.group(0).startswith("/box/") and SCRATCH.search(m.group(0))) for m in PROTECTED.finditer(text))


def verb(seg):
    """The program a segment runs: first word, skipping VAR=x, sudo / time / nohup, `timeout N`."""
    toks = seg.split()
    i = 0
    while i < len(toks):
        t = toks[i]
        if re.fullmatch(r"\w+=\S*", t) or t.lower() in WRAPPERS:
            i += 1
        elif t == "timeout" and i + 1 < len(toks):
            i += 2
        else:
            break
    if i >= len(toks):
        return ""
    return re.sub(r"\.exe$", "", toks[i].replace("\\", "/").rsplit("/", 1)[-1].lower())


def shell_verdict(cmd):
    """[(pattern id, message)] — why a shell command is refused; [] — passes."""
    if not any(t.lower() in cmd.lower() for t in _TRIGGERS):
        return []
    body = strip_heredocs(cmd)
    segs = split_segments(body)
    flat = QUOTED.sub('""', body)
    out = []
    # a command line that runs only text / read programs (git, grep, echo, cat …) may quote anything; message arguments of chron.py /
    # kb.py / git commit / gh are text too
    scan = "" if all(verb(sg) in TEXTUAL for sg in segs) else FLAG_ALONE.sub('""', MSG_ARG.sub(" ", body))
    for sg in segs:
        v = verb(sg)
        plain = QUOTED.sub('""', sg)
        sub, rest = git_sub(unquote_words(sg)) if v == "git" else ("", "")
        if sub == "push" and FORCE_PUSH.search(" " + rest):
            out.append(("force-push", "AGENTS.md Trunk: no force-push (also no +refspec, --force-with-lease). Merge, tag "
                                      "archive/<name>; a rejected push = fetch, merge, push."))
        if v == "cargo":  # owner 28.09 «зачем на моей машине»: builds and tests only on Sofia / srv; `ssh host cargo …` has the verb ssh and passes
            words = unquote_words(sg).split()  # after `cargo`: VAR=x / time / sudo may stand before it
            at = next((i for i, t in enumerate(words) if re.sub(r"\.exe$", "", t.replace("\\", "/").rsplit("/", 1)[-1].lower()) == "cargo"), 0)
            toks = [t for t in words[at + 1:] if not t.startswith("+")]
            sub = next((t for t in toks if not t.startswith("-")), "")
            if sub in CARGO_LOCAL:
                out.append(("local-cargo", "Owner rule 28.09 («зачем на моей машине»): no cargo build / test / run / clippy on the owner's PC — "
                                           "`bash tools/vps-check.sh <tree> all|test <filter>` runs it on Sofia (`CHECK_HOST=srv` for srv)."))
        if v == "ssh" and KILL_BY_NAME.search(sg) and "13.140.29.171" not in sg:  # Sofia builds are not srv
            out.append(("pkill-srv", "AGENTS.md Pitfalls (19.11, it killed someone else's run TK-599): on srv no pkill / killall by "
                                     "name — `systemctl stop <your own unit>`."))
        if v in ("ssh", "scp", "rsync", "sftp", "curl", "wget", "ping", "nc", "telnet") and FORBIDDEN_HOST.search(sg):
            out.append(("forbidden-host", "AGENTS.md Machines (В-102, В-104): the old collector 139.99.91.22 is not used."))
        if v == "ssh" and "13.140.29.171" in sg and SOFIA_OWNER.search(sg):
            out.append(("sofia-owner-services", "Owner rule В-154 (13.11): Solta and docker services on VPS Sofia are the owner's — do not stop, "
                                                "remove, restart or prune them; reading (docker ps, logs) is fine."))
        if v not in TEXTUAL and v != "ssh" and BROWSER.search(plain):
            out.append(("local-browser", "AGENTS.md «Machines» (owner 28.09 «зачем на моей машине»): no headless browser or Playwright on the owner's "
                                         "PC — run it on Sofia (ssh)."))
    if scan and STORE_FLAG.search(scan):
        out.append(("store-verify", "AGENTS.md Pitfalls (19.11 «сверка зип архива до после? ты еблан?»): the tick store is proven — "
                                    "no --store-verify, no repeated zip checks."))
    if scan and deletes_dataset(scan) and not DELETE_ESCAPE.search(cmd):
        out.append(("delete-data", "Owner rule (В-131, В-132; 29.11 an rm broke review runs): no recursive delete of raw datasets "
                                   "(/data/collect, collect/, tick-store, bnws, bbws, p42-tk599, p42-live, liq-vendor, /box, the Storage Box) without the owner's word. If he said it, append "
                                   "`# Owner delete: «his words»` to the command; check ROOT+\"/sub\" users first. Your own cleanup next to a read of a "
                                   "dataset in one line: run the delete as a separate command."))
    for loop in POLL_LOOP.finditer(flat):
        if re.search(r"\bssh\b", loop.group(1)) and re.search(r"\bsleep\b", loop.group(1)):
            out.append(("ssh-poll", "No ssh + sleep polling loop (owner 17.11) — wait with `tools/srv-wait.sh` in the background "
                                    "(docs/COMMANDS.md, «Waiting»)."))
            break
    return out


SPAWN_KINDS = {"executor", "verifier", "critic", "turbo-critic", "reader", "light", "Explore", "claude-code-guide"}  # a child = an agent file (t3-runtime)
DEADLINE_LINE = re.compile(r"^(?:DEADLINE|Deadline)\b[^\n]*\b\d{1,2}:\d{2}", re.M)  # poteto «The brief»: one clock time GMT+4
CRITIC_LINE = re.compile(r"^Critic:\s*(\S+\.md)", re.M)
CRITIC_NA = re.compile(r"^Critic:\s*n/a\s*[—-]\s*rerun of frozen P-\d+", re.M | re.I)
FEE_LINE = re.compile(r"^Fee:\s*\S", re.M)
WINDOW_LINE = re.compile(r"^Window:\s*(\S[^\n]*)", re.M)
FULL_WINDOW = re.compile(r"2025-06-28|28\.06\.2025|all data|все данные", re.I)
REPLAN_LINE = re.compile(r"^Replan:\s*\S", re.M)
BRIEF_MAX = 12_000  # t3-runtime: pointers, never pasted files


def critic_passes(path_text):
    """The review file named in a run brief exists in some tree of the repo and says PASS."""
    root = os.environ.get("CLAUDE_PROJECT_DIR") or os.getcwd()
    try:
        roots = checkout_roots(root)
    except Exception:
        roots = [root]
    for r in roots + [""]:
        f = os.path.join(r, path_text) if r else path_text
        if os.path.isfile(f):
            try:
                with open(f, encoding="utf-8", errors="ignore") as fh:
                    return "PASS" in fh.read(400_000)
            except OSError:
                return False
    return False


def spawn_verdict(inp):
    """[(pattern id, message)] for the Agent tool: the role check of every spawn, the title and brief checks of executor / verifier / critic."""
    kind = inp.get("subagent_type")
    desc, prompt = inp.get("description"), inp.get("prompt")
    if kind not in SPAWN_KINDS:
        return [("spawn-role", "Ребёнок — файл агента: executor / verifier / critic / reader / light (t3-runtime «Roles = agent files»); "
                               "general-purpose и чужие роли обходят все проверки спавна.")]
    if kind not in SPAWN_ROLE or not isinstance(desc, str) or not isinstance(prompt, str):
        return []
    out = []
    m = re.fullmatch(SPAWN_ROLE[kind] + r" · TK-\d+ · [a-z0-9]+(?:-[a-z0-9]+)* · v(\d+)", desc.strip())
    if not m:
        out.append(("spawn-title", "poteto-mode SKILL «Child agents» (owner 16.11): the Agent description is «%s · TK-<N> · <topic-kebab> · v<N>» — the TK of the "
                                   "task itself, one topic name, the same TK and vN for executor and verifier." % SPAWN_ROLE[kind]))
    elif int(m.group(1)) >= 3 and not REPLAN_LINE.search(prompt):
        out.append(("spawn-replan", "После двух попыток — не третья: бросай и перепланируй (landing 6). Нужна строка «Replan: <что не так в плане и что меняем>»."))
    out += spawn_brief_verdict(kind, prompt)
    if kind == "executor":
        out += spawn_effort_verdict(inp.get("effort"), prompt)
    return out


def spawn_effort_verdict(effort, prompt):
    """В-295: a code / doc / config edit → effort high; a run or an analysis → xhigh from the frontmatter (no override below it)."""
    if ROW_NA.search(prompt):
        if effort != "high":
            return [("spawn-effort", "В-295: правка кода — spawn с effort: high (параметр Agent), сейчас: %s." % (effort or "не задан"))]
    elif RUN_BRIEF.search(prompt) and effort and effort != "xhigh":
        return [("spawn-effort", "В-295: прогон / анализ — xhigh из frontmatter; effort: %s его занижает, убери параметр." % effort)]
    return []


def spawn_brief_verdict(kind, prompt):
    """The checks of the brief text (the same for the Agent tool and the T3 spawn tools)."""
    out = []
    if not OWNER_QUOTE.search(prompt) and not OWNER_NA.search(prompt):
        out.append(("spawn-quote", "AGENTS.md Core 17 (08.12 «нахуй ты теневика включил»): the brief is the owner's words verbatim in "
                                   "«…» plus context. A task of your own: a line «Owner words: n/a — <reason>»."))
    if kind == "executor" and not ROW_NA.search(prompt) and not re.search(r"\bThesis\s*:", prompt):
        out.append(("spawn-thesis", "В-272, В-282 (no thesis, no run): an executor brief carries «Thesis:» (one line: what we see → what we do → "
                                    "why money comes; the VESSELS row is guidance, not a gate), or «Row: n/a — code only»."))
    if kind == "executor" and not SPLIT_LINE.search(prompt):
        out.append(("spawn-split", "Нет строки Split: — загляни в материал, посчитай части (В-297): «Split: N of M by <unit>» или «Split: none — 1 part, <reason>»."))
    if kind == "executor" and RUN_BRIEF.search(prompt) and not SPEED_LINE.search(prompt):
        out.append(("spawn-speed", "Нет строки Speed: (В-305) — «Speed: <fastest path: driver / resident engine / cores>; report wall time and engine idle share»."))
    if kind == "executor" and not DEADLINE_LINE.search(prompt):
        out.append(("spawn-deadline", "Нет строки DEADLINE: — одно время GMT+4, «DEADLINE: 21:30» (poteto-mode «The brief»)."))
    if kind == "executor" and RUN_STRICT.search(prompt) and not ROW_NA.search(prompt):
        out += run_brief_verdict(prompt)
    if len(prompt) > BRIEF_MAX or "THE MAIN ORDER (В-277" in prompt:
        out.append(("spawn-paste", "Бриф — указатели на файлы, не вставка (> 12 КБ или вставлен preferences.md): «Read <path>»."))
    return out


def run_brief_verdict(prompt):
    """RULEBOOK §2–§3: a run brief names its critic PASS, the fee and the window."""
    out = []
    m = CRITIC_LINE.search(prompt)
    if not CRITIC_NA.search(prompt) and not (m and critic_passes(m.group(1))):
        out.append(("spawn-critic", "Прогон без PASS крита: «Critic: docs/research/reviews/<файл>.md» (файл есть и в нём PASS) или "
                                    "«Critic: n/a — rerun of frozen P-NN» (RULEBOOK §2)."))
    if not FEE_LINE.search(prompt):
        out.append(("spawn-fee", "Нет строки «Fee: …» — комиссия называется в каждом брифе прогона (RULEBOOK §3)."))
    w = WINDOW_LINE.search(prompt)
    if not w or not (FULL_WINDOW.search(w.group(1)) or re.search(r"\bReason\b|причин", w.group(1), re.I)):
        out.append(("spawn-window", "Нет строки «Window: все данные с 2025-06-28» (короче — только с «Reason: …» в той же строке; RULEBOOK §3)."))
    return out


T3_SPAWN = ("delegate_task", "t3_thread_launch", "create_threads")  # mcp__t3-code__<name>: spawns that bypassed the Agent gate
EXECUTOR_BRIEF = re.compile(r"\bRole:\s*(?:executor|исп)\b", re.I)


def t3_spawn_verdict(tool, inp):
    """[(pattern id, message)] for the T3 spawn tools: the brief checks of an Agent spawn that do not need a subagent_type (the owner's
    quote, Thesis / Split / Speed of an executor brief). The title is free text in T3, so no title check. The count of running children
    is not here: a stateless hook cannot see which children are alive."""
    name = tool.rsplit("__", 1)[-1]
    if name == "delegate_task":
        jobs = [(inp.get("task"), inp.get("role") == "implementation")]
    elif name == "t3_thread_launch":
        jobs = [(inp.get("message"), False)]
    else:
        jobs = [(t.get("prompt"), False) for t in inp.get("threads") or [] if isinstance(t, dict)]
    out = []
    for prompt, impl in jobs:
        if not isinstance(prompt, str) or not prompt.strip():
            continue  # an idle thread has no brief
        out += spawn_brief_verdict("executor" if impl or EXECUTOR_BRIEF.search(prompt) else "other", prompt)
    seen, uniq = set(), []
    for h in out:
        if h[0] not in seen:
            seen.add(h[0])
            uniq.append(h)
    return uniq


def last_owner_text(path):
    """The last real owner message of the session (agent events skipped)."""
    for e in reversed(list(_entries(path, 600_000))):
        if e.get("type") == "user":
            t = _user_text(e)
            if t and not AGENT_EVENT.search(t):
                return t
    return ""


def artifact_verdict(d):
    tool = (d.get("tool_name") or "").rsplit("__", 1)[-1]
    if tool not in ART_WRITES:
        return []
    if ART_ESCAPE.search(json.dumps(d.get("tool_input") or {}, ensure_ascii=False)):
        return []
    path = d.get("transcript_path")
    text = last_owner_text(path) if path and os.path.exists(path) else ""
    if not text or ASKED_PAGE.search(text):
        return []
    return [("artifact", "Owner rule 08.10 («артефакт не нужно было делать. убирай его»): text in chat; a page or an artifact only on "
                         "his direct request. If he asked, put «Owner asked: «his words»» into the title or label and retry.")]


def land_call(fn, *a):  # .claude/hooks/land_gate.py: the trunk gate and the verifier's LAND records (a failure of the module = pass)
    try:
        sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
        import land_gate
        return getattr(land_gate, fn)(*a)
    except Exception:
        return None


def pretool_verdict(d):
    tool, inp = d.get("tool_name") or "", d.get("tool_input") or {}
    if not isinstance(inp, dict):
        return []
    if tool in SHELL_TOOLS:
        return shell_verdict(inp.get("command") or "") + (land_call("hits", inp.get("command") or "", d.get("cwd"), split_segments, git_sub, unquote_words) or [])
    if tool in ("Write", "Edit", "MultiEdit", "NotebookEdit"):
        return land_call("file_hits", tool, inp) or []
    if tool in SPAWN_TOOLS:
        return spawn_verdict(inp)
    if tool.startswith("mcp__claude-artifacts__"):
        return artifact_verdict(d)
    if tool.startswith("mcp__t3-code__") and tool.rsplit("__", 1)[-1] in T3_SPAWN:
        if d.get("agent_id"):  # present only in a subagent's payload (`agent_type` also reaches a coordinator started with --agent)
            return [("child-spawn", "Дети не порождают детей — только координатор (t3-runtime).")]
        return t3_spawn_verdict(tool, inp)
    return []


_MODS = {}


def helper(name):
    """A module shared by both hooks (child_limit, owner_lexicon): next to this hook when installed, else tools/portable-workflow/hooks/ of
    the repo. None when absent or broken (the check is then off, never a block)."""
    if name not in _MODS:
        mod = None
        try:
            import importlib.util
            here = os.path.dirname(os.path.abspath(__file__))
            for p in (os.path.join(here, name + ".py"), os.path.join(here, "..", "..", "tools", "portable-workflow", "hooks", name + ".py")):
                if os.path.exists(p):
                    spec = importlib.util.spec_from_file_location(name, p)
                    mod = importlib.util.module_from_spec(spec)
                    spec.loader.exec_module(mod)
                    break
        except Exception:
            mod = None
        _MODS[name] = mod
    return _MODS[name]


def limiter():
    """The child-limit module (В-302)."""
    return helper("child_limit")


def lexicon():
    """The owner-lexicon module (rows 1 9 13 14 15 67 68 of the text-only inventory)."""
    return helper("owner_lexicon")


def stamp():
    """Local time with its zone («2026-12-13T21:05:09+04:00»): the block log was zoneless."""
    import datetime
    return datetime.datetime.now().astimezone().isoformat(timespec="seconds")


def log_block(d, hits, mode="hard"):
    """One JSON line per block: the base of the weekly validation count (tools/rules-validate.py). mode «soft» = a warning on the next prompt."""
    if BLOCK_LOG.lower() == "off":
        return
    try:
        import time
        os.makedirs(os.path.dirname(BLOCK_LOG), exist_ok=True)
        with open(BLOCK_LOG, "a", encoding="utf-8") as f:
            for pid in hits:
                f.write(json.dumps({"t": stamp(), "event": d.get("hook_event_name"), "hook": pid,
                                    "session": d.get("session_id"), "mode": mode}) + "\n")
    except Exception:
        pass


# ---------- owner orders (TK-1022): a decision said in chat must become a card ----------
# Replayed over the week's owner messages before enabling (card TK-1022): the words alone are noisy («как всегда», «больше не будут»,
# «правильно» ≠ «правило»), so a sentence counts only when it is not a question, not a quote, and the word has the order form.
ORDER_WORD = re.compile(
    r"(?<!как\s)(?<!почти\s)(?<!не\s)\b(?:всегда|никогда)\b|\bвпредь\b|\bотныне\b|\bзапрещаю\b|с\s+этого\s+момента|"
    r"\b(?:вы|от)?ключаем\b|по\s+умолчанию|\bбольше\s+не\s+(?!буд|был|нужн|хватит)\w+|"
    r"\b(?:новое|общее|жёсткое|жесткое|главное|такое|моё|мое)\s+правило\b|\bправило\s*(?::|—|-\s|такое|теперь|будет)", re.I)
ORDER_QUESTION = re.compile(r"^\W*(?:а\s+|и\s+|ну\s+)?(?:почему|зачем|как(?:ой|ая|ое|ие|им|ое)?|что|чего|где|когда|сколько|кто|какой|ли)\b", re.I)
ORDER_PASTED = re.compile(r"^\s*\|.*\|\s*$|^\s*-{3,}\s*$|^\s*#{1,4}\s|\brc=\d", re.M)  # a table, a rule line, a heading, a script's exit code
ORDER_REPORTED = re.compile(r"\b(?:ты|вы)\s+(?:говор|пиш|сказал)\w*|\bговоришь\b", re.I)  # the owner repeats what the coordinator said
ORDER_CLAUSE = re.compile(r"\b(?:что|чтобы|если|услови\w*|допустим)\b", re.I)  # the word sits in a subordinate clause, a description
ORDER_QUOTED = re.compile(r"```.*?```|`[^`\n]*`|«[^»]*»|\"[^\"]*\"", re.S)
ORDER_SENTENCE = re.compile(r"[^.!?\n]+[.!?]*")
ORDER_MAX = 3000  # a longer message is pasted material (a report, a log), not an order
ORDER_KEEP_DAYS = 3
ORDER_CHECKOUT_S = 60  # a card written less than a minute after its worktree was created is the checkout, not a decision
NOT_DECISION = re.compile(r"^\s*[-*]?\s*(?:Не решение|Not a decision)\s*:\s*\S{3,}", re.I | re.M)
ORDER_NOISE = re.compile(r"^\s*(?:Stop hook feedback|<task-notification>|<system-reminder>|<command-|<local-command|Context cleared|"
                         r"\[T3 Code: the agent in T3 thread|Another Claude session sent a message|<cross-session-message)")


def order_hit(prompt):
    """The sentence of the owner's message that carries an order word, or None."""
    if not prompt or len(prompt) > ORDER_MAX or ORDER_NOISE.match(prompt) or ORDER_PASTED.search(prompt):
        return None
    for s in ORDER_SENTENCE.findall(ORDER_QUOTED.sub(" ", prompt)):
        s = s.strip()
        if not s or s.endswith("?") or ORDER_QUESTION.match(s) or ORDER_REPORTED.search(s):
            continue
        m = ORDER_WORD.search(s)
        if m and not ORDER_CLAUSE.search(s[:m.start()]):
            return s[:200]
    return None


def order_state_path(sid):
    """One file per session (~/.alpha/pending-order-<session_id>.json; env ALPHA_ORDER_DIR moves the directory)."""
    d = os.environ.get("ALPHA_ORDER_DIR") or os.path.join(os.path.expanduser("~"), ".alpha")
    return os.path.join(d, "pending-order-" + re.sub(r"[^\w.-]", "_", str(sid)) + ".json")


def order_load(path):
    try:
        with open(path, encoding="utf-8") as f:
            st = json.load(f)
        return st if isinstance(st, dict) else {}
    except Exception:
        return {}


def order_save(path, state):
    """Writes the state, or removes the file when `state` is empty. Never raises."""
    try:
        if state:
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "w", encoding="utf-8") as f:
                json.dump(state, f, ensure_ascii=False)
        elif os.path.exists(path):
            os.remove(path)
    except Exception:
        pass


def order_remember(d):
    """UserPromptSubmit: an order word in the owner's message → this session's state file {session, quote, time, t}; the first
    unmet order keeps its `t`. Files of other sessions older than ORDER_KEEP_DAYS are removed here (the rare path)."""
    prompt = d.get("prompt") or ""
    sid = d.get("session_id")
    quote = order_hit(prompt) if sid and not AGENT_EVENT.search(prompt) else None
    if not quote:
        return
    import glob
    import time
    path, now = order_state_path(sid), time.time()
    old = order_load(path)
    order_save(path, {"session": sid, "quote": quote, "time": old.get("time") or time.strftime("%Y-%m-%dT%H:%M:%S"), "t": old.get("t") or now})
    try:
        for f in glob.glob(os.path.join(os.path.dirname(path), "pending-order-*.json")):
            if now - os.path.getmtime(f) > ORDER_KEEP_DAYS * 86400:
                os.remove(f)
    except OSError:
        pass


def checkout_roots(root):
    """The project tree, the main checkout and every git worktree of the repo (a child's card lives in its own tree), read from
    `.git` / `<common>/worktrees/*/gitdir` files: no git call, no walk."""
    import glob
    roots = [root]
    try:
        g = os.path.join(root, ".git")
        common = g if os.path.isdir(g) else None
        if common is None and os.path.isfile(g):
            with open(g, encoding="utf-8") as f:
                gd = os.path.normpath(os.path.join(root, f.read().split("gitdir:", 1)[1].strip()))  # <common>/worktrees/<name>
            common = os.path.dirname(os.path.dirname(gd))
        if common:
            roots.append(os.path.dirname(common))
            for gf in glob.glob(os.path.join(common, "worktrees", "*", "gitdir")):
                with open(gf, encoding="utf-8") as f:
                    roots.append(os.path.dirname(os.path.normpath(os.path.join(os.path.dirname(gf), f.read().strip()))))  # <tree>/.git
    except (OSError, IndexError):
        pass
    roots += glob.glob(os.path.join(root, ".claude", "worktrees", "*"))
    seen, out = set(), []
    for r in roots:
        k = os.path.normcase(os.path.normpath(r))
        if k not in seen:
            seen.add(k)
            out.append(r)
    return out


def decision_changed_since(d, t):
    """True when a card appeared or changed under kb/decision/ in any tree of the repo after `t`. The project tree and the main
    checkout are scanned file by file; every other worktree (47 on the PC, ~250 ms scanned) only by the mtime of its kb/decision
    dir (a new card changes it; an in-place edit in a sibling tree is not seen). A tree whose `.git` is a file (a worktree)
    counts only what is newer than its creation + ORDER_CHECKOUT_S: the checkout itself writes every card."""
    root = os.environ.get("CLAUDE_PROJECT_DIR") or d.get("cwd") or os.getcwd()
    for i, r in enumerate(checkout_roots(root)):
        try:
            g = os.path.join(r, ".git")
            since = max(t, os.stat(g).st_mtime + ORDER_CHECKOUT_S) if os.path.isfile(g) else t
            dd = os.path.join(r, "kb", "decision")
            if os.stat(dd).st_mtime > since:
                return True
            if i < 2:
                with os.scandir(dd) as it:
                    if any(e.stat().st_mtime > since for e in it):
                        return True
        except OSError:
            continue
    return False


def order_verdict(d, text, may_block):
    """Stop (the coordinator): a pending order of this session without a changed decision card or a «Не решение:» line → one
    Russian line. Satisfied → the state is cleared."""
    sid = d.get("session_id")
    path = order_state_path(sid) if sid else None
    if not path or not os.path.exists(path):
        return None
    import time
    cur = order_load(path)
    if not cur or time.time() - cur.get("t", 0) > ORDER_KEEP_DAYS * 86400:
        order_save(path, None)
        return None
    if NOT_DECISION.search(text or "") or decision_changed_since(d, cur.get("t", 0)):
        order_save(path, None)
        return None
    if not may_block:
        return None
    log_block(d, ["owner-order"])
    return ORDER_BLOCK


ORDER_BLOCK = "Приказ владельца не записан: карточка решения или строка «Не решение: …»."


# ---------- owner lexicon (rows 1 9 13 14 15 67 68) and the child report checks (rows 23, six record lines, numbered items) ----------

def all_owner_texts(path):
    """Every real owner message of the session (for the «ты сказал «…»» check): read only when that phrase is in the reply."""
    out = []
    for e in _prompt_entries(path, 64_000_000):
        if e.get("type") == "user":
            t = _user_text(e)
            if t and not AGENT_EVENT.search(t):
                out.append(t)
    return out


def lexicon_hits(text, path, child=False, event=False):
    """([hard messages], [soft messages], [ids hard], [ids soft]) of the lexicon pack for a reply (coordinator) or a child report."""
    lx = lexicon()
    if lx is None:
        return [], [], [], []
    try:
        if child:
            hits = lx.owner_checks(text)  # a child cannot be warned on a next prompt: every hit is a return
            return [m for _, m in hits], [], [i for i, _ in hits], []
        owners = all_owner_texts(path) if lx.SAID.search(text) else None
        hits = lx.coordinator_checks(text, None if event else last_owner_text(path), owners)
    except Exception:
        return [], [], [], []
    hard = [h for h in hits if h[0] not in lx.SOFT]
    soft = [h for h in hits if h[0] in lx.SOFT]
    return [m for _, m in hard], [m for _, m in soft], [i for i, _ in hard], [i for i, _ in soft]


ITEM = re.compile(r"^[ \t>*_-]*(\d{1,2})[.)][ \t]+\S", re.M)  # «1. do x» at the line start: a numbered item of a brief
ITEM_REPORT = re.compile(r"^[\s>*_`-]*\d{1,2}(?:\s*[–-]\s*\d{1,2})?(?:\s*[,&]\s*\d{1,2}(?:\s*[–-]\s*\d{1,2})?)*\s*[:.)—-]*\s*(?:not\s+done|done)\b", re.I)
NOT_BRIEF = re.compile(r"\s*(?:This session is being continued|Base directory for this skill|<system-reminder>|Caveat:)")  # a compaction summary / a loaded skill is no item list
ALL_DONE = re.compile(r"\ball\s+(\d{1,2})\s+(?:items?\s+)?(?:are\s+)?done\b", re.I)  # «All 4 items done <SHA>» (N must match the brief)
ITEM_NUMS = re.compile(r"\d{1,2}(?:\s*[–-]\s*\d{1,2})?")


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
        if t and not NOT_BRIEF.match(t) and not (e.get("isCompactSummary") or e.get("isMeta")):
            out.append(t)
    return out


def brief_items(path):
    """The set of numbered items of the brief and of the messages added later; empty unless it is a list (≥ 2 items, starting at 1)."""
    nums = set()
    for t in agent_prompts(path):
        nums |= {int(n) for n in ITEM.findall(t)}
    return nums if len(nums) >= 2 and 1 in nums else set()


def accounted(text, nums=()):
    """The item numbers a report accounts for: lines «N: done …», «N: not done: …», «1–4: done …», or «All N items done» when N is the brief's last."""
    got = set()
    m = ALL_DONE.search(text)
    if m and nums and int(m.group(1)) == max(nums):
        got |= set(nums)
    for row in text.splitlines():
        m = ITEM_REPORT.match(row)
        if m:
            for n in ITEM_NUMS.findall(m.group(0)):
                a = [int(x) for x in re.split(r"\s*[–-]\s*", n)]
                got |= set(range(a[0], a[-1] + 1))
    return got


def items_verdict(text, nums):
    miss = sorted(nums - accounted(text, nums))
    if not miss:
        return None
    return ("Report accounts for each numbered item of the brief: «N: done <SHA|file> | not done: <why>» (or «1–4: done <SHA>»). Missing: "
            + ", ".join(map(str, miss)) + ".")


def record_paths(text, d):
    """Existing .md files named in a report (a critic / verifier record): absolute, or relative to the cwd / the project / any worktree."""
    roots = [x for x in (d.get("cwd"), os.environ.get("CLAUDE_PROJECT_DIR")) if x]
    try:
        for r in list(roots):
            roots += checkout_roots(r)
    except Exception:
        pass
    found = []
    for m in re.finditer(r"[\w./\\:~-]+\.md\b", text):
        for base in [""] + roots:
            f = os.path.join(base, m.group(0)) if base else m.group(0)
            if os.path.isfile(f):
                found.append(f)
                break
    return found[:3]


def record_verdict(text, d):
    """Verifier / critic report: the six owner-rule lines (value «n/a» allowed) stand in the report or in the record it names."""
    body = text
    for f in record_paths(text, d):
        try:
            with open(f, encoding="utf-8", errors="ignore") as fh:
                body += "\n" + fh.read(300_000)
        except OSError:
            pass
    miss = [n for n in RECORD_LINES if not re.search(r"(?im)^[\s>*_-]*" + re.escape(n) + r"[\s*_]*:", body)]
    if not miss:
        return None
    return "Record lacks owner-rule lines (value «n/a» allowed): " + "; ".join(miss) + "."


def child_checks(d, text):
    """All SubagentStop checks of one of our children → [(id, message)]."""
    agent = d.get("agent_type")
    out = []
    nums = set()
    path = d.get("agent_transcript_path")
    if agent in ("executor", "light") and path and os.path.exists(path):
        nums = brief_items(path)
    why = child_verdict(text, agent, bool(nums))
    if why:
        out.append(("child-report", why))
    if agent != "reader":
        lx = lexicon()
        for pid, msg in (lx.owner_checks(text) if lx else []):
            out.append((pid, msg))
    if nums:
        why = items_verdict(text, nums)
        if why:
            out.append(("child-items", why))
    if agent in RECORD_AGENTS:
        why = record_verdict(text, d)
        if why:
            out.append(("record-lines", why))
    return out


# ---------- events ----------

def on_prompt(d):
    ctx = []
    path = d.get("transcript_path")
    if path and os.path.exists(path):
        n = context_tokens(path)
        if n >= CTX_LIMIT:
            ctx.append(f"Context {n // 1000}k ≥ {CTX_LIMIT // 1000}k tokens. Write the handoff "
                       f"(state, open items, next step) to docs/plan/coord-handoff.md now, then KEEP WORKING the plan "
                       f"(running tasks, their next steps, the plan queue); only work outside the plan waits. Never ask the owner for /clear. "
                       f"Before the handoff: python tools/order_sweep.py → each owner decision without a card → a card (TK-1022).")
    prompt = d.get("prompt") or ""
    if limiter() and (AGENT_EVENT.search(prompt) or prompt.lstrip().startswith("Delegated task ")):  # the latter: a delegate_task child's end
        limiter().on_notification(d.get("session_id"), prompt)
    order_remember(d)
    if ctx:
        return {"hookSpecificOutput": {"hookEventName": "UserPromptSubmit", "additionalContext": "\n".join(ctx)}}
    return None


def on_pretool(d):
    hits = pretool_verdict(d)
    if not hits and limiter() and (d.get("tool_name") or "") in limiter().SPAWN_NAMES:  # a spawn that passed the brief gate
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


def on_stop(d):
    path = d.get("transcript_path")
    if limiter():
        limiter().on_stop(d.get("session_id"))
    if not path or not os.path.exists(path):
        return None
    text = d.get("last_assistant_message")
    if not isinstance(text, str):
        text = last_text(path)
    active = bool(d.get("stop_hook_active"))  # the retry after our block: never block twice, but still clear a satisfied order
    order = order_verdict(d, text, not active)
    if active or not text:
        return {"decision": "block", "reason": order} if order else None
    last_user = last_user_text(path)
    if delegated_child_reply(path, last_user):
        why = child_verdict(text)
        lex = lexicon_hits(text, path, child=True)
        why = "\n".join(m for m in [why] + lex[0] if m)
        if why:
            log_block(d, ["child-report"] + lex[2])
        return {"decision": "block", "reason": why} if why else None
    event = bool(AGENT_EVENT.search(last_user))
    hits = style_verdict(text, event)
    lex_hard, lex_soft, lex_hard_ids, lex_soft_ids = lexicon_hits(text, path, event=event)
    if lex_soft:  # a rule whose replay showed false positives: counted in the block log only, nothing is injected (owner 13.12: reminders are text rules)
        log_block(d, lex_soft_ids, "soft")
    long = length_verdict(text, event)
    if long and not ASK_DETAIL.search(last_owner_text(path)):  # owner 13.12 «нахуя это?»: a length block duplicates the reply, so it is only counted
        log_block(d, ["length"], "soft")
    status = status_verdict(text, last_user, path)
    parts = [go_verdict(text), order, status] + [h[1] for h in hits] + lex_hard
    why = "\n".join(p for p in parts if p)
    if why:
        log_block(d, [h[0] for h in hits] + lex_hard_ids + (["event-status"] if status else []))
        return {"decision": "block", "reason": why}
    return None


def on_subagent_stop(d):
    land_call("record_verdict", d)  # a verifier's `LAND <branch> <sha>` line becomes a hook-owned record (land.sh trusts only it)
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


HANDLERS = {"UserPromptSubmit": on_prompt, "Stop": on_stop, "SubagentStop": on_subagent_stop,
            "PreToolUse": on_pretool, "PostToolUse": on_posttool}


def main():
    d = json.loads(_RAW) if _RAW is not None else json.load(sys.stdin)
    fn = HANDLERS.get(d.get("hook_event_name"))
    out = fn(d) if fn else None
    if out:
        sys.stdout.write(json.dumps(out))  # ASCII-escaped: no console encoding can break the Russian text


if __name__ == "__main__":
    try:
        main()
    except Exception:
        pass
