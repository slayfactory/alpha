#!/usr/bin/env python3
"""kb — база знаний проекта (TK-629): карточки `kb/<тип>/<id>.md` в git → sqlite/FTS5, проверка ссылок. Сайта нет (TK-1019): читают через CLI.

Один файл, только стандартная библиотека Python 3.8+ (Windows / Linux / macOS). Настройки — `kb/kb.toml`; путей проекта в коде нет.
Команды: new · build · find · show · list · check · relations · precommit · install-hook. Архивные карточки find / show / list скрывают, `--all` показывает. Описание — `kb/README.md`, перенос — `kb/PORTING.md`.
"""
import argparse
import datetime
import json
import os
import re
import sqlite3
import subprocess
import sys
import unicodedata
from collections import namedtuple
from pathlib import Path

DEFAULT_TYPES = ["decision", "task", "finding", "protocol", "runbook", "rule", "machine", "source"]   # TK-1031 / В-296: source = third-party material (SRC-NNN)
DEFAULT_STATUSES = ["open", "running", "done", "dropped", "superseded", "new", "read", "mapped"]   # new / read / mapped — source cards
REQUIRED = ("id", "type", "status", "title", "date")
LIST_FIELDS = ("links", "supersedes", "amends")   # TK-1064: amends = a part of the older card is replaced, the card itself stands
DB_NAME = ".kb.sqlite"

Issue = namedtuple("Issue", "path level code msg")
Card = namedtuple("Card", "id type status title date links supersedes amends body path extra has")
Edge = namedtuple("Edge", "src dst kind")


class KbError(Exception):
    pass


# ───────────────────────── parsing: normalisation, mini-TOML, front matter ─────────────────────────

def nfc(s):
    return unicodedata.normalize("NFC", s)


def fold(s):
    """Свёртка для поиска: регистр, NFC, ё = е (диакритику не трогаем: й ≠ и)."""
    return nfc(s).lower().replace("ё", "е")


def split_items(s):
    """Делит `a, "b, c", d` по запятым вне кавычек."""
    items, buf, q, esc = [], [], "", False
    for ch in s:
        if esc:
            buf.append(ch)
            esc = False
        elif q:
            buf.append(ch)
            if ch == "\\" and q == '"':
                esc = True
            elif ch == q:
                q = ""
        elif ch in "\"'":
            q = ch
            buf.append(ch)
        elif ch == ",":
            items.append("".join(buf).strip())
            buf = []
        else:
            buf.append(ch)
    tail = "".join(buf).strip()
    if tail:
        items.append(tail)
    return items


def unquote(v):
    v = v.strip()
    if len(v) >= 2 and v[0] == '"' and v[-1] == '"':
        try:
            return json.loads(v)
        except ValueError:
            return v[1:-1]
    if len(v) >= 2 and v[0] == "'" and v[-1] == "'":
        return v[1:-1].replace("''", "'")
    return v


def parse_value(v):
    """Скаляр (строка) или встроенный список `[a, b]`; общий для kb.toml и front matter."""
    v = v.strip()
    if v.startswith("["):
        if not v.endswith("]"):
            raise ValueError("список не закрыт ]")
        return [unquote(x) for x in split_items(v[1:-1])]
    return unquote(v)


def strip_toml_comment(line):
    q = ""
    for i, ch in enumerate(line):
        if q:
            if ch == q:
                q = ""
        elif ch in "\"'":
            q = ch
        elif ch == "#":
            return line[:i]
    return line


def parse_toml(text):
    """Подмножество TOML: `[секция]`, `ключ = "строка"`, `ключ = ["a", "b"]`, комментарии `#`."""
    out, cur = {}, None
    cur = out
    for n, raw in enumerate(text.lstrip("﻿").splitlines(), 1):
        line = strip_toml_comment(raw).strip()
        if not line:
            continue
        if line.startswith("["):
            cur = out.setdefault(line.strip("[] \t"), {})
            continue
        k, sep, v = line.partition("=")
        if not sep:
            raise KbError("kb.toml:%d: ожидалось «ключ = значение»" % n)
        try:
            cur[k.strip()] = parse_value(v)
        except ValueError as e:
            raise KbError("kb.toml:%d: %s" % (n, e))
    return out


_KEY_RE = re.compile(r"^([A-Za-z_][\w-]*)\s*:\s*(.*)$")
_ITEM_RE = re.compile(r"^\s+-\s*(.*)$")


def parse_card_text(text):
    """→ (meta: dict, body: str). Front matter — между строками `---`; значения: скаляр, `[a, b]` или блок `- a`."""
    text = text.lstrip("﻿").replace("\r\n", "\n").replace("\r", "\n")
    lines = text.split("\n")
    if lines[0].rstrip() != "---":
        raise ValueError("нет front matter: первая строка должна быть ---")
    end = next((i for i in range(1, len(lines)) if lines[i].rstrip() == "---"), None)
    if end is None:
        raise ValueError("front matter не закрыт строкой ---")
    meta, block = {}, None
    for n, line in enumerate(lines[1:end], 2):
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        m = _ITEM_RE.match(line)
        if m and block is not None:
            meta[block].append(unquote(m.group(1)))
            continue
        m = _KEY_RE.match(line)
        if not m:
            raise ValueError("строка %d: ожидалось «ключ: значение»" % n)
        key, val = m.group(1), m.group(2)
        if key in meta:
            raise ValueError("строка %d: ключ %s повторён" % (n, key))
        if val.strip() == "":
            meta[key], block = [], key
        else:
            meta[key], block = parse_value(val), None
    return meta, "\n".join(lines[end + 1:]).strip("\n")


def strip_code(body):
    """Тело без блоков кода и `встроенного кода` — ссылки `[[…]]` внутри кода ссылками не считаются."""
    out, fence = [], False
    for line in body.split("\n"):
        if line.lstrip().startswith(("```", "~~~")):
            fence = not fence
            continue
        if not fence:
            out.append(re.sub(r"`[^`\n]*`", "", line))
    return "\n".join(out)


_INLINE_RE = re.compile(r"\[\[([^\[\]\n|]+?)\]\]")


def inline_links(body):
    seen, out = set(), []
    for t in _INLINE_RE.findall(strip_code(body)):
        t = nfc(t.strip())
        if t not in seen:
            seen.add(t)
            out.append(t)
    return out


_FILE_EXT_RE = re.compile(r"\.(md|json|py|rs|sh|toml|txt|csv|yml|yaml|html|js|ts|sql|service|timer|cfg|ini|lock)$", re.I)


def is_path(target):
    """Ссылка на файл репозитория: есть «/» или расширение известного типа (`AGENTS.md`); иначе — id карточки."""
    return "/" in target or bool(_FILE_EXT_RE.search(target))


# ───────────────────────── kb root, config, card loading ─────────────────────────

class Kb:
    def __init__(self, kb_dir):
        self.dir = Path(kb_dir).resolve()
        self.repo = self.dir.parent
        cfg_path = self.dir / "kb.toml"
        self.cfg = parse_toml(cfg_path.read_text(encoding="utf-8")) if cfg_path.exists() else {}
        self.types = list(self.cfg.get("types") or DEFAULT_TYPES)
        self.statuses = list(self.cfg.get("statuses") or DEFAULT_STATUSES)
        self.orphans = (self.cfg.get("check") or {}).get("orphans", "error")
        chk = self.cfg.get("check") or {}
        self.home_from = chk.get("home_from", "")  # TK-1017 rework: decision cards from this date carry `home:` (the file that enforces the decision)
        self.rel = self.dir.name

    @property
    def db_path(self):
        return self.dir / DB_NAME

    def card_files(self):
        out = []
        for d in sorted(self.dir.iterdir()):
            if d.is_dir() and not d.name.startswith((".", "_")):
                out += sorted(f for f in d.glob("*.md") if f.name != "README.md")   # TK-1031: a dir's README is not a card
        return out


def find_kb_dir(explicit=None):
    cand = explicit or os.environ.get("KB_DIR")
    if cand:
        return Path(cand)
    here = Path.cwd().resolve()
    for p in [here] + list(here.parents):
        if (p / "kb" / "kb.toml").exists():
            return p / "kb"
        if p.name == "kb" and (p / "kb.toml").exists():
            return p
    fallback = Path(__file__).resolve().parent.parent / "kb"
    if fallback.exists():
        return fallback
    raise KbError("не найден kb/kb.toml (запусти из репозитория или укажи --kb)")


def load_cards(kb):
    """→ (cards, issues): разобранные карточки и ошибки разбора/полей. Дубли id — первая берётся, остальные в issues."""
    cards, issues, by_id = [], [], {}
    for d in sorted(kb.dir.iterdir()):
        if d.is_dir() and not d.name.startswith((".", "_")) and d.name not in kb.types:
            for f in sorted(d.glob("*.md")):
                if f.name == "README.md":
                    continue
                issues.append(Issue(rel_path(kb, f), "error", "unknown-dir", "каталог «%s» не из списка типов %s" % (d.name, kb.types)))
    for f in kb.card_files():
        rel = rel_path(kb, f)
        if f.parent.name not in kb.types:
            continue
        try:
            meta, body = parse_card_text(f.read_text(encoding="utf-8-sig"))
        except (ValueError, UnicodeDecodeError) as e:
            issues.append(Issue(rel, "error", "front-matter", str(e)))
            continue
        card = make_card(kb, f, rel, meta, body, issues)
        if card is None:
            continue
        if card.id in by_id:
            issues.append(Issue(rel, "error", "duplicate-id", "id %s уже есть в %s" % (card.id, by_id[card.id].path)))
            continue
        by_id[card.id] = card
        cards.append(card)
    return cards, issues


def rel_path(kb, f):
    return f.relative_to(kb.repo).as_posix()


def make_card(kb, f, rel, meta, body, issues):
    def bad(code, msg):
        issues.append(Issue(rel, "error", code, msg))

    for k in REQUIRED:
        if k not in meta or meta[k] in ("", []):
            bad("front-matter", "нет обязательного поля «%s»" % k)
    if any(k not in meta or meta[k] in ("", []) for k in ("id", "type")):
        return None
    for k in REQUIRED:
        if isinstance(meta.get(k), list):
            bad("front-matter", "поле «%s» — не список" % k)
            return None
    cid, ctype = nfc(meta["id"]), meta["type"]
    if not re.match(r"^[\w.\-]+$", cid):
        bad("front-matter", "id «%s»: только буквы, цифры, «.», «-», «_»" % cid)
    if ctype not in kb.types:
        bad("front-matter", "тип «%s» не из списка %s" % (ctype, kb.types))
    status = meta.get("status", "")
    if status and status not in kb.statuses:
        bad("front-matter", "статус «%s» не из списка %s" % (status, kb.statuses))
    date = meta.get("date", "")
    if date:
        try:
            if not re.match(r"^\d{4}-\d{2}-\d{2}$", date):
                raise ValueError
            datetime.date.fromisoformat(date)
        except ValueError:
            bad("front-matter", "дата «%s» — нужен формат ГГГГ-ММ-ДД" % date)
    if nfc(f.stem) != cid or f.parent.name != ctype:
        bad("path-mismatch", "файл должен лежать в %s/%s/%s.md" % (kb.rel, ctype, cid))
    lists = {}
    for k in LIST_FIELDS:
        v = meta.get(k, [])
        lists[k] = [nfc(x.strip()) for x in (v if isinstance(v, list) else [v]) if x.strip()]
    extra = {k: v for k, v in meta.items() if k not in REQUIRED + LIST_FIELDS}
    return Card(cid, ctype, status, meta.get("title", ""), date, lists["links"], lists["supersedes"], lists["amends"], body, rel, extra, tuple(k for k in LIST_FIELDS if k in meta))


def edges_of(cards):
    seen, out = set(), []
    for c in cards:
        for kind, targets in (("links", c.links), ("supersedes", c.supersedes), ("amends", c.amends), ("inline", inline_links(c.body))):
            for t in targets:
                e = Edge(c.id, t, kind)
                if e not in seen:
                    seen.add(e)
                    out.append(e)
    return out


def resolves(kb, target, ids):
    if is_path(target):
        return (kb.repo / target.split("#")[0]).exists()
    return target in ids


# ───────────────────────── check ─────────────────────────

HOME_FIELD = re.compile(r"^(none|[^\s,:][^,]*?(:[^,\s][^,]*)?(, *[^\s,:][^,]*?(:[^,\s][^,]*)?)*)$")  # none | path[:anchor][, path[:anchor]]


# TK-1064 (TK-1062 audit Q2, verifier RETURN 2): replacements are DECLARED, never guessed from prose.
# The gate: a new or changed decision card carries both `supersedes:` and `amends:` (an empty list is an answer), `check_decision_fields`.
# The prose scan below is only the report `kb.py relations`: candidate pairs for a one-time backfill and for a reviewer; it has no guard and no exit code
# (the first version filtered «stays / unchanged / Nothing» and hid a real edge, В-282 → В-272).
REPL_HEAD = re.compile(r"(?im)^#{1,6}[ \t]*(?:Заменяет|Замены|Replaces|Supersedes|Amends)\b.*$")
REPL_ANY_HEAD = re.compile(r"(?m)^#{1,6}[ \t]")
REPL_INLINE = re.compile(r"(?i)(?<![\w-])(?:(?:заменяет|replaces|supersedes|amends|отменяет|(?:частично\s+)?снимает)(?![\w-])[^\n;]{0,160}|(?:по)?правк[аи]\s+(?:к\s+)?\[*[ВBS]-\d+)")
REPL_PASSIVE = re.compile(r"(?i)(?:partially superseded by|частично заменена)\s+\[*\s*([ВBS]-\d+)")   # written in the OLDER card: the id named is the newer one
REPL_SECTION_END = re.compile(r"(?im)^(?:Реестр\b|(?:also )?partially superseded by\b).*$")
REPL_ID = re.compile(r"(?<![\w-])[ВBS]-\d+(?!\d)")


def repl_ids(text, own=""):
    """Ids named in text; in an S-card (the Sept–Oct registry) a bare «В-N» is the registry number = S-N."""
    ids = [norm_cite(m) for m in REPL_ID.findall(text)]
    return ["S-" + t[2:] if own.startswith("S-") and t.startswith("В-") else t for t in ids]


def one_line(text, n=140):
    return " ".join(text.split())[:n]


def section_pairs(rest, own=""):
    """[(id, line)] of a «Заменяет / Replaces / Amends» section: up to the next heading or the registry / «Partially superseded» paragraph;
    a table gives its first cells only. Nothing is filtered: «Nothing», «unchanged», «stays» rows are listed for the reader to judge."""
    nxt = [m.start() for m in (REPL_ANY_HEAD.search(rest), REPL_SECTION_END.search(rest)) if m]
    text = REPL_PASSIVE.sub("", rest[:min(nxt)] if nxt else rest).strip()
    rows = [ln for ln in text.splitlines() if ln.lstrip().startswith("|")]
    if rows:
        return [(t, one_line(ln)) for ln in rows for t in repl_ids(ln.strip().strip("|").split("|")[0], own)]
    return [(t, one_line(text)) for t in repl_ids(text, own)]


def replacement_pairs(card):
    """-> [(newer, older, form, phrase)]: what the text of a decision card says it replaces / amends / is partially replaced by."""
    out, body = [], card.body
    for m in REPL_HEAD.finditer(body):
        for t, ph in section_pairs(body[m.end():], card.id):
            out.append((card.id, t, "section", ph))
    text = card.title + "\n" + body
    for m in REPL_INLINE.finditer(text):
        found = m.group(0)
        if re.match(r"(?i)(?:частично\s+)?снимает", found):   # «уточняет В-114, снимает оговорку …»: the ids of the same clause before the verb
            before = re.search(r"(?i)уточняет[^;.()\n]*$", re.split(r"[;.()\n]", text[max(0, m.start() - 90):m.start()])[-1])
            found = (before.group(0) if before else "") + found
        for t in repl_ids(found, card.id):
            out.append((card.id, t, "inline", one_line(found)))
    for m in REPL_PASSIVE.finditer(body):
        out.append((norm_cite(m.group(1)), card.id, "partially superseded by", one_line(body[m.start():m.end() + 100])))
    return out


def undeclared_pairs(cards, declared=False):
    """[(newer, older, form, phrase)] decision pairs the text names; by default only those in neither `supersedes:` nor `amends:` of the newer card."""
    ids = {c.id: c for c in cards}
    out, seen = [], set()
    for c in cards:
        if c.type != "decision":
            continue
        for newer, older, form, ph in replacement_pairs(c):
            n, o = ids.get(newer), ids.get(older)
            if newer == older or not n or not o or n.type != "decision" or o.type != "decision" or (newer, older) in seen:
                continue
            if not declared and (older in n.supersedes or older in n.amends):
                continue
            seen.add((newer, older))
            out.append((newer, older, form, ph))
    return out


def cmd_relations(kb, a):
    """Report, not a gate (exit code 0): replacements the text of decision cards names that no front matter declares."""
    cards, _ = load_cards(kb)
    pairs = undeclared_pairs(cards, a.all)
    ids = {c.id: c for c in cards}
    for newer, older, form, ph in sorted(pairs):
        mark = "declared" if older in ids[newer].supersedes + ids[newer].amends else "undeclared"
        print("%s -> %s  [%s, %s]  %s" % (newer, older, form, mark, ph))
    print("kb relations: %d candidate pairs (a report from prose, read each; declare with `supersedes:` / `amends:`)" % len(pairs))
    return 0


def changed_decision_paths(kb):
    """Decision cards new or changed in the working tree / index against HEAD (needs git; no git → none)."""
    names = git_lines(kb.repo, "status", "--porcelain", "-z", "-uall", "--", kb.rel + "/decision")
    return {x[3:].replace("\\", "/") for x in names if x[:2].strip() and "D" not in x[:2]}


def check_decision_fields(cards, changed):
    """A new or changed decision card names its replacements itself: both `supersedes:` and `amends:` present (`[]` is a valid answer)."""
    return [Issue(c.path, "error", "decision-fields",
                  "decision card changed in this commit: add both `supersedes: [...]` and `amends: [...]` (an empty list is a valid answer; missing: %s)"
                  % ", ".join("`%s:`" % k for k in ("supersedes", "amends") if k not in c.has))
            for c in cards if c.type == "decision" and c.path in changed and not {"supersedes", "amends"} <= set(c.has)]


NONE_HOME = re.compile(r"^none(?:\s+[—–-]\s+\S.*)?$")   # `home: none` or `home: none — <reason>`


def check_cards(kb, cards, issues):
    """Добавляет к issues: битые ссылки, сироты, заменённые без замены; предупреждение — заменена, но статус не superseded."""
    issues = list(issues)
    ids = {c.id: c for c in cards}
    edges = edges_of(cards)
    for e in edges:
        if not resolves(kb, e.dst, ids):
            what = "файл" if is_path(e.dst) else "карточка"
            issues.append(Issue(ids[e.src].path, "error", "broken-link", "%s не найдена: %s (%s)" % (what, e.dst, e.kind)))
    replaced_by = {}
    for c in cards:
        for t in c.supersedes:
            replaced_by.setdefault(t, []).append(c.id)
    for c in cards:
        if c.status == "superseded" and c.id not in replaced_by:
            issues.append(Issue(c.path, "error", "no-replacement", "статус superseded, но ни одна карточка не указывает supersedes: [%s]" % c.id))
        if c.id in replaced_by and c.status != "superseded":
            issues.append(Issue(c.path, "warning", "stale-status", "заменена карточкой %s, но статус %s, не superseded" % (", ".join(replaced_by[c.id]), c.status)))
    issues += check_homes(kb, cards)
    linked = set()
    for e in edges:
        if e.dst in ids and e.src != e.dst:
            linked.add(e.src)
            linked.add(e.dst)
    level = "error" if kb.orphans == "error" else "warning"
    for c in cards:
        if c.id not in linked:
            issues.append(Issue(c.path, level, "orphan", "нет ни исходящих, ни входящих ссылок на другие карточки"))
    for c in cards:  # TK-1018: `kind` — только one-off (разовое, исполнено — в архив)
        if c.extra.get("kind", "one-off") != "one-off":
            issues.append(Issue(c.path, "error", "bad-kind", "kind «%s»: допустимо только one-off (разовое, исполнено — в архив)" % c.extra["kind"]))
    return issues


# TK-1017 rework: rules no longer live in the owner's memory; a decision card names the operative file that enforces it (`home:`),
# and the rule homes must not cite a replaced decision card.
CARD_CITE = re.compile(r"\b[ВBS]-\d+\b")
RULE_HOMES = ("AGENTS.md", ".claude/agents/*.md", ".claude/skills/**/*.md", "docs/research/RULEBOOK.md", ".claude/hooks/*.py")


def norm_cite(s):
    return nfc(s).replace("B-", "В-")


def home_parts(value):
    """`a/b.md:anchor, c.py` -> [(path, anchor)]; the anchor is whatever follows the first colon."""
    out = []
    for part in str(value).split(","):
        path, _, anchor = part.strip().partition(":")
        out.append((path.strip(), anchor.strip()))
    return out


def mentions_id(text, cid):
    return re.search(r"(?<![\w-])" + re.escape(cid) + r"(?!\d)", norm_cite(text)) is not None


def check_homes(kb, cards):
    """A decision card dated from `home_from`: `home: none | path[:anchor]`; the path exists and mentions the card id (and the anchor)."""
    out = []
    if not kb.home_from:
        return out
    for c in cards:
        if c.type != "decision" or c.date < kb.home_from:
            continue
        v = str(c.extra.get("home", "?"))
        if NONE_HOME.match(v):
            continue
        if not HOME_FIELD.match(v) or v == "?":
            out.append(Issue(c.path, "error", "home-field", "decision card dated %s or later needs `home: none` or `home: <path>[:<anchor>]` (the file that enforces it)" % kb.home_from))
            continue
        for path, anchor in home_parts(v):
            f = kb.repo / path
            if not f.is_file():
                out.append(Issue(c.path, "error", "home-missing", "home %s: file not found" % path))
                continue
            text = f.read_text(encoding="utf-8", errors="replace")
            if not mentions_id(text, c.id):
                out.append(Issue(c.path, "error", "home-no-id", "home %s does not mention %s" % (path, c.id)))
            elif anchor and anchor not in text:
                out.append(Issue(c.path, "error", "home-no-anchor", "home %s has no anchor «%s»" % (path, anchor)))
    return out


def rule_home_files(kb):
    seen, files = set(), []
    for g in RULE_HOMES:
        for f in sorted(kb.repo.glob(g)):
            if f.is_file() and f not in seen:
                seen.add(f)
                files.append(f)
    return files


def check_rule_homes(kb, cards):
    """Reverse check: a rule home (AGENTS.md, agents, skills, RULEBOOK, hooks) citing a replaced decision card = error."""
    ids = {c.id: c for c in cards}
    new = {}
    for c in cards:
        for t in c.supersedes:
            new.setdefault(t, []).append(c.id)
    out = []
    allow = {k.strip("\"' "): v for k, v in (kb.cfg.get("home_stale_allow") or {}).items()}  # explicit, temporary: `path = ["id"]` until the rule file is fixed
    for f in rule_home_files(kb):
        rel = f.relative_to(kb.repo).as_posix()
        for n, line in enumerate(f.read_text(encoding="utf-8", errors="replace").splitlines(), 1):
            for cid in sorted({norm_cite(m) for m in CARD_CITE.findall(line)} & ids.keys()):
                if ids[cid].type == "decision" and (ids[cid].status == "superseded" or cid in new) and cid not in (allow.get(rel) or []):
                    out.append(Issue("%s:%d" % (rel, n), "error", "home-stale", "cites %s, replaced by %s — update the rule" % (cid, ", ".join(new.get(cid, ["?"])))))
    return out


PLAN_FILE = "docs/plan/PLAN.md"
PLAN_STALE_DAYS = 7


def today_gmt4():
    return (datetime.datetime.now(datetime.timezone.utc) + datetime.timedelta(hours=4)).date()


def plan_queue_items(text):
    """TK-1041: numbered items of PLAN.md section C (up to Parked / Removed / next heading) -> [(number, item text)]."""
    items, cur, in_c = [], None, False
    for line in text.splitlines():
        if line.startswith("## "):
            in_c = line.startswith("## C.")
            cur = None
        elif in_c and re.match(r"(Parked|Removed)\b", line.strip().lstrip("*_ ")):
            cur = None
            in_c = False
        elif in_c:
            m = re.match(r"(\d+)\.\s", line)
            if m:
                cur = [int(m.group(1)), line]
                items.append(cur)
            elif cur and line.strip():
                cur[1] += " " + line.strip()
    return [(n, t) for n, t in items]


def check_plan(kb, issues, today=None):
    """В-300: every queue item carries `why:` and `checked: DD.MM`; a `checked:` older than 7 days = warning."""
    f = kb.repo / PLAN_FILE
    if not f.is_file():
        return issues
    issues, today = list(issues), today or today_gmt4()
    for n, t in plan_queue_items(f.read_text(encoding="utf-8", errors="replace")):
        where = "%s item %d" % (PLAN_FILE, n)
        if not re.search(r"\bwhy:", t):
            issues.append(Issue(where, "error", "plan-why", "queue item %d has no «why:» (В-300)" % n))
        m = re.search(r"\bchecked:\s*(\d{1,2})\.(\d{1,2})\b", t)
        if not m:
            issues.append(Issue(where, "error", "plan-checked", "queue item %d has no «checked: DD.MM» (В-300)" % n))
            continue
        d, mo = int(m.group(1)), int(m.group(2))
        try:
            day = datetime.date(today.year, mo, d)
            if day > today + datetime.timedelta(days=31):
                day = datetime.date(today.year - 1, mo, d)
        except ValueError:
            issues.append(Issue(where, "error", "plan-checked", "queue item %d: «checked: %s.%s» is not a valid day.month" % (n, m.group(1), m.group(2))))
            continue
        if (today - day).days > PLAN_STALE_DAYS:
            issues.append(Issue(where, "warning", "plan-stale", "queue item %d checked %02d.%02d, %d days ago (> %d) — re-check why" % (n, d, mo, (today - day).days, PLAN_STALE_DAYS)))
    return issues


# TK-1064 (TK-1062 audit Q2): a handoff names a task that is already done / has no card
HANDOFF_FILES = ("docs/plan/coord-handoff.md", "docs/plan/harness-handoff-*.md")
HANDOFF_LINE = re.compile(r"(?:^[-*\s]*|[.;]\s+)(?:Running|Next)\b[^:\n]{0,40}:(.*)$")
HANDOFF_ROW = re.compile(r"^\s*\|\s*\**(TK-\d+)\b")
HANDOFF_TASK = re.compile(r"\bTK-\d+\b")


def handoff_refs(rel, text):
    """-> [(line number, TK id)] named by the «Running» / «Next» lines (and, in harness-handoff files, the task-table rows).
    coord-handoff.md is an append log: only its newest block (after the last heading) is the state."""
    lines = text.splitlines()
    first = 0
    if rel.endswith("coord-handoff.md"):
        heads = [i for i, ln in enumerate(lines) if re.match(r"#{1,6}\s", ln)]
        first = heads[-1] + 1 if heads else 0
    out = []
    for i in range(first, len(lines)):
        m = HANDOFF_LINE.search(lines[i])
        ids = HANDOFF_TASK.findall(m.group(1)) if m else []
        if not rel.endswith("coord-handoff.md") and HANDOFF_ROW.match(lines[i]):
            ids = [HANDOFF_ROW.match(lines[i]).group(1)]
        out += [(i + 1, t) for t in dict.fromkeys(ids)]
    return out


def check_handoffs(kb, cards, issues):
    """Error: a Running / Next line names a task whose card is `done`; warning: it names a task with no card in the repo."""
    issues = list(issues)
    tasks = {c.id: c for c in cards if c.type == "task"}
    for g in HANDOFF_FILES:
        for f in sorted(kb.repo.glob(g)):
            rel = f.relative_to(kb.repo).as_posix()
            for n, t in handoff_refs(rel, f.read_text(encoding="utf-8", errors="replace")):
                c = tasks.get(t)
                if c is None:
                    issues.append(Issue("%s:%d" % (rel, n), "warning", "handoff-no-card", "Running / Next names %s: no card in the repo" % t))
                elif c.status == "done":
                    issues.append(Issue("%s:%d" % (rel, n), "error", "handoff-stale", "Running / Next names %s, whose card is done — update the handoff" % t))
    return issues


def format_issues(issues):
    return ["%s: %s [%s] %s" % (i.path, "ошибка" if i.level == "error" else "предупреждение", i.code, i.msg)
            for i in sorted(issues, key=lambda i: (i.path, i.code, i.msg))]


# ───────────────────────── sqlite / FTS5 ─────────────────────────

SCHEMA_VERSION = "2"   # TK-1019: + cards.archived
SCHEMA = """
CREATE TABLE cards(id TEXT PRIMARY KEY, type TEXT, status TEXT, title TEXT, date TEXT, path TEXT, body TEXT, extra TEXT, archived TEXT);
CREATE TABLE links(src TEXT, dst TEXT, kind TEXT, is_path INTEGER, ok INTEGER);
CREATE INDEX links_dst ON links(dst);
CREATE INDEX links_src ON links(src);
CREATE TABLE meta(key TEXT PRIMARY KEY, value TEXT);
"""


def build_db(kb, cards):
    tmp = kb.db_path.with_name(DB_NAME + ".tmp")
    if tmp.exists():
        tmp.unlink()
    conn = sqlite3.connect(str(tmp))
    conn.executescript(SCHEMA)
    try:
        conn.execute("CREATE VIRTUAL TABLE fts USING fts5(id, title, body, tokenize='unicode61 remove_diacritics 0')")
        fts = 1
    except sqlite3.OperationalError:
        fts = 0
    ids = {c.id for c in cards}
    arch = archive_map(kb, cards)
    for c in cards:
        cur = conn.execute("INSERT INTO cards VALUES (?,?,?,?,?,?,?,?,?)",
                           (c.id, c.type, c.status, c.title, c.date, c.path, c.body, json.dumps(c.extra, ensure_ascii=False), arch.get(c.id, "")))
        if fts:
            conn.execute("INSERT INTO fts(rowid, id, title, body) VALUES (?,?,?,?)", (cur.lastrowid, fold(c.id), fold(c.title), fold(c.body)))
    for e in edges_of(cards):
        conn.execute("INSERT INTO links VALUES (?,?,?,?,?)", (e.src, e.dst, e.kind, int(is_path(e.dst)), int(resolves(kb, e.dst, ids))))
    n_files = len(kb.card_files())
    conn.executemany("INSERT INTO meta VALUES (?,?)", [("fts", str(fts)), ("files", str(n_files)), ("schema", SCHEMA_VERSION)])
    conn.commit()
    conn.close()
    os.replace(str(tmp), str(kb.db_path))
    return len(cards)


def ensure_db(kb):
    """Пересобирает `.kb.sqlite`, если его нет или карточки новее/другого числа."""
    files = kb.card_files()
    stale = not kb.db_path.exists()
    if not stale:
        # the archive flag depends on kb.toml and on the files that cite decisions (cited_files): their edit also rebuilds
        newest = max([f.stat().st_mtime for f in files + cited_files(kb)] + [(kb.dir / "kb.toml").stat().st_mtime if (kb.dir / "kb.toml").exists() else 0])
        conn = sqlite3.connect(str(kb.db_path))
        try:
            n = dict(conn.execute("SELECT key, value FROM meta").fetchall())
        finally:
            conn.close()
        stale = newest > kb.db_path.stat().st_mtime or int(n.get("files", -1)) != len(files) or n.get("schema") != SCHEMA_VERSION
    if stale:
        cards, _ = load_cards(kb)
        build_db(kb, cards)
    conn = sqlite3.connect(str(kb.db_path))
    conn.row_factory = sqlite3.Row
    return conn


def search(conn, q, limit=20, all_=False):
    """→ список строк cards; id-совпадение первым, дальше bm25 (id×8, заголовок×4, текст×1) или счёт вхождений без FTS5. Архивные — только при all_."""
    toks = fold(q).split()
    if not toks:
        return []
    live = "" if all_ else " AND archived=''"
    exact = conn.execute("SELECT * FROM cards WHERE lower(id)=?" + live, (fold(q.strip()),)).fetchall()
    has_fts = conn.execute("SELECT value FROM meta WHERE key='fts'").fetchone()[0] == "1"
    if has_fts:
        match = " ".join('"%s"*' % t.replace('"', '""') for t in toks)
        rows = conn.execute("SELECT c.* FROM fts JOIN cards c ON c.rowid = fts.rowid WHERE fts MATCH ?%s ORDER BY bm25(fts, 8.0, 4.0, 1.0) LIMIT ?" % live.replace("archived", "c.archived"),
                            (match, limit)).fetchall()
    else:
        rows = []
        for r in conn.execute("SELECT * FROM cards WHERE 1=1" + live):
            hay = fold(r["id"] + " " + r["title"] + " " + r["body"])
            if all(t in hay for t in toks):
                rows.append((sum(hay.count(t) for t in toks), r))
        rows = [r for _, r in sorted(rows, key=lambda x: -x[0])][:limit]
    seen, out = set(), []
    for r in list(exact) + list(rows):
        if r["id"] not in seen:
            seen.add(r["id"])
            out.append(r)
    return out[:limit]


def snippet(body, q, width=110):
    flat = re.sub(r"\s+", " ", body)
    folded = fold(flat)
    for t in fold(q).split():
        i = folded.find(t)
        if i >= 0 and len(folded) == len(flat):
            a = max(0, i - 40)
            return ("…" if a else "") + flat[a:a + width] + ("…" if a + width < len(flat) else "")
    return flat[:width] + ("…" if len(flat) > width else "")


# ───────────────────────── commands ─────────────────────────

def cmd_new(kb, a):
    if a.type not in kb.types:
        raise KbError("тип «%s» не из списка %s" % (a.type, kb.types))
    cid = nfc(a.id)
    if not re.match(r"^[\w.\-]+$", cid):
        raise KbError("id «%s»: только буквы, цифры, «.», «-», «_»" % cid)
    cards, _ = load_cards(kb)
    for c in cards:
        if c.id == cid:
            raise KbError("id %s уже есть: %s" % (cid, c.path))
    path = kb.dir / a.type / (cid + ".md")
    tpl_dir = kb.dir / "_templates"
    tpl = next((p for p in (tpl_dir / (a.type + ".md"), tpl_dir / "default.md") if p.exists()), None)
    extra = "home: ?\n" if a.type == "decision" and kb.home_from else ""
    if a.type == "source":   # TK-1031 / В-296: the source card also names the author, the form and the original outside git
        extra = "author: ?\nform: ?\noriginal: data/external/%s/\n" % cid
    head = "---\nid: %s\ntype: %s\nstatus: %s\ntitle: %s\ndate: %s\nlinks: []\nsupersedes: []\namends: []\n%s---\n\n" % (
        cid, a.type, "new" if a.type == "source" else "open", json.dumps(a.title, ensure_ascii=False), datetime.date.today().isoformat(), extra)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(head + (tpl.read_text(encoding="utf-8") if tpl else ""), encoding="utf-8", newline="\n")
    print(rel_path(kb, path))
    return 0


def cmd_build(kb, a):
    cards, issues = load_cards(kb)
    n = build_db(kb, cards)
    conn = sqlite3.connect(str(kb.db_path))
    links = conn.execute("SELECT count(*) FROM links").fetchone()[0]
    conn.close()
    print("kb: %d карточек, %d ссылок → %s%s" % (n, links, rel_path(kb, kb.db_path), ("; проблем при разборе: %d (kb check)" % len(issues)) if issues else ""))
    return 0


def cmd_find(kb, a):
    conn = ensure_db(kb)
    rows = search(conn, a.query, a.n, a.all)
    conn.close()
    for r in rows:
        print("%-12s %-9s %-10s %s%s" % (r["id"], r["type"], r["status"], r["title"], "  [архив]" if r["archived"] else ""))
        print("    " + snippet(r["body"], a.query))
    if not rows:
        print("ничего не найдено")
    return 0


def link_rows(conn, cid):
    out = conn.execute("SELECT dst, kind, is_path, ok FROM links WHERE src=? ORDER BY kind, dst", (cid,)).fetchall()
    inn = conn.execute("SELECT src, kind FROM links WHERE dst=? AND src<>? ORDER BY kind, src", (cid, cid)).fetchall()
    return out, inn


def cmd_show(kb, a):
    conn = ensure_db(kb)
    try:
        return show_card(conn, a)
    finally:
        conn.close()


def show_card(conn, a):
    r = conn.execute("SELECT * FROM cards WHERE id=?", (nfc(a.id),)).fetchone()
    if not r:
        raise KbError("карточки %s нет" % a.id)
    print("%s  [%s · %s]  %s\n%s\n%s\n" % (r["id"], r["type"], r["status"], r["date"], r["title"], r["path"]))
    if r["archived"]:
        print("в архиве: %s\n" % r["archived"])
    print(r["body"].strip("\n") + "\n")
    out, inn = link_rows(conn, r["id"])
    n_in = len(inn)
    if not a.all:
        arch = {x[0] for x in conn.execute("SELECT id FROM cards WHERE archived<>''")}
        inn = [x for x in inn if x[0] not in arch]

    def describe(i):
        c = conn.execute("SELECT type, status, title, archived FROM cards WHERE id=?", (i,)).fetchone()
        return "%s · %s  %s%s" % (c["type"], c["status"], c["title"], "  [архив]" if c["archived"] else "") if c else "нет карточки"

    print("Ссылки из карточки:")
    for dst, kind, path, ok in out:
        print("  → %-14s (%s) %s" % (dst, kind, "файл" + ("" if ok else " — НЕ НАЙДЕН") if path else describe(dst)))
    if not out:
        print("  —")
    print("Ссылки на карточку:")
    for src, kind in inn:
        print("  ← %-14s (%s) %s" % (src, kind, describe(src)))
    if not inn:
        print("  —")
    if n_in > len(inn):
        print("  (+%d из архива: kb.py show --all %s)" % (n_in - len(inn), r["id"]))
    return 0


def cmd_list(kb, a):
    conn = ensure_db(kb)
    try:
        return list_cards(conn, a)
    finally:
        conn.close()


def list_cards(conn, a):
    sql, args = "SELECT * FROM cards WHERE 1=1" + ("" if a.all else " AND archived=''"), []
    if a.type:
        sql += " AND type=?"
        args.append(a.type)
    if a.status:
        sql += " AND status=?"
        args.append(a.status)
    if a.link:
        t = nfc(a.link)
        sql += " AND (id IN (SELECT src FROM links WHERE dst=?) OR id IN (SELECT dst FROM links WHERE src=?))"
        args += [t, t]
    for r in conn.execute(sql + " ORDER BY date DESC, id", args):
        print("%-12s %-9s %-10s %s  %s%s" % (r["id"], r["type"], r["status"], r["date"], r["title"], "  [архив]" if r["archived"] else ""))
    return 0


def cmd_check(kb, a):
    cards, issues = load_cards(kb)
    issues = check_handoffs(kb, cards, check_plan(kb, check_cards(kb, cards, issues) + check_rule_homes(kb, cards)))
    issues += check_decision_fields(cards, changed_decision_paths(kb))
    for line in format_issues(issues):
        print(line)
    errors = sum(1 for i in issues if i.level == "error")
    warns = len(issues) - errors
    n_edges = len(edges_of(cards))
    print("kb check: %d карточек, %d ссылок, ошибок %d, предупреждений %d" % (len(cards), n_edges, errors, warns))
    return 1 if errors else 0


def git_lines(repo, *args):
    r = subprocess.run(["git", "-C", str(repo)] + list(args), stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    return [x.decode("utf-8", "replace") for x in r.stdout.split(b"\0") if x] if r.returncode == 0 else []


# TK-1006: проверки карточки задачи, ставшей done в этом коммите (preferences 6 / 35 / 45 / 48, В-263; аудит H1 и H2)
CARD_ALGO = re.compile(r"(?im)^[ \t]*(?:[-*][ \t]+)?\**(?:Algorithm|Алгоритм)\**[ \t]*:(.*)$")
CARD_ALGO_WORDS = (("variants", "варианты"), ("measurement", "замер"), ("chosen", "выбран"))
CARD_WEAK = re.compile(r"(?im)^#{1,6}[ \t]*(?:Weak points|Слабые места)\b")
CARD_RUN = re.compile(r"Σ|P&L|Sharpe|Шарп")
CARD_METRICS_NA = re.compile(r"(?im)^[ \t]*(?:[-*][ \t]+)?\**Metrics\**[ \t]*:[ \t]*n/a\b")
CARD_METRICS = (  # (what the owner asked for, regex)
    ("перехай / re-high days", re.compile(r"перехай|re-?high", re.I)),
    ("drawdown / DD", re.compile(r"drawdown|просадк|\bDD\b", re.I)),
    ("win rate / WR", re.compile(r"win[ -]?rate|винрейт|\bWR\b", re.I)),
    ("Sharpe", re.compile(r"Sharpe|Шарп", re.I)),
    ("stops n·$", re.compile(r"\bstops?\b|стоп", re.I)),
    ("small minuses n·$", re.compile(r"small (?:minuses|losses)|мелк\w+ минус|небольш\w+ минус|малых минус", re.I)),
)


# Text-only rules made mechanical (RULEBOOK §2 / §4 / §5, critic.md, executor.md): a done card is checked for the shape the rule demands
CARD_DEV = re.compile(r"(?im)^#{1,6}[ \t]*(?:Development|Next|Дальше)\b")                       # #10
CARD_NO = re.compile(r"no money (?:at|in|on|for)\b|не работает|does not work", re.I)                               # #39
CARD_NOT_CHECKED = re.compile(r"\bnot (?:checked|tested)\b|\bunchecked\b|не проверен", re.I)   # the list of what was not checked: a heading, a line or a clause
# #40: a «yes» is a verdict LINE («Result: …», «H-418 — works») — never a «quoted» label, «works-like», «what part works», «Works already»
CARD_YES_WORD = r"(?<!not )(?<!не )\b(?:works(?!-)|работает|кандидат|candidate)\b"
CARD_YES = re.compile(r"(?im)^[#>*\s-]*\**(?:verdict|result|label|вердикт|итог|метка)\**\s*[:—–-]+\**.*?" + CARD_YES_WORD
                      + r"|\b[HГ]-\d+\b[^\n]{0,40}?[—–]\s*\**\s*" + CARD_YES_WORD)
CARD_TRIALS = re.compile(r"(?im)^[ \t]*(?:[-*][ \t]+)?\**Trials\**[ \t]*:[ \t]*\**[ \t]*\d+")
CARD_UNSEEN = re.compile(r"(?im)^[ \t]*(?:[-*][ \t]+)?\**Unseen\**[ \t]*:")
# #41: a median of the per-trade result (P&L, win, loss) — a median of times, prices, nulls, features is not this rule
_STAT = r"\b(?:P&L|pnl|per[- ]trades?|trade (?:return|result|gain)|win(?:s|ners?)?|loss(?:es)?|losers?|на сделку|прибыл\w*|убыт\w*)\b"
CARD_MEDIAN = re.compile(r"(?i)\b(?:median|медиан\w*)\b(?:\W+\w+){0,2}?\W+" + _STAT + r"|" + _STAT + r"(?:\W+\w+){0,1}?\W+(?:median|медиан\w*)\b")
CARD_QUOTED = re.compile(r"```.*?```|`[^`\n]*`|«[^»]*»|“[^”]*”|\"[^\"\n]*\"", re.S)
CARD_TOP3 = re.compile(r"without top 3|без топ-3", re.I)                                        # #118
CARD_DATA = re.compile(r"(?im)^(?:#{1,6}[ \t]*|[ \t]*(?:[-*][ \t]+)?\**)Data\b\**[ \t]*:?")      # #119
CARD_MONTH = re.compile(r"\b20\d\d-\d\d\b")                                                      # #120
CARD_ROBUST = re.compile(r"(?im)^#{1,6}[ \t]*Robustness\b")


def card_gaps(text, was_done):
    """Что не хватает карточке задачи, которая стала done в этом коммите; [] — всё есть или карточка не новая done."""
    try:
        meta, body = parse_card_text(text)
    except ValueError:
        return []  # front matter проверяет kb check
    if meta.get("type") != "task" or meta.get("status") != "done" or was_done:
        return []
    gaps = []
    m = CARD_ALGO.search(body)
    if not m:
        gaps.append("no «Algorithm: variants — …; measurement — …; chosen — … because …» line (preferences 6); "
                    "infra / code-only card: «Algorithm: n/a — reason»")
    elif "n/a" not in m.group(1).lower() and not all(any(w in m.group(1).lower() for w in ws) for ws in CARD_ALGO_WORDS):
        gaps.append("Algorithm line lacks variants / measurement / chosen (preferences 6), or write «Algorithm: n/a — reason»")
    if not CARD_WEAK.search(body):
        gaps.append("no «Weak points» heading (preferences 45)")
    quoted = CARD_QUOTED.sub(" ", body)  # quoted text (old labels, citations of the rules) is not a claim of this card
    no_run = CARD_METRICS_NA.search(body)  # «Metrics: n/a — reason»: no run in this card (infra, benchmark): the result-shape rules below do not apply
    if not CARD_DEV.search(body):
        gaps.append("no «Development» / «Next» / «Дальше» heading: every result ends with development paths (RULEBOOK §4)")
    if not no_run:
        if CARD_NO.search(quoted) and not CARD_NOT_CHECKED.search(body):
            gaps.append("a «no» without the list of what was «not checked»: nearest variant, opposite action, the not-checked list (RULEBOOK §4)")
        if CARD_YES.search(quoted) and not (CARD_TRIALS.search(body) and CARD_UNSEEN.search(body)):
            gaps.append("a «yes» needs «Trials: N» (best of how many) and «Unseen:» (days not seen) lines (RULEBOOK §4)")
        if CARD_MEDIAN.search(quoted):
            gaps.append("median of a per-trade result: no median, no mixed per-trade mean — sums and count (RULEBOOK §5); no trades here: «Metrics: n/a — reason»")
    if CARD_RUN.search(body) and not no_run:
        if not CARD_TOP3.search(body):
            gaps.append("run card lacks «without top 3» / «без топ-3» (trade list + sum without the top 3, best month, best coin; RULEBOOK §5)")
        if not CARD_DATA.search(body):
            gaps.append("run card lacks a «Data:» heading (the report opens with a data sheet; RULEBOOK §2)")
        if len(set(CARD_MONTH.findall(body))) < 3:
            gaps.append("run card lacks the monthly table (≥ 3 rows 20YY-MM; RULEBOOK §5)")
        if not CARD_ROBUST.search(body):
            gaps.append("run card lacks a «Robustness» heading (RULEBOOK §5)")
        if not re.search(r"deposit|депозит", body, re.I):
            gaps.append("run card lacks money as month % of the «deposit» (RULEBOOK §5, В-274)")
    if CARD_RUN.search(body) and not no_run:
        miss = [name for name, rx in CARD_METRICS if not rx.search(body)]
        if miss:
            gaps.append("run card lacks key metrics (preferences 35, В-263): " + ", ".join(miss)
                        + "; no run in this card: «Metrics: n/a — reason»")
    return gaps


CARD_STATE_HEAD = re.compile(r"(?im)^#{1,6}[ \t]*State\b[^\n]*$")


def state_text(body):
    """Text of the «State» section of a task card ('' when the heading is missing or empty)."""
    m = CARD_STATE_HEAD.search(body)
    if not m:
        return ""
    rest = body[m.end():]
    nxt = re.search(r"(?m)^#{1,6}[ \t]", rest)
    return (rest[:nxt.start()] if nxt else rest).strip()


def new_done_gaps(text, was_done):
    """TK-1064: what a card that becomes `done` in this commit lacks beyond card_gaps: a task card — a non-empty «State» section;
    a decision card — `home:` (the file where its rule acts, or `home: none — <reason>`). Old done cards are not asked."""
    try:
        meta, body = parse_card_text(text)
    except ValueError:
        return []
    if meta.get("status") != "done" or was_done:
        return []
    if meta.get("type") == "task" and not state_text(body):
        return ["no non-empty «State» section: the card is the state of the task (what is done, what is next)"]
    if meta.get("type") == "decision" and not str(meta.get("home", "")).strip():
        return ["a done decision needs `home:` — the file where its rule acts, or `home: none — <reason>`"]
    return []


def changed_done_cards(kb, names, new_rev, old_rev):
    """[(путь, текст в new_rev, был ли done в old_rev)] для карточек kb/task/TK-N.md и kb/decision/*.md из names; new_rev "" = индекс."""
    out = []
    for name in names:
        if not re.fullmatch(r".*kb/(?:task/TK-\d+|decision/[^/]+)\.md", name.replace("\\", "/")):
            continue
        new = subprocess.run(["git", "-C", str(kb.repo), "show", "%s:%s" % (new_rev, name)], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
        if new.returncode != 0:
            continue
        old = subprocess.run(["git", "-C", str(kb.repo), "show", "%s:%s" % (old_rev, name)], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
        was_done = False
        if old.returncode == 0:
            try:
                was_done = parse_card_text(old.stdout.decode("utf-8", "replace"))[0].get("status") == "done"
            except ValueError:
                pass
        out.append((name, new.stdout.decode("utf-8", "replace"), was_done))
    return out


def staged_done_cards(kb):
    """[(путь, текст в индексе, был ли done в HEAD)] для staged kb/task/TK-N.md (добавлены или изменены)."""
    names = git_lines(kb.repo, "diff", "--cached", "--name-only", "--diff-filter=AM", "-z", "--", kb.rel)
    return changed_done_cards(kb, names, "", "HEAD")


def cmd_cardgate(kb, a):
    """tools/land.sh, предусловия (до слияния и до набора тестов): те же пробелы карточек, что видит precommit в коммите слияния
    (State / Algorithm / Weak points / метрики у карточки, ставшей done), но по ветке: карточки, изменённые в base...head, против merge-base."""
    mb = git_lines(kb.repo, "merge-base", a.base, a.head)
    if not mb:
        raise KbError("нет merge-base %s %s" % (a.base, a.head))
    names = git_lines(kb.repo, "diff", "--name-only", "--diff-filter=AM", "-z", "%s...%s" % (a.base, a.head), "--", kb.rel)
    bad = [(n, g) for n, t, w in changed_done_cards(kb, names, a.head, mb[0].strip()) for g in [card_gaps(t, w) + new_done_gaps(t, w)] if g]
    for name, gaps in bad:
        print("kb cardgate: %s set to done —" % name)
        for g in gaps:
            print("  - " + g)
    return 1 if bad else 0


def cmd_precommit(kb, a):
    """Для git-хука и хука Claude: `kb check` только если в коммит попал kb/ (или, с --changed, есть любые правки kb/);
    потом (только staged) карточки задач, ставшие done: Algorithm, Weak points, метрики прогона (TK-1006, H1 / H2)."""
    if a.changed:
        names = [x[3:] for x in git_lines(kb.repo, "status", "--porcelain", "-z", "--", kb.rel)]
    else:
        names = git_lines(kb.repo, "diff", "--cached", "--name-only", "-z", "--", kb.rel)
    if not names:
        return 0
    rc = cmd_check(kb, a)
    if rc or a.changed:
        return rc
    try:  # a bug of this gate never blocks a commit
        bad = [(n, g) for n, t, w in staged_done_cards(kb) for g in [card_gaps(t, w) + new_done_gaps(t, w)] if g]
    except Exception:
        return 0
    for name, gaps in bad:
        print("kb precommit: %s set to done —" % name)
        for g in gaps:
            print("  - " + g)
    return 1 if bad else 0


def cmd_install_hook(kb, a):
    hooks = git_lines(kb.repo, "rev-parse", "--git-path", "hooks")
    if not hooks:
        raise KbError("не git-репозиторий")
    hook = (kb.repo / hooks[0].strip()).resolve()
    hook.mkdir(parents=True, exist_ok=True)
    f = hook / "pre-commit"
    me = os.path.relpath(str(Path(__file__).resolve()), str(kb.repo)).replace(os.sep, "/")
    block = ('# kb-hook: проверка карточек, только если в коммит попал kb/\n'
             'PY=$(command -v python3 || command -v python) && "$PY" "$(git rev-parse --show-toplevel)/%s" precommit || '
             '{ [ -z "$PY" ] || exit 1; }\n' % me)
    cur = f.read_text(encoding="utf-8") if f.exists() else "#!/bin/sh\n"
    if "# kb-hook" in cur:
        print("хук уже установлен: %s" % f)
        return 0
    f.write_text(cur.rstrip("\n") + "\n" + block, encoding="utf-8", newline="\n")
    try:
        f.chmod(f.stat().st_mode | 0o111)
    except OSError:
        pass
    print("хук установлен: %s" % f)
    return 0


# ───────────────────────── archive view (TK-1018 v2; the site is gone, TK-1019): find / show / list hide archived cards ─────────────────────────

def cited_files(kb):
    """Files of `[view] cited_in` (globs from the repo root): what agents and the owner follow now."""
    return [f for g in (kb.cfg.get("view") or {}).get("cited_in") or [] for f in sorted(kb.repo.glob(g)) if f.is_file()]


def cited_ids(kb):
    """Ids named in cited_files."""
    return {m.replace("B", "В") for f in cited_files(kb) for m in CARD_CITE.findall(f.read_text(encoding="utf-8", errors="replace"))}


def archive_map(kb, cards):
    """id → причина архива (нет в словаре — карточка в рабочем виде). Правила — kb.toml [view], [keep], [archive]; файлы не двигаются, ссылки живы (TK-1018 v2).
    Решение (В-289: лишнее убрано из виду, ничего не удалено): заменено / снято / `kind: one-off` (разовое, исполнено; кроме названных в `cited_in`) → архив. Задача остаётся: открыта, ссылка из цепочки базы `base_chain` или `keep` (последняя карточка живой линии).
    Протокол остаётся: идёт, или на него ссылаются цепочка базы / открытая задача."""
    cfg = kb.cfg.get("view") or {}
    edges = [e for e in edges_of(cards) if e.kind != "supersedes"]
    new = {}
    for c in cards:
        for t in c.supersedes:
            new.setdefault(t, []).append(c.id)
    live = {c.id for c in cards if c.type == "task" and c.status in ("open", "running")}
    chain = {e.dst for e in edges if e.src in set(cfg.get("base_chain") or [])}   # задачи и протоколы, на которые ссылаются шаги базы
    liveref = {e.dst for e in edges if e.src in live}
    keep = kb.cfg.get("keep") or {}
    cited = cited_ids(kb)
    manual = kb.cfg.get("archive") or {}
    out = {}
    for c in cards:
        if c.id in manual:
            out[c.id] = manual[c.id]
        elif c.id in keep or c.id in live:
            continue
        elif c.status in ("superseded", "dropped"):
            out[c.id] = ("заменено: " + ", ".join(new[c.id])) if c.id in new else "снято"
        elif c.extra.get("kind") == "one-off" and c.id not in cited:
            out[c.id] = "разовое, исполнено"
        elif c.type == "task" and c.id not in chain:
            out[c.id] = "задача закрыта: не в цепочке базы и не последняя карточка живой линии"
        elif c.type == "protocol" and c.status != "running" and c.id not in chain | liveref:
            out[c.id] = "протокол прошлой базы или закрытой задачи"
    return out



# ───────────────────────── main ─────────────────────────

def main(argv=None):
    p = argparse.ArgumentParser(prog="kb", description="база знаний проекта: карточки Markdown в git")
    p.add_argument("--kb", help="каталог kb (по умолчанию — ближайший kb/kb.toml вверх от текущего, или $KB_DIR)")
    sp = p.add_subparsers(dest="cmd", required=True)
    s = sp.add_parser("new", help="создать карточку из шаблона")
    s.add_argument("type")
    s.add_argument("id")
    s.add_argument("title")
    s.set_defaults(fn=cmd_new)
    sp.add_parser("build", help="собрать kb/.kb.sqlite (карточки, ссылки, FTS5)").set_defaults(fn=cmd_build)
    s = sp.add_parser("find", help="полнотекстовый поиск")
    s.add_argument("query")
    s.add_argument("-n", type=int, default=20)
    s.add_argument("--all", action="store_true", help="и архивные карточки")
    s.set_defaults(fn=cmd_find)
    s = sp.add_parser("show", help="карточка + ссылки из неё и на неё")
    s.add_argument("id")
    s.add_argument("--all", action="store_true", help="архивную карточку и ссылки на неё из архива")
    s.set_defaults(fn=cmd_show)
    s = sp.add_parser("list", help="список карточек")
    s.add_argument("--type")
    s.add_argument("--status")
    s.add_argument("--link", help="только карточки, связанные с этим id (в любую сторону)")
    s.add_argument("--all", action="store_true", help="и архивные карточки")
    s.set_defaults(fn=cmd_list)
    sp.add_parser("check", help="битые ссылки, сироты, дубли, front matter; код 1 при ошибках").set_defaults(fn=cmd_check)
    s = sp.add_parser("precommit", help="check, только если в коммит попал kb/")
    s.add_argument("--changed", action="store_true", help="смотреть любые правки kb/ (не только staged)")
    s.set_defaults(fn=cmd_precommit)
    s = sp.add_parser("cardgate", help="карточки, ставшие done в base...head, без State / Algorithm / метрик (предусловие tools/land.sh); код 1")
    s.add_argument("base")
    s.add_argument("head")
    s.set_defaults(fn=cmd_cardgate)
    s = sp.add_parser("relations", help="отчёт (не проверка, код 0): замены, названные в тексте решений, но не объявленные в supersedes / amends")
    s.add_argument("--all", action="store_true", help="и уже объявленные")
    s.set_defaults(fn=cmd_relations)
    sp.add_parser("install-hook", help="поставить git pre-commit, вызывающий precommit").set_defaults(fn=cmd_install_hook)
    a = p.parse_args(argv)
    for stream in (sys.stdout, sys.stderr):
        if hasattr(stream, "reconfigure"):
            stream.reconfigure(encoding="utf-8")
    try:
        return a.fn(Kb(find_kb_dir(a.kb)), a)
    except KbError as e:
        print("kb: %s" % e, file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
