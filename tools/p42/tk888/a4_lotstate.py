"""TK-888: line trades by lot state (lot 1 only / both lots at once / lot 2 later): stop rate, mean; join of /data/tk861/b25 lots+orders (K0, byte-equal c0) to the line rows by (window, sym, sig_ms)."""
import csv, collections, sys
sys.path.insert(0,'/data/tk888/code')
from lib888 import *
import numpy as np
rows=load()
W=['m01','m02','m03','m04','m05','m06','wa','wb','wc','n1']
info={}
for w in W:
    base=f'/data/tk861/b25/hist/{w}/b25'
    tr={(r['sym'],int(r['sig_ms'])):r for r in csv.DictReader(open(f'{base}/short-trades.csv'))}
    lots={(r['sym'],int(r['sig_ms'])):r for r in csv.DictReader(open(f'{base}/short-lots.csv'))}
    for k,l in lots.items():
        info[(w,)+k]=l
    e2={}
    for r in csv.DictReader(open(f'{base}/short-orders.csv')):
        if r['role']=='e2' and r['event']=='fill': e2[(w,r['sym'],int(r['sig_ms']))]=int(r['ms'])
    for k,v in e2.items(): info[k]=dict(info.get(k,{}),e2ms=v)
    for k,r in tr.items():
        info.setdefault((w,)+k,{})['entry_ms']=int(r['entry_ms'])
for r in rows:
    i=info.get((r['w'],r['sym'],r['sig']))
    if i is None: r['state']='fwd/na'; continue
    l2=i.get('lot2')=='1'
    if not l2: r['state']='lot1 only'
    else:
        d=(i['e2ms']-i['entry_ms'])/1000 if 'e2ms' in i else -1
        r['state']='both at once (<2 s)' if d<2 else 'lot2 later (>=2 s)'
        r['d2']=d
print('state | n | stops | stop rate | Σ line $ | mean $ | stops $ | mean non-stop | trail n')
for s in ['lot1 only','both at once (<2 s)','lot2 later (>=2 s)','fwd/na']:
    x=[r for r in rows if r['state']==s]
    if not x: continue
    st=[r for r in x if r['kind']=='stop']; ns=[r for r in x if r['kind']!='stop']
    print(f"{s:22s} {len(x):4d} {len(st):3d} {len(st)/len(x)*100:5.1f}% {sum(r['pnl'] for r in x):+9.1f} {np.mean([r['pnl'] for r in x]):+7.2f} {sum(r['pnl'] for r in st):+8.1f} {np.mean([r['pnl'] for r in ns]):+7.2f} {sum(r['kind']=='trail' for r in x)}")
for h in ('A1','A2'):
    print(h)
    for s in ['lot1 only','both at once (<2 s)','lot2 later (>=2 s)']:
        x=[r for r in half(rows,h) if r['state']==s]
        st=[r for r in x if r['kind']=='stop']
        print(f"  {s:22s} n {len(x)} stops {len(st)} Σ {sum(r['pnl'] for r in x):+.1f} stops$ {sum(r['pnl'] for r in st):+.1f}")
import pickle; pickle.dump({(r['w'],r['sym'],r['sig']):r.get('state') for r in rows},open('/data/tk888/lotstate.pkl','wb'))
print([ (r['sym'],r['day'],r['state'],round(r.get('d2',-1),0),round(r['pnl'],1)) for r in rows if r['kind']=='stop' and r['state'].startswith(('both','lot2'))])
