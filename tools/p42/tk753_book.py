#!/usr/bin/env python3
"""TK-753: тики Binance USD-M и лучшие bid/ask в окне каждой сделки страницы :8090 «Сделки». Только srv.

  python3 -I tk753_book.py plan  <pages/ml/data/trades> <период, D30 | ALL — все строки индекса> <windows.json>
  python3 -I tk753_book.py build <windows.json> <каталог book> [--force]

Окно сделки: сигнал (создание заявки e1) − 60 мин … последнее исполнение + 15 мин, мс эпохи UTC; на границе суток берутся оба дня.
Файл сделки `<book>/<МОНЕТА>-<вход_мс>.json` (формат v2; столбцы — смещения от `lo`):
  tr — сделки Binance USD-M (aggTrades) со склада тиков движка `/data/p42-tk599/tick-store` (`*.tk`, формат — src/breakout/store.rs):
       t — мс от `lo` (разности), p — цена в шагах `g` (разности; первая цена `px0` ×1e8), q — количество (×10^-qd), s — строка «0/1»:
       1 = продавец-агрессор (покупатель — мейкер, сделка по bid), 0 = покупатель-агрессор (по ask).
  bk — лучшие bid/ask Binance (b-записи живого коллектора `/data/collect/binance/data/<сутки>/book*.tsv.zst`, docs/collector-ws-format.md):
       t — мс от `lo` по времени биржи T, b/bs/a/as — bid, объём, ask, объём, на каждое изменение. null — у коллектора за окно записей нет.
Публичный архив Binance bookTicker кончается 2024-03-30, суррогат из сделок не строится (В-172): нет записей — нет линий bid/ask.
"""
import bisect, glob, json, os, subprocess, sys, time

PRE_MS, POST_MS = 60 * 60_000, 15 * 60_000
STORE = os.environ.get('TK753_STORE', '/data/p42-tk599/tick-store')
COLL = os.environ.get('TK753_COLL', '/data/collect/binance/data')
HEAD_LEN = 96


def day_of(ms):
    import datetime as dt
    return dt.datetime.fromtimestamp(ms / 1000, tz=dt.timezone.utc).strftime('%Y-%m-%d')


def day_start(d):
    import datetime as dt
    return int(dt.datetime.strptime(d, '%Y-%m-%d').replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


# ── plan
def plan(trades_dir, per, out):
    idx = json.load(open(os.path.join(trades_dir, 'index.json'), encoding='utf-8'))
    ci = {c: i for i, c in enumerate(idx['cols'])}
    res = []
    for r in sorted((r for r in idx['trades'] if per == 'ALL' or r[ci['per']] == per), key=lambda r: r[ci['entry_ms']]):
        f = json.load(open(os.path.join(trades_dir, '%d.json' % r[ci['i']]), encoding='utf-8'))
        t0 = f['t0']; sig = None; last = r[ci['exit_ms']]
        for o in f.get('ord') or []:
            if o[0] == 'e1' and o[9]: sig = t0 + o[9][0]
            if o[4] == 'f': last = max(last, t0 + o[5])
        sig = sig if sig is not None else r[ci['entry_ms']]
        res.append({'id': r[ci['i']], 'sym': r[ci['sym']], 'entry_ms': r[ci['entry_ms']], 'exit_ms': r[ci['exit_ms']], 'signal_ms': sig, 'last_ms': last,
                    'lo': sig - PRE_MS, 'hi': last + POST_MS})
    json.dump({'per': per, 'n': len(res), 'trades': res}, open(out, 'w'), ensure_ascii=False)
    print('plan: %d сделок → %s' % (len(res), out))


# ── ticks: the *.tk store
def zstd(b):
    r = subprocess.run(['zstd', '-dc'], input=b, capture_output=True)
    if r.returncode: raise RuntimeError('zstd: ' + r.stderr.decode()[:200])
    return r.stdout


def varints(b, n):
    out, i, ln = [], 0, len(b)
    for _ in range(n):
        v = s = 0
        while True:
            c = b[i]; i += 1
            v |= (c & 0x7f) << s
            if c < 0x80: break
            s += 7
        out.append(v)
    if i != ln: raise ValueError('лишние байты в блоке')
    return out


def read_tk(path):
    """Сутки склада → (off_ms[], px×1e8[], qty[], bm[], qty_dec, flags). Формат — src/breakout/store.rs (v2)."""
    b = open(path, 'rb').read()
    if b[:4] != b'TK42' or int.from_bytes(b[4:8], 'little') != 2: raise ValueError('не склад v2: ' + path)
    u32 = lambda o: int.from_bytes(b[o:o + 4], 'little'); u64 = lambda o: int.from_bytes(b[o:o + 8], 'little')
    n, raw_a, comp_a, flags, qd, qstep, raw_q, comp_q = u32(28), u32(64), u32(68), u32(72), u32(76), u64(80), u32(88), u32(92)
    if len(b) != HEAD_LEN + comp_a + comp_q: raise ValueError('размер файла: ' + path)
    a = zstd(b[HEAD_LEN:HEAD_LEN + comp_a]); q = zstd(b[HEAD_LEN + comp_a:])
    if len(a) != raw_a or len(q) != raw_q: raise ValueError('длина блока: ' + path)
    px = int.from_bytes(a[:8], 'little', signed=True); g = int.from_bytes(a[8:16], 'little')
    v = varints(a[16:], 2 * n); qv = varints(q, n)
    offs, pxs, bms, off = [], [], [], 0
    for i in range(n):
        z, w = v[2 * i], v[2 * i + 1]
        px += ((z >> 1) ^ -(z & 1)) * g; off += w >> 1
        offs.append(off); pxs.append(px); bms.append(w & 1)
    return offs, pxs, [x * qstep for x in qv], bms, qd, flags


def dec8(x):
    """Десятичная строка aggTrades → целое ×1e8 с отбрасыванием хвоста (как `tick::parse_px` движка); Binance пишет большие и малые
    числа записью Java (`1.0989775E7`, `9.16E-4`) — TK-780: раньше такая строка роняла сборку окон. Не число — None."""
    from decimal import Decimal, InvalidOperation, ROUND_DOWN
    try: v = Decimal(x.strip())
    except InvalidOperation: return None
    if not v.is_finite() or v < 0: return None
    return int(v.scaleb(8).to_integral_value(rounding=ROUND_DOWN))


BAD_ROWS = []      # (coin, day, line) — skipped zip lines, printed in the build summary


def parse_agg_csv(text, d0):
    """CSV aggTrades суток → (off_ms[], px×1e8[], qty×1e8[], bm[], плохие строки[]); заголовок пропускается, строка с нечислом — в плохие."""
    offs, pxs, qs, bms, bad = [], [], [], [], []
    for line in text.splitlines():
        c = line.split(',')
        if not c[0].isdigit(): continue
        p, q = (dec8(c[1]), dec8(c[2])) if len(c) >= 7 else (None, None)
        if p is None or q is None or not c[5].strip().isdigit(): bad.append(line); continue
        offs.append(int(c[5]) - d0); pxs.append(p); qs.append(q); bms.append(1 if c[6].strip().lower() == 'true' else 0)
    order = sorted(range(len(offs)), key=lambda i: offs[i])      # store — a stable sort by time
    return [offs[i] for i in order], [pxs[i] for i in order], [qs[i] for i in order], [bms[i] for i in order], bad


ZIP_ROOTS = ('/data/p42-tk621/*/aggtrades', '/data/p42-tk803/w-*/n2/tree/aggtrades')      # TK-862: the forward windows' trees hold the days after the TK-621 trees (23.11 …)


def find_zip(sym, d):
    for root in ZIP_ROOTS:
        g = sorted(glob.glob('%s/%s/%s-aggTrades-%s.zip' % (root, sym, sym, d)))
        if g: return g[0]
    return None


def read_zip(sym, d):
    """Сутки, которых нет в складе (склад пишется при чтении движком): исходный zip aggTrades Binance → те же столбцы, qty_dec = 8."""
    import zipfile
    z = find_zip(sym, d)
    if z is None: return None
    zf = zipfile.ZipFile(z)
    offs, pxs, qs, bms, bad = parse_agg_csv(zf.open(zf.namelist()[0]).read().decode(), day_start(d))
    BAD_ROWS.extend((sym, d, b) for b in bad)
    return offs, pxs, qs, bms, 8, 0


def archive_has(sym, d):
    return os.path.exists(os.path.join(STORE, sym, '%s-%s.tk' % (sym, d))) or find_zip(sym, d) is not None


# TK-862: days that are neither in the store nor in a zip yet (the last, not yet archived UTC day) — the live collector's trade records (`t`, Binance aggTrade stream) and the
# REST backfill of its gaps (`rt` of backfill-binance-*.tsv.zst). Time of a trade = receive − lag − ET (as the b-records); the id `a` is the running sum of `da`.
COLL_T = {}      # (sym, day) → (off_ms[], px×1e8[], qty×1e8[], bm[], 8, 0) for the day, filled by collector_ticks()
AWK_T = r'''BEGIN{FS="\t"; t=0; n=split(S,a,","); for(i=1;i<=n;i++) w[a[i]]=1}
NR==1{print "#BASE\t" $2; b0=$2+0}
NR>1{t+=$2; if (E > 0 && (b0 + t) / 1e6 > E) exit}
$1=="t" && ($5 in w){s=$5; if (s in last) cur=last[s]+1+$6; else cur=$6; last[s]=cur; printf "%.0f\t%s\t%s\t%s\t%.0f\t%s\t%s\t%s\n", t, $3, $4, s, cur, $7, $8, $11}'''
AWK_R = r'''BEGIN{FS="\t"; n=split(S,a,","); for(i=1;i<=n;i++) w[a[i]]=1}
$1=="rt" && ($3 in w){print $3 "\t" $4 "\t" $5 "\t" $6 "\t" $7 "\t" $10}'''


def collector_ticks(items):
    """items: [(sym, day)] без склада и zip → заполняет COLL_T одним проходом шардов trade* суток на день (все монеты дня сразу)."""
    by_day = {}
    for s, d in items: by_day.setdefault(d, set()).add(s)
    for d, syms in sorted(by_day.items()):
        dd = os.path.join(COLL, d)
        if not os.path.isdir(dd): continue
        d0 = day_start(d); E = str(d0 + 86_400_000 + 600_000)
        rows = {s: {} for s in syms}      # sym → {a: (T, px×1e8, qty×1e8, bm)}

        def one(f):
            pr = subprocess.Popen('zstd -dc --long=27 "$F" | LC_ALL=C awk -v S="$S" -v E="$E" "$A"', shell=True, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True,
                                  bufsize=1 << 20, env={**os.environ, 'F': f, 'S': ','.join(sorted(syms)), 'E': E, 'A': AWK_T})
            base, out = None, []
            for line in pr.stdout:
                c = line.rstrip('\n').split('\t')
                if c[0] == '#BASE': base = int(c[1]); continue
                if base is None or len(c) < 8: continue
                T = (base + int(c[0])) // 1_000_000 - int(c[1] or 0) - int(c[2] or 0)
                p, q = dec8(c[5]), dec8(c[6])
                if p is None or q is None: continue
                out.append((c[3], int(c[4]), T, p, q, 1 if c[7].strip() == '1' else 0))
            pr.wait()
            return out
        from concurrent.futures import ThreadPoolExecutor
        with ThreadPoolExecutor(int(os.environ.get('TK753_JOBS', '4'))) as ex:
            for part in ex.map(one, sorted(glob.glob(os.path.join(dd, 'trade*.tsv.zst')))):
                for s, a, T, p, q, m in part: rows[s][a] = (T, p, q, m)
        for f in sorted(glob.glob(os.path.join(dd, 'backfill-*.tsv.zst'))):      # REST backfill of the lost ids: only the ids the WS did not deliver
            r = subprocess.run('zstd -dc --long=27 "$F" | LC_ALL=C awk -v S="$S" "$A"', shell=True, capture_output=True, text=True,
                               env={**os.environ, 'F': f, 'S': ','.join(sorted(syms)), 'A': AWK_R})
            for line in r.stdout.splitlines():
                c = line.split('\t')
                if len(c) < 6 or not c[1].isdigit() or not c[2].isdigit(): continue
                p, q = dec8(c[3]), dec8(c[4])
                if p is None or q is None: continue
                rows[c[0]].setdefault(int(c[1]), (int(c[2]), p, q, 1 if c[5].strip() == '1' else 0))
        for s, m in rows.items():
            if not m: continue
            v = sorted(m.items(), key=lambda kv: (kv[1][0], kv[0]))
            COLL_T[(s, d)] = ([x[1][0] - d0 for x in v], [x[1][1] for x in v], [x[1][2] for x in v], [x[1][3] for x in v], 8, 0)


def ticks_window(sym, lo, hi):
    """Сделки [lo, hi] (мс эпохи) по суткам склада; пропавшие сутки — в `miss`."""
    t, p, q, s, miss, flags, qd0 = [], [], [], [], [], 0, None
    live = set()
    for d in sorted({day_of(lo), day_of(hi)}):
        f = os.path.join(STORE, sym, '%s-%s.tk' % (sym, d))
        got = read_tk(f) if os.path.exists(f) else read_zip(sym, d)
        if got is None:
            got = COLL_T.get((sym, d))      # TK-862: not archived yet — the live collector
            if got is not None: live.add(d)
        if got is None: miss.append(d); continue
        offs, pxs, qs, bms, qd, fl = got; flags |= fl
        if qd0 is not None and qd != qd0:      # different qty_dec across days: bring to the larger
            k = 10 ** (max(qd, qd0) - qd); qs = [x * k for x in qs]; qd = max(qd, qd0)
        qd0 = qd
        d0 = day_start(d)
        i0 = bisect.bisect_left(offs, lo - d0); i1 = bisect.bisect_right(offs, hi - d0)
        t += [d0 + x for x in offs[i0:i1]]; p += pxs[i0:i1]; q += qs[i0:i1]; s += bms[i0:i1]
    return t, p, q, s, qd0 or 0, miss, flags, live


def pack_ticks(t, p, q, s, qd, lo):
    from math import gcd
    g = 0
    for i in range(1, len(p)): g = gcd(g, abs(p[i] - p[i - 1]))
    g = g or 1
    out = {'n': len(t), 'px0': p[0] if p else 0, 'g': g, 'qd': qd, 't': [], 'p': [], 'q': q, 's': ''.join(map(str, s))}
    pt = lo
    for x in t: out['t'].append(x - pt); pt = x
    pp = p[0] if p else 0
    for x in p: out['p'].append((x - pp) // g); pp = x
    return out


# ── bid/ask: the collector's b-records
AWK = r'''BEGIN{FS="\t"; t=0; n=split(S,a,","); for(i=1;i<=n;i++) w[a[i]]=1}
NR==1{base=$2 ""; print "#BASE\t" base; b0=$2+0}
NR>1{t+=$2; if (E > 0 && (b0 + t) / 1e6 > E) exit}
$1=="b" && ($5 in w){print t "\t" $3 "\t" $4 "\t" $5 "\t" $7 "\t" $8 "\t" $9 "\t" $10}'''


def collector_rows(day, items):
    """Сутки коллектора → {(монета, lo): {'rows': [(T_мс, bid, bsz, ask, asz)] в окне, 'before': последнее состояние до окна}}; нет каталога суток — None.
    Потоком: у BTC / ETH десятки миллионов b-записей в сутки — в памяти только окна."""
    dd = os.path.join(COLL, day)
    if not os.path.isdir(dd): return None
    by = {}
    for s, lo, hi in items: by.setdefault(s, []).append((lo, hi))
    E = str(max(hi for v in by.values() for _, hi in v) + 600_000)

    def one(f):      # one shard: stream zstd | awk (early exit at the end of the last window), only the windows are kept in memory
        part = {(s, lo): {'rows': [], 'before': None} for s, lo, hi in items}
        pr = subprocess.Popen('zstd -dc --long=27 "$F" | LC_ALL=C awk -v S="$S" -v E="$E" "$A"', shell=True, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True,
                              bufsize=1 << 20, env={**os.environ, 'F': f, 'S': ','.join(sorted(by)), 'E': E, 'A': AWK})
        base = None
        for line in pr.stdout:
            c = line.split('	')
            if c[0] == '#BASE': base = int(c[1]); continue
            if base is None or len(c) < 8: continue
            T = (base + int(c[0])) // 1_000_000 - int(c[1] or 0) - int(c[2] or 0)
            for lo, hi in by[c[3]]:
                if T > hi: continue
                x = part[(c[3], lo)]
                r = (T, float(c[4]), float(c[5]), float(c[6]), float(c[7]))
                if T < lo:
                    if x['before'] is None or T >= x['before'][0]: x['before'] = r
                else: x['rows'].append(r)
        pr.wait()
        return part

    from concurrent.futures import ThreadPoolExecutor
    st = {(s, lo): {'rows': [], 'before': None} for s, lo, hi in items}
    with ThreadPoolExecutor(int(os.environ.get('TK753_JOBS', '4'))) as ex:
        for part in ex.map(one, sorted(glob.glob(os.path.join(dd, 'book*.tsv.zst')))):
            for k, x in part.items():
                st[k]['rows'] += x['rows']
                if x['before'] is not None and (st[k]['before'] is None or x['before'][0] >= st[k]['before'][0]): st[k]['before'] = x['before']
    return st


def book_rows(items):
    """items: [(sym, lo, hi)] → {(sym, lo): строки}; подряд идущие равные состояния сняты, первая строка — состояние на `lo` (последнее до него)."""
    acc = {(s, lo): {'rows': [], 'before': None} for s, lo, _ in items}
    for d in sorted({d for _, lo, hi in items for d in (day_of(lo), day_of(hi))}):
        got = collector_rows(d, [(s, lo, hi) for s, lo, hi in items if d in (day_of(lo), day_of(hi))])
        if got is None: continue
        for k, x in got.items():
            acc[k]['rows'] += x['rows']
            if x['before'] is not None and (acc[k]['before'] is None or x['before'][0] >= acc[k]['before'][0]): acc[k]['before'] = x['before']
    out = {}
    for (s, lo), x in acc.items():
        keep, prev = [], None
        if x['before'] is not None: keep.append((lo,) + x['before'][1:]); prev = x['before'][1:]
        for r in sorted(x['rows'], key=lambda r: r[0]):
            if r[1:] == prev: continue
            keep.append(r); prev = r[1:]
        out[(s, lo)] = keep
    return out


def file_win(path):
    """(lo, hi) готового файла окна по его голове (поля lo, hi — в первых 400 байтах), None — не прочитать."""
    import re
    head = open(path, 'rb').read(400).decode('utf-8', 'replace')
    m_lo, m_hi = re.search(r'"lo":(\d+)', head), re.search(r'"hi":(\d+)', head)
    return (int(m_lo.group(1)), int(m_hi.group(1))) if m_lo and m_hi else None


def need(t, path, force):
    """Окно сделки к сборке или None. Файл назван по монете и входу; у той же сделки в другом прогоне выход бывает позже (TK-780: ок
    прогона кончалось раньше выхода — в конце сделки не было тиков): не покрывает [lo, hi] — пересборка на объединение окон.
    TK-862: файл из живого коллектора (`live`: сутки ещё не в архиве) пересобирается, когда сутки пришли в склад / zip (точное время биржи)."""
    if force or not os.path.exists(path): return t
    w = file_win(path)
    if w is None: return t
    head = open(path, 'rb').read(200).decode('utf-8', 'replace')
    if '"live":1' in head and all(archive_has(t['sym'], d) for d in {day_of(t['lo']), day_of(t['hi'])}): return t
    if w[0] <= t['lo'] and w[1] >= t['hi']: return None
    if '"live":1' in head and w[0] <= t['lo'] and t['hi'] > time.time() * 1000 - 60_000: return None      # a running window is capped at «now» and rebuilt once, when it is complete
    return dict(t, lo=min(t['lo'], w[0]), hi=max(t['hi'], w[1]))


def build(wpath, bdir, force):
    W = json.load(open(wpath, encoding='utf-8'))['trades']
    os.makedirs(bdir, exist_ok=True)
    fn = lambda t: os.path.join(bdir, '%s-%d.json' % (t['sym'], t['entry_ms']))
    todo = [x for x in (need(t, fn(t), force) for t in W) if x is not None]
    now_ms = int(time.time() * 1000)
    collector_ticks(sorted({(t['sym'], d) for t in todo for d in {day_of(t['lo']), day_of(t['hi'])} if not archive_has(t['sym'], d)}))
    bk = book_rows([(t['sym'], t['lo'], t['hi']) for t in todo]) if todo and not os.environ.get('TK753_NOBK') else {}      # TK753_NOBK=1 — ticks only (a quick check)
    tot = {'trades': len(W), 'todo': len(todo), 'built': 0, 'with_book': 0, 'ticks': 0, 'miss_days': 0, 'live': 0, 'empty': 0}
    for t in todo:
        lo = t['lo']
        tt, p, q, s, qd, miss, flags, live = ticks_window(t['sym'], lo, t['hi'])
        rows = bk.get((t['sym'], lo)) or []
        hi = min(t['hi'], now_ms - 60_000) if live and t['hi'] > now_ms - 60_000 else t['hi']      # a window still running: the file covers up to now, rebuilt next time
        doc = {'v': 2, **({'live': 1} if live else {}), 'sym': t['sym'], 'id': t['id'], 'entry_ms': t['entry_ms'], 'signal_ms': t['signal_ms'], 'exit_ms': t['last_ms'], 'lo': lo, 'hi': hi,
               'src_tr': 'Binance USD-M aggTrades — ' + ('склад тиков движка / архив zip' + (' + живой коллектор (сутки ещё не в архиве)' if live else '')), 'miss_tr': miss, 'flags': flags, 'tr': pack_ticks(tt, p, q, s, qd, lo)}
        if rows:
            doc['src_bk'] = 'Binance USD-M bookTicker — живой коллектор'
            doc['bk'] = {'t': [r[0] - lo for r in rows], 'b': [r[1] for r in rows], 'bs': [r[2] for r in rows], 'a': [r[3] for r in rows], 'as': [r[4] for r in rows]}
        else: doc['bk'] = None
        tmp = fn(t) + '.tmp%d' % os.getpid()      # atomic: the page never reads a half-written file (two timers write here)
        json.dump(doc, open(tmp, 'w'), separators=(',', ':'), ensure_ascii=False)
        os.replace(tmp, fn(t))
        tot['built'] += 1; tot['with_book'] += bool(rows); tot['ticks'] += len(tt); tot['miss_days'] += len(miss); tot['live'] += bool(live); tot['empty'] += (len(tt) == 0)
    tot['bad_rows'] = len(BAD_ROWS)
    for sym, d, line in BAD_ROWS[:5]: print('плохая строка zip %s %s: %s' % (sym, d, line[:120]), flush=True)
    print('build:', json.dumps(tot), flush=True)


if __name__ == '__main__':
    a = sys.argv[1:]
    if a and a[0] == 'plan': plan(a[1], a[2], a[3])
    elif a and a[0] == 'build': build(a[1], a[2], '--force' in a)
    else: print(__doc__)
