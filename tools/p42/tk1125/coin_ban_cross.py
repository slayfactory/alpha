#!/usr/bin/env python3
"""TK-1125 liquidity ban (В-352): an independent recount of the ban table, glue only (the table is `alpha-wickentry retune coin-ban`).
For every coin-hour row of `ban.tsv` it recomputes, with numpy from the minute store, the medians (every lookback column, the hour before, the UTC day before), the days held among the 7 before, and the flag of every rule
(a block = an hour or a UTC day; the median minute of the lookback strictly before the block start; unknown window = banned; the wake lifts it when the block before alone is at or above it), and compares each number to the table.
The decode of the store is the critic's `read_m42` (`/data/tk1125/liq-coin-ban/code/coin_ban.py`, quote volume only), the rule text is read from the table's `#rules` line.
Also, for the daily rules with a 7-day lookback (P / S1 / S2 of the critic), the critic's own way of counting a day with fewer than 7 days in the store (he pools the days that exist; the table bans an unknown window): counted apart.
Usage: coin_ban_cross.py M42_DIR BAN_TSV OUT_DIR   (run with `python -I` in a venv that has numpy and zstandard). Writes OUT_DIR/summary.txt and OUT_DIR/mismatch.tsv."""
import os
import struct
import sys

import numpy as np
import zstandard

M42, BAN, OUT = sys.argv[1], sys.argv[2], sys.argv[3]
os.makedirs(OUT, exist_ok=True)
dctx = zstandard.ZstdDecompressor()
NAN = float('nan')


def read_q(path, d0, d1):
    """{abs_day: per-minute quote volume in $ (1440)} for d0 <= day <= d1 (the critic's read_m42, quote volume only)"""
    b = open(path, 'rb').read()
    assert b[:4] == b'M42\x01', path
    nd, _nf = struct.unpack_from('<II', b, 4)
    out = {}
    for k in range(nd):
        d, off, ln = struct.unpack_from('<iII', b, 12 + 12 * k)
        if d < d0 or d > d1:
            continue
        raw = np.frombuffer(dctx.decompress(b[off:off + ln], max_output_size=57600), dtype=np.uint8).reshape(5, 8, 1440)
        u = np.zeros(1440, dtype=np.uint64)
        for byte in range(8):
            u |= raw[4, byte, :].astype(np.uint64) << np.uint64(8 * byte)
        v = (u >> np.uint64(1)).astype(np.int64) ^ -((u & np.uint64(1)).astype(np.int64))
        out[d] = np.cumsum(v) / 1e5
    return out


def lookback_min(s):
    n, u = int(s[:-1]), s[-1]
    return n * {'m': 1, 'h': 60, 'd': 1440}[u]


def parse_rule(spec):
    name, rest = spec.split('=')
    f = rest.split(':')
    return dict(name=name, cad=f[0], lb=lookback_min(f[1]), bar=float(f[2]), wake=float(f[3]) if len(f) > 3 else 0.0)


def med(q, end, ln):
    if ln == 0 or end < ln or end > len(q):
        return NAN
    w = q[end - ln:end]
    if np.isnan(w).any():
        return NAN
    return float(np.median(w))


def decide(m, prev, r):
    if m != m:
        return 1
    if m >= r['bar']:
        return 0
    if r['wake'] > 0 and prev == prev and prev >= r['wake']:
        return 0
    return 1


def same(a, b):
    return (a != a and b != b) or abs(a - b) <= 1e-9 * max(1.0, abs(a), abs(b))


lines = open(BAN).read().split('\n')
assert lines[0].startswith('#rules\t'), 'the first line must be the rules'
rules = [parse_rule(s) for s in lines[0].split('\t')[1:]]
head = lines[1].split('\t')
col = {n: i for i, n in enumerate(head)}
lbs = sorted({r['lb'] for r in rules})
for l in lbs:
    assert f'med_{l}' in col, f'no column med_{l}'
rows = {}
for ln in lines[2:]:
    if ln:
        f = ln.split('\t')
        rows.setdefault(f[0], []).append(f)

n_rows = n_bad = n_short = n_short_free = 0
bad = []
kinds = {}


def note(coin, hour, kind, rust, py):
    global n_bad
    n_bad += 1
    kinds[kind] = kinds.get(kind, 0) + 1
    bad.append((coin, hour, kind, rust, py))


for coin, rs in sorted(rows.items()):
    h_first, h_last = int(rs[0][col['hour']]), int(rs[-1][col['hour']])
    d_first, d_last = h_first // 24, h_last // 24
    q_day0 = d_first - (max(r['lb'] for r in rules) + 1439) // 1440
    days = read_q(os.path.join(M42, coin + '.m42'), q_day0, d_last)
    q = np.full((d_last - q_day0 + 1) * 1440, NAN)
    for d, a in days.items():
        q[(d - q_day0) * 1440:(d - q_day0 + 1) * 1440] = a
    for f in rs:
        h = int(f[col['hour']])
        n_rows += 1
        m0 = (h - q_day0 * 24) * 60
        dstart = (h // 24 - q_day0) * 1440
        dd = h // 24
        have = sum(1 for x in range(dd - 7, dd) if x in days)
        if have != int(f[col['have']]):
            note(coin, h, 'have', f[col['have']], have)
        meds = {l: med(q, m0, l) for l in lbs}
        for l in lbs:
            if not same(float(f[col[f'med_{l}']]), meds[l]):
                note(coin, h, f'med_{l}', f[col[f'med_{l}']], meds[l])
        ph, pd = med(q, m0, 60), med(q, dstart, 1440)
        if not same(float(f[col['prev_hour']]), ph):
            note(coin, h, 'prev_hour', f[col['prev_hour']], ph)
        if not same(float(f[col['prev_day']]), pd):
            note(coin, h, 'prev_day', f[col['prev_day']], pd)
        for r in rules:
            if r['cad'] == 'h':
                m, prev = meds[r['lb']], ph
            else:
                m, prev = med(q, dstart, r['lb']), pd
            want = decide(m, prev, r)
            if int(f[col[r['name']]]) != want:
                note(coin, h, 'flag_' + r['name'], f[col[r['name']]], want)
        # the critic's way for a day with fewer than 7 prior days: pool what exists (first hour of the day, the daily 7-day rules)
        if h % 24 == 0 and have < 7:
            n_short += 1
            prior = [days[x] for x in range(dd - 7, dd) if x in days]
            if prior and float(np.median(np.concatenate(prior))) >= 2000:
                n_short_free += 1

with open(os.path.join(OUT, 'mismatch.tsv'), 'w') as w:
    w.write('coin\thour\tkind\trust\tpython\n')
    for b in bad:
        w.write('\t'.join(str(x) for x in b) + '\n')
msg = (f'rules {len(rules)}, coins {len(rows)}, coin-hours {n_rows}; compared: have, {len(lbs)} medians, prev_hour, prev_day and {len(rules)} flags per row; '
       f'mismatches {n_bad}' + (' (' + ', '.join(f'{k} {v}' for k, v in sorted(kinds.items())) + ')' if kinds else '') + '; '
       f'coin-days with fewer than 7 prior days in the store (the table bans them; the critic pools what exists): {n_short}, of which his pooled median would be 2 000 $ or more: {n_short_free}\n')
open(os.path.join(OUT, 'summary.txt'), 'w').write(msg)
print(msg, end='')
