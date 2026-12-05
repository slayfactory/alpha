"""TK-888: are the stops wicks? For every K0 stop (unique): seconds above the trigger before the first tick back below it, and whether price returned below the lot-1 entry within 30 / 60 min (the trade would have been in profit)."""
import csv, sys, datetime as dt, collections
sys.path.insert(0,'/data/tk888/code')
from tape import *
import numpy as np
W=[('m01','2025-12-12'),('m02','2026-01-12'),('m03','2026-02-09'),('m04','2026-03-12'),('m05','2026-04-11'),('m06','2026-05-12'),('wa','2026-06-17'),('wb','2026-07-25'),('wc','2026-09-01'),('n1','2026-10-25')]
line={(r['sym'],r['day']) for r in csv.DictReader(open('/data/tk888/line.csv'))}
seen=set(); out=[]
for w,d0 in W:
    t0=int(dt.datetime.fromisoformat(d0).replace(tzinfo=dt.timezone.utc).timestamp()*1000)
    base=f'/data/tk861/b25/hist/{w}/b25'
    tr=[r for r in csv.DictReader(open(f'{base}/short-trades.csv')) if r['kind']=='stop']
    od=collections.defaultdict(list)
    for r in csv.DictReader(open(f'{base}/short-orders.csv')): od[(r['sym'],int(r['sig_ms']))].append(r)
    for x in tr:
        key=(x['sym'],t0+int(x['entry_ms']))
        if key in seen: continue
        seen.add(key)
        o=od[(x['sym'],int(x['sig_ms']))]
        e1=[r for r in o if r['role']=='e1' and r['event']=='fill'][0]
        stp=[r for r in o if r['role']=='stop' and r['event']=='place' and r['lot']=='0'][0]
        sf=[r for r in o if r['role']=='stop' and r['event']=='fill' and r['lot']=='0'][0]
        trig=t0+int(sf['aux_ms']); fill=t0+int(sf['ms']); sp=int(stp['px_e8'])/1e8; ep=int(e1['px_e8'])/1e8
        tt=load_range(x['sym'],trig,trig+3600*1000)
        if tt is None: continue
        t,p,q,s=tt
        below=np.where(p<sp)[0]; 
        dur=(t[below[0]]-trig)/1000 if len(below) else 3600
        be=np.where(p<=ep)[0]; back=(t[be[0]]-trig)/1000 if len(be) else None
        lots=len([r for r in o if r['role']=='stop' and r['event']=='fill'])
        day=dt.datetime.fromtimestamp((t0+int(x['entry_ms']))/1000,dt.timezone.utc).strftime('%Y-%m-%d')
        out.append((x['sym'],day,lots,float(x['net'])*5,dur,back,(x['sym'],day) in line))
print('sym day lots net secs_above_trigger back_below_entry_s in_line')
for r in sorted(out,key=lambda z:z[4]): print(r[0],r[1],r[2],f'{r[3]:.1f}',f'{r[4]:.1f}',None if r[5] is None else f'{r[5]:.0f}',r[6])
n=len(out)
for lim in (0.1,1,10,60):
    a=[r for r in out if r[4]<lim]; print(f'stops with price back below trigger within {lim}s: {len(a)} of {n}; in line {sum(r[6] for r in a)}; $ {sum(r[3] for r in a):.1f}')
for lim in (600,1800,3600):
    a=[r for r in out if r[5] is not None and r[5]<=lim]; print(f'stops where price returned below entry within {lim/60:.0f} min: {len(a)} of {n}; in line {sum(r[6] for r in a)}; $ {sum(r[3] for r in a):.1f}')
