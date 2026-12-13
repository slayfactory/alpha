"""Owner-facing lexicon checks shared by the alpha hook and the portable hook (one module, loaded next to the hook, like child_limit.py).
Every check is a mechanical signal of a rule the owner wrote down (user-level CLAUDE.md «How you talk», «How you think»); the lexicon runs outside
code, «owner quotes» and links. A rule that a replay over real transcripts showed to be unsafe as a block is in SOFT: the hook warns on the next
prompt and logs it, it does not return the reply. Any failure here = pass (the hooks wrap the call)."""
import re

SOFT = {"first-line", "said-quote", "dead-end", "critic-says", "rent"}  # replayed: a hard block would hit ordinary replies (see the replay record of the commit)

RU = re.compile(r"[А-Яа-яЁё]{3,}")
DEAD = re.compile(r"\bтупик\w*|\bdead[- ]?ends?\b|\bwinners?\b|\bпобедител\w*", re.I)
CLEAR = re.compile(r"(?<![\w/.-])/clear\b")
CRITIC_SAYS = re.compile(r"\b(?:fable-)?критик\s+(?:говорит|сказал|утверждает|полагает)|по\s+словам\s+критика|\bcritic\s+(?:says|said|thinks)\b", re.I)
RENT = re.compile(r"\bаренд\w*|\bнанять\b|\bнаним\b|купить\s+сервер\w*|реальн\w+\s+деньг\w*|\bхедж\w*", re.I)
HASH = re.compile(r"(?<![\w/.#:@=-])(?=[0-9a-f]{7,12}(?![\w-]))(?=[0-9a-f]*[a-f])(?=[0-9a-f]*\d)[0-9a-f]{7,12}", re.I)
SAID = re.compile(r"\b(?:вы|ты)\s+сказал\w*|\bкак\s+(?:вы|ты)\s+просил\w*", re.I)
NEG = re.compile(r"\bне\b|\bбез\b|\bнет\b|\bни\b", re.I)  # «Аренду не берём» is a refusal, not a proposal
FIRST_OK = re.compile(r"\d|\b(?:да|нет|частично|не\s+посчитано)\b", re.I)
WH = re.compile(r"\b(?:почему|зачем|как(?:ой|ая|ое|ие|им|ого|ую)?|что|чего|чем|где|куда|откуда|когда|сколько|кто|кого|ли|или|чё|че|чета)\b", re.I)
LEN_ESCAPE = re.compile(r"^\s*(Подробно по запросу|Detail on request)\s*:", re.I)
NOT_OWNER = ("<task-notification", "[bb message", "Another Claude session", "[T3 Code", "Delegated task ", "<cross-session")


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


def owner_checks(text):
    """[(id, message)] for any reply or child report: dead-end words, /clear, «critic says»."""
    b = bare(text)
    out = []
    if DEAD.search(b):
        out.append(("dead-end", "Не тупик / победитель — направление и пути развития (В-282)."))
    if CLEAR.search(b):
        out.append(("ask-clear", "Не проси /clear — handoff в файл, работа продолжается."))
    return out


def coordinator_checks(text, last_owner=None, owner_texts=None, rent=True, hashes=True):
    """[(id, message)] for the coordinator's reply to the owner (Russian text)."""
    out = owner_checks(text)
    b = bare(text)
    if not RU.search(b):
        return out
    if CRITIC_SAYS.search(b):
        out.append(("critic-says", "«Почему» — твой механизм своими словами, не «критик говорит»."))
    if rent and any(RENT.search(sn) and not NEG.search(sn) for sn in re.split(r"(?<=[.!?])\s+|\n", b)):
        out.append(("rent", "Не предлагать аренду / найм / реальные деньги — ускоряй метод."))
    if hashes and HASH.search(b):
        out.append(("hash", "Без хэшей коммитов владельцу — словами, что сделано."))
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
