"""The alpha project hook entry (TK-1005, TK-1063). ONE codebase: the generic rules (child reports, coordinator length / go-question / agree-opener,
spawn gate, force-push, artifact gate, child limit, owner lexicon) are `tools/portable-workflow/hooks/workflow_hooks.py` and its modules; this file
imports them from the repo (path relative to this file, so it works in every worktree) and adds ONLY what is alpha's own:
the style of the owner-facing reply (bps, task ids, UTC, AUC), the shell guard of the machines (local cargo / browser, Sofia owner services, pkill on srv,
the old collector, raw-dataset delete, store-verify, ssh+sleep polling), the executor brief of the research (`Type: run`: Thesis, registered run: critic PASS, fee,
window), the trunk gate of `land_gate.py`, and the pending owner order (TK-1022: a decision said in chat must become a card).
Events (`.claude/settings.json`; `python -S`): UserPromptSubmit, Stop, SubagentStop, PreToolUse, PostToolUse, PostToolUseFailure (a failed spawn frees its slot) — each one process, the handlers are the base's.
Escapes: «Подробно по запросу:» (length), «Owner decision: …» (go-question), «Reason: …» (child), «Owner words: n/a — reason» (spawn),
«Owner delete: «…»», «Owner asked: «…»», «Не решение: reason» (a pending owner order); ids and bps in `backticks` or «…» (style).
Any failure of a check = pass. The base missing / broken = one loud stderr line, every event passes except a PreToolUse line that holds a guarded word (denied: a
guard that is off must not look like a pass). Names the tests and tools read (`H.on_stop`, `H.child_verdict` …) resolve to the base module (`__getattr__`)."""
import sys

_STDIN = None
_PY_PASS_TRIGGERS = ("aggtrades", "cryptohft", "orderbook", "bookdepth", "multiprocessing", "processpool", "numba", "fromfile", "memmap", "tick_store", "grid.npy")  # В-367 python_pass below (`tick-store` is an _ALPHA_TRIGGERS word)
_CAP_TRIGGERS = ("pytest", "cargo", "vps-check", "land.sh")  # TK-1087 output-cap rule (output_cap_pretool below)
# PreToolUse is called on every shell command: a call that cannot hit a rule leaves before json / re are imported
_ALPHA_TRIGGERS = ('"agent_id"', "handoff.md", "timeout", "kill", "store-verify", "push", "headless", "playwright", "puppeteer", "139.99", "docker", "solta", "sleep", "storagebox", "u677479", "/box/",
             "collect", "tick-store", "liq-vendor", "/data/bnws", "/data/bbws", "/data/health", "/data/p42", "/data/srv-cold", '"Agent"', '"Task"',
             "claude-artifacts", "send_to_user", "delegate_task", "t3_thread_launch", "create_threads", "cargo", "merge", "pull", "reset", "update-ref", "branch -", "checkout", "switch", "commit", "cherry-pick", "rebase", "revert", "alpha-", "alpha_", "claude/*", "claude\\\\*", "delegate-", "delegate_", "HOME", "USERPROFILE", " am ", "land.sh", "fetch", "land-token", "land_token")  # (TK-1085: `git fetch -u` on the trunk, the landing token file; TK-1092 v2: `alpha-` / `alpha_` also reach a GLOB of the records name, `claude/*` the glob over its directory) every pattern below needs one of these words; `ssh`, `rm` alone are not enough
if __name__ == "__main__":
    _STDIN = sys.stdin.read()
    if '"PreToolUse"' in _STDIN and not any(t.lower() in _STDIN.lower() for t in _ALPHA_TRIGGERS + _CAP_TRIGGERS + _PY_PASS_TRIGGERS):  # case-insensitive: `GIT.EXE`
        sys.exit(0)

import json
import os
import re

_HERE = os.path.dirname(os.path.abspath(__file__))


def _load_base():
    """workflow_hooks.py next to this file (an installed copy) or in tools/portable-workflow/hooks/ of the repo."""
    import importlib.util
    for p in (os.path.join(_HERE, "workflow_hooks.py"), os.path.join(_HERE, "..", "..", "tools", "portable-workflow", "hooks", "workflow_hooks.py")):
        if os.path.exists(p):
            spec = importlib.util.spec_from_file_location("workflow_hooks", p)
            mod = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(mod)
            if mod.SC is None:
                raise ImportError("shared_checks.py missing or broken next to " + p)
            return mod
    raise ImportError("workflow_hooks.py not found next to the hook or in tools/portable-workflow/hooks/")


try:
    W = _load_base()
except Exception as _e:
    if __name__ != "__main__":
        raise
    sys.stderr.write("alpha_hooks: HOOK BROKEN, checks are OFF: %s\n" % _e)
    try:
        _ev = json.loads(_STDIN or "{}").get("hook_event_name")
    except Exception:
        _ev = None
    if _ev == "PreToolUse":  # fail-closed: the shell guards (force-push, trunk) and the spawn checks live in the base
        sys.stdout.write(json.dumps({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "deny",
                                                            "permissionDecisionReason": "хук сломан: shared_checks"}}))
    sys.exit(0)

SC = W.SC


def __getattr__(name):  # PEP 562: the base module (then shared_checks) owns every name this file does not define
    if name == "BLOCK_LOG":
        return W.block_log()
    for m in (W, SC):
        if hasattr(m, name):
            return getattr(m, name)
    raise AttributeError(name)


# ---------- the base's PROJECT block ----------
W.LOG_ENV, W.LOG_NAME = "ALPHA_HOOK_LOG", "alpha-hook-blocks.jsonl"
W.CHILD_TAG = "В-164 "
W.SPAWN_TITLE = r" · TK-\d+ · [a-z0-9]+(?:-[a-z0-9]+)* · v(\d+)"  # the TK of the task itself (poteto-mode «Child agents»)
W.STRICT_ROLES = W.FORCE_PUSH_ANY = W.RENT = True
W.HANDOFF_TO = ".claude/handoff.md"  # UNTRACKED and gitignored (TK-1079): a tracked file dirtied the trunk and every landing refused; the repo's own state is printed by SessionStart
W.HANDOFF_NOTE = " Before the handoff: python tools/order_sweep.py → each owner decision without a card → a card (TK-1022)."
W._MODS["land_gate"] = None  # the base's portable land gate is off: alpha's own `land_gate.py` is registered below

# ---------- coordinator style (preferences 4 / 5 / 29; audit rows O02 O05 O12 O13 M04 E01 E38) ----------
# Replayed over the week's 1 548 coordinator messages before enabling (docs/findings/rules-audit-2026-12-11.md):
# the three patterns that fired on ordinary words («стоит», «дн», «держится на N стопах») are NOT here.

BPS = re.compile(r"\bbps?\b", re.I)
OWNER_FACING = re.compile(r"[А-Яа-яЁё]{3,}")  # a reply the owner reads is Russian
BARE_ID = re.compile(r"\b(?:TK|G)-\d+|(?<![\wА-Яа-яЁё])[ВB]-\d+")
UTC = re.compile(r"\bUTC\b|\b\d{1,2}:\d{2}\s?Z\b")
AUC = re.compile(r"\bAUC\b|угадыва\w*[^.\n]{0,60}\d+\s*%", re.I)
IDLE_FIRST = re.compile(r"^\W*Простой\b(?!\s*:)", re.I)  # «Простой: <причина>» is the escape of the load check (portable load_check.py): never a status
IDLE_PHRASE = re.compile(r"ещё идёт|еще идёт|\bwaiting:|\b(?:critic|критик)\s+PASS\b", re.I)


def bare_text(text):
    """The message without code, owner quotes and links: what the owner reads as our own words."""
    t = re.sub(r"```.*?```", "", text, flags=re.S)
    return re.sub(r"«[^»]*»|`[^`]*`|\[[^\]]*\]\([^)]*\)", "", t)


def style_verdict(text, agent_event):
    """[(pattern id, message)] — why the coordinator's message is returned; [] — passes. The base's agree-opener / promise are repeated here (one list for
    callers); the Stop handler keeps one line per id."""
    bare = bare_text(text)
    lines = [ln for ln in bare.splitlines() if ln.strip()]
    out = []
    if BPS.search(bare):
        out.append(("bps", "Без bps — $ и %."))
    if BARE_ID.search(bare) and OWNER_FACING.search(bare):  # English text (a brief for a child, a file) needs the ids
        out.append(("bare-id", "Без голых номеров задач — словами."))
    if any(UTC.search(ln) and "GMT+4" not in ln for ln in lines):
        out.append(("utc", "Время в GMT+4, не UTC."))
    first = re.sub(r"^[\s>*_#-]+", "", lines[0]) if lines else ""
    for pid, why in (("agree-opener", W.agree_verdict(text)), ("promise", SC.promise_verdict(text))):  # promise = В-307 (owner 14.12); estimate ranges: owner_lexicon.time_checks
        if why:
            out.append((pid, why))
    if AUC.search(bare) and "из 100" not in bare:
        out.append(("auc", "Модель — «из 100 сигналов верны N», не AUC."))
    if agent_event and (IDLE_FIRST.search(first) or IDLE_PHRASE.search(bare)):
        out.append(("idle", "Без «ещё идёт» — только результат."))
    return out


W.STYLE_EXT.append(style_verdict)

# ---------- the shell guard of the machines (TK-1006; the force-push is the base's, FORCE_PUSH_ANY) ----------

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
SCRATCH = re.compile(r"(?i)(?:^|[-_./])(?:tmp|test|bench|scratch|smoke)(?![A-Za-z])")  # an agent's own throwaway dir on the box
DELETE_ESCAPE = re.compile(r"Owner delete\s*:\s*«[^»]{3,}»", re.I)

def deletes_dataset(text):
    """A delete verb and a raw-dataset token anywhere in the text (/box/ tokens named tmp / test / bench are the agents' own)."""
    if not DELETE_VERB.search(text):
        return False
    if BARE_ARG.search(text):
        return True
    return any(not (m.group(0).startswith("/box/") and SCRATCH.search(m.group(0))) for m in PROTECTED.finditer(text))


def shell_alpha(cmd, cwd=None):
    """[(pattern id, message)] — why a shell command is refused on this project's machines; [] — passes."""
    if not any(t.lower() in cmd.lower() for t in _ALPHA_TRIGGERS):
        return []
    body = SC.strip_heredocs(cmd)
    segs = SC.split_segments(body)
    flat = SC.QUOTED.sub('""', body)
    out = []
    # a command line that runs only text / read programs (git, grep, echo, cat …) may quote anything; message arguments of chron.py /
    # kb.py / git commit / gh are text too
    scan = "" if all(SC.verb(sg) in SC.TEXTUAL for sg in segs) else FLAG_ALONE.sub('""', MSG_ARG.sub(" ", body))
    for sg in segs:
        v = SC.verb(sg)
        plain = SC.QUOTED.sub('""', sg)
        if v == "cargo":  # owner 28.09 «зачем на моей машине»: builds and tests only on Sofia / srv; `ssh host cargo …` has the verb ssh and passes
            words = SC.unquote_words(sg).split()  # after `cargo`: VAR=x / time / sudo may stand before it
            at = next((i for i, t in enumerate(words) if re.sub(r"\.exe$", "", t.replace("\\", "/").rsplit("/", 1)[-1].lower()) == "cargo"), 0)
            toks = [t for t in words[at + 1:] if not t.startswith("+")]
            sub = next((t for t in toks if not t.startswith("-")), "")
            if sub in CARGO_LOCAL:
                out.append(("local-cargo", "Owner rule 28.09 («зачем на моей машине»): no cargo build / test / run / clippy on the owner's PC — "
                                           "push the branch: GitHub CI is the gate (В-355; `gh run list --branch <b> --limit 4`); a binary for a run is built on srv."))
        if v == "ssh" and KILL_BY_NAME.search(sg) and "13.140.29.171" not in sg:  # Sofia builds are not srv
            out.append(("pkill-srv", "AGENTS.md Pitfalls (19.11, it killed someone else's run TK-599): on srv no pkill / killall by "
                                     "name — `systemctl stop <your own unit>`."))
        if v in ("ssh", "scp", "rsync", "sftp", "curl", "wget", "ping", "nc", "telnet") and FORBIDDEN_HOST.search(sg):
            out.append(("forbidden-host", "AGENTS.md Machines (В-102, В-104): the old collector 139.99.91.22 is not used."))
        if v == "ssh" and "13.140.29.171" in sg and SOFIA_OWNER.search(sg):
            out.append(("sofia-owner-services", "Owner rule В-154 (13.11): Solta and docker services on VPS Sofia are the owner's — do not stop, "
                                                "remove, restart or prune them; reading (docker ps, logs) is fine."))
        if v not in SC.TEXTUAL and v != "ssh" and BROWSER.search(plain):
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


W.SHELL_EXT.append(shell_alpha)

# ---------- the executor brief of the research (В-272, В-282, В-297, В-305; RULEBOOK §2–§3) ----------

RUN_STRICT = re.compile(r"run it strictly|registered run", re.I)  # inside a `Type: run` brief: the pre-registered protocol run (RULEBOOK §2-§3) also names critic / fee / window
CRITIC_LINE = re.compile(r"^Critic:\s*(\S+\.md)", re.M)
CRITIC_NA = re.compile(r"^Critic:\s*n/a\s*[—-]\s*rerun of frozen P-\d+", re.M | re.I)
FEE_LINE = re.compile(r"^Fee:\s*\S", re.M)
WINDOW_LINE = re.compile(r"^Window:\s*(\S[^\n]*)", re.M)
FULL_WINDOW = re.compile(r"2025-06-28|28\.06\.2025|all data|все данные", re.I)

def critic_passes(path_text):
    """The review file named in a run brief exists in some tree of the repo and says PASS."""
    root = os.environ.get("CLAUDE_PROJECT_DIR") or os.getcwd()
    try:
        roots = SC.checkout_roots(root)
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

DROPS_POINTER = r"(?:\bPS-\d+\b|§\s*\d[\w.]*|[\w./-]*[\w-]\.(?:md|tsv|csv|txt|json|rs|py|toml|ya?ml)\b)"  # a section PS-N, a § number, or a file with its extension
DROPS_LINE = re.compile(r"^Drops:[ \t]*(?:none\b|[^\n]*" + DROPS_POINTER + ")", re.M | re.I)  # В-350: `Drops: none` or a line that POINTS to the «Drop basis» table (a bare «Drop basis» is no pointer)
DROPS_KINDS = ("executor", "critic", "turbo-critic")

def brief_alpha(kind, prompt):
    """Executor brief: `Type: run` carries «Thesis:» (the project's thesis rule, В-272 / В-282) and «Drops:» (В-350: no unchecked condition of ours drops trades), a registered run its critic PASS / fee / window; a pasted preferences.md is a paste."""
    out = []
    if kind in DROPS_KINDS and SC.brief_type(prompt) == "run" and not DROPS_LINE.search(prompt):
        out.append(("spawn-drops", "В-350: a «Type: run» brief carries «Drops: none» or «Drops: <path / § / PS-N of the «Drop basis» table of the protocol>» "
                                   "(every condition that removes a trade / cell: whose notion, formula, checked as a detector, count removed)."))
    if kind == "executor" and SC.brief_type(prompt) == "run":
        if not re.search(r"^Thesis\s*:", prompt, re.M):
            out.append(("spawn-thesis", "В-272, В-282 (no thesis, no run): a «Type: run» brief carries «Thesis:» (one line: what we see → what we do → "
                                        "why money comes; the VESSELS row is guidance, not a gate)."))
        if RUN_STRICT.search(prompt):
            out += run_brief_verdict(prompt)
    if "THE MAIN ORDER (В-277" in prompt and len(prompt) <= SC.BRIEF_MAX:
        out.append(("spawn-paste", "Бриф — указатели на файлы, не вставка (вставлен preferences.md): «Read <path>»."))
    return out


W.BRIEF_EXT.append(brief_alpha)


# ---------- the critic's record line «Drop basis:» (В-350): alpha only, never in the portable record lines ----------

DROP_RECORD_AGENTS = ("critic", "turbo-critic")
DROP_RECORD_LINE = re.compile(r"(?im)^[\s>*_-]*Drop basis[\s*_]*:[ \t*_]*(.*)$")
DROP_RECORD_MSG = "Record lacks «Drop basis: N conditions, M checked as detectors, K only label» (numbers, or «n/a — <reason>»; В-350)."


def drop_record_missing(body):
    """True when no line `Drop basis:` has a number (outside ids) or «n/a — <reason>» (the same value rule as the critic's axis lines)."""
    return not any(SC._axis_value_ok(v) for v in DROP_RECORD_LINE.findall(body))


def child_drop_basis(d, text):
    """A critic / turbo-critic final report: the line stands in the report or in the record it names (В-350). A failure of the check = pass."""
    if d.get("agent_type") not in DROP_RECORD_AGENTS:
        return []
    try:
        body = text
        for f in SC.record_paths(text, d):
            try:
                with open(f, encoding="utf-8", errors="ignore") as fh:
                    body += "\n" + fh.read(300_000)
            except OSError:
                pass
        return [("record-drop-basis", DROP_RECORD_MSG)] if drop_record_missing(body) else []
    except Exception:
        return []


W.CHILD_EXT.append(child_drop_basis)

# ---------- the trunk gate (`land_gate.py` next to this file: master moves only via tools/land.sh) ----------

def land_call(fn, *a):  # a failure of the module = pass
    try:
        if _HERE not in sys.path:
            sys.path.insert(0, _HERE)
        import land_gate
        return getattr(land_gate, fn)(*a)
    except Exception:
        return None


def land_pretool(d):
    tool, inp = d.get("tool_name") or "", d.get("tool_input") or {}
    if not isinstance(inp, dict):
        return []
    if tool in W.SHELL_TOOLS:
        return land_call("hits", inp.get("command") or "", d.get("cwd"), SC.split_segments, SC.git_sub, SC.unquote_words, 0, SC.read_only_command) or []
    if tool in ("Write", "Edit", "MultiEdit", "NotebookEdit"):
        return land_call("file_hits", tool, inp) or []
    return []


W.PRETOOL_EXT.append(land_pretool)


# ---------- no computing pass in Python (В-339, В-367): the order stood in the agent files only, and on 22.12 the coordinator had written 64 Python passes over the tape / the book ----------

# plain strings, compiled on the first use: an owner message pays for no pattern of this check (the CompileCount test)
PY_PASS = (r"(?i)tick[-_]store|aggTrades|cryptohft|order_?book\b|bookDepth|\bmultiprocessing\b|ProcessPool|\bnumba\b|np\.(?:fromfile|memmap)|\bgrid\.npy")  # raw market data, or the tools a heavy pass needs
PY_CODE = r"""(?m)(?:^|;)\s*(?:import\s+[\w.]+\s*(?:$|[,;#"']|as\b)|from\s+[\w.]+\s+import\b)"""  # code, not prose that starts with «import of …» / «from now on»
PY_GLUE = (r"(?i)#[ \t]*Glue:[ \t]*\S+(?:[ \t]+\S+){3,}")  # on one line: a reason of at least four words
PY_FREE_PATH = (r"(?i)(?:^|/)(?:tests?|\.claude/hooks|tools/portable-workflow)/|(?:^|/)test_[^/]*\.py$")
PY_INLINE = r"(?i)\bpython[\w.]*\b|\.py\b"
PY_PASS_MSG = ("Owner rule В-339 / В-367 («все долэно быть на раст за исключением мелких скриптов который не влияют ни на что»): a pass over the tape, the tick store or the "
               "order book is Rust under src/, never Python. A small script no number rests on: add the line `# Glue: <what it reads and why nothing rests on it>`.")


def python_pass_verdict(tool, inp):
    """A Python file written, or Python code inside a shell command, that reads raw market data or starts a worker pool."""
    if tool in W.SHELL_TOOLS:
        text = inp.get("command") or ""
        if not re.search(PY_INLINE, text) or not re.search(PY_CODE, re.sub(r"""(\s-c\s+)["']""", r"\1\n", text)):
            return []
    else:
        path = str(inp.get("file_path") or "").replace("\\", "/")
        if not path.lower().endswith(".py") or re.search(PY_FREE_PATH, path):
            return []
        text = "\n".join([inp.get("content") or "", inp.get("new_string") or ""] + [e.get("new_string") or "" for e in inp.get("edits") or [] if isinstance(e, dict)])
    return [("python-pass", PY_PASS_MSG)] if re.search(PY_PASS, text) and not re.search(PY_GLUE, text) else []


def python_pass_pretool(d):
    tool, inp = d.get("tool_name") or "", d.get("tool_input") or {}
    if not isinstance(inp, dict) or not (tool in W.SHELL_TOOLS or tool in ("Write", "Edit", "MultiEdit")):
        return []
    return python_pass_verdict(tool, inp)


W.PRETOOL_EXT.append(python_pass_pretool)


# ---------- the output-cap guard (TK-1087): `bashOutputMaxChars` 11000 keeps only the HEAD of a failed command's output ----------
# Measured on Claude Code 2.1.346: a failed command over the cap arrives as its first 11000 characters, the last line (the test summary) lost, no file path.
# So a foreground pytest / cargo / vps-check / land.sh writes to a file and the child reads its tail; a background run is written to a file by the harness.
CAP_MSG = ("A foreground pytest / cargo / vps-check / land.sh must write to a file (a failed run over 11000 characters loses its tail): "
           "`cmd > f.log 2>&1; echo \"exit=$?\"; tail -n 30 f.log`; `-q` on one test file piped to `tail` is fine.")
CAP_SEP = re.compile(r"(\|\||&&|[;|\n&])")
CAP_FD_DUP = re.compile(r"(\d*)>&(\d+|-)")
CAP_REDIR = re.compile(r"(\d*|\*)>>?\s*([^\s;&|<>()\x00]+)")  # fd "" / 1 / * = stdout (2> is stderr only); `&>` is rewritten to `1>` before
CAP_WRAP = ("time", "sudo", "env", "nohup", "exec", "command", "nice")
CAP_SCRIPTS = ("vps-check.sh", "land.sh")
CAP_DRY = {"--check", "--sweep", "--cleanup"}  # land.sh modes that print a few lines and change nothing without --apply
CAP_QUIET = re.compile(r"^(?:--quiet|-[a-zA-Z]*q[a-zA-Z]*)$")


def cap_kind(seg):
    """The long-output runner a shell segment starts: pytest / cargo / vps-check.sh / land.sh, else None (git, grep, cat … that only name them pass)."""
    words = seg.replace("\x00", "").lstrip("({ \t").split()  # a subshell / group `(pytest …) &` is the same run
    while words and (words[0] in CAP_WRAP or ("=" in words[0] and not words[0].startswith(("-", "/", ".")))):
        words = words[1:]
    if words and words[0] == "timeout":  # `timeout 600 pytest …`
        words = words[2:]
    if not words:
        return None
    base = lambda w: re.sub(r"\.exe$", "", w.replace("\\", "/").rsplit("/", 1)[-1].lower())
    w0 = base(words[0])
    if w0 in ("pytest", "py.test"):
        return "pytest"
    if w0 in ("python", "python3", "py") and any(a == "-m" and b == "pytest" for a, b in zip(words, words[1:])):
        return "pytest"
    if w0 == "cargo":
        sub = next((w for w in words[1:] if not w.startswith(("-", "+"))), "")
        return "cargo" if sub in CARGO_LOCAL else None
    if w0 in CAP_SCRIPTS:
        return None if base(w0) == "land.sh" and CAP_DRY.intersection(words[1:]) else w0
    if w0 in ("bash", "sh", "zsh", "source", "."):
        script = next((w for w in words[1:] if not w.startswith("-")), "")
        if base(script) == "land.sh" and CAP_DRY.intersection(words[1:]):  # `land.sh --check|--sweep|--cleanup`: short dry runs
            return None
        return base(script) if base(script) in CAP_SCRIPTS else None
    return None


def cap_to_file(seg):
    """True when the segment redirects its STDOUT to a file (`> f`, `>> f`, `1> f`, `&> f`); `2>&1`, `2> f` and /dev/null do not."""
    for m in CAP_REDIR.finditer(seg):
        if m.group(1) in ("", "1", "*") and not m.group(2).lower().startswith(("/dev/null", "$null", "nul")):
            return True
    return False


def cap_quiet_one_file_tail(seg, sep, nxt):
    """The allowed short form: `pytest -q one_file.py | tail …` (the summary is the tail, the exit code of tail is 0, the result is short)."""
    words = seg.split()
    if cap_kind(seg) != "pytest" or sep != "|" or not nxt.split() or nxt.split()[0] != "tail":
        return False
    files = [w for w in words if ".py" in w and not w.startswith("-")]
    return len(files) == 1 and any(CAP_QUIET.match(w) for w in words)


def output_cap_verdict(cmd):
    """[(pattern id, message)] — a foreground long-output runner without a stdout redirect to a file."""
    flat = SC.QUOTED.sub('""', SC.strip_heredocs(cmd))
    flat = CAP_FD_DUP.sub(lambda m: m.group(1) + ">\x00" + m.group(2), flat).replace("&>>", "1>>").replace("&>", "1>")
    parts = CAP_SEP.split(flat)
    for i in range(0, len(parts), 2):
        seg = parts[i].strip()
        sep = parts[i + 1] if i + 1 < len(parts) else ""
        nxt = parts[i + 2].strip() if i + 2 < len(parts) else ""
        if cap_kind(seg) and not cap_to_file(seg) and not cap_quiet_one_file_tail(seg, sep, nxt):
            return [("output-cap", CAP_MSG)]
    return []


def output_cap_pretool(d):
    tool, inp = d.get("tool_name") or "", d.get("tool_input") or {}
    if tool not in W.SHELL_TOOLS or not isinstance(inp, dict):
        return []
    bg = inp.get("run_in_background")
    if bg is True or str(bg).strip().lower() == "true":  # the harness writes a background run to a file
        return []
    cmd = inp.get("command") or ""
    if not any(w in cmd.lower() for w in _CAP_TRIGGERS):
        return []
    return output_cap_verdict(cmd)


W.PRETOOL_EXT.append(output_cap_pretool)


def land_records():
    """The gate's own record file (the SessionStart state tells which worktree heads have a verifier LAND)."""
    if _HERE not in sys.path:
        sys.path.insert(0, _HERE)
    import land_gate
    return land_gate.RECORDS


W.LAND_RECORDS = land_records


# ---------- SessionStart: open task cards with their «Next» line (TK-1079) ----------
CARD_STATUS = re.compile(r"^status:\s*(\w+)", re.M)
CARD_NEXT = re.compile(r"^##\s+(?:Next|Дальше)\b[^\n]*\n+(.*?)(?=\n##\s|\Z)", re.S | re.M)
CARDS_MAX = 14


def open_cards(root):
    """Lines for the SessionStart state: every kb/task card with status running / open and the first line of its «Next» section."""
    import glob
    found = []
    for f in glob.glob(os.path.join(root, "kb", "task", "TK-*.md")):
        try:
            head = open(f, encoding="utf-8", errors="replace").read(60_000)
        except OSError:
            continue
        m = CARD_STATUS.search(head[:600])
        if not m or m.group(1) not in ("running", "open"):
            continue
        n = CARD_NEXT.search(head)
        nxt = next((x.strip(" -*") for x in (n.group(1).splitlines() if n else []) if x.strip()), "(no Next section)")
        found.append((os.path.getmtime(f), os.path.basename(f)[:-3], m.group(1), nxt))
    found.sort(reverse=True)
    out = [f"Open task cards (status running / open): {len(found)}"]
    out += [f"- {tk} [{st}] Next: {' '.join(nxt.split())[:130]}" for _, tk, st, nxt in found[:CARDS_MAX]]
    if len(found) > CARDS_MAX:
        out.append(f"- … and {len(found) - CARDS_MAX} more (python tools/kb.py list)")
    return out


W.SESSION_EXT.append(open_cards)
W.SUBAGENT_EXT.append(lambda d: land_call("record_verdict", d))  # a verifier's `LAND <branch> <sha>` line becomes a hook-owned record (land.sh trusts only it)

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
    quote = order_hit(prompt) if sid and not W.AGENT_EVENT.search(prompt) else None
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


def decision_changed_since(d, t):
    """True when a card appeared or changed under kb/decision/ in any tree of the repo after `t`. The project tree and the main
    checkout are scanned file by file; every other worktree (47 on the PC, ~250 ms scanned) only by the mtime of its kb/decision
    dir (a new card changes it; an in-place edit in a sibling tree is not seen). A tree whose `.git` is a file (a worktree)
    counts only what is newer than its creation + ORDER_CHECKOUT_S: the checkout itself writes every card."""
    root = os.environ.get("CLAUDE_PROJECT_DIR") or d.get("cwd") or os.getcwd()
    for i, r in enumerate(SC.checkout_roots(root)):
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
    return ("owner-order", ORDER_BLOCK) if may_block else None


ORDER_BLOCK = "Приказ владельца не записан: карточка решения или строка «Не решение: …»."
W.STOP_EXT.append(order_verdict)
W.PROMPT_EXT.append(order_remember)



if __name__ == "__main__":
    try:
        W.main(_STDIN, standalone=False)
    except Exception:
        pass
