"""Puts the columns s1, s28, s508 of my own walk of the stopped lots beside the stored walk, after checking that s4 and s108 of both are equal. usage: joinwalk.py stored mine out"""
# Glue: joins two text tables of finished lots by their key; the check on the shared columns is the gate, no number is computed
import sys
stored, mine, out = sys.argv[1:4]
KEY = ['cell', 'phase', 'coin', 'sd', 't_in_ms']
ADD = [f's{n}_{c}' for n in (1, 28, 508) for c in ('t_ms', 'model_bps', 'real_bps')]
SAME = [f's{n}_{c}' for n in (4, 108) for c in ('t_ms', 'model_bps', 'real_bps')]


def rows(p):
    f = open(p)
    h = f.readline().rstrip('\n').split('\t')
    return h, (x.rstrip('\n').split('\t') for x in f)


h, it = rows(mine)
at = {c: i for i, c in enumerate(h)}
print('mine columns', len(h), [c for c in ADD + SAME if c not in at])
got = {tuple(r[at[c]] for c in KEY): r for r in it}
h2, it2 = rows(stored)
a2 = {c: i for i, c in enumerate(h2)}
n = stopped = joined = differ = 0
w = open(out, 'w', newline='\n')
new = [c for c in ADD if c not in a2]
w.write('\t'.join(h2 + new) + '\n')
for r in it2:
    n += 1
    m = got.get(tuple(r[a2[c]] for c in KEY))
    if r[a2['how']] == '4' and r[a2['cell']] in ('3404', '7101'):
        stopped += 1
        if m:
            joined += 1
            differ += any(m[at[c]] != r[a2[c]] for c in SAME)
    w.write('\t'.join(r + [m[at[c]] if m else '' for c in new]) + '\n')
print(f'rows {n}, stopped of the two cells {stopped}, joined {joined}, of them with another s4 or s108 {differ}')
