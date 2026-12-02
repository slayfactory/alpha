#!/usr/bin/env python3
"""TK-836 / В-248: check that a translated document lost and gained nothing that must survive byte-for-byte.

Usage: python tools/translate_check.py <path> [<git ref of the original>] [--allow-residual] [--exceptions FILE]

The translation is the working-tree file <path>; the original is `git show <ref>:<path>`.
Default ref: HEAD when the working tree differs from HEAD, else HEAD~1 (the translation is already committed).
Compared as multisets, original vs translation, every difference printed, exit 1 on any:
  numbers      digits (thousands spaces / commas removed, decimal comma -> dot)
  ids          TK-836, В-248, П-42, PS-1136, L-652, thr_xxx, п. 41, git SHAs
  code         inline `code spans` and fenced blocks (byte-for-byte, including any Russian inside)
  paths        tokens with a slash or a file extension (outside code spans)
  links        [[wiki links]], [text](url) targets, bare URLs
  quotes       «…» that contain Cyrillic (the owner's words stay verbatim in Russian)
  structure    counts of heading / bullet / numbered / table / quote / fence lines
Residual Russian prose in the translation (Cyrillic outside code, ids, paths, links and «…» quotes) is listed and
fails too, unless --allow-residual.
`--exact-numbers` (default; `--comma-normalised` switches it off): per line, the number tokens of the translation are byte-equal to
the original's — `0,5` stays `0,5`, it is not read as `0.5` (code spans left out; the same numbers in another order are allowed).
A `residual` exception cuts its substring out of the line and the REST of the line is tested again.
Category `residual_token` (whole token, not a substring): a residual line is excused when EVERY Cyrillic token left in it
(`А`, `Э200`, `(а)` ...; trailing punctuation and, for upper-case labels, brackets are ignored) is listed for the file.
Exceptions: tools/translate_check_exceptions.tsv, tab-separated `path<TAB>category<TAB>token<TAB>reason`; a line removes
ONE occurrence of that token from the difference lists (either side). Every applied exception is printed.
"""
import collections
import os
import re
import subprocess
import sys

CYR = re.compile(r'[Ѐ-ӿ]')
FENCE = re.compile(r'^[ \t]*(```+|~~~+)[^\n]*\n.*?^[ \t]*\1[ \t]*$', re.S | re.M)
INLINE = re.compile(r'(?<!`)(`+)(?!`)(.+?)(?<!`)\1(?!`)', re.S)
WIKI = re.compile(r'\[\[[^\]\n]+\]\]')
MDLINK = re.compile(r'\]\(([^)\s]+)\)')
URL = re.compile(r'https?://[^\s)>\]`]+')
COMMENT = re.compile(r'(^|\s)#\s(.*)$')
COMMENT_TOK = re.compile(r'--[\w-]+|\$\{?\w+\}?')
PLACEHOLDER = re.compile(r'<[^<>\s=][^<>\n]{0,60}>')
ID = re.compile(r'(?<![\w/])(?:[A-ZА-ЯЁ][A-Za-zА-Яа-яЁё]{0,3})-(?:\d+(?:[.-]\d+)*|[NM]{1,3}(?![\w])|(?=<))'
                r'|thr_[a-z0-9]+|(?<![\w])п\. ?\d+|(?<![\w])(?=[0-9a-f]*\d)(?=[0-9a-f]*[a-f])[0-9a-f]{7,40}(?![\w])')
TOP = r'(?:kb|docs|src|tools|data|\.claude|\.github|playbooks|references|templates|scripts|memory|vendor|examples|fuzz|tests|\.autopilot|\.memory)'
PATH = re.compile(r'(?<![\w/.])(?:~/|/)?(?:' + TOP + r'/[\w.\-<>*{}~$%]+(?:/[\w.\-<>*{}~$%]+)*/?'
                  r'|[\w\-<>]+(?:/[\w.\-<>*{}~$%]+)+/?(?=[\s,;:)\]»”"\'`.]|$)'
                  r'|[\w\-<>]+\.(?:md|py|rs|sh|toml|json|jsonl|csv|tsv|html|yml|yaml|service|timer|conf|txt|js|sql|lock)\b)')
QUOTE = re.compile(r'«([^«»\n]*)»')
NUM = re.compile(r'(?<![\w.,])\d+(?:[.,]\d+)*(?![\w])|\d+')
GROUP_SP = re.compile(r'(?<![\d.,])(\d{1,3})((?:[    ]\d{3})+)(?![\d])')
GROUP_COMMA = re.compile(r'(?<![\d.,])(\d{1,3})((?:,\d{3})+)(?![\d,])')


def read_original(path, ref):
    r = subprocess.run(['git', 'show', f'{ref}:{path}'], capture_output=True)
    if r.returncode:
        sys.exit(f'translate_check: cannot read {ref}:{path}: {r.stderr.decode("utf-8", "replace").strip()}')
    return r.stdout.decode('utf-8').replace('\r\n', '\n')


def read_new(path):
    with open(path, 'rb') as f:
        return f.read().decode('utf-8').replace('\r\n', '\n')


def pick_ref(path, new):
    head = subprocess.run(['git', 'show', f'HEAD:{path}'], capture_output=True)
    if head.returncode == 0 and head.stdout.decode('utf-8').replace('\r\n', '\n') != new:
        return 'HEAD'
    return 'HEAD~1'


EXACT_MODE = True  # --exact-numbers (default): the notation is gated per line by exact_number_diff, here only the value


def canon_number(tok, translated):
    tok = tok.rstrip('.,')
    if EXACT_MODE:
        return tok.replace(',', '.')
    if translated:
        tok = GROUP_COMMA.sub(lambda m: m.group(1) + m.group(2).replace(',', ''), tok)
    else:
        tok = tok.replace(',', '.')
    return tok


def extract(text, translated):
    items = {k: collections.Counter() for k in ('numbers', 'ids', 'code', 'code_comment_tokens', 'paths', 'links', 'quotes', 'structure')}
    # fenced blocks and inline code first; they are removed before the other categories
    for m in FENCE.finditer(text):
        # shell comments inside a fenced block are prose (translated): compared by their flags / $VARS only
        body = []
        for ln in m.group(0).split(chr(10)):
            cm = COMMENT.search(ln)
            if cm:
                for t in COMMENT_TOK.findall(cm.group(2)):
                    items['code_comment_tokens'][t] += 1
                ln = ln[:cm.start()].rstrip()
            body.append(ln)
        items['code'][PLACEHOLDER.sub('<P>', chr(10).join(body))] += 1
    rest = FENCE.sub(' ', text)
    for m in INLINE.finditer(rest):
        items['code'][PLACEHOLDER.sub('<P>', m.group(2))] += 1
    rest = INLINE.sub(' ', rest)
    for m in WIKI.finditer(rest):
        items['links'][m.group(0)] += 1
    for m in MDLINK.finditer(rest):
        items['links'][m.group(1)] += 1
    for m in URL.finditer(rest):
        items['links'][m.group(0)] += 1
    for m in QUOTE.finditer(rest):
        if CYR.search(m.group(1)):
            items['quotes'][m.group(1)] += 1
    prose = WIKI.sub(' ', rest)
    prose = URL.sub(' ', prose)
    for m in ID.finditer(prose):
        items['ids'][m.group(0).replace(' ', '')] += 1
    for m in PATH.finditer(prose):
        t = PLACEHOLDER.sub('<P>', m.group(0)).rstrip('.,;:')
        if '/' in t and not re.search(r'[.\d_\-<>~]', t) and not re.match(r'^(?:~/|/)?' + TOP + '/', t):
            continue  # plain «and/or»
        items['paths'][t] += 1
    # numbers: in prose AND inside code spans do not matter twice; code is compared whole, so numbers from prose only
    nump = GROUP_SP.sub(lambda m: m.group(1) + re.sub(r'\D', '', m.group(2)), prose)
    for m in NUM.finditer(nump):
        items['numbers'][canon_number(m.group(0), translated)] += 1
    for line in text.split('\n'):
        s = line.lstrip()
        if re.match(r'^#{1,6} ', s):
            k = 'heading' + str(len(re.match(r'^#+', s).group(0)))
        elif re.match(r'^[-*+] ', s):
            k = 'bullet'
        elif re.match(r'^\d+[.)] ', s):
            k = 'numbered'
        elif s.startswith('|'):
            k = 'table'
        elif s.startswith('>'):
            k = 'blockquote'
        elif s.startswith('```') or s.startswith('~~~'):
            k = 'fence'
        else:
            continue
        items['structure'][k] += 1
    return items, residual(rest)


def residual(rest):
    """Lines of the translation that still hold Russian prose (outside code, ids, paths, links, «…» quotes)."""
    out = []
    for i, line in enumerate(rest.split('\n'), 1):
        s = QUOTE.sub(' ', line)
        s = ID.sub(' ', s)
        s = PLACEHOLDER.sub(' ', s)
        s = WIKI.sub(' ', s)
        s = URL.sub(' ', s)
        s = PATH.sub(' ', s)
        if CYR.search(s):
            out.append((i, line.strip()))
    return out


def cyr_tokens(line):
    """Whitespace tokens with Cyrillic that are left of a line after the quotes, ids, links and paths are cut out."""
    s = QUOTE.sub(' ', line)
    for rx in (ID, PLACEHOLDER, WIKI, URL, PATH):
        s = rx.sub(' ', s)
    s = re.sub(r'[/\\|]', ' ', s)  # `(б)/(в)`, an escaped table bar `А\|`
    return re.findall(r'\S*[Ѐ-ӿ]\S*', s)


def token_forms(tok):
    """Forms a leftover token is compared with the `residual_token` exceptions in: trailing punctuation cut; an upper-case
    label also without its brackets (`(А,` / `А)` -> `А`); a lower-case label keeps them (`(а)`), a bare `а` / `в` is a word."""
    t = tok.strip('*').rstrip(',.:;–—')
    while t[-1:] in (')', ']') and t.count(t[-1]) > t.count('(' if t[-1] == ')' else '['):
        t = t[:-1]  # a closing bracket of the surrounding text
    forms = {t}
    u = t.lstrip('([').rstrip(')]')
    if u and u[0].isupper():
        forms.add(u)
    return forms


def unescape(t):
    return re.sub(r'\\(.)', lambda m: {'n': chr(10), 't': chr(9)}.get(m.group(1), m.group(1)), t)


def load_exceptions(path, fname):
    ex = collections.defaultdict(collections.Counter)
    used = []
    if not os.path.exists(fname):
        return ex, used
    for ln in open(fname, encoding='utf-8'):
        ln = ln.rstrip('\n')
        if not ln or ln.startswith('#'):
            continue
        parts = ln.split('\t')
        if len(parts) >= 3 and parts[0] == path:
            ex[parts[1]][unescape(parts[2])[:200]] += 1
    return ex, used


CODE_SPAN = re.compile(r'`[^`\n]*`')
NUM_EXACT = re.compile(r'(?<!\w)\d+(?:[.,]\d+)*')


def number_seq(line):
    """Number tokens of a line exactly as written (a decimal comma stays a comma), code spans left out."""
    return NUM_EXACT.findall(CODE_SPAN.sub(' ', line))


def exact_number_diff(old, new):
    """[(line, original tokens, translation tokens, same multiset)] where the number tokens differ byte for byte
    (not comma-normalised: `0,5` and `0.5` differ). Same number of lines: per line; otherwise the whole text."""
    ol, nl = old.split(chr(10)), new.split(chr(10))
    if len(ol) != len(nl):
        sa, sb = number_seq(old), number_seq(new)
        return [] if sa == sb else [(0, sa, sb, sorted(sa) == sorted(sb))]
    out = []
    for i, (x, y) in enumerate(zip(ol, nl), 1):
        sa, sb = number_seq(x), number_seq(y)
        if sa != sb:
            out.append((i, sa, sb, sorted(sa) == sorted(sb)))
    return out


def residual_left(line, exc):
    """Cyrillic tokens of a residual line that no exception covers: every `residual` substring exception that the line
    holds is cut out of the line first and the REST is tested again; `residual_token` exceptions cover whole tokens."""
    hit = [t for t in exc['residual'] if exc['residual'][t] > 0 and t in line]
    rest = line
    for t in sorted(hit, key=len, reverse=True):
        rest = rest.replace(t, ' ')
    tok_ok = set(exc['residual_token'])
    return [t for t in cyr_tokens(rest) if not (token_forms(t) & tok_ok)], hit


def main(argv):
    global EXACT_MODE
    EXACT_MODE = '--comma-normalised' not in argv
    args = [a for a in argv if not a.startswith('--')]
    allow_res = '--allow-residual' in argv
    exc_file = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'translate_check_exceptions.tsv')
    if '--exceptions' in argv:
        exc_file = argv[argv.index('--exceptions') + 1]
        args = [a for a in args if a != exc_file]
    if not args:
        sys.exit(__doc__)
    path = args[0].replace('\\', '/')
    new = read_new(path)
    ref = args[1] if len(args) > 1 else pick_ref(path, new)
    old = read_original(path, ref)
    a, _ = extract(old, False)
    b, res = extract(new, True)
    exc, _ = load_exceptions(path, exc_file)
    bad = 0
    print(f'{path}: original {ref} {len(old)} chars (Cyrillic {len(CYR.findall(old))}) -> translation {len(new)} chars '
          f'(Cyrillic {len(CYR.findall(new))}); ratio {len(new) / max(len(old), 1):.2f}')
    for cat in ('numbers', 'ids', 'code', 'code_comment_tokens', 'paths', 'links', 'quotes', 'structure'):
        lost = a[cat] - b[cat]
        gained = b[cat] - a[cat]
        for side, cnt in (('only in original', lost), ('only in translation', gained)):
            for tok, n in sorted(cnt.items()):
                n_left = n
                while n_left and exc[cat][tok[:200]] > 0:
                    exc[cat][tok[:200]] -= 1
                    n_left -= 1
                    print(f'  [{cat}] exception applied ({side}): {tok[:100]!r}')
                if n_left:
                    bad += n_left
                    print(f'  [{cat}] {side} x{n_left}: {tok[:200]!r}')
    if '--comma-normalised' not in argv:  # --exact-numbers (default): the notation of every number is the original's
        for i, sa, sb, same in exact_number_diff(old, new):
            if same:
                print(f'  [numbers exact] line {i}: same numbers in another order (allowed): {sa[:6]} -> {sb[:6]}')
                continue
            bad += 1
            print(f'  [numbers exact] line {i}: original {sa[:8]} translation {sb[:8]}')
    if res and not allow_res:
        old_lines = {x.strip() for x in old.split(chr(10))}
        for i, line in res:
            if line.startswith('>') and line in old_lines:  # a `>` line (the owner's words) kept verbatim
                print(f'  [residual] owner quote line kept verbatim, line {i}')
                continue
            left, hit = residual_left(line, exc)
            if not left:
                print(f'  [residual] exception applied, line {i}: {hit[:4] if hit else "whole tokens"}')
                continue
            bad += 1
            print(f'  [residual Russian] line {i}: {line[:160]}  [left: {" ".join(left[:6])}]')
    elif res:
        print(f'  [residual Russian] {len(res)} lines (allowed by --allow-residual)')
    print(f'{path}: {"FAIL, " + str(bad) + " differences" if bad else "PASS"}')
    return 1 if bad else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
