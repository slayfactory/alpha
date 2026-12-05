"""TK-888: MAE screen of the line's 2-lot trades (lot 2 filled): how many non-stop trades went against by >= X % of the full position before exiting? (mae in engine $, full 2-lot notional 500 engine $ -> % = mae / 500 *100)"""
import pickle, sys
sys.path.insert(0,'/data/tk888/code')
from lib888 import *
import numpy as np
rows=load(); ls=pickle.load(open('/data/tk888/lotstate.pkl','rb'))
for r in rows: r['state']=ls.get((r['w'],r['sym'],r['sig']),'na')
two=[r for r in rows if r['state'].startswith(('both','lot2'))]
one=[r for r in rows if r['state']=='lot1 only']
for name,xs,notional in (('2-lot',two,500.0),('lot1-only',one,250.0)):
    print(name,len(xs),'mae % of its notional: ')
    mae=np.array([float(r['mae'])/notional*100 if r['mae']!='' else np.nan for r in xs])
    ok=~np.isnan(mae); print('  with mae',ok.sum())
    for X in (0.5,1.0,1.25,1.5,1.75,2.0,2.25):
        hit=[r for r,m in zip(xs,mae) if m==m and m<=-X]
        ns=[r for r in hit if r['kind']!='stop']; st=[r for r in hit if r['kind']=='stop']
        print(f"  MAE <= -{X:4.2f}%: {len(hit):3d} trades | non-stop {len(ns):3d} Σ their final P&L {sum(r['pnl'] for r in ns):+8.1f} (win {sum(r['pnl']>0 for r in ns)}) | stops {len(st)} Σ {sum(r['pnl'] for r in st):+.1f}")
# 2-lot stops mae
print([(r['sym'],r['day'],r['mae'],round(r['pnl'],1)) for r in two if r['kind']=='stop'])
print('example 2-lot non-stop worst mae:',sorted([(float(r['mae'])/500*100,r['sym'],r['day'],round(r['pnl'],1),r['kind']) for r in two if r['kind']!='stop' and r['mae']!=''])[:8])
