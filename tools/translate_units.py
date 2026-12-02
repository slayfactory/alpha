#!/usr/bin/env python3
"""TK-843 / В-250: translate only the units of a file that hold Russian; every other byte stays untouched by construction.

  python tools/translate_units.py extract <paths...> --out units.jsonl [--kinds md,code]
  python tools/translate_units.py apply units.jsonl translated.jsonl [--dry-run] [--refused refused.jsonl] [--exceptions-out FILE]
  python tools/translate_units.py residual <paths...>
  (translated.jsonl: {"id", "text"} lines; translated.txt: blocks `@@@ <n>` + text, n = 1-based position in units.jsonl)

extract  Markdown: unit = paragraph / list item / heading / blockquote line / one table row / `title:` of the front matter /
         a `#` comment line inside a fenced shell block. Code (.rs .py .sh): unit = a block of consecutive comment lines or one
         trailing comment; string literals, docstrings, heredocs are never emitted. A unit without translatable Russian (Cyrillic
         outside code spans, ids, paths, links, «…» quotes) is never emitted. Each unit: id, path, kind, text, lines, 2 lines of
         read-only context before / after (ctx_before, ctx_after), `header` of a table row, `owner` = quotes must stay verbatim.
apply    replaces exactly the byte ranges of the units. A unit is refused (the file keeps its bytes there) when the source of the
         range no longer matches the sha of its id, when the line count of a code unit (or of a one-line Markdown unit) changed,
         or when a protected token differs (numbers, ids, code spans, paths, links, symbols, identifier-like tokens, owner quotes).
residual per file: Cyrillic characters left, split into allowed (code spans, ids, paths, links, «…» quotes, fenced code,
         string literals and docstrings in code) and not allowed (translatable prose, comments).
"""
import argparse
import collections
import hashlib
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import translate_check as tc  # noqa: E402  (the protected-token functions are reused, not copied)

CYR = tc.CYR
FRONT = re.compile(rb'^---[ \t]*\r?\n')
HEADING = re.compile(r'^(#{1,6})[ \t]+(.*\S)[ \t]*$')
FENCE_LINE = re.compile(r'^[ \t]*(```+|~~~+)(.*)$')
BULLET = re.compile(r'^([ \t]*)([-*+]|\d+[.)])([ \t]+)(\S.*)?$')
QUOTE_LINE = re.compile(r'^([ \t]*(?:>[ \t]?)+)(.*)$')
TABLE_ROW = re.compile(r'^[ \t]*\|')
TABLE_SEP = re.compile(r'^[ \t]*\|?[ \t]*:?-{2,}:?[ \t]*(\|[ \t]*:?-{2,}:?[ \t]*)*\|?[ \t]*$')
RULE = re.compile(r'^[ \t]*([-*_])([ \t]*\1){2,}[ \t]*$')
OWNER_HEAD = re.compile(r"^(Слов[ао] владельца|Owner'?s words?)\b", re.I)
OWNER_WORD = re.compile(r'владел|owner', re.I)
SHELL_FENCE = {'', 'bash', 'sh', 'shell', 'console', 'zsh', 'text', 'txt'}
SYMBOLS = '→≥≤±×≈Σ'
# identifier-like tokens: they must survive the translation at least as often as in the source
IDENT = re.compile(r'[^\sА-Яа-яЁё]*(?:_|::|=|\(\)|[a-z][A-Z]|\b[A-Z][A-Z0-9]+\b)[^\sА-Яа-яЁё]*')
CRLF = chr(13) + chr(10)
LF = chr(10)
TRIM = '.,;:!?"\'«»—–*()[]{}<>'


def sha(b):
    return hashlib.sha1(b).hexdigest()[:10]


def translatable(text):
    """True when Russian prose is left after code spans, quotes, ids, placeholders, links, URLs and paths are cut out."""
    s = tc.FENCE.sub(' ', text)
    s = tc.INLINE.sub(' ', s)
    s = tc.MDLINK.sub(' ', s)
    s = tc.WIKI.sub(' ', s)
    s = tc.URL.sub(' ', s)
    s = tc.QUOTE.sub(' ', s)
    s = tc.ID.sub(' ', s)
    s = tc.PLACEHOLDER.sub(' ', s)
    s = tc.PATH.sub(' ', s)
    return bool(CYR.search(s))


def split_lines(data):
    """[(start, end_without_eol, line_end_incl_eol)] over bytes."""
    out = []
    pos = 0
    n = len(data)
    while pos < n:
        nl = data.find(b'\n', pos)
        if nl < 0:
            nl = n
            nxt = n
        else:
            nxt = nl + 1
        end = nl - 1 if nl > pos and data[nl - 1:nl] == b'\r' else nl
        out.append((pos, end, nxt))
        pos = nxt
    return out


def context(lines, data, i0, i1):
    def get(i):
        a, b, _ = lines[i]
        return data[a:b].decode('utf-8', 'replace')
    before = [get(i) for i in range(max(0, i0 - 2), i0)]
    after = [get(i) for i in range(i1 + 1, min(len(lines), i1 + 3))]
    return before, after


def mk_unit(path, data, lines, kind, start, end, text, i0, i1, **extra):
    raw = data[start:end]
    u = {'id': f'{path}:{start}-{end}:{sha(raw)}', 'path': path, 'kind': kind, 'text': text,
         'lines': text.count('\n') + 1}
    u['ctx_before'], u['ctx_after'] = context(lines, data, i0, i1)
    u.update(extra)
    return u


# ---------------------------------------------------------------- Markdown

def extract_md(path, data):
    units = []
    lines = split_lines(data)
    txt = [data[a:b].decode('utf-8') for a, b, _ in lines]
    n = len(lines)
    i = 0
    if n and FRONT.match(data):
        j = 1
        while j < n and txt[j].strip() != '---':
            m = re.match(r'^title:[ \t]*(.*)$', txt[j])
            if m and CYR.search(m.group(1)):
                val = m.group(1)
                off = lines[j][0] + len(txt[j].encode('utf-8')) - len(val.encode('utf-8'))
                end = lines[j][1]
                if len(val) >= 2 and val[0] == val[-1] and val[0] in '"\'':
                    off += 1
                    end -= 1
                    val = val[1:-1]
                if translatable(val):
                    units.append(mk_unit(path, data, lines, 'title', off, end, val, j, j))
            j += 1
        i = j + 1
    fence = None
    fence_lang = ''
    owner_sec = False
    cur = None  # open paragraph / list item: dict(start_line, first_text_off, indent, texts)

    def flush():
        nonlocal cur
        if cur is None:
            return
        text = '\n'.join(cur['texts'])
        if translatable(text):
            s = cur['off']
            e = lines[cur['last']][1]
            units.append(mk_unit(path, data, lines, cur['kind'], s, e, text, cur['first'], cur['last'],
                                 indent=cur['cont_indent'], owner=bool(OWNER_WORD.search(text))))
        cur = None

    while i < n:
        a, b, _ = lines[i]
        line = txt[i]
        fm = FENCE_LINE.match(line)
        if fence is not None:
            if fm and fm.group(1)[0] == fence[0] and len(fm.group(1)) >= len(fence) and not fm.group(2).strip():
                fence = None
            elif fence_lang in SHELL_FENCE:
                cm = re.search(r'(^|[ \t])#[ \t]?(.*)$', line)
                if cm and not line.lstrip().startswith('#!') and CYR.search(cm.group(2)) and translatable(cm.group(2)):
                    start = a + len(line[:cm.start(2)].encode('utf-8'))
                    units.append(mk_unit(path, data, lines, 'fence-comment', start, b, cm.group(2), i, i))
            i += 1
            continue
        if fm:
            flush()
            fence = fm.group(1)
            fence_lang = fm.group(2).strip().lower()
            i += 1
            continue
        if not line.strip():
            flush()
            i += 1
            continue
        hm = HEADING.match(line)
        if hm:
            flush()
            owner_sec = bool(OWNER_HEAD.match(hm.group(2)))
            if translatable(hm.group(2)):
                start = a + len(line[:hm.start(2)].encode('utf-8'))
                units.append(mk_unit(path, data, lines, 'heading', start, b, hm.group(2), i, i))
            i += 1
            continue
        if TABLE_ROW.match(line):
            flush()
            if not TABLE_SEP.match(line) and translatable(line.strip()):
                lead = len(line) - len(line.lstrip())
                start = a + len(line[:lead].encode('utf-8'))
                header = None
                k = i
                while k > 0 and TABLE_ROW.match(txt[k - 1]):
                    k -= 1
                if k != i and k + 1 < n:
                    header = txt[k].strip()
                units.append(mk_unit(path, data, lines, 'table-row', start, b, line.strip(), i, i, header=header))
            i += 1
            continue
        qm = QUOTE_LINE.match(line)
        if qm:
            flush()
            if not owner_sec and translatable(qm.group(2)):
                start = a + len(qm.group(1).encode('utf-8'))
                units.append(mk_unit(path, data, lines, 'quote', start, b, qm.group(2), i, i,
                                     owner=bool(OWNER_WORD.search(qm.group(2)))))
            i += 1
            continue
        if RULE.match(line):
            flush()
            i += 1
            continue
        bm = BULLET.match(line)
        if bm and bm.group(4):
            flush()
            start = a + len(line[:bm.start(4)].encode('utf-8'))
            cur = {'kind': 'item', 'first': i, 'last': i, 'off': start, 'texts': [bm.group(4)], 'cont_indent': None}
            i += 1
            continue
        # plain text: a new paragraph or a continuation of the open one
        if cur is None:
            lead = len(line) - len(line.lstrip())
            start = a + len(line[:lead].encode('utf-8'))
            cur = {'kind': 'paragraph', 'first': i, 'last': i, 'off': start, 'texts': [line.strip()], 'cont_indent': None}
        else:
            lead = len(line) - len(line.lstrip())
            if cur['cont_indent'] is None:
                cur['cont_indent'] = line[:lead]
            cur['texts'].append(line[lead:].rstrip())
            cur['last'] = i
        i += 1
    flush()
    for u in units:
        u.setdefault('indent', None)
    return units


# ---------------------------------------------------------------- code comments

def lex_rust(b):
    """Comment tokens [(start, end)] of a Rust source (marker included); strings, chars, raw strings are skipped."""
    out = []
    i = 0
    n = len(b)
    while i < n:
        c = b[i:i + 1]
        if b[i:i + 2] == b'//':
            e = i
            while e < n and b[e] not in (10, 13):
                e += 1
            out.append((i, e))
            i = e
        elif b[i:i + 2] == b'/*':
            depth = 1
            j = i + 2
            while j < n and depth:
                if b[j:j + 2] == b'/*':
                    depth += 1
                    j += 2
                elif b[j:j + 2] == b'*/':
                    depth -= 1
                    j += 2
                else:
                    j += 1
            out.append((i, j))
            i = j
        elif c == b'"':
            i = skip_dq(b, i + 1)
        elif c == b'r' and (i == 0 or not (b[i - 1:i].isalnum() or b[i - 1:i] == b'_')) and re.match(rb'r#*"', b[i:i + 40]):
            m = re.match(rb'r(#*)"', b[i:i + 40])
            close = b'"' + m.group(1)
            j = b.find(close, i + len(m.group(0)))
            i = n if j < 0 else j + len(close)
        elif c == b"'":
            if b[i + 1:i + 2] == b'\\':
                j = b.find(b"'", i + 2)
                i = i + 1 if j < 0 else j + 1
            else:
                ln = 1
                lead = b[i + 1] if i + 1 < n else 0
                if lead >= 0xF0:
                    ln = 4
                elif lead >= 0xE0:
                    ln = 3
                elif lead >= 0xC0:
                    ln = 2
                if b[i + 1 + ln:i + 2 + ln] == b"'":
                    i = i + 2 + ln
                else:
                    i += 1
        else:
            i += 1
    return out


def skip_dq(b, i):
    n = len(b)
    while i < n:
        if b[i] == 92:
            i += 2
        elif b[i] == 34:
            return i + 1
        else:
            i += 1
    return n


def lex_py(b):
    out = []
    i = 0
    n = len(b)
    while i < n:
        c = b[i]
        if c == 35:
            e = i
            while e < n and b[e] not in (10, 13):
                e += 1
            out.append((i, e))
            i = e
        elif c in (34, 39):
            q = bytes([c])
            if b[i:i + 3] == q * 3:
                j = i + 3
                while j < n and b[j:j + 3] != q * 3:
                    j += 2 if b[j] == 92 else 1
                i = min(n, j + 3)
            else:
                j = i + 1
                while j < n and b[j] != c and b[j] != 10:
                    j += 2 if b[j] == 92 else 1
                i = min(n, j + 1)
        else:
            i += 1
    return out


def lex_sh(b):
    out = []
    i = 0
    n = len(b)
    heredocs = []  # (word, strip_tabs)
    word_start = True
    while i < n:
        c = b[i]
        if c == 10:
            i += 1
            while heredocs:
                word, strip = heredocs.pop(0)
                while i < n:
                    e = b.find(b'\n', i)
                    e = n if e < 0 else e
                    ln = b[i:e].rstrip(b'\r')
                    i = e + 1
                    if (ln.lstrip(b'\t') if strip else ln) == word:
                        break
            word_start = True
            continue
        if c == 92:
            i += 2
            word_start = False
            continue
        if c == 35 and word_start:
            e = i
            while e < n and b[e] not in (10, 13):
                e += 1
            if b[i:i + 2] != b'#!' or i != 0:
                out.append((i, e))
            i = e
            continue
        if c == 39:
            j = b.find(b"'", i + 1)
            i = n if j < 0 else j + 1
            word_start = False
            continue
        if c == 34:
            i = skip_dq(b, i + 1)
            word_start = False
            continue
        if b[i:i + 2] == b'<<' and b[i:i + 3] != b'<<<':
            m = re.match(rb'<<(-?)[ \t]*(?:\'([^\']+)\'|"([^"]+)"|([A-Za-z_][A-Za-z0-9_]*))', b[i:i + 80])
            if m:
                heredocs.append((m.group(2) or m.group(3) or m.group(4), bool(m.group(1))))
                i += len(m.group(0))
                word_start = False
                continue
        word_start = c in b' \t;&|(){'
        i += 1
    return out


LEXERS = {'.rs': (lex_rust, (b'///', b'//!', b'//')), '.py': (lex_py, (b'#',)), '.sh': (lex_sh, (b'#',))}


def extract_code(path, data):
    lex, markers = LEXERS[os.path.splitext(path)[1]]
    lines = split_lines(data)
    starts = [a for a, _, _ in lines]
    import bisect
    toks = []
    for s, e in lex(data):
        if data[s:s + 2] == b'/*':
            continue  # block comments are reported by `residual`; none in scope
        li = bisect.bisect_right(starts, s) - 1
        a, b_, _ = lines[li]
        marker = next(m for m in markers if data[s:].startswith(m))
        full = not data[a:s].strip()
        te = min(e, b_)
        toks.append((li, s, te, marker, full, data[a:s]))
    units = []
    k = 0
    while k < len(toks):
        li, s, e, marker, full, lead = toks[k]
        if not full:
            body_s = s + len(marker) + (1 if data[s + len(marker):s + len(marker) + 1] == b' ' else 0)
            text = data[body_s:e].decode('utf-8').rstrip()
            if CYR.search(text) and translatable(text):
                units.append(mk_unit(path, data, lines, 'trail', body_s, body_s + len(text.encode('utf-8')), text, li, li))
            k += 1
            continue
        block = [toks[k]]
        while k + 1 < len(toks):
            nx = toks[k + 1]
            if nx[4] and nx[0] == block[-1][0] + 1 and nx[3] == marker and nx[5] == lead:
                block.append(nx)
                k += 1
            else:
                break
        k += 1
        prefixes = []
        texts = []
        for (bl, bs, be, bm, _, _) in block:
            p = bs + len(bm) + (1 if data[bs + len(bm):bs + len(bm) + 1] == b' ' else 0)
            prefixes.append(data[lines[bl][0]:p].decode('utf-8'))
            texts.append(data[p:be].decode('utf-8').rstrip())
        text = '\n'.join(texts)
        if CYR.search(text) and translatable(text):
            first_start = lines[block[0][0]][0] + len(prefixes[0].encode('utf-8'))
            last_end = block[-1][2]
            # trailing whitespace of the last line is outside the unit; of inner lines it is dropped (rstrip) only if present in source
            units.append(mk_unit(path, data, lines, 'comment', first_start, last_end, text, block[0][0], block[-1][0],
                                 prefixes=prefixes[1:]))
    return units


def extract_file(path):
    with open(path, 'rb') as f:
        data = f.read()
    ext = os.path.splitext(path)[1]
    if ext == '.md':
        return extract_md(path, data)
    if ext in LEXERS:
        return extract_code(path, data)
    raise SystemExit(f'translate_units: unsupported file type {path}')


# ---------------------------------------------------------------- apply

def tokens_of(text):
    cnt = collections.Counter()
    for t in text.split():
        t = re.sub(r'(?<=\d),(?=\d)', '.', t.strip(TRIM))  # a decimal comma inside a name (MR(1,5) == MR(1.5)
        if t and not CYR.search(t) and IDENT.fullmatch(t):
            cnt[t] += 1
        elif t and CYR.search(t) and '_' in t and re.fullmatch(r'[\w.\-]+', t):
            cnt[t] += 1  # a name with Cyrillic inside (`ρ_ось`) is an identifier too
    for ch in text:
        if ch in SYMBOLS:
            cnt['sym:' + ch] += 1
    return cnt


def protected_diff(src, dst, owner):
    if owner:  # owner quotes are compared whole (category quotes); their decimal commas are not numbers of the text
        cut = lambda t: tc.QUOTE.sub(lambda m: m.group(0) if not CYR.search(m.group(1)) else '«»', t)
        a, _ = tc.extract(cut(src), False)
        b, _ = tc.extract(cut(dst), True)
        qa = [m.group(1) for m in tc.QUOTE.finditer(src) if CYR.search(m.group(1))]
        qb = collections.Counter(m.group(1) for m in tc.QUOTE.finditer(dst) if CYR.search(m.group(1)))
        out = [f'quotes lost: {q[:80]!r}' for q in (collections.Counter(qa) - qb).elements()]
        for cat in ['numbers', 'ids', 'code', 'paths', 'links']:
            out += [f'{cat} lost x{n}: {t[:80]!r}' for t, n in (a[cat] - b[cat]).items()]
            out += [f'{cat} added x{n}: {t[:80]!r}' for t, n in (b[cat] - a[cat]).items()]
        for tok, n in (tokens_of(src) - tokens_of(dst)).items():
            out.append(f'token lost x{n}: {tok!r}')
        return out
    a, _ = tc.extract(src, False)
    b, _ = tc.extract(dst, True)
    cats = ['numbers', 'ids', 'code', 'paths', 'links'] + (['quotes'] if owner else [])
    out = []
    for cat in cats:
        for tok, n in (a[cat] - b[cat]).items():
            out.append(f'{cat} lost x{n}: {tok[:80]!r}')
        for tok, n in (b[cat] - a[cat]).items():
            out.append(f'{cat} added x{n}: {tok[:80]!r}')
    for tok, n in (tokens_of(src) - tokens_of(dst)).items():
        out.append(f'token lost x{n}: {tok!r}')
    return out


def lost_quotes(src, dst):
    a, _ = tc.extract(src, False)
    b, _ = tc.extract(dst, True)
    return list((a['quotes'] - b['quotes']).elements())


def build_replacement(u, new, eol):
    """New bytes for the range of the unit, or a refusal reason string."""
    if not isinstance(new, str) or not new.strip():
        return 'empty translation'
    new = new.replace('\r\n', '\n')
    nl = new.count('\n') + 1
    kind = u['kind']
    if kind == 'comment':
        if nl != u['lines']:
            return f'line count {u["lines"]} -> {nl}'
        parts = new.split('\n')
        pre = u['prefixes']
        out = [parts[0]]
        for p, t in zip(pre, parts[1:]):
            out.append((p if t.strip() else p.rstrip()) + t)
        return eol.join(out).encode('utf-8')
    if kind in ('trail', 'heading', 'title', 'table-row', 'quote', 'fence-comment'):
        if nl != 1:
            return f'line count 1 -> {nl}'
        if kind == 'table-row':
            s, t = u['text'].strip(), new.strip()
            if not (t.startswith('|') and t.endswith('|') == s.endswith('|')):
                return 'table row edges changed'
            if t.count('|') != s.count('|'):
                return f'pipe count {s.count("|")} -> {t.count("|")}'
        return new.rstrip().encode('utf-8')
    # paragraph / item: any number of lines >= 1 when the source had several; no line may open a block
    if u['lines'] == 1 and nl != 1:
        return f'line count 1 -> {nl}'
    parts = [p.strip() for p in new.split('\n')]
    if '' in parts:
        return 'blank line inside the unit'
    ind = u.get('indent') or ''
    for p in parts[1:]:
        if BULLET.match(p) or HEADING.match(p) or TABLE_ROW.match(p) or p.startswith('>') or FENCE_LINE.match(p):
            return f'a continuation line opens a block: {p[:40]!r}'
    return (eol.join([parts[0]] + [ind + p for p in parts[1:]])).encode('utf-8')


def apply_units(units, translated, dry=False):
    by_path = collections.defaultdict(list)
    for u in units:
        by_path[u['path']].append(u)
    refused = []
    done = 0
    quote_exc = []
    for path, us in by_path.items():
        with open(path, 'rb') as f:
            data = f.read()
        eol = '\r\n' if b'\r\n' in data else '\n'
        edits = []
        for u in us:
            m = re.match(r'^(.*):(\d+)-(\d+):([0-9a-f]+)$', u['id'])
            s, e, h = int(m.group(2)), int(m.group(3)), m.group(4)
            if sha(data[s:e]) != h:
                refused.append((u, 'source sha mismatch (file changed since extract)'))
                continue
            if u['id'] not in translated:
                refused.append((u, 'no translation'))
                continue
            new = translated[u['id']]
            r = build_replacement(u, new, eol)
            if isinstance(r, str):
                refused.append((u, r))
                continue
            diff = protected_diff(u['text'], new.replace('\r\n', '\n'), bool(u.get('owner')))
            if diff:
                refused.append((u, 'protected: ' + '; '.join(diff[:4])))
                continue
            if not u.get('owner') and path.endswith('.md'):
                lq = lost_quotes(u['text'], new)
                if lq and re.search(r'В-\d+', u['text']):  # a quote next to a decision id may be the owner's words
                    refused.append((u, f'a translated quote {lq[0][:60]!r} in a unit with a В-NNN id: keep the Russian quote and add the gloss'))
                    continue
                for q in lq:
                    quote_exc.append((path, q))
            edits.append((s, e, r))
        edits.sort()
        for (s1, e1, _), (s2, _, _) in zip(edits, edits[1:]):
            if e1 > s2:
                raise SystemExit(f'translate_units: overlapping units in {path}')
        out = bytearray(data)
        for s, e, r in reversed(edits):
            out[s:e] = r
        if edits and not dry:
            with open(path, 'wb') as f:
                f.write(bytes(out))
        done += len(edits)
    return done, refused, quote_exc


# ---------------------------------------------------------------- residual

def md_residual(path, data):
    """(allowed, not_allowed) Cyrillic counts of a Markdown file."""
    text = data.decode('utf-8')
    total = len(CYR.findall(text))
    units = extract_md(path, data)
    bad = sum(len(CYR.findall(u['text'])) for u in units)
    return total - bad, bad


def code_residual(path, data):
    lex, markers = LEXERS[os.path.splitext(path)[1]]
    total = len(CYR.findall(data.decode('utf-8')))
    comments = 0
    for s, e in lex(data):
        comments += len(CYR.findall(data[s:e].decode('utf-8', 'replace')))
    return total - comments, comments


def cmd_residual(paths):
    rows = []
    for p in paths:
        with open(p, 'rb') as f:
            data = f.read()
        ext = os.path.splitext(p)[1]
        if ext == '.md':
            ok, bad = md_residual(p, data)
        elif ext in LEXERS:
            ok, bad = code_residual(p, data)
        else:
            ok, bad = len(CYR.findall(data.decode('utf-8', 'replace'))), 0
        rows.append((p, ok, bad))
    print('| file | Cyrillic total | allowed | not allowed |')
    print('|---|---|---|---|')
    for p, ok, bad in rows:
        print(f'| {p} | {ok + bad} | {ok} | {bad} |')
    print(f'| TOTAL | {sum(r[1] + r[2] for r in rows)} | {sum(r[1] for r in rows)} | {sum(r[2] for r in rows)} |')
    return 0


def load_translated(units, path):
    """{id: text}. *.jsonl: lines {"id", "text"}. *.txt: blocks `@@@ <n>` (n = 1-based position of the unit in the units
    file) followed by the translated text; the text may span several lines."""
    translated = {}
    with open(path, encoding='utf-8') as f:
        raw = f.read().replace(CRLF, LF)
    if path.endswith('.txt'):
        parts = re.split(r'(?m)^@@@ (\d+)[ \t]*$\n?', raw)
        for k in range(1, len(parts) - 1, 2):
            n = int(parts[k])
            if 1 <= n <= len(units):
                translated[units[n - 1]['id']] = parts[k + 1].rstrip(LF)
        return translated
    for x in raw.split(LF):
        if x.strip():
            d = json.loads(x)
            translated[d['id']] = d['text']
    return translated


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest='cmd', required=True)
    e = sub.add_parser('extract')
    e.add_argument('paths', nargs='+')
    e.add_argument('--out', required=True)
    a = sub.add_parser('apply')
    a.add_argument('units')
    a.add_argument('translated')
    a.add_argument('--refused')
    a.add_argument('--exceptions-out')
    a.add_argument('--dry-run', action='store_true', help='check every unit, write nothing')
    r = sub.add_parser('residual')
    r.add_argument('paths', nargs='+')
    args = ap.parse_args(argv)
    if args.cmd == 'extract':
        n = chars = 0
        with open(args.out, 'w', encoding='utf-8', newline='\n') as f:
            for p in args.paths:
                for u in extract_file(p.replace('\\', '/')):
                    f.write(json.dumps(u, ensure_ascii=False) + '\n')
                    n += 1
                    chars += len(u['text'])
        print(f'{n} units, {chars} characters -> {args.out}')
        return 0
    if args.cmd == 'apply':
        units = [json.loads(x) for x in open(args.units, encoding='utf-8') if x.strip()]
        translated = load_translated(units, args.translated)
        done, refused, quote_exc = apply_units(units, translated, args.dry_run)
        print(f'{"would apply" if args.dry_run else "applied"} {done}, refused {len(refused)}')
        for u, why in refused:
            print(f'  REFUSED {u["id"]}: {why}')
        if args.refused:
            with open(args.refused, 'w', encoding='utf-8', newline='\n') as f:
                for u, why in refused:
                    f.write(json.dumps(dict(u, refusal=why), ensure_ascii=False) + '\n')
        if args.exceptions_out:
            with open(args.exceptions_out, 'a', encoding='utf-8', newline='\n') as f:
                for path, q in quote_exc:
                    f.write(f'{path}\tquotes\t{q}\tterm in «…» translated by the glossary (TK-843)\n')
        return 1 if refused else 0
    return cmd_residual([p.replace('\\', '/') for p in args.paths])


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
