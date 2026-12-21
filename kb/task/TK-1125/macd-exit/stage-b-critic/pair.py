# one-off critic count (not pipeline code): pair every cell's lots with the OFF row's lots of the same pass
import sys, collections
f = sys.argv[1]; out = sys.argv[2]
def rows():
    with open(f) as fh:
        h = fh.readline().rstrip('\n').split('\t'); ix = {n:i for i,n in enumerate(h)}
        c = [ix[n] for n in ('cell','job','coin','sd','rung','t_in_ms','t_out_ms','how','net_usd','mae_bps','mfe_bps','net_bps')]
        for line in fh:
            p = line.rstrip('\n').split('\t')
            yield [p[i] for i in c]
off = {}
for cell,job,coin,sd,rung,ti,to,how,usd,mae,mfe,bps in rows():
    if cell != '0': continue
    k = (coin,sd,rung,ti)
    if k in off: off[k] = None; continue
    off[k] = (float(usd), how, (int(to)-int(ti))/1000.0, float(mae), job, float(mfe))
dup = sum(1 for v in off.values() if v is None)
off = {k:v for k,v in off.items() if v is not None}
def hb(h):
    for i,b in enumerate((10,60,600,3600,21600)):
        if h < b: return i
    return 5
def mb(m):
    for i,b in enumerate((-1000,-500,-200,-100,-50)):
        if m < b: return i
    return 5
A = collections.defaultdict(lambda: collections.defaultdict(float))
H = collections.defaultdict(list)
for cell,job,coin,sd,rung,ti,to,how,usd,mae,mfe,bps in rows():
    a = A[cell]; usd = float(usd); a['n_all'] += 1; a['net_all'] += usd; a['how_'+how] += 1; a['howusd_'+how] += usd
    o = off.get((coin,sd,rung,ti))
    if o is None: a['n_new'] += 1; a['net_new'] += usd; continue
    ou, ohow, oh, omae, ojob, omfe = o
    h = (int(to)-int(ti))/1000.0
    H[cell].append(h)
    a['n_c'] += 1; a['c_cell'] += usd; a['c_off'] += ou
    a['prot'] += usd if usd < 0 else ou
    a['ptake'] += usd if usd > 0 else ou
    a['best'] += max(usd, ou)
    a['win_n'] += 1 if usd > ou else 0
    for tag in ('oh%d' % hb(oh), 'ow' + ohow, 'om%d' % mb(omae), 'sd' + sd, 'mo' + ojob, 'ol' + ('neg' if ou < 0 else 'pos')):
        a[tag+'_n'] += 1; a[tag+'_cell'] += usd; a[tag+'_off'] += ou
    a['coin|'+coin+'_cell'] += usd; a['coin|'+coin+'_off'] += ou; a['coin|'+coin+'_n'] += 1
keys = sorted({k for a in A.values() for k in a if not k.startswith('coin|')})
with open(out, 'w') as o:
    o.write('cell\thold_mean\thold_med\thold_p90\tcoins\tcoins_cell_gt_off\tcoins20\tcoins20_gt\t' + '\t'.join(keys) + '\n')
    for cell in sorted(A, key=int):
        a = A[cell]; h = sorted(H[cell]) or [0]
        cn = [k[5:-5] for k in a if k.startswith('coin|') and k.endswith('_cell')]
        gt = sum(1 for c in cn if a['coin|'+c+'_cell'] > a['coin|'+c+'_off'])
        c20 = [c for c in cn if a['coin|'+c+'_n'] >= 20]
        gt20 = sum(1 for c in c20 if a['coin|'+c+'_cell'] > a['coin|'+c+'_off'])
        o.write('%s\t%.2f\t%.2f\t%.2f\t%d\t%d\t%d\t%d\t' % (cell, sum(h)/len(h), h[len(h)//2], h[int(len(h)*0.9)], len(cn), gt, len(c20), gt20) + '\t'.join('%.2f' % a.get(k,0) for k in keys) + '\n')
print('off lots', len(off), 'dup keys', dup, 'cells', len(A))
