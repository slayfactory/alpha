"""TK-888: tick-level screen of «stop both lots at X % of their own entries once lot 2 is filled» on the line's 177 two-lot trades.
For each two-lot trade: ticks from the lot-2 fill to the exit; first tick >= lot_entry x (1 + X) for either lot; P&L if stopped there (-X % x lot notionals x 5 + fees) vs the actual line P&L."""
import csv, sys, pickle, datetime as dt, collections
sys.path.insert(0,'/data/tk888/code')
from tape import *
from lib888 import *
import numpy as np
rows=load(); ls=pickle.load(open('/data/tk888/lotstate.pkl','rb'))
W={'m01':'2025-12-12','m02':'2026-01-12','m03':'2026-02-09','m04':'2026-03-12','m05':'2026-04-11','m06':'2026-05-12','wa':'2026-06-17','wb':'2026-07-25','wc':'2026-09-01','n1':'2026-10-25'}
orders={}
for w,d0 in W.items():
    base=f'/data/tk861/b25/hist/{w}/b25'
    for r in csv.DictReader(open(f'{base}/short-orders.csv')):
        if r['role'] in ('e1','e2') and r['event']=='fill': orders[(w,r['sym'],int(r['sig_ms']),r['role'])]=(int(r['ms']),int(r['px_e8'])/1e8)
res=[]
for r in rows:
    st=ls.get((r['w'],r['sym'],r['sig']))
    if st is None or not st.startswith(('both','lot2')): continue
    t0=int(dt.datetime.fromisoformat(W[r['w']]).replace(tzinfo=dt.timezone.utc).timestamp()*1000)
    e1=orders[(r['w'],r['sym'],r['sig'],'e1')]; e2=orders[(r['w'],r['sym'],r['sig'],'e2')]
    ta=t0+e2[0]; tb=r['ext']
    tt=load_range(r['sym'],ta,tb)
    if tt is None: continue
    t,p,q,s=tt
    fac=float(r['size'])
    out={}
    for X in (1.0,1.25,1.5,1.75,2.0,2.25):
        lim=min(e1[1],e2[1])*(1+X/100)   # first tick above the lower of the two stop prices (the tighter lot stop), then both exit
        k=np.where(p>=lim)[0]
        out[X]=(t[k[0]] if len(k) else None)
    res.append((r,e1,e2,out,fac))
print('two-lot trades screened',len(res))
print('X% | non-stop trades that breach X% (after lot 2 fill, before exit) n, Σ their actual P&L | stops (all breach) | est. P&L of a stop-both-lots-at-X policy on breached trades (-X%*2500*fac - fees) | net change vs actual')
for X in (1.0,1.25,1.5,1.75,2.0,2.25):
    br=[x for x in res if x[3][X] is not None]
    ns=[x for x in br if x[0]['kind']!='stop']; stp=[x for x in br if x[0]['kind']=='stop']
    new=sum(-(X/100)*2500*x[4]-3.2*x[4] for x in br)  # fees ~1.6 per lot round trip x2
    act=sum(x[0]['pnl'] for x in br)
    print(f"{X:4.2f} | non-stop {len(ns):3d} Σ actual {sum(x[0]['pnl'] for x in ns):+8.1f} | stops {len(stp)} Σ {sum(x[0]['pnl'] for x in stp):+7.1f} | est new {new:+8.1f} | change {new-act:+8.1f}")
print('non-stop breaching 1.5%:',[(x[0]['sym'],x[0]['day'],x[0]['kind'],round(x[0]['pnl'],1)) for x in res if x[3][1.5] is not None and x[0]['kind']!='stop'])
print('non-stop breaching 1.0%:',[(x[0]['sym'],x[0]['day'],x[0]['kind'],round(x[0]['pnl'],1)) for x in res if x[3][1.0] is not None and x[0]['kind']!='stop'])
