#!/usr/bin/env python3
"""Where the Claude tokens of alpha go (TK token-spend): python -X utf8 tools/token-split.py [hours=168] [--json out.json]

Complements tools/token-usage.py (В-158) with the splits it lacks: role from bb.db thread titles (bb CLI not needed),
effort + thinking tokens from the transcript, fable weight, 1h-cache write, fixed prefix, big tool results, levers.
Source: ~/.claude/projects/*alpha*/ (+ subagents), trailing window of `hours` (UTC). Streams file by file, one process.
Unit = effective tokens (token-usage.py): input x1 + cache write x1.25 + cache read x0.1 + output x5, times model weight
(Opus 1, Sonnet 0.6, Haiku 0.2, Fable 1.0 = ASSUMPTION, price unknown). Tool-result tokens = chars/3 (estimate).
"""
import collections, datetime, glob, json, os, re, sqlite3, statistics, sys

HOURS = float(sys.argv[1]) if len(sys.argv) > 1 and not sys.argv[1].startswith('--') else 168.0
JSON_OUT = sys.argv[sys.argv.index('--json') + 1] if '--json' in sys.argv else None
NOW = datetime.datetime.now(datetime.timezone.utc)
CUT = (NOW - datetime.timedelta(hours=HOURS)).strftime('%Y-%m-%dT%H:%M:%S')
ROOT = os.path.expanduser('~/.claude/projects')
MW = {'opus': 1.0, 'sonnet': 0.6, 'haiku': 0.2, 'fable': 1.0}
WI, WCW, WCR, WO = 1.0, 1.25, 0.1, 5.0


def mw(m):
    for k, v in MW.items():
        if m and k in m:
            return v
    return 0.0


# ---- thread titles (bb.db), read-only
TITLE = {}; CREATED = {}
try:
    c = sqlite3.connect('file:' + os.path.expanduser('~/.bb/bb.db').replace('\\', '/') + '?mode=ro', uri=True)
    for i, t, ca in c.execute('select id,title,created_at from threads'):
        TITLE[i] = t or ''; CREATED[i] = ca or 0
except Exception:
    pass


def role_from_text(t):
    t = (t or '')[:400].lower()
    if 'крит' in t or 'critic' in t: return 'critic'
    if 'пров' in t[:60] or 'verifier' in t or 'verdict' in t[:300] or 'verify' in t[:60]: return 'verifier'
    if 'чит' in t[:12] or 'reader' in t[:40]: return 'reader'
    if 'исп' in t[:12] or 'executor' in t or 'helper' in t[:60]: return 'executor'
    return None


def role_of(s):
    m = re.search(r'thr-([a-z0-9]{10})', s['proj'])
    if m:
        t = TITLE.get('thr_' + m.group(1), '')
        r0 = role_from_text(s['first']) or 'thr-other'
        for k, r in (('исп', 'executor'), ('пров', 'verifier'), ('крит', 'critic'), ('чит', 'reader')):
            if t.startswith(k): r0 = r
        return r0 + ('-helper' if s['sub'] else '')
    if s['sub']:
        return 'coord-sub:' + (s['agent_type'] or '?').split(':')[-1][:14]
    if 'orca-workspaces' in s['proj']:
        return 'orca-worker'
    f = s['first'] or ''
    if f.startswith('[bb message') or f.startswith('You are') or f.startswith('Repo alpha') or f.startswith('Brief'):
        return role_from_text(f) or 'child-in-main'
    return 'coordinator'


# ---- pass over files
files = []
cut_ts = (NOW - datetime.timedelta(hours=HOURS)).timestamp()
for proj in os.listdir(ROOT):
    if 'alpha' not in proj: continue
    pd = os.path.join(ROOT, proj)
    for f in glob.glob(os.path.join(pd, '*.jsonl')) + glob.glob(os.path.join(pd, '*', 'subagents', '*.jsonl')):
        if os.path.getmtime(f) >= cut_ts: files.append((proj, f))

SKIP = ('{"type":"api-request', '{"type":"data-flow', '{"type":"atis', '{"type":"queue-op', '{"type":"last-prompt', '{"type":"ai-title', '{"type":"tools-used')
ATT_MID = ('hook_additional_context', 'hook_system_message', 'silent_turn_reminder', 'output_style', 'edited_text_file', 'queued_command')
seen = {}
bash_tot = [0, 0]
sessions = []
att_pre = collections.Counter()  # attachment chars before the first assistant turn, by type
att_n = 0
for proj, f in files:
    sub = os.sep + 'subagents' + os.sep in f
    s = dict(proj=proj, sess=os.path.basename(f)[:-6], sub=sub, agent_type=None, first=None, turns=[], big=[], reread=0.0)
    if sub:
        try: s['agent_type'] = json.load(open(f[:-6] + '.meta.json', encoding='utf-8')).get('agentType')
        except Exception: pass
    tool_name, tool_path, pend, readseen, written, cmdseen = {}, {}, [], set(), set(), set()
    pre_att = collections.Counter(); got_asst = False
    for line in open(f, encoding='utf-8', errors='replace'):
        if line.startswith(SKIP): continue
        try: d = json.loads(line)
        except Exception: continue
        t = d.get('type')
        if t == 'attachment':
            a = d.get('attachment') or {}
            at = a.get('type')
            if not got_asst:
                if at in ('prompt_snapshot',): continue
                pre_att[at] += len(json.dumps(a, ensure_ascii=False))
            elif at in ATT_MID:
                pend.append(('__att:' + at, len(json.dumps(a, ensure_ascii=False)), 0))
        elif t == 'user':
            c = (d.get('message') or {}).get('content')
            if isinstance(c, str):
                if s['first'] is None and not d.get('isMeta'): s['first'] = c[:600]
                pend.append(('__user_text', len(c), 0))
            elif isinstance(c, list):
                for b in c:
                    bt = b.get('type')
                    if bt == 'tool_result':
                        cc = b.get('content'); n = 0
                        if isinstance(cc, str): n = len(cc)
                        elif isinstance(cc, list):
                            for x in cc: n += 4500 if x.get('type') == 'image' else len(x.get('text', '') or '')
                        tid = b.get('tool_use_id'); nm = tool_name.get(tid, '?')
                        rr = 0
                        if nm == 'Read':
                            p = tool_path.get(tid)
                            if p in readseen: rr = 1
                            readseen.add(p)
                        pend.append((nm, n, rr))
                    elif bt == 'text':
                        if s['first'] is None: s['first'] = (b.get('text') or '')[:600]
                        pend.append(('__user_text', len(b.get('text') or ''), 0))
        elif t == 'assistant':
            m = d.get('message') or {}; u = m.get('usage')
            blocks = m.get('content') or []
            key = (m.get('id'), d.get('requestId'))
            tr = seen.get(key)
            for b in blocks:
                if isinstance(b, dict) and b.get('type') == 'tool_use':
                    nm = b.get('name'); inp = b.get('input') or {}
                    if nm in ('Bash', 'PowerShell'):
                        c0 = inp.get('command', ''); h0 = hash(c0)
                        bash_tot[0] += len(c0)
                        if h0 in cmdseen and len(c0) > 300: bash_tot[1] += len(c0)
                        cmdseen.add(h0)
                        cmd = re.sub(r'^\s*cd\s+("[^"]*"|\S+)\s*(&&|;)\s*', '', inp.get('command', ''))
                        w = cmd.strip().split()
                        k = 'ssh' if 'ssh ' in cmd else (w[0] if w else '')
                        nm = nm + ':' + k[:14]
                    elif nm == 'Read': tool_path[b.get('id')] = inp.get('file_path')
                    elif nm == 'Write':
                        fp_ = inp.get('file_path')
                        if fp_ in written: s['rewrite'] = s.get('rewrite', 0) + len(inp.get('content') or '')
                        written.add(fp_)
                    tool_name[b.get('id')] = nm
            if not u: continue
            if tr is None:
                got_asst = True
                cwd = u.get('cache_creation') or {}
                cw = u.get('cache_creation_input_tokens', 0) or 0
                tr = dict(ts=(d.get('timestamp') or '')[:19], model=m.get('model'), eff=d.get('perTurnEffort') or d.get('effort'),
                          i=u.get('input_tokens', 0) or 0, cw=cw, cw1h=cwd.get('ephemeral_1h_input_tokens', 0) or 0,
                          cr=u.get('cache_read_input_tokens', 0) or 0, o=u.get('output_tokens', 0) or 0,
                          th=(u.get('output_tokens_details') or {}).get('thinking_tokens'), res=pend, xc=0, uc=0, nt=0, tu={})
                pend = []
                seen[key] = tr; s['turns'].append(tr)
            for b in blocks:
                if not isinstance(b, dict): continue
                if b.get('type') == 'text': tr['xc'] += len(b.get('text') or '')
                elif b.get('type') == 'tool_use':
                    n_ = len(json.dumps(b.get('input') or {}, ensure_ascii=False)); tr['uc'] += n_; tr['nt'] += 1
                    tr['tu'][b.get('name')] = tr['tu'].get(b.get('name'), 0) + n_
    if s['turns']:
        s['pre_att'] = pre_att
        sessions.append(s)

# ---- aggregate
def ctx(t): return t['i'] + t['cw'] + t['cr']
ttl5 = collections.Counter(); carry = collections.Counter(); gchk = collections.Counter(); over = collections.Counter(); thr_ratio = []; thk_by = collections.defaultdict(lambda: [0.0, 0, 0])
def sz_ok(t, p): return ctx(t) >= 0.6 * ctx(p)
def cost(t):
    w = mw(t['model'])
    return dict(i=w * WI * t['i'], cw=w * WCW * t['cw'], cr=w * WCR * t['cr'], o=w * WO * t['o'])
tot = collections.Counter(); raw = collections.Counter()
by = {k: collections.defaultdict(collections.Counter) for k in ('role', 'model', 'eff', 'day', 'roleday', 'rolemodeleff')}
bucket = collections.Counter(); bucket_n = collections.Counter()
per_sess = []; prefix_wt = 0.0; prefix_by_role = collections.Counter(); alt_extra = 0.0
think_raw = collections.Counter(); vis_raw = collections.Counter(); prose = collections.Counter(); narr = collections.Counter(); toolin = collections.Counter(); thinkw = collections.Counter(); toolin_by = collections.Counter(); toolin_n = collections.Counter()
tool_cost = collections.Counter(); tool_n = collections.Counter(); tool_tok = collections.Counter()
big_rows = []; reread_cost = 0.0; user_cost = 0.0
miss = dict(n=0, wt_extra=0.0, wt_all=0.0)
micro = dict(n=0, wt=0.0)
P_first = collections.defaultdict(list); P_min = collections.defaultdict(list); brief_cost = collections.Counter(); brief_tok = collections.defaultdict(list)
sim = {X: 0.0 for X in ((100e3, 10e3), (150e3, 10e3), (200e3, 10e3), (300e3, 10e3), (150e3, 40e3), (200e3, 40e3), (265e3, 10e3), (265e3, 40e3))}; sim_base = 0.0; sim_resets = {X: 0 for X in sim}
cap_save = {L: 0.0 for L in (8e3, 20e3, 40e3)}; cap_tok = {L: 0.0 for L in cap_save}

for s in sessions:
    r = role_of(s); s['role'] = r
    T = s['turns']; n = len(T)
    P = min(ctx(t) for t in T)  # prefix proxy: smallest context seen in the session (after clear/compact ~ prefix + brief)
    first_ctx = ctx(T[0])
    sc = collections.Counter(); first_in = None
    peak = 0; eff = collections.Counter(); models = collections.Counter(); nbig = 0; rch = collections.Counter(); wt200 = 0.0; gaps = 0
    # context life for tool results
    sizes = [ctx(t) for t in T]
    v = None; vP = P
    for idx, t in enumerate(T):
        if t['ts'] < CUT: continue
        if first_in is None: first_in = idx
        c = cost(t); w = mw(t['model']); wt = sum(c.values())
        # effective cost with 1h write premium (x2.0 instead of x1.25)
        alt_extra += w * (2.0 - WCW) * t['cw1h']
        for k, val in c.items(): tot[k] += val
        tot['wt'] += wt; tot['turns'] += 1
        for k in ('i', 'cw', 'cr', 'o'): raw[k] += t[k]
        e = t['eff'] or '?'
        for dim, key in (('role', r), ('model', t['model'] or '?'), ('eff', e), ('day', t['ts'][:10]), ('roleday', (r, t['ts'][:10])), ('rolemodeleff', (r, (t['model'] or '?').replace('claude-', ''), e))):
            b = by[dim][key]; b['wt'] += wt; b['turns'] += 1
            for k in ('i', 'cw', 'cr', 'o'): b[k] += t[k]
            for k, val in c.items(): b['w' + k] += val
            if t['th'] is not None: b['th'] += t['th']
        sc['wt'] += wt; sc['turns'] += 1
        for k, val in c.items(): sc['w' + k] += val
        for k in ('cr', 'cw', 'o'): sc[k] += t[k]
        sc['th'] += t['th'] or 0
        if ctx(t) >= 200e3: wt200 += wt
        for Xo in (150e3, 265e3):
            if ctx(t) >= Xo: over[(Xo, r)] += wt; over[(Xo, 'ALL')] += wt; over[(Xo, 'n')] += 1
        for nm_, ch_, rr_ in t['res']: rch[nm_] += ch_
        if idx > 0:
            gap = (datetime.datetime.fromisoformat(t['ts']) - datetime.datetime.fromisoformat(T[idx - 1]['ts'])).total_seconds()
            if gap > 300 and sz_ok(t, T[idx - 1]):
                ttl5['n'] += 1; ttl5['extra'] += w * (WCW - WCR) * t['cr'] if gap <= 3600 else 0.0
            if gap > 3600 and sz_ok(t, T[idx - 1]): ttl5['n1h'] += 1
        sz = sizes[idx]; peak = max(peak, sz)
        bk = '<50k' if sz < 50e3 else '50-100k' if sz < 100e3 else '100-200k' if sz < 200e3 else '200-400k' if sz < 400e3 else '400k+'
        bucket[bk] += wt; bucket_n[bk] += 1
        eff[e] += 1; models[(t['model'] or '?').replace('claude-', '')] += 1
        # output split: prose (text blocks) vs tool_use input, by chars; narration = text in a turn that also calls a tool
        vis = t['o'] - min(t['th'] or 0, t['o']); chs = t['xc'] + t['uc']
        if chs:
            pr_ = vis * t['xc'] / chs
            prose[r] += w * WO * pr_
            if t['nt'] > 0: narr[r] += w * WO * pr_
            toolin[r] += w * WO * (vis - pr_)
            for nm_, n_ in t['tu'].items(): toolin_by[nm_] += w * WO * (vis - pr_) * n_ / max(t['uc'], 1); toolin_n[nm_] += n_
        thinkw[r] += w * WO * min(t['th'] or 0, t['o'])
        # output split
        if t['th'] is not None:
            thk = min(t['th'], t['o']); think_raw[r] += thk; vis_raw[r] += t['o'] - thk
        # prefix share: min(P, ctx) read each turn at 0.1 (+1.25 write once, at the first turn)
        pr = w * (WCR * min(P, sz) + (WCW * P if idx == 0 else 0))
        prefix_wt += pr; prefix_by_role[r] += pr
        # cache-miss restarts (non-first turn, < 20% of context read from cache, not a compaction drop)
        if idx > 0 and sz > 20e3 and t['cr'] < 0.2 * sz and sz >= 0.6 * sizes[idx - 1]:
            miss['n'] += 1; miss['wt_extra'] += w * (WCW - WCR) * t['cw']
        # micro turns: tiny tool results, tiny output, big context
        rs = sum(x[1] for x in t['res'] if not x[0].startswith('__'))
        if idx > 0 and sz > 100e3 and rs < 1500 and t['o'] < 250 and t['nt'] > 0:
            micro['n'] += 1; micro['wt'] += wt
        # tool results with life
        life = 0; prev = sz
        for j in range(idx + 1, n):
            szj = sizes[j]
            if szj < prev * 0.6: break
            life += 1; prev = szj
        if idx > 0 and sz >= 0.6 * sizes[idx - 1]:
            gchk['dctx'] += sz - sizes[idx - 1]; gchk['o_prev'] += T[idx - 1]['o']; gchk['th_prev'] += min(T[idx - 1]['th'] or 0, T[idx - 1]['o'])
            gchk['res'] += sum(x[1] for x in t['res']) / 3.0
            th_p = min(T[idx - 1]['th'] or 0, T[idx - 1]['o'])
            if th_p > 400 and sum(x[1] for x in t['res']) < 800 and sizes[idx] - sizes[idx - 1] > 0:
                thr_ratio.append((sz - sizes[idx - 1] - (T[idx - 1]['o'] - th_p)) / th_p)
        thk_ = min(t['th'] or 0, t['o']); vis_ = t['o'] - thk_; chs_ = t['xc'] + t['uc']
        cf = w * (WCW + WCR * life)
        carry['thinking'] += cf * thk_
        tk_ = (r, (t['model'] or '?').replace('claude-', ''), t['eff'] or '?'); thk_by[tk_][0] += cf * thk_ + w * WO * thk_; thk_by[tk_][1] += thk_; thk_by[tk_][2] += 1
        carry['prose'] += cf * (vis_ * t['xc'] / chs_ if chs_ else 0)
        carry['toolin'] += cf * (vis_ * t['uc'] / chs_ if chs_ else vis_)
        for nm, ch, rr in t['res']:
            tok = ch / 3.0; cst = w * tok * (WCW + WCR * life)
            if nm == '__user_text': user_cost += cst
            tool_cost[nm] += cst; tool_n[nm] += 1; tool_tok[nm] += tok
            if rr: reread_cost += cst
            if ch > 8000 and not nm.startswith('__'):
                for L in cap_save:
                    if ch > L: cap_save[L] += w * (ch - L) / 3.0 * (WCW + WCR * life); cap_tok[L] += (ch - L) / 3.0
            if ch > 40000 and not nm.startswith('__'): nbig += 1; big_rows.append((cst, nm, ch, life, r))
    if first_in is None: continue
    # brief (first user text) cost: tokens carried for the whole session
    bt = len(s['first'] or '') / 3.0
    if s['first']:
        # first text can be truncated to 600 chars here; use first __user_text chars of first turn instead
        ft = sum(x[1] for x in T[0]['res'] if x[0] == '__user_text')
        bt = ft / 3.0
        brief_tok[r].append(bt)
        brief_cost[r] += mw(T[first_in]['model']) * bt * (WCW + WCR * max(0, sc['turns'] - 1))
    P_first[r].append(first_ctx); P_min[r].append(P)
    # handoff simulation, per session, window turns only
    base_cache = 0.0; vs = {X: [None, 0.0, 0] for X in sim}
    for idx, t in enumerate(T):
        if t['ts'] < CUT: continue
        w = mw(t['model']); sz = sizes[idx]; prv = sizes[idx - 1] if idx > 0 else 0
        real = w * (WCR * t['cr'] + WCW * t['cw'])
        base_cache += real
        for X, st in vs.items():
            vv, acc, rs_ = st
            if vv is None or sz < 0.6 * prv or idx == 0:
                st[0] = sz; st[1] += real; continue
            delta = max(sz - prv, 0)
            if vv + delta > X[0]:
                H = X[1]
                acc += w * (WCR * vv + WO * H + WCR * P + WCW * (H + delta)); st[0] = P + H + delta; st[2] += 1
            else:
                acc += w * (WCR * vv + WCW * delta); st[0] = vv + delta
            st[1] = acc
    sim_base += base_cache
    for X, st in vs.items(): sim[X] += st[1]; sim_resets[X] += st[2]
    title = TITLE.get('thr_' + (re.search(r'thr-([a-z0-9]{10})', s['proj']).group(1)) if re.search(r'thr-([a-z0-9]{10})', s['proj']) else '', '') or (s['first'] or '')[:70].replace('\n', ' ')
    per_sess.append(dict(wt=sc['wt'], role=r, title=title[:60], turns=sc['turns'], peak=peak, wcr=sc['wcr'], wcw=sc['wcw'], wo=sc['wo'], th=sc['th'], o=sc['o'], nbig=nbig,
                         eff=dict(eff), models=dict(models), sess=s['sess'][:8], P=P, medctx=statistics.median(sizes), wt200=wt200,
                         rtok=sum(v for k, v in rch.items() if not k.startswith('__')) / 3.0, rtop=','.join(f'{k}:{v/3e3:.0f}k' for k, v in rch.most_common(2)), grow=(peak - ctx(T[0])) / max(sc['turns'], 1), first=ctx(T[0])))

TW = tot['wt']
def pct(x, d=None): return 100.0 * x / (d or TW)
M = 1e6
print(f"WINDOW since {CUT}Z ({HOURS:g} h), files={len(files)}, sessions={len(sessions)}, turns={int(tot['turns'])}")
print(f"TOTAL wt={TW/M:.1f}M | raw in={raw['i']/M:.2f}M cw={raw['cw']/M:.1f}M cr={raw['cr']/M:.0f}M out={raw['o']/M:.2f}M | alt(1h write x2.0): +{alt_extra/M:.1f}M ({pct(alt_extra):.1f}%)")
print('KIND wt%: ' + ' '.join(f"{k}={pct(tot[k]):.1f}" for k in ('i', 'cw', 'cr', 'o')))
def table(name, d, top=30, keyf=str):
    print(f'\n== {name}')
    print('key | wt M | wt% | turns | cr M | cw M | out M | think% of out | ctx/turn k | out/turn')
    for k, b in sorted(d.items(), key=lambda x: -x[1]['wt'])[:top]:
        print(f"{keyf(k)[:44]} | {b['wt']/M:.1f} | {pct(b['wt']):.1f} | {int(b['turns'])} | {b['cr']/M:.0f} | {b['cw']/M:.1f} | {b['o']/M:.2f} | {100*b['th']/max(b['o'],1):.0f} | {(b['i']+b['cw']+b['cr'])/max(b['turns'],1)/1e3:.0f} | {b['o']/max(b['turns'],1):.0f}")
table('role', by['role']); table('model', by['model']); table('effort', by['eff'])
table('role x model x effort', by['rolemodeleff'], 25, lambda k: ' / '.join(k))
print('\n== role x kind wt% of role: cr cw out in')
for k, b in sorted(by['role'].items(), key=lambda x: -x[1]['wt']): print(f"{k[:24]} | cr {100*b['wcr']/b['wt']:.0f} cw {100*b['wcw']/b['wt']:.0f} out {100*b['wo']/b['wt']:.0f} in {100*b['wi']/b['wt']:.1f}")
def grp(r):
    return 'coord' if r == 'coordinator' else 'exec' if r.startswith('executor') else 'crit+ver' if r.split('-')[0] in ('critic', 'verifier') else 'other'
dg = collections.defaultdict(collections.Counter)
for (r, d), b in by['roleday'].items(): dg[d][grp(r)] += b['wt']
print('\n== day (UTC): wt M | turns | out M | coord M | exec M | crit+ver M | other M')
for d, b in sorted(by['day'].items()):
    print(f"{d} | {b['wt']/M:.1f} | {int(b['turns'])} | {b['o']/M:.2f} | " + ' | '.join(f"{dg[d][g]/M:.1f}" for g in ('coord', 'exec', 'crit+ver', 'other')))
print('\n== context size bucket: turns | wt%')
for k in ('<50k', '50-100k', '100-200k', '200-400k', '400k+'): print(k, bucket_n[k], f'{pct(bucket[k]):.1f}')
print(f"\n== fixed prefix proxy (min ctx per session) share: {pct(prefix_wt):.1f}% of wt; by role: " + ', '.join(f'{k} {pct(v):.1f}' for k, v in prefix_by_role.most_common(6)))
print('role | sessions | median first-turn ctx k | median min ctx k | median brief tok')
for k in sorted(P_first, key=lambda x: -len(P_first[x])): print(k, len(P_first[k]), f'{statistics.median(P_first[k])/1e3:.0f}', f'{statistics.median(P_min[k])/1e3:.0f}', f'{statistics.median(brief_tok[k]) if brief_tok[k] else 0:.0f}')
print('brief (first user text) carried-cost wt% by role: ' + ', '.join(f'{k} {pct(v):.2f}' for k, v in brief_cost.most_common(6)), f'| all {pct(sum(brief_cost.values())):.2f}')
pa = collections.Counter(); pn = collections.Counter()
for s in sessions:
    for k, v in s['pre_att'].items(): pa[k] += v; pn[k] += 1
print('pre-first-turn attachment chars per session (mean): ' + ', '.join(f'{k} {v/len(sessions):.0f}' for k, v in pa.most_common(8)))
print('\n== output split (raw tokens): role | thinking | visible | thinking%')
for k in sorted(think_raw, key=lambda x: -(think_raw[x] + vis_raw[x])): print(k, think_raw[k], vis_raw[k], f'{100*think_raw[k]/max(think_raw[k]+vis_raw[k],1):.0f}')
print('\n== output wt% of total: role | thinking | prose total | of which narration between tool calls | tool-call inputs')
for k in sorted(thinkw, key=lambda x: -(thinkw[x] + prose[x] + toolin[x]))[:9]: print(f"{k} | {pct(thinkw[k]):.2f} | {pct(prose[k]):.2f} | {pct(narr[k]):.2f} | {pct(toolin[k]):.2f}")
print(f"ALL | {pct(sum(thinkw.values())):.2f} | {pct(sum(prose.values())):.2f} | {pct(sum(narr.values())):.2f} | {pct(sum(toolin.values())):.2f}")
print('tool-call input wt% by tool: ' + ', '.join(f'{k} {pct(v):.2f}% ({toolin_n[k]/3e3:.0f}k tok)' for k, v in toolin_by.most_common(8)))
print('sessions with peak ctx >= 265k (n of total): ' + ', '.join(f"{r}: {sum(1 for x in per_sess if x['role']==r and x['peak']>=265e3)}/{sum(1 for x in per_sess if x['role']==r)}" for r in ('coordinator', 'executor', 'executor-helper', 'critic', 'verifier')))
print(f"Bash inputs: {bash_tot[0]/3e6:.2f}M tok total; exact repeats of a >300-char command in the same session: {bash_tot[1]/3e6:.2f}M tok ({100*bash_tot[1]/max(bash_tot[0],1):.1f}%)")
print(f"Write of a file already written in the same session: {sum(x.get('rewrite',0) for x in sessions)/3e6:.2f}M tok (of {toolin_n['Write']/1e6:.2f}M... chars/3)")
res_all = sum(v for k, v in tool_cost.items() if not k.startswith('__'))
mid_all = sum(v for k, v in tool_cost.items() if k.startswith('__'))
rows = [('fixed prefix (min ctx x reads)', prefix_wt), ('thinking: output price', sum(thinkw.values())), ('thinking: carried in context', carry['thinking']),
        ('tool-call inputs: output price', sum(toolin.values())), ('tool-call inputs: carried', carry['toolin']),
        ('prose: output price + carried', sum(prose.values()) + carry['prose']), ('tool results carried (est)', res_all), ('owner/brief text + hook/queued attachments carried (est)', mid_all)]
print(f"context growth check (turns without a drop): sum d(ctx)={gchk['dctx']/M:.1f}M ; prev output (incl thinking)={gchk['o_prev']/M:.1f}M ; of which thinking={gchk['th_prev']/M:.1f}M ; new tool results/user text est={gchk['res']/M:.1f}M ; => output+results={(gchk['o_prev']+gchk['res'])/M:.1f}M vs without thinking={(gchk['o_prev']-gchk['th_prev']+gchk['res'])/M:.1f}M")
if thr_ratio: print(f"thinking retained in context? turns with thinking>400 tok and next result<800 chars: n={len(thr_ratio)}, median (d(ctx) - visible_prev)/thinking_prev = {statistics.median(thr_ratio):.2f} (1 = thinking stays in context, 0 = stripped)")
print('thinking total cost (price + carried) by role/model/effort: wt% | thinking tok per turn | turns')
for k, v in sorted(thk_by.items(), key=lambda x: -x[1][0])[:10]: print(f"  {' / '.join(k)} | {pct(v[0]):.2f}% | {v[1]/max(v[2],1):.0f} | {v[2]}")
for Xo in (150e3, 265e3):
    print(f"turns with ctx >= {int(Xo/1e3)}k: n={over[(Xo,'n')]} wt%={pct(over[(Xo,'ALL')]):.1f}; by role: " + ', '.join(f"{k[1]} {pct(v):.1f}" for k, v in sorted(over.items(), key=lambda x: -x[1]) if k[0] == Xo and k[1] not in ('ALL', 'n') and pct(v) >= 0.3))
print('\n== attribution of total wt by content (carried = chars/3 x (1.25 + 0.1 x turns it stays in context)); coverage check')
for k, v in rows: print(f'{k} | {pct(v):.1f}%')
print(f'sum of rows {pct(sum(v for _, v in rows)):.1f}% (rest = estimation error: tokens vs chars/3, prefix double count with early results)')
print('\n== tool results (est, wt% of total): name | wt% | calls | Mtok')
for k, v in tool_cost.most_common(16): print(f"{k[:28]} | {pct(v):.2f} | {tool_n[k]} | {tool_tok[k]/M:.1f}")
print(f"re-read of an already read file: {pct(reread_cost):.2f}% ; owner/brief user text {pct(user_cost):.2f}%; all tool results {pct(sum(v for k, v in tool_cost.items() if not k.startswith('__'))):.1f}%")
print('\n== big results > 40k chars: n, wt%:', len(big_rows), f"{pct(sum(x[0] for x in big_rows)):.2f}")
for x in sorted(big_rows, reverse=True)[:6]: print(f'  {x[1][:22]} chars={x[2]} life={x[3]} role={x[4]} wt={x[0]/M:.2f}M')
print('cap tool result at L chars -> saving wt%:', ', '.join(f'{int(L/1000)}k: {pct(cap_save[L]):.2f}% ({cap_tok[L]/M:.2f}M tok)' for L in cap_save))
print(f"\ncache-miss restarts (non-first turn, <20% read): n={miss['n']} extra wt={pct(miss['wt_extra']):.2f}%")
print(f"micro turns (ctx>100k, result<1.5k chars, out<250): n={micro['n']} wt%={pct(micro['wt']):.1f}")
print('handoff sim: base cache wt%', f'{pct(sim_base):.1f}', '| ' + ', '.join(f'X={int(X[0]/1e3)}k H={int(X[1]/1e3)}k: resets={sim_resets[X]} saving {pct(sim_base-sim[X]):.1f}%' for X in sim))
print(f"gaps > 5 min (cache would expire on a 5m TTL): n={ttl5['n']} (<=1h) / {ttl5['n1h']} (>1h); extra read->write cost if TTL were 5m: {pct(ttl5['extra']):.2f}% vs 1h-write premium {pct(alt_extra):.2f}%")
print('\n== top sessions')
print('wt M | wt% | role | title | turns | first/peak/median ctx k | growth k/turn | wt% at ctx>=200k | tool-result tok (top2) | cr% cw% out% | think% of out | effort | models')
for x in sorted(per_sess, key=lambda x: -x['wt'])[:12]:
    print(f"{x['wt']/M:.1f} | {pct(x['wt']):.1f} | {x['role']} | {x['title']} | {x['turns']} | {x['first']/1e3:.0f}/{x['peak']/1e3:.0f}/{x['medctx']/1e3:.0f} | {x['grow']/1e3:.1f} | {100*x['wt200']/x['wt']:.0f} | {x['rtok']/1e3:.0f}k ({x['rtop']}) | {100*x['wcr']/x['wt']:.0f} {100*x['wcw']/x['wt']:.0f} {100*x['wo']/x['wt']:.0f} | {100*x['th']/max(x['o'],1):.0f} | {x['eff']} | {x['models']} | {x['sess']}")
for rr in ('critic', 'verifier', 'executor', 'executor-helper', 'coordinator'):
    xs = sorted((x for x in per_sess if x['role'] == rr), key=lambda x: -x['wt'])
    print(f"\n-- {rr}: sessions={len(xs)} wt%={pct(sum(x['wt'] for x in xs)):.1f}; mean {sum(x['wt'] for x in xs)/max(len(xs),1)/M:.2f}M/session; median turns {statistics.median([x['turns'] for x in xs]) if xs else 0}; median-of-median ctx {statistics.median([x['medctx'] for x in xs])/1e3 if xs else 0:.0f}k; sessions with median ctx>300k: {sum(1 for x in xs if x['medctx']>300e3)} wt%={pct(sum(x['wt'] for x in xs if x['medctx']>300e3)):.1f}")
    for x in xs[:4]: print(f"   {x['wt']/M:.1f}M {x['title'][:50]} t={x['turns']} peak={x['peak']/1e3:.0f}k med={x['medctx']/1e3:.0f}k {x['models']} {x['eff']}")
srt = sorted((x['wt'] for x in per_sess), reverse=True)
print(f"\nsessions={len(srt)}; top10 = {pct(sum(srt[:10])):.1f}%, top30 = {pct(sum(srt[:30])):.1f}%, top100 = {pct(sum(srt[:100])):.1f}%")
# verifier/executor rounds per TK
rounds = collections.defaultdict(collections.Counter)
for s in sessions:
    mm = re.search(r'thr-([a-z0-9]{10})', s['proj'])
    t = TITLE.get('thr_' + mm.group(1), '') if mm else ''
    m = re.search(r'TK-(\d+)', t)
    if m and s['role'] in ('executor', 'verifier', 'critic'):
        rounds[m.group(1)][s['role']] += 1
grpc = collections.defaultdict(list)
wtby = {x['sess']: x['wt'] for x in per_sess}
for s_ in sessions:
    if s_['sub']: continue
    mm = re.search(r'thr-([a-z0-9]{10})', s_['proj'])
    if not mm: continue
    t = TITLE.get('thr_' + mm.group(1), ''); m = re.search(r'TK-(\d+)', t)
    rr = s_['role']
    if m and rr in ('verifier', 'critic') and s_['sess'][:8] in wtby:
        grpc[(rr, m.group(1))].append((CREATED.get('thr_' + mm.group(1), 0), wtby[s_['sess'][:8]]))
for rr in ('verifier', 'critic'):
    first = extra = 0.0; ne = 0
    for (r2, tk), lst in grpc.items():
        if r2 != rr: continue
        lst.sort(); first += lst[0][1]; extra += sum(x[1] for x in lst[1:]); ne += len(lst) - 1
    print(f"{rr}: first-thread wt%={pct(first):.2f}, later threads on the same TK: n={ne} wt%={pct(extra):.2f}")
vr = [c['verifier'] for c in rounds.values() if c['verifier']]
print(f"TK with verifier threads: {len(vr)}; threads {sum(vr)}; with >=2 rounds: {sum(1 for x in vr if x>=2)} (threads beyond 1st: {sum(x-1 for x in vr if x>=2)})")
cr_ = [c['critic'] for c in rounds.values() if c['critic']]
print(f"TK with critic threads: {len(cr_)}; threads {sum(cr_)}; >=2 rounds: {sum(1 for x in cr_ if x>=2)}")
if JSON_OUT:
    json.dump(dict(total=TW, kinds={k: tot[k] for k in ('i', 'cw', 'cr', 'o')}), open(JSON_OUT, 'w'))
