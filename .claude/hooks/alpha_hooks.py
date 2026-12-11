"""All project hooks in one process per event (TK-1005, В-279: Orca, tokens and latency). Replaces 8 scripts
(TK-982 and earlier): every hook was its own Python start, ~0,5 s each on Windows, 6–7 per Bash call.
TK-1006 (rules audit 11.12) adds the checks that code can do better than memory: the PreToolUse handler and the style
checks of the coordinator's Stop.

Events (`.claude/settings.json`; the command runs `python -S` — no site import, 0,45 → 0,09 s on this PC):
- UserPromptSubmit — context guard (В-280, the handoff at 265k); a child result arriving → the В-264 checklist into the context.
- Stop — coordinator: message length (owner 10.12 «зачем мне это знать?», 11.12 «зачем пишешь так дохуя?»), no
  «Запускать?» for a step of the owner's own order (AGENTS.md Permission 27.11), and the style checks of preferences 4 /
  5 / 29: no bps, no bare task ids, no bare UTC, no estimate ranges, no «Согласен» opener, no AUC as a percent, no
  «Простой» after an agent event. An Orca worker session (its first message is a dispatch preamble with worker_done)
  gets the child rule instead.
- SubagentStop — our child agents (executor, verifier, critic, light): final report in English, ≤ 5 lines (В-164).
- SubagentStart / SubagentStop — also keep the child list of the Orca panel `tools/orca-children-panel/` (TK-1009): a JSON file
  `~/.alpha/children.json` (agent id, type, title, model, start / end, first word of the report); the hook prints nothing.
- PreToolUse (matchers Bash, PowerShell, Agent, artifact writes) — ONE handler: the shell guard (force-push, local
  browser automation, forbidden host, Sofia owner services (В-154), pkill on srv, --store-verify, ssh+sleep polling, recursive delete of protected
  data), the spawn gate (title «role · TK-N · topic · vN», an owner quote in the brief, Thesis / Vessel / Ceiling of an
  executor), the artifact gate (a page only on the owner's request). Blocks are logged to ~/.claude/alpha-hook-blocks.jsonl.
Escapes: «Подробно по запросу:» / «Detail on request:» (length), «Owner decision: …» (go-question), «Reason: …» (child),
ids and bps in `backticks` or «…» (style), «Owner words: n/a — reason» / «Row: n/a — reason» (spawn), «Owner delete: «…»»
(delete), «Owner asked: «…»» (artifact). Any failure of the hook itself = pass (never block work on a hook bug)."""
import sys

_RAW = None
# PreToolUse is called on every shell command: a call that cannot hit a rule leaves before json / re are imported
_TRIGGERS = ("kill", "store-verify", "push", "headless", "playwright", "puppeteer", "139.99", "docker", "solta", "sleep", "storagebox", "u677479", "/box/",
             "collect", "tick-store", "liq-vendor", "/data/bnws", "/data/bbws", "/data/health", "/data/p42", "/data/srv-cold", '"Agent"', '"Task"',
             "claude-artifacts")  # every pattern below needs one of these words; `ssh`, `rm` alone are not enough
if __name__ == "__main__":
    _RAW = sys.stdin.read()
    if '"PreToolUse"' in _RAW and not any(t in _RAW for t in _TRIGGERS):
        sys.exit(0)

import json
import os
import re

CTX_LIMIT = 265_000  # В-280 (owner 11.12): one threshold — the handoff; replaces В-161's 260k handoff / 265k clear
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


# ---------- coordinator style (preferences 4 / 5 / 29; audit rows O02 O05 O12 O13 M04 E01 E38) ----------
# Replayed over the week's 1 548 coordinator messages before enabling (docs/findings/rules-audit-2026-12-11.md):
# the three patterns that fired on ordinary words («стоит», «дн», «держится на N стопах») are NOT here.

BPS = re.compile(r"\bbps?\b", re.I)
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
        out.append(("bps", "Owner rule (19.11 «я в бп не понимаю»): $ and % of the $500 margin, never bps. Rewrite in $ and %; "
                           "a bps figure only inside `backticks`."))
    if BARE_ID.search(bare):
        out.append(("bare-id", "Owner rule (03.12 «не признаю задачи», 11.12 «нормально можно написать?»): no bare task / decision "
                               "number (TK-, В-, G-) — say what it is in trading words; an id only in `backticks` or «…»."))
    if any(UTC.search(ln) and "GMT+4" not in ln for ln in lines):
        out.append(("utc", "Owner rule (22.09): the owner's clock is GMT+4; no bare UTC / «…Z» times."))
    if any(ESTIMATE_RANGE.search(ln) and ESTIMATE_LINE.search(ln) for ln in lines):
        out.append(("estimate-range", "Owner rule (28.11, 01.12): a deadline question gets ONE nearest clock time in GMT+4, "
                                      "labelled «оценка»; no ranges."))
    first = re.sub(r"^[\s>*_#-]+", "", lines[0]) if lines else ""
    if AGREE_OPEN.search(first) and not re.search(r"\d", first):
        out.append(("agree-opener", "В-277 (11.12 «ты рил согласился потому что я так сказал?»): the first line is what the checked "
                                    "numbers say, with the number — not «Согласен / Ты прав». No numbers → «не посчитано»."))
    if AUC.search(bare) and "из 100" not in bare:
        out.append(("auc", "Owner rule (10.12 «заливал что угадывает с 90%»): a model claim = «из 100 сигналов верны N» + the base "
                           "rate; AUC never as a percent."))
    if agent_event and (IDLE_FIRST.search(first) or IDLE_PHRASE.search(bare)):
        out.append(("idle", "Owner rule (22.11, 10.12 «зачем мне это знать?»): an agent event with no result or decision gets NO "
                            "owner text — no «Простой», «waiting:», «ещё идёт», «critic PASS». Write nothing or the result only."))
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
    if not any(t in cmd for t in _TRIGGERS):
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
        if v == "ssh" and KILL_BY_NAME.search(sg) and "13.140.29.171" not in sg:  # Sofia builds are not srv
            out.append(("pkill-srv", "AGENTS.md Pitfalls (19.11, it killed someone else's run TK-599): on srv no pkill / killall by "
                                     "name — `systemctl stop <your own unit>`."))
        if v in ("ssh", "scp", "rsync", "sftp", "curl", "wget", "ping", "nc", "telnet") and FORBIDDEN_HOST.search(sg):
            out.append(("forbidden-host", "AGENTS.md Machines (В-102, В-104): the old collector 139.99.91.22 is not used."))
        if v == "ssh" and "13.140.29.171" in sg and SOFIA_OWNER.search(sg):
            out.append(("sofia-owner-services", "Owner rule В-154 (13.11): Solta and docker services on VPS Sofia are the owner's — do not stop, "
                                                "remove, restart or prune them; reading (docker ps, logs) is fine."))
        if v not in TEXTUAL and v != "ssh" and BROWSER.search(plain):
            out.append(("local-browser", "Preferences 8 (28.09 «зачем на моей машине»): no headless browser or Playwright on the owner's "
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
            out.append(("ssh-poll", "Preferences 33: no ssh + sleep polling loop — wait with `tools/srv-wait.sh` in the background "
                                    "(docs/COMMANDS.md, «Waiting»)."))
            break
    return out


def spawn_verdict(inp):
    """[(pattern id, message)] for the Agent tool: executor / verifier / critic spawns only."""
    kind = inp.get("subagent_type")
    desc, prompt = inp.get("description"), inp.get("prompt")
    if kind not in SPAWN_ROLE or not isinstance(desc, str) or not isinstance(prompt, str):
        return []
    out = []
    if not re.fullmatch(SPAWN_ROLE[kind] + r" · TK-\d+ · [a-z0-9]+(?:-[a-z0-9]+)* · v\d+", desc.strip()):
        out.append(("spawn-title", "Preferences 17 (16.11): the Agent description is «%s · TK-<N> · <topic-kebab> · v<N>» — the TK of the "
                                   "task itself, one topic name, the same TK and vN for executor and verifier." % SPAWN_ROLE[kind]))
    if not OWNER_QUOTE.search(prompt) and not OWNER_NA.search(prompt):
        out.append(("spawn-quote", "Preferences 18, 26 (08.12 «нахуй ты теневика включил»): the brief is the owner's words verbatim in "
                                   "«…» plus context. A task of your own: a line «Owner words: n/a — <reason>»."))
    if kind == "executor" and not ROW_NA.search(prompt) and not all(
            re.search(w + r"\s*:", prompt) for w in ("Thesis", "Vessel", "Ceiling")):
        out.append(("spawn-row", "В-272, В-276 (no row — no task): an executor brief carries «Thesis:» (one line), «Vessel:» and "
                                 "«Ceiling:» (docs/research/VESSELS.md § 2, counted before the run), or «Row: n/a — code only»."))
    return out


def last_owner_text(path):
    """The last real owner message of the session (agent events and Orca mail skipped)."""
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


def pretool_verdict(d):
    tool, inp = d.get("tool_name") or "", d.get("tool_input") or {}
    if not isinstance(inp, dict):
        return []
    if tool in SHELL_TOOLS:
        return shell_verdict(inp.get("command") or "")
    if tool in SPAWN_TOOLS:
        return spawn_verdict(inp)
    if tool.startswith("mcp__claude-artifacts__"):
        return artifact_verdict(d)
    return []


def log_block(d, hits):
    """One JSON line per block: the base of the weekly validation count (tools/rules-validate.py)."""
    if BLOCK_LOG.lower() == "off":
        return
    try:
        import time
        os.makedirs(os.path.dirname(BLOCK_LOG), exist_ok=True)
        with open(BLOCK_LOG, "a", encoding="utf-8") as f:
            for pid in hits:
                f.write(json.dumps({"t": time.strftime("%Y-%m-%dT%H:%M:%S"), "event": d.get("hook_event_name"), "hook": pid,
                                    "session": d.get("session_id")}) + "\n")
    except Exception:
        pass


# ---------- children panel state (TK-1009: the Orca sidebar panel `tools/orca-children-panel/` reads this file) ----------
# SubagentStart / SubagentStop write one row per child into a JSON file outside the repo; nothing is printed (0 tokens).
# The title, model and type are not in the hook input: Claude Code writes `<session>/subagents/agent-<id>.meta.json`
# (agentType, description = the Agent call's title, model, toolUseId) beside every child's transcript.
STATE_KEEP_MS = 3 * 24 * 3600 * 1000
MODEL_ID = re.compile(r"claude-([a-z]+)-(\d+)-(\d+)")


def children_path():
    return os.environ.get("ALPHA_CHILDREN_FILE") or os.path.join(os.path.expanduser("~"), ".alpha", "children.json")


def _json_file(path):
    try:
        with open(path, encoding="utf-8") as f:
            v = json.load(f)
        return v if isinstance(v, dict) else {}
    except (OSError, ValueError):
        return {}


def child_meta(d, agent_id):
    """meta.json of a child: beside its transcript, or under the parent session's folder."""
    cands = []
    ap = d.get("agent_transcript_path")
    if isinstance(ap, str) and ap.endswith(".jsonl"):
        cands.append(ap[:-6] + ".meta.json")
    tp = d.get("transcript_path")
    if isinstance(tp, str) and tp.endswith(".jsonl"):
        cands.append(os.path.join(tp[:-6], "subagents", "agent-%s.meta.json" % agent_id))
    for c in cands:
        m = _json_file(c)
        if m:
            return m
    return {}


def parent_spawn(d, taken):
    """Fallback when meta.json is not written yet: the newest Agent call of the parent transcript of this type that no
    other row has claimed (the hook runs after the model's message with the tool_use is on disk)."""
    tp = d.get("transcript_path")
    if not (isinstance(tp, str) and os.path.exists(tp)):
        return {}
    for e in reversed(list(_entries(tp, 400_000))):
        for c in (e.get("message") or {}).get("content") or []:
            if isinstance(c, dict) and c.get("type") == "tool_use" and c.get("name") in SPAWN_TOOLS and c.get("id") not in taken:
                inp = c.get("input") or {}
                if inp.get("subagent_type") == d.get("agent_type"):
                    return {"description": inp.get("description"), "model": inp.get("model"), "toolUseId": c.get("id")}
    return {}


def model_label(*names):
    """claude-sonnet-5-5 -> «Sonnet 5.5»; an alias («opus») -> «Opus»."""
    for n in names:
        m = MODEL_ID.fullmatch(n) if isinstance(n, str) else None
        if m:
            return "%s %s.%s" % (m.group(1).capitalize(), m.group(2), m.group(3))
    for n in names:
        if isinstance(n, str) and n.isalpha() and n != "inherit":
            return n.capitalize()
    return ""


def first_word(text):
    for line in (text or "").splitlines():
        m = re.search(r"[^\W\d_]+", line) if line.strip() else None
        if m:
            return m.group(0)[:12]
    return ""


def _first_stamp(path):
    """The first entry's ISO time of a child transcript, in epoch ms (0 = unknown)."""
    try:
        with open(path, "rb") as f:
            line = f.readline(200_000).decode("utf-8", "ignore")
        ts = json.loads(line).get("timestamp")
        import datetime
        return int(datetime.datetime.fromisoformat(ts.replace("Z", "+00:00")).timestamp() * 1000)
    except Exception:
        return 0


def update_children(fn):
    """Read-modify-write of the state file under a lock file; a lock held > 3 s is stale, a lock never obtained = go on."""
    import time
    path = children_path()
    os.makedirs(os.path.dirname(path), exist_ok=True)
    lock, held = path + ".lock", False
    for _ in range(40):
        try:
            os.close(os.open(lock, os.O_CREAT | os.O_EXCL | os.O_WRONLY))
            held = True
            break
        except OSError:
            try:
                if time.time() - os.path.getmtime(lock) > 3:
                    os.remove(lock)
            except OSError:
                pass
            time.sleep(0.025)
    try:
        agents = _json_file(path).get("agents")
        agents = agents if isinstance(agents, dict) else {}
        fn(agents)
        now = int(time.time() * 1000)
        agents = {k: r for k, r in agents.items() if now - (r.get("end") or r.get("start") or 0) < STATE_KEEP_MS}
        tmp = "%s.%d.tmp" % (path, os.getpid())
        with open(tmp, "w", encoding="utf-8") as f:
            json.dump({"v": 1, "agents": agents}, f, ensure_ascii=False)
        os.replace(tmp, path)
    finally:
        if held:
            try:
                os.remove(lock)
            except OSError:
                pass


def _fill(row, d, meta):
    row["type"] = row.get("type") or d.get("agent_type") or meta.get("agentType") or ""
    row["desc"] = row.get("desc") or meta.get("description") or ""
    row["model"] = row.get("model") or model_label(meta.get("model"), meta.get("pickedEffortModel"))
    row["tool_use"] = row.get("tool_use") or meta.get("toolUseId") or ""


def track_start(d):
    import time
    aid = d.get("agent_id")
    if not isinstance(aid, str) or not aid:
        return
    meta = child_meta(d, aid)

    def put(agents):
        if not meta.get("description"):
            taken = {r.get("tool_use") for r in agents.values()}
            meta.update({k: v for k, v in parent_spawn(d, taken).items() if v})
        row = agents.setdefault(aid, {"id": aid, "start": int(time.time() * 1000), "end": None, "result": ""})
        row["session"] = d.get("session_id") or ""
        _fill(row, d, meta)
    update_children(put)


def track_stop(d, text):
    import time
    aid = d.get("agent_id")
    if not isinstance(aid, str) or not aid:
        return
    meta = child_meta(d, aid)
    ap = d.get("agent_transcript_path")

    def put(agents):
        row = agents.get(aid)
        if row is None:  # the hook came after the child began: take its first entry's time
            began = _first_stamp(ap) if isinstance(ap, str) else 0
            row = agents.setdefault(aid, {"id": aid, "start": began or int(time.time() * 1000), "end": None, "result": ""})
        _fill(row, d, meta)
        row["end"] = int(time.time() * 1000)
        row["result"] = first_word(text)
    update_children(put)


# ---------- events ----------

def on_prompt(d):
    ctx = []
    path = d.get("transcript_path")
    if path and os.path.exists(path):
        n = context_tokens(path)
        if n >= CTX_LIMIT:
            ctx.append(f"Context {n // 1000}k ≥ {CTX_LIMIT // 1000}k tokens. Stop starting new work: write the handoff "
                       f"(state, open items, next step) to docs/plan/coord-handoff.md now; never ask the owner for /clear.")
    prompt = d.get("prompt") or ""
    if AGENT_EVENT.search(prompt) and not WORKER_PREAMBLE.search(prompt):
        ctx.append(CHECK)
    if ctx:
        return {"hookSpecificOutput": {"hookEventName": "UserPromptSubmit", "additionalContext": "\n".join(ctx)}}
    return None


def on_pretool(d):
    hits = pretool_verdict(d)
    if not hits:
        return None
    log_block(d, [h[0] for h in hits])
    return {"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "deny",
                                   "permissionDecisionReason": "\n".join(h[1] for h in hits)}}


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
        event = bool(AGENT_EVENT.search(last_user_text(path)))
        hits = style_verdict(text, event)
        parts = [length_verdict(text, event), go_verdict(text)] + [h[1] for h in hits]
        why = "\n".join(p for p in parts if p)
        if hits:
            log_block(d, [h[0] for h in hits])
    return {"decision": "block", "reason": why} if why else None


def on_subagent_stop(d):
    text = d.get("last_assistant_message")
    if not isinstance(text, str):
        path = d.get("agent_transcript_path")
        text = last_text(path) if path and os.path.exists(path) else ""
    block = None
    if not d.get("stop_hook_active") and d.get("agent_type") in CHILD_AGENTS:
        why = child_verdict(text) if text else None
        block = {"decision": "block", "reason": why} if why else None
    if block is None:  # a blocked report means the child keeps working: it is still running
        try:
            track_stop(d, text)
        except Exception:
            pass
    return block


def on_subagent_start(d):
    try:
        track_start(d)
    except Exception:
        pass
    return None  # prints nothing: 0 model tokens (owner 11.12 «если токены уйдут на постройку и больше не будут тратиться»)


HANDLERS = {"UserPromptSubmit": on_prompt, "Stop": on_stop, "SubagentStart": on_subagent_start, "SubagentStop": on_subagent_stop,
            "PreToolUse": on_pretool}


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
