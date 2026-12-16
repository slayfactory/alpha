# paired medians of tail_proof.sh time result files: python med.py <results-time.tsv>...   (m = master binary, b = branch binary; a pair = the same round)
import csv, statistics as st, sys
rows = []
for f in sys.argv[1:]:
    for r in csv.DictReader(open(f), delimiter='\t'):
        if r['run'] == 'w': continue
        rows.append((f, r['window'], r['run'][0], int(r['run'][2:]), float(r['wall_s']), float(r['phase1_s']), float(r['phase2_s'])))
for w in dict.fromkeys(r[1] for r in rows):
    sel = [r for r in rows if r[1] == w]
    m = {(r[0], r[3]): r for r in sel if r[2] == 'm'}; b = {(r[0], r[3]): r for r in sel if r[2] == 'b'}
    ks = sorted(set(m) & set(b)); med = st.median
    dw = [b[k][4] - m[k][4] for k in ks]; d2 = [b[k][6] - m[k][6] for k in ks]
    print('%s n=%d wall m %.2f b %.2f (median of pair d %+.2f, b faster %d/%d) | phase1 m %.2f b %.2f | phase2 m %.2f b %.2f (median of pair d %+.2f)' % (
        w, len(ks), med(m[k][4] for k in ks), med(b[k][4] for k in ks), med(dw), sum(1 for x in dw if x < 0), len(ks),
        med(m[k][5] for k in ks), med(b[k][5] for k in ks), med(m[k][6] for k in ks), med(b[k][6] for k in ks), med(d2)))
# the table stage = "built in X s" + "written in Y s" of the engine's own log line (column 7), paired the same way
import re
print('table stage (built + written):')
rows2 = []
for f in sys.argv[1:]:
    for r in csv.DictReader(open(f), delimiter='\t'):
        if r['run'] == 'w': continue
        mm = re.search(r'built in ([0-9.]+) s.*written in ([0-9.]+) s', r['log_line'])
        if mm: rows2.append((f, r['window'], r['run'][0], int(r['run'][2:]), float(mm.group(1)), float(mm.group(2))))
for w in dict.fromkeys(r[1] for r in rows2):
    sel = [r for r in rows2 if r[1] == w]
    m = {(r[0], r[3]): r for r in sel if r[2] == 'm'}; b = {(r[0], r[3]): r for r in sel if r[2] == 'b'}
    ks = sorted(set(m) & set(b)); med = st.median
    ds = [(b[k][4] + b[k][5]) - (m[k][4] + m[k][5]) for k in ks]
    print('%s n=%d  m built %.2f written %.2f = %.2f | b built %.2f written %.2f = %.2f | median of pair d %+.2f, b faster %d/%d' % (
        w, len(ks), med(m[k][4] for k in ks), med(m[k][5] for k in ks), med(m[k][4] + m[k][5] for k in ks),
        med(b[k][4] for k in ks), med(b[k][5] for k in ks), med(b[k][4] + b[k][5] for k in ks), med(ds), sum(1 for x in ds if x < 0), len(ks)))
