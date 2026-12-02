#!/usr/bin/env python3
"""TK-836 inventory: files / characters / Cyrillic share per tier. Reads git-tracked text files only."""
import re, subprocess, sys, collections, os
CYR = re.compile(r'[Ѐ-ӿ]')
TEXT_EXT = {'.md', '.py', '.rs', '.sh', '.toml', '.txt', '.json', '.js', '.html', '.css', '.yml', '.yaml',
            '.service', '.timer', '.conf', '.slice', '.csv', '.sql', '.ts', '.tsx', '.jsonl', ''}

def files():
    out = subprocess.run(['git', '-c', 'core.quotepath=off', 'ls-files', '-z'], capture_output=True, check=True).stdout
    return [p.decode('utf-8') for p in out.split(b'\0') if p]

DATA_EXT = {'.csv', '.json', '.jsonl', '.html'}
OWNER_PAGES = ('tools/chron_site.py', 'tools/kb.py', 'tools/dashboard/', 'tools/p42/ml_page_server.py', 'tools/p42/tk593_page.py',
               'tools/p42/tk593_template.html', 'tools/p42/tk741_pagedata.py', 'tools/p42/tk744_pagedata.py', 'tools/p42/ctor_api.py')
MEMORY_DIR = os.path.expanduser('~/.claude/projects/C--visual-projects-alpha/memory')

def tier(p):
    base = tier0(p)
    if os.path.splitext(p)[1].lower() in DATA_EXT and not base.startswith('5c'):
        return base + ' [data: csv/json/jsonl/html]'
    return base

def tier0(p):
    if p.startswith(OWNER_PAGES):
        return '5c owner pages (:8090/:8091 builders)'
    if p in ('AGENTS.md', 'CLAUDE.md', '.claude/preferences.md', 'docs/plan/coord-handoff.md'):
        return '1 start: root + preferences + handoff'
    if p.startswith('.claude/skills/'):
        return '1 start: .claude/skills/**'
    if p.startswith('.claude/'):
        return '1b .claude other (agents, hooks, decisions stub)'
    if p.startswith('kb/_templates/') or p in ('kb/README.md', 'kb/PORTING.md'):
        return '2 kb: README + templates'
    if p.startswith('kb/'):
        parts = p.split('/')
        return '2 kb: ' + (parts[1] if len(parts) > 2 else 'root files')
    if p.startswith('docs/archive/'):
        return '4b docs/archive/**'
    if p.startswith('docs/'):
        parts = p.split('/')
        return '4a docs: ' + (parts[1] if len(parts) > 2 else 'root files')
    if p.startswith('src/'):
        return '5a src/**'
    if p.startswith('tools/'):
        return '5b tools/**'
    return '6 other: ' + p.split('/')[0]

def main():
    rows = collections.OrderedDict()
    per_file = []
    for p in files():
        ext = os.path.splitext(p)[1].lower()
        if ext not in TEXT_EXT:
            continue
        try:
            s = open(p, encoding='utf-8').read()
        except Exception:
            continue
        n = len(s); c = len(CYR.findall(s))
        t = tier(p)
        r = rows.setdefault(t, [0, 0, 0, 0])
        r[0] += 1; r[1] += n; r[2] += c
        if c:
            r[3] += 1
        per_file.append((p, n, c))
    if os.path.isdir(MEMORY_DIR):
        for fn in sorted(os.listdir(MEMORY_DIR)):
            fp = os.path.join(MEMORY_DIR, fn)
            if fn.endswith('.md') and os.path.isfile(fp):
                s = open(fp, encoding='utf-8').read()
                t = '1 start: memory index MEMORY.md (outside repo)' if fn == 'MEMORY.md' else '7 memory files (outside repo)'
                r = rows.setdefault(t, [0, 0, 0, 0])
                r[0] += 1; r[1] += len(s); r[2] += len(CYR.findall(s)); r[3] += 1 if CYR.search(s) else 0
    print('| tier | files | files with Cyrillic | chars | Cyrillic chars | share |')
    print('|---|---|---|---|---|---|')
    tot = [0, 0, 0, 0]
    for t in sorted(rows):
        f, n, c, fc = rows[t]
        print(f'| {t} | {f} | {fc} | {n} | {c} | {100*c/n if n else 0:.0f} % |')
        for i, v in enumerate((f, n, c, fc)):
            tot[i] += v
    print(f'| TOTAL | {tot[0]} | {tot[3]} | {tot[1]} | {tot[2]} | {100*tot[2]/tot[1]:.0f} % |')
    if len(sys.argv) > 1 and sys.argv[1] == '--top':
        print()
        for p, n, c in sorted(per_file, key=lambda x: -x[2])[:int(sys.argv[2]) if len(sys.argv) > 2 else 30]:
            print(f'{c}\t{n}\t{p}')

if __name__ == '__main__':
    main()
