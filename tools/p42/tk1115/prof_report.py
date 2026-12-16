#!/usr/bin/env python3
"""TK-1115 window profile: the tables of the card from the raw runs of window_profile.sh (and of the list lane, `list` mode).
  prof_report.py windows <root> <window…> [--out <dir>]     phases x windows (wall, CPU, cores, busy threads), thread timeline, top functions by self time, function buckets per phase
  prof_report.py list    <root> <window…> [--out <dir>]     the same for a build_set.sh run: every window dir `<root>/<w>/` holds the engine log + prof-log.*; xcols logs in <root>
Phases are cut by the times at which the poller saw the engine's own log lines (monotonic seconds):
  start      the poller starts beside the engine                      (T0)
  load       `загружено символов`  (graph, variants, minute bars of every coin loaded)
  p1         `фаза 1 готова`       (signal build: ticks of every coin-day, level tables, candidate walk)
  p2         `xgrid batch`         (table: ticks of the entry days, walk of the trades, write)
  exit       the poller sees the process gone
CPU of a phase = the process's utime+stime from /proc/<pid>/task (10 ms jiffies, every 100 ms, interpolated) in a time run; perf runs (-e cpu-clock) are only used for the SHARES of the functions inside a phase
(perf distorts the wall by 20-30 %, so its timeline is not a timing)."""
import collections, os, re, statistics, subprocess, sys

MARKS = [('load', 'загружено символов'), ('p1', 'фаза 1 готова'), ('p2', 'xgrid batch')]
PHASES = [('start->first log', None), ('load', 'load'), ('phase 1', 'p1'), ('phase 2 (table)', 'p2'), ('exit', 'end')]


def read_run(d, name='log'):
    """-> dict t0, marks{load,p1,p2,end}, cpu[(t, jiffies, busy, n)], clock or None"""
    pre = os.path.join(d, 'prof-' + name)
    if not os.path.exists(pre + '.logts.tsv'):
        return None
    t0 = float(open(pre + '.clock').read().split()[1])
    marks = {}; first = None
    for line in open(pre + '.logts.tsv', encoding='utf-8'):
        t, _, txt = line.rstrip('\n').partition('\t')
        t = float(t)
        if first is None and txt != 'POLL-END':
            first = t
        for k, pat in MARKS:
            if k not in marks and pat in txt:
                marks[k] = t
        if txt == 'POLL-END':
            marks['end'] = t
    marks['first'] = first
    cpu = []
    if os.path.exists(pre + '.cpu.tsv'):
        for line in open(pre + '.cpu.tsv'):
            a = line.split('\t')
            cpu.append((float(a[0]), int(a[1]), int(a[2]), int(a[3])))
    hi = 0
    for i, c in enumerate(cpu):   # the last samples of an exiting process fall back to the live threads: keep the running maximum
        hi = max(hi, c[1]); cpu[i] = (c[0], hi, c[2], c[3])
    return dict(t0=t0, marks=marks, cpu=cpu, pre=pre)


def jiffies_at(cpu, t):
    if not cpu:
        return None
    if t <= cpu[0][0]:
        return float(cpu[0][1])
    for (ta, ja, _, _), (tb, jb, _, _) in zip(cpu, cpu[1:]):
        if ta <= t <= tb:
            return ja + (jb - ja) * (t - ta) / (tb - ta) if tb > ta else ja
    return float(cpu[-1][1])


def phases(r, total_cpu=None):
    """-> [(name, wall s, cpu s or None, mean busy threads or None, wall s with <= 2 busy threads or None)] for the five phases"""
    m = r['marks']; edges = [r['t0'], m.get('first'), m.get('load'), m.get('p1'), m.get('p2'), m.get('end')]
    names = ['start (exec, args)', 'load (graph, minute bars)', 'phase 1 (signals)', 'phase 2 (table)', 'exit (teardown)']
    # edges: t0, first log line, load done, p1 done, p2 done, end  -> 5 phases between
    out = []
    for i, nm in enumerate(names):
        a, b = edges[i], edges[i + 1]
        if a is None or b is None:
            out.append((nm, None, None, None, None)); continue
        wall = b - a; cpu = busy = low = None
        if r['cpu']:
            ja, jb = jiffies_at(r['cpu'], a), jiffies_at(r['cpu'], b)
            cpu = (jb - ja) / 100.0 if ja is not None else None
            if i == 4 and total_cpu is not None and edges[4] is not None:   # exit: the whole process CPU of the wall command minus what was counted before
                cpu = max(0.0, total_cpu - jiffies_at(r['cpu'], edges[4]) / 100.0)
            bs = [x[2] for x in r['cpu'] if a <= x[0] <= b]
            busy = sum(bs) / len(bs) if bs else None
            low = 0.05 * sum(1 for x in bs if x <= 2) if bs else None
        out.append((nm, wall, cpu, busy, low))
    return out


def med(xs):
    xs = [x for x in xs if x is not None]
    return statistics.median(xs) if xs else None


def fmt(x, p=1):
    return '-' if x is None else ('%.*f' % (p, x))


def demangle(s):
    s = re.sub(r'\.llvm\.\d+$', '', s)
    m = re.match(r'^_ZN(.*?)(?:17h[0-9a-f]{16})?E$', s)
    if m:
        body, parts = m.group(1), []
        while body:
            n = re.match(r'(\d+)', body)
            if not n:
                break
            k = int(n.group(1)); parts.append(body[len(n.group(1)):len(n.group(1)) + k]); body = body[len(n.group(1)) + k:]
        s = '::'.join(p.replace('$u7b$', '{').replace('$u7d$', '}').replace('$LT$', '<').replace('$GT$', '>').replace('$u20$', ' ') for p in parts)
    s = re.sub(r'::h[0-9a-f]{16}$', '', s)
    return s.replace('alpha::breakout::', '')


# buckets of the self time, first match wins (names of the master binary; unknown stays `other`)
BUCKETS = [
    ('zstd (bars + tick .tk blocks)', r'^(ZSTD_|HUF_|FSE_|zstd|XXH)'),
    ('minute-bar parse (bars42)', r'^bars42::'),
    ('tick unpack (store::decode)', r'^store::'),
    ('kernel: page zeroing / faults / copy', r'^(clear_page|rep_movs|do_user_addr_fault|handle_mm_fault|__handle_mm|do_anonymous|prep_new_page|get_page_from|try_charge|__mem_cgroup|_copy_to_iter|filemap|smp_call|asm_exc_page|irqentry|handle_softirqs|_raw_spin|rcu_core|__list_del|get_mem_cgroup|statx|__d_lookup)'),
    ('lazy per-coin series (natr, bars_of, tr_prefix, vol, cols)', r'^(data::(natr_of|bars_of|tr_prefix|Sym::|fund_line|vol)|std::sync::once::Once::call_once_force)'),
    ('level tables (levels::)', r'^levels::'),
    ('signal walk (cursor, candidates)', r'^(tick::sim::|tick::cands::|cands_pass)'),
    ('table walk (xgrid::table)', r'^xgrid::table::'),
    ('hashing / alloc', r'(hash|Hasher|cfree|malloc|alloc::|memcpy|memmove|memset)'),
]


def bucket(sym):
    for nm, pat in BUCKETS:
        if re.search(pat, sym):
            return nm
    return 'other / unknown'


def perf_samples(r, freq):
    """-> [(t, tid, normalised sym)] from the perf data of a run"""
    f = r['pre'] + '.perf'
    if not os.path.exists(f):
        return None
    txt = subprocess.run(['perf', 'script', '-i', f, '-F', 'tid,time,ip,sym'], capture_output=True, text=True, errors='replace').stdout
    out = []
    for line in txt.splitlines():
        m = re.match(r'^\s*(\d+)\s+([\d.]+):\s+[0-9a-f]+\s+(.*)$', line)
        if m:
            out.append((float(m.group(2)), int(m.group(1)), demangle(m.group(3).strip())))
    return out


# call-chain classes of a dwarf run: the first class in this order that any frame of the sample's chain matches (decode / IO before the compute that calls them)
CHAINS = [
    ('raw trades CSV (unzip + parse_rows, one thread per coin-day)', r'tick::src::parse_|ZipSrc::load_csv|load_csv'),
    ('tick store read (.tk file read + zstd + unpack)', r'store::TickStore::read|store::decode|TickStore::read_with'),
    ('minute-bar file (read + zstd + bars42 decode)', r'bars42::read_b42|bars42::decode_day'),
    ('lazy per-coin series (natr, bars_of, tr_prefix, vol)', r'data::(natr_of|bars_of|tr_prefix|fund_line|Sym::)'),
    ('level tables (levels::)', r'levels::'),
    ('candidates (cands::)', r'cands::'),
    ('table walk (xgrid::table::walk_*)', r'xgrid::table::walk'),
    ('table write / lot index', r'write_bin|write_map|Batch::write|LotIdx::build|table::map::|xgrid::batch::hook'),
    ('tick cursor (sim::Cursor)', r'sim::Cursor'),
    ('threads start / exit, allocator, drop', r'thread_start|drop_in_place|munmap|exit_mmap|do_exit|free'),
]


def chain_samples(r):
    """-> [(t, [frame syms leaf->root])] of a perf run recorded with a call graph"""
    f = r['pre'] + '.perf'
    txt = subprocess.run(['perf', 'script', '-i', f, '-F', 'tid,time,ip,sym'], capture_output=True, text=True, errors='replace').stdout
    out = []; cur = None
    for line in txt.splitlines():
        m = re.match(r'^\s*(\d+)\s+([\d.]+):', line)
        if m:
            cur = (float(m.group(2)), []); out.append(cur)
        elif cur is not None and line.strip():
            cur[1].append(demangle(line.strip().split(None, 1)[1] if len(line.strip().split(None, 1)) > 1 else '?'))
    return out


def chain_class(frames):
    for nm, pat in CHAINS:   # the first class (in list order: decode and IO before the compute that calls them) that any frame of the chain matches
        if any(re.search(pat, fr) for fr in frames):
            return nm
    return 'other (leaf: %s)' % (frames[0][:40] if frames else '?')


def incl_report(root, droot, wins, out):
    """droot: window_profile.sh run with PROF_CG=dwarf (p1 dirs); root: the timed run of the same windows (CPU of the phases)"""
    lines = []
    for w in wins:
        r = read_run(os.path.join(droot, w, 'p1'))
        if not r:
            continue
        m = r['marks']; edges = [r['t0'], m.get('first'), m.get('load'), m.get('p1'), m.get('p2'), m.get('end')]
        pn = ['start', 'load', 'phase 1', 'phase 2', 'exit']
        cnt = collections.defaultdict(lambda: collections.defaultdict(int)); tot = collections.defaultdict(int)
        for ts, fr in chain_samples(r):
            ph = 4
            for i in range(5):
                if edges[i] is not None and edges[i + 1] is not None and edges[i] <= ts < edges[i + 1]:
                    ph = i; break
            cnt[chain_class(fr)][ph] += 1; tot[ph] += 1
        n = sum(tot.values())
        lines += ['', '### %s, call-chain classes (innermost marker; perf dwarf run, %d samples; shares of the phase samples, and of all)' % (w, n), '', '| class | load | phase 1 | phase 2 | exit | all % |', '|---|---|---|---|---|---|']
        for c, d in sorted(cnt.items(), key=lambda x: -sum(x[1].values())):
            lines.append('| %s | %s | %s | %s | %s | %.1f |' % (c, *('%.0f' % (100 * d[p] / tot[p]) if tot[p] else '-' for p in (1, 2, 3, 4)), 100 * sum(d.values()) / n))
    open(os.path.join(out, 'incl-profile.md'), 'w').write('\n'.join(lines) + '\n'); print('\n'.join(lines))


def window_report(root, w, out):
    runs = {t: read_run(os.path.join(root, w, t)) for t in os.listdir(os.path.join(root, w)) if re.match(r'^t\d+$', t)}
    runs = {t: r for t, r in runs.items() if r}
    walls = {}; tcpu = {}
    for line in open(os.path.join(root, 'results.tsv')):
        a = line.rstrip('\n').split('\t')
        if a[0] == w and a[1] != 'run':
            walls[a[1]] = None if a[2] == 'FAIL' else float(a[2])
            mm = re.search(r'cpu ([0-9.]+) s user \+ ([0-9.]+) s sys', a[5] if len(a) > 5 else '')
            if mm:
                tcpu[a[1]] = float(mm.group(1)) + float(mm.group(2))
    tw = [walls[t] for t in sorted(walls) if re.match(r'^t\d+$', t)]
    lines = ['### %s: wall of the timed runs %s s, median %s s' % (w, ', '.join(fmt(x) for x in tw), fmt(med(tw)))]
    per = collections.defaultdict(list)
    for t, r in sorted(runs.items()):
        for i, p in enumerate(phases(r, tcpu.get(t))):
            per[i].append(p)
    lines += ['', '| phase | wall s | CPU s | cores (CPU/wall) | busy threads (mean) | wall s with <= 2 busy threads | share of wall % | share of CPU % |', '|---|---|---|---|---|---|---|---|']
    totw = sum(med([p[1] for p in per[i]]) or 0 for i in per); totc = sum(med([p[2] for p in per[i]]) or 0 for i in per)
    rows = []
    for i in sorted(per):
        nm = per[i][0][0]; mw = med([p[1] for p in per[i]]); mc = med([p[2] for p in per[i]]); mb = med([p[3] for p in per[i]]); ml = med([p[4] for p in per[i]])
        rows.append((nm, mw, mc, mb, ml))
        lines.append('| %s | %s | %s | %s | %s | %s | %s | %s |' % (nm, fmt(mw, 2), fmt(mc), fmt(mc / mw if mw and mc is not None else None), fmt(mb), fmt(ml, 2), fmt(100 * mw / totw if totw else None, 0), fmt(100 * mc / totc if totc and mc is not None else None, 0)))
    totl = sum(r_[4] or 0 for r_ in rows)
    lines.append('| **total (process)** | %s | %s | %s | | %s | 100 | 100 |' % (fmt(totw, 2), fmt(totc), fmt(totc / totw if totw else None), fmt(totl, 2)))
    # the thread timeline of the first timed run: one digit per 100 ms (busy threads, mean of two 50 ms samples; 9 = 9 or more)
    r1 = runs.get('t1')
    if r1 and r1['cpu']:
        c = r1['cpu']; tl = ''.join(str(min(9, int(round((c[i][2] + (c[i + 1][2] if i + 1 < len(c) else c[i][2])) / 2.0)))) for i in range(0, len(c), 2))
        m = r1['marks']; lines += ['', 'busy threads per 100 ms of run t1 (marks at %s s: load %.2f, phase 1 end %.2f, phase 2 end %.2f, exit %.2f): `%s`' % ('from process start', m['load'] - r1['t0'], m['p1'] - r1['t0'], m['p2'] - r1['t0'], m['end'] - r1['t0'], tl)]
    # perf: self time per bucket and per phase
    pruns = sorted(t for t in os.listdir(os.path.join(root, w)) if re.match(r'^p\d+$', t))
    freq = 999.0
    allb = collections.defaultdict(float); phb = collections.defaultdict(lambda: collections.defaultdict(float)); sym = collections.defaultdict(float); ns = 0
    pnames = ['start (exec, args)', 'load (graph, minute bars)', 'phase 1 (signals)', 'phase 2 (table)', 'exit (teardown)']
    for t in pruns:
        r = read_run(os.path.join(root, w, t)); s = perf_samples(r, freq) if r else None
        if not s:
            continue
        m = r['marks']; edges = [r['t0'], m.get('first'), m.get('load'), m.get('p1'), m.get('p2'), m.get('end')]
        for (ts, tid, sy) in s:
            ph = 4
            for i in range(5):
                if edges[i] is not None and edges[i + 1] is not None and edges[i] <= ts < edges[i + 1]:
                    ph = i; break
            b = bucket(sy); allb[b] += 1; phb[pnames[ph]][b] += 1; sym[sy] += 1; ns += 1
    if ns:
        lines += ['', 'perf (-e cpu-clock %d Hz, %d runs, %d samples = %.1f CPU-s sampled; the sampled total is below the kernel CPU time because perf throttles; shares are of the samples):' % (freq, len(pruns), ns, ns / freq), '',
                  '| bucket (self time) | share % | per phase: ' + ' / '.join(p.split(' ')[0] for p in pnames) + ' (samples %) |', '|---|---|---|']
        for b, c in sorted(allb.items(), key=lambda x: -x[1]):
            lines.append('| %s | %.1f | %s |' % (b, 100 * c / ns, ' / '.join('%.0f' % (100 * phb[p][b] / ns) for p in pnames)))
        lines += ['', '| top functions (self) | samples % | CPU s (share x process CPU) |', '|---|---|---|']
        for sy, c in sorted(sym.items(), key=lambda x: -x[1])[:12]:
            lines.append('| `%s` | %.1f | %s |' % (sy[:90], 100 * c / ns, fmt(totc * c / ns if totc else None)))
    open(os.path.join(out, 'window-%s.md' % w), 'w').write('\n'.join(lines) + '\n')
    return lines, rows, allb, (ns, sym)


def list_report(root, wins, out):
    """build_set.sh list-mode passes: <root>/sets/prof_time (and prof_perf): <w>/prof-log.* per window, prof-xcols-<fam>.log.* per tick-root family"""
    lines = []
    for ps in ('time',):
        base = os.path.join(root, 'sets', 'prof_' + ps)
        tot = collections.defaultdict(lambda: [0.0, 0.0, 0.0]); rows = []
        for w in wins:
            r = read_run(os.path.join(base, w))
            if not r:
                continue
            ph = phases(r); rows.append((w, ph))
            for i, p in enumerate(ph):
                for k in range(3):
                    tot[i][k] += (p[(1, 2, 4)[k]] or 0)
        lines += ['### list build, per window (time pass; wall s / CPU s / wall s with <= 2 busy threads)', '', '| window | ' + ' | '.join(n for n, *_ in rows[0][1]) + ' | total wall |', '|---' * 7 + '|']
        for w, ph in rows:
            lines.append('| %s | ' % w + ' | '.join('%s / %s / %s' % (fmt(p[1], 2), fmt(p[2]), fmt(p[4], 2)) for p in ph) + ' | %s |' % fmt(sum(p[1] or 0 for p in ph), 2))
        sw = sum(tot[i][0] for i in tot); sc = sum(tot[i][1] for i in tot); sl = sum(tot[i][2] for i in tot)
        lines.append('| **sum of %d windows** | ' % len(rows) + ' | '.join('%s / %s / %s' % (fmt(tot[i][0]), fmt(tot[i][1]), fmt(tot[i][2])) for i in range(5)) + ' | %s (CPU %s, low-parallel %s) |' % (fmt(sw), fmt(sc), fmt(sl)))
        lines += ['', '| phase | wall s (sum) | share of window wall % | CPU s (sum) | share of CPU % | cores | wall s with <= 2 busy threads |', '|---|---|---|---|---|---|---|']
        for i in range(5):
            lines.append('| %s | %s | %s | %s | %s | %s | %s |' % (rows[0][1][i][0], fmt(tot[i][0]), fmt(100 * tot[i][0] / sw if sw else None, 0), fmt(tot[i][1]), fmt(100 * tot[i][1] / sc if sc else None, 0), fmt(tot[i][1] / tot[i][0] if tot[i][0] else None), fmt(tot[i][2])))
        xs = []
        for fam in ('y', 'm', 'o'):
            f = os.path.join(base, 'prof-xcols-%s.log.clock' % fam)
            if os.path.exists(f):
                pre = os.path.join(base, 'xcols-%s.log' % fam)
                rr = read_run(base, 'xcols-%s.log' % fam)
                if rr and rr['cpu']:
                    c = rr['cpu']; wall = rr['marks']['end'] - rr['t0']; cpu = (c[-1][1] - c[0][1]) / 100.0
                    bs = [x[2] for x in c]; xs.append((fam, wall, cpu, sum(bs) / len(bs), 0.05 * sum(1 for x in bs if x <= 2)))
        lines += ['', '### native columns (breakout xcols), the three tick-root families at once', '', '| family | wall s | CPU s | cores | mean busy threads | wall s with <= 2 busy threads |', '|---|---|---|---|---|---|']
        for fam, wall, cpu, b, lo in xs:
            lines.append('| %s | %s | %s | %s | %s | %s |' % (fam, fmt(wall), fmt(cpu), fmt(cpu / wall), fmt(b), fmt(lo)))
    # perf pass: buckets and top functions over every window and the xcols processes
    base = os.path.join(root, 'sets', 'prof_perf')
    allb = collections.defaultdict(float); sym = collections.defaultdict(float); ns = 0; xb = collections.defaultdict(float); xs_ = collections.defaultdict(float); nx = 0
    for fn in sorted(os.listdir(base)) if os.path.isdir(base) else []:
        d = os.path.join(base, fn)
        items = []
        if os.path.isdir(d):
            items.append((d, 'log', False))
        elif fn.startswith('prof-xcols-') and fn.endswith('.perf'):
            items.append((base, fn[len('prof-'):-len('.perf')], True))
        for dd, nm, isx in items:
            r = read_run(dd, nm)
            smp = perf_samples(r, 999.0) if r else None
            for (ts, tid, sy) in smp or []:
                b = bucket(sy)
                if isx:
                    xb[b] += 1; xs_[sy] += 1; nx += 1
                else:
                    allb[b] += 1; sym[sy] += 1; ns += 1
    for title, B, S, N in (('batch-ext windows', allb, sym, ns), ('xcols', xb, xs_, nx)):
        if not N:
            continue
        lines += ['', 'perf self time, %s (%d samples = %.1f CPU-s sampled):' % (title, N, N / 999.0), '', '| bucket | share % |', '|---|---|']
        lines += ['| %s | %.1f |' % (b, 100 * c / N) for b, c in sorted(B.items(), key=lambda x: -x[1])]
        lines += ['', '| top functions (self) | share % |', '|---|---|'] + ['| `%s` | %.1f |' % (sy[:90], 100 * c / N) for sy, c in sorted(S.items(), key=lambda x: -x[1])[:12]]
    open(os.path.join(out, 'list-profile.md'), 'w').write('\n'.join(lines) + '\n')
    print('\n'.join(lines))


def main():
    mode, root, *rest = sys.argv[1:]
    out = '.'
    if '--out' in rest:
        i = rest.index('--out'); out = rest[i + 1]; rest = rest[:i] + rest[i + 2:]
    os.makedirs(out, exist_ok=True)
    if mode == 'windows':
        allrows = {}; agg = collections.Counter(); aggb = collections.Counter(); nall = 0
        for w in rest:
            lines, rows, bk, (ns, sym) = window_report(root, w, out)
            print('\n'.join(lines)); print()
            allrows[w] = rows
            for k, v in sym.items():
                agg[k] += v
            for k, v in bk.items():
                aggb[k] += v
            nall += ns
        if nall:
            print('top 10 functions by self time, all windows together (%d perf samples):' % nall); print('')
            print('| function | share % |'); print('|---|---|')
            for k, v in agg.most_common(10):
                print('| `%s` | %.1f |' % (k[:90], 100 * v / nall))
            print(''); print('| bucket | share % |'); print('|---|---|')
            for k, v in aggb.most_common():
                print('| %s | %.1f |' % (k, 100 * v / nall))
            print('')
        print('| phase | ' + ' | '.join('%s wall s (CPU s; wall with <= 2 busy)' % w for w in rest) + ' |'); print('|---' * (len(rest) + 1) + '|')
        for i in range(5):
            print('| %s | ' % allrows[rest[0]][i][0] + ' | '.join('%s (%s; %s)' % (fmt(allrows[w][i][1], 2), fmt(allrows[w][i][2]), fmt(allrows[w][i][4], 2)) for w in rest) + ' |')
    elif mode == 'incl':   # prof_report.py incl <dwarf root> <window…>
        incl_report(None, root, rest, out)
    elif mode == 'list':
        list_report(root, rest, out)
    else:
        sys.exit('mode?')


if __name__ == '__main__':
    main()
