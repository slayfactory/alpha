"""Owner-facing lexicon checks shared by the alpha hook and the portable hook (one module, loaded next to the hook, like child_limit.py).
Every check is a mechanical signal of a rule the owner wrote down (user-level CLAUDE.md «How you talk», «How you think»); the lexicon runs outside
code, «owner quotes» and links. A rule that a replay over real transcripts showed to be unsafe as a block is in SOFT: the hook warns on the next
prompt and logs it, it does not return the reply. Any failure here = pass (the hooks wrap the call)."""
import re

SOFT = {"first-line", "said-quote", "dead-end", "critic-says", "rent"}  # replayed: a hard block would hit ordinary replies (see the replay record of the commit)

RU = re.compile(r"[А-Яа-яЁё]{3,}")
DEAD = re.compile(r"\bтупик\w*|\bdead[- ]?ends?\b|\bwinners?\b|\bпобедител\w*", re.I)
CLEAR = re.compile(r"(?<![\w/.-])/clear\b")
CLEAR_OK = re.compile(r"Контекст \d+k: передача записана, можно /clear")  # the ONE line the main chat may end a turn with at the context limit (В-327); a child report never
CRITIC_SAYS = re.compile(r"\b(?:fable-)?критик\s+(?:говорит|сказал|утверждает|полагает)|по\s+словам\s+критика|\bcritic\s+(?:says|said|thinks)\b", re.I)
RENT = re.compile(r"\bаренд\w*|\bнанять\b|\bнаним\b|купить\s+сервер\w*|реальн\w+\s+деньг\w*|\bхедж\w*", re.I)
AVG = re.compile(r"\bв\s+среднем\b|\bусредн[её]нн\w*|(?<!скользящ[а-я]{2}\s)\bсредн(?:ее|его|ему|ем|им|ий|яя|ей|юю|ие|их|ими|е)\b(?!\s+(?:лини|полос|скользящ)\w*)|\b(?<!moving\s)average\w*\b(?!\s+true\s+range)|\bon\s+avg\b", re.I)  # В-322: an average hides that the parts differ; trading terms pass
HASH = re.compile(r"(?<![\w/.#:@=-])(?=[0-9a-f]{7,12}(?![\w-]))(?=[0-9a-f]*[a-f])(?=[0-9a-f]*\d)[0-9a-f]{7,12}", re.I)
SAID = re.compile(r"\b(?:вы|ты)\s+сказал\w*|\bкак\s+(?:вы|ты)\s+просил\w*", re.I)
NEG = re.compile(r"\bне\b|\bбез\b|\bнет\b|\bни\b", re.I)  # «Аренду не берём» is a refusal, not a proposal
FIRST_OK = re.compile(r"\d|\b(?:да|нет|частично|не\s+посчитано)\b", re.I)
WH = re.compile(r"\b(?:почему|зачем|как(?:ой|ая|ое|ие|им|ого|ую)?|что|чего|чем|где|куда|откуда|когда|сколько|кто|кого|ли|или|чё|че|чета)\b", re.I)
LEN_ESCAPE = re.compile(r"^\s*(Подробно по запросу|Detail on request)\s*:", re.I)
NOT_OWNER = ("<task-notification", "[bb message", "Another Claude session", "[T3 Code", "Delegated task ", "<cross-session")


# owner 13.12: «нахуй ты пишешь что это догадка?» (a time estimate carries no label) · «сроки пишутся самые короткие?» (one number, the shortest)
# TK-1098 (owner 14.12, В-317: a refusal of shown text is a duplicate): the rule is for an ETA only - a forecast of WHEN THE WORK FINISHES. A measured
# duration, a saving, a model number about speed is no ETA: it keeps its label (измерено / модель / догадка), the labelling rule wins there.
_N = r"\d+(?:[.,]\d+)?"
_U = r"(?:мин(?:ут\w*)?|час(?:а|ов)?|ч|сек(?:унд\w*)?|с|h|hrs?|hours?|mins?|minutes?|sec|seconds?)\b"
_NU = _N + r"(?:\s*[–—-]\s*" + _N + r")?\s*" + _U  # a number or a range + a unit
_FUT = r"(?:около\s+|примерно\s+|~\s*|≈\s*)?"
_WORD_TIME = r"(?:полчаса|пол\s?часа|час|минуту|пару\s+минут|несколько\s+минут)(?!\w)"
TIME_EST = re.compile(r"(?<![\w:])" + _N + r"\s*" + _U + r"|(?<!\w)(?:к|до|в)\s*\d{1,2}:\d{2}|(?<!\w)через\s+" + _WORD_TIME, re.I)
TIME_RANGE = re.compile(r"(?<![\w:])" + _N + r"\s*[–—-]\s*" + _N + r"\s*" + _U + r"|(?<!\w)от\s+" + _N + r"\s+до\s+" + _N + r"\s*" + _U, re.I)
# an ETA = one of these anchors in the sentence. HARD: the work's end, a clock deadline, «срок» / «оценка», «через N мин» (not «через N мин после <event>»: a data fact);
# SOFT: a duration forecast of the work ahead, vetoed by a saving; WEAK: «около / примерно / ~ / ≈ / за N мин», «это N мин», «N мин работы», cancelled by a saving, by «измерено»
# or by a measured / present-state word (a model number about speed «предел около 68 секунд» is no forecast of when the work ends)
ETA_HARD = re.compile(r"закончит\w*|завершит\w*|будет\s+готов\w*|готов\w*\s+(?:к|в|через|за)\b|\beta\b|(?:finish|complete|done|ready)\w*\s+(?:in|by|at|within)\b|will\s+(?:take|finish|be\s+done|be\s+ready)\b"
                      r"|\bещ[её]\s+" + _FUT + _NU + r"|\bосталось\s+" + _FUT + _NU + r"|(?<![\w:])(?:до|к)\s*\d{1,2}:\d{2}|\bбудет\s+в\s+\d{1,2}:\d{2}"
                      r"|\bсрок\w*|\bоценк\w*|(?<!\w)через\s+" + _FUT + _NU + r"(?!\s+(?:после|от|с)\b)|(?<!\w)через\s+" + _WORD_TIME, re.I)
ETA_SOFT = re.compile(r"займ[её]т|займ[её]м|займут|потребу\w+|понадоби\w+|уйд[её]т|будет\s+(?:идти|длиться|считать\w*)|ориентир|\bждат\w*|\bждём|\bждем|подожд\w+"
                      r"|(?:сделаю|сделаем|доделаю|доделаем|успею|успеем|справлюсь)\s+(?:это\s+|всё\s+|все\s+)?за\b", re.I)
ETA_WEAK = re.compile(r"(?:около|примерно|~|≈)\s*" + _NU + r"|(?<!\w)за\s+" + _NU + r"|(?<!\w)это\s+" + _NU + r"|" + _NU + r"\s+работы\b", re.I)
SAVING = re.compile(r"→|->|⇒|вместо|экономи\w*|ускор\w*|сокращ\w*|сократ\w*|быстрее|медленнее|\bбыло\b|на\s+кажд\w+|\bиз\s+\d|в\s+" + _N + r"\s*раз", re.I)
MEASURED = re.compile(r"измерен\w*|занима\w+|занял\w*|заняло|длит\w+|составля\w+|составил\w*|прош[её]л\w*|прошл\w*|отработал\w*|выполнил\w*|выполнен\w*|сделан\w*|сделал\w*|"
                      r"закончен\w*|закончил(?:а|и|о)?\b|завершил(?:ся|ась|ось)|\bпредел\w*|потол\w+", re.I)
LABEL_WORD = re.compile(r"догадк\w*|(?:[(\[,;—–-]|\bэто)\s*(?:модель|guess)\s*(?:[)\].;]|$)", re.I | re.M)  # a label, not the noun «модель» (alpha: ML models); «измерено» is a machine's count, not an estimate
ETA_MSG = "Срок — одно число, без пометки догадка / модель — только прогноз, когда закончится работа; числа про скорость, экономию, длительность — с пометкой измерено / модель / догадка."


def is_eta(sn):
    """True when the sentence forecasts when the work finishes (an ETA); a measured duration, a saving, a model number about speed is not."""
    if ETA_HARD.search(sn):
        return True
    saving = SAVING.search(sn)
    return (bool(ETA_SOFT.search(sn)) and not saving) or (bool(ETA_WEAK.search(sn)) and not saving and not MEASURED.search(sn))


def time_checks(b):
    """[(id, message)]: in the sentence of an ETA only - a label word; a range instead of one (shortest) number."""
    out = []
    for sn in re.split(r"(?<=[.!?])\s+|\n", b):
        if not (TIME_EST.search(sn) and is_eta(sn)):
            continue
        if TIME_RANGE.search(sn) and not any(i == "time-range" for i, _ in out):
            out.append(("time-range", "Срок — одно число, самый короткий (одно время, без диапазона) — только прогноз, когда закончится работа; измеренная длительность — не срок."))
        if LABEL_WORD.search(sn) and not any(i == "time-label" for i, _ in out):
            out.append(("time-label", ETA_MSG))
    return out


def bare(text):
    """The message without code, owner quotes and links: what the owner reads as our own words."""
    t = re.sub(r"```.*?```", "", text, flags=re.S)
    return re.sub(r"«[^»]*»|`[^`]*`|\[[^\]]*\]\([^)]*\)", "", t)


def norm(s):
    return re.sub(r"[\W_]+", " ", s.lower().replace("ё", "е")).strip()


def first_line(text):
    for ln in text.splitlines():
        s = re.sub(r"^[\s>*_#-]+", "", ln)
        if s.strip() and not LEN_ESCAPE.search(s):
            return s
    return ""


def yes_no_question(owner):
    """The owner's last question when it is a yes / no one (no wh-word, not a choice «или»), else None."""
    if not owner or owner.lstrip().startswith(NOT_OWNER):
        return None
    qs = re.findall(r"[^.!?\n]*\?", re.sub(r"«[^»]*»|`[^`]*`", "", owner))
    q = qs[-1].strip() if qs else ""
    return q if len(q) > 3 and not WH.search(q) else None


def owner_checks(text, allow_clear=False):
    """[(id, message)] for any reply or child report: dead-end words, /clear, «critic says». allow_clear: the coordinator's reply to the owner may hold the
    CLEAR_OK line (В-327)."""
    b = bare(text)
    cb = CLEAR_OK.sub("", b) if allow_clear else b
    out = []
    if DEAD.search(b):
        out.append(("dead-end", "Не тупик / победитель — направление и пути развития (В-282)."))
    if CLEAR.search(cb):
        out.append(("ask-clear", "Не проси /clear — handoff в файл, работа продолжается."))
    return out


def coordinator_checks(text, last_owner=None, owner_texts=None, rent=True, hashes=True):
    """[(id, message)] for the coordinator's reply to the owner (Russian text)."""
    out = owner_checks(text, allow_clear=True)
    b = bare(text)
    if not RU.search(b):
        return out
    out += time_checks(b)
    if CRITIC_SAYS.search(b):
        out.append(("critic-says", "«Почему» — твой механизм своими словами, не «критик говорит»."))
    if rent and any(RENT.search(sn) and not NEG.search(sn) for sn in re.split(r"(?<=[.!?])\s+|\n", b)):
        out.append(("rent", "Не предлагать аренду / найм / реальные деньги — ускоряй метод."))
    if hashes and HASH.search(b):
        out.append(("hash", "Без хэшей коммитов владельцу — словами, что сделано."))
    if AVG.search(b):
        out.append(("avg", "Без «в среднем» — части: по месяцам / группам, с числом каждой (В-322)."))
    if owner_texts is not None:
        sh = said_hit(text, owner_texts)
        if sh:
            out.append(("said-quote", sh))
    if yes_no_question(last_owner) and not text.strip().endswith("?") and not FIRST_OK.search(first_line(text)):
        out.append(("first-line", "Первая строка: да / нет / частично + число, или «не посчитано: <что решает>»."))
    return out


def said_hit(text, owner_texts):
    """«вы сказали …» / «как ты просил» → the next «…» must be a verbatim part of an owner message; none → the message."""
    t = re.sub(r"```.*?```|`[^`\n]*`", "", text, flags=re.S)
    pool = None
    for m in SAID.finditer(t):
        q = re.search(r"«([^»]+)»", t[m.end():m.end() + 160])
        if not q:
            return "Цитата владельца — дословно «…» из его сообщения; нет цитаты — не пиши «ты сказал»."
        if pool is None:
            pool = " ".join(norm(o) for o in owner_texts)
        parts = [norm(p) for p in re.split(r"…|\.\.\.", q.group(1))]
        if not all(p in pool for p in parts if p):
            return "Цитата владельца не найдена в его сообщениях — только дословно, без выдумки его слов."
    return None


# ---------- a turn woken by an agent event: the owner gets no statuses ----------
WOKEN = re.compile(r"^\s*(?:<task-notification>|Delegated task )", re.I)  # an agent / background-command event
FINAL_MARK = re.compile(r"(?mi)^[\s>*_#-]*(?:Итог|Owner decision|Решение владельца)[\s*_]*:")  # «Итог:», «**Итог**:», «**Итог:**», «- Owner decision:»
STATUS_MSG = "Статус не нужен: молчи (≤ 1 строки, 60 зн.); «Итог: …» — только деньги / направление / риск / необратимое, не требуется."  # counted only (В-314 line, owner 14.12)


def _prompt_text(e):
    if e.get("type") == "user":
        c = (e.get("message") or {}).get("content")
    elif e.get("type") == "attachment" and (e.get("attachment") or {}).get("type") == "queued_command":
        c = e["attachment"].get("prompt")
    else:
        return None
    if isinstance(c, str):
        return c
    return "\n".join(p.get("text", "") for p in c or [] if isinstance(p, dict) and p.get("type") == "text" and "<system-reminder>" not in p.get("text", ""))


def turn_opened_by_event(entries):
    """True when the turn that ends with the last entry was opened by an agent event; False when an owner message opened it (an event that
    arrived mid-turn, after a tool call or a tool result, does not open a turn) or when it cannot be told."""
    items = []
    for e in entries:
        t = e.get("type")
        if t == "assistant":
            c = (e.get("message") or {}).get("content") or []
            items.append(("a", any(isinstance(x, dict) and x.get("type") == "tool_use" for x in c)))
        elif t in ("user", "attachment"):
            c = (e.get("message") or {}).get("content") if t == "user" else None
            if isinstance(c, list) and any(isinstance(x, dict) and x.get("type") == "tool_result" for x in c):
                items.append(("tr", None))
                continue
            txt = _prompt_text(e)
            if txt and txt.strip():
                items.append(("p", txt))
    while items and items[-1][0] == "a" and not items[-1][1]:
        items.pop()  # the reply being checked (a text-only entry), or its preamble
    i = max((k for k, it in enumerate(items) if it[0] == "p"), default=None)
    while i is not None:
        prev = items[i - 1] if i > 0 else None
        mid = prev is not None and (prev[0] in ("tr", "p") or (prev[0] == "a" and prev[1]))  # after a tool step, or before any answer to the previous prompt
        if not mid:
            return bool(WOKEN.search(items[i][1]))
        i = max((k for k in range(i) if items[k][0] == "p"), default=None)
    return False


def status_verdict(text, last_user, entries=None):
    """A turn woken by an agent event, with no owner message opening it, is silent (≤ 1 line, ≤ 60 chars), or carries «Итог:» (a final result)
    or «Owner decision:» (owner 13.12 «вот это все в том объёме что прилетело действительно необходимо?»). `entries`: a callable giving the
    parsed transcript (read only when the rule can fire)."""
    if not WOKEN.search(last_user or "") or FINAL_MARK.search(text):
        return None
    s = text.strip()
    if len(s.splitlines()) <= 1 and len(s) <= 60:
        return None
    if entries is not None and not turn_opened_by_event(entries()):
        return None  # an owner message opened this turn: the reply answers him
    return STATUS_MSG
