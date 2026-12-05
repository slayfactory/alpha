import sys; sys.path.insert(0,'/data/tk888/code')
from lib888 import *
import copy
rows=load()
base=stats(rows); print('LINE',fmt(base))
def mod(f):
    out=[]
    for r in rows:
        r2=dict(r); f(r2); out.append(r2)
    return out
def siren(r2,new):
    if r2['sym']=='SIRENUSDT' and r2['day']=='2026-02-27': r2['pnl']=new
def beat(r2,new):
    if r2['sym']=='BEATUSDT' and r2['kind']=='stop': r2['pnl']=new
cfs={'SIREN no slip (-62.5-1.6)':lambda r:siren(r,-64.1),'SIREN 1-lot stop (-32.4)':lambda r:siren(r,-32.4),'SIREN skipped':lambda r:siren(r,0.0),
     'BEAT x1 (-32.1)':lambda r:beat(r,-32.05),'BEAT skipped':lambda r:beat(r,0.0),
     'SIREN no slip + BEAT x1':lambda r:(siren(r,-64.1),beat(r,-32.05)),'SIREN 1-lot + BEAT x1':lambda r:(siren(r,-32.4),beat(r,-32.05))}
for k,f in cfs.items():
    s=stats(mod(f)); print(f'{k:28s}',fmt(s))
