import sys; sys.path.insert(0,'/data/tk888/code')
from tape import *
import numpy as np
T0=1768176000000
trig=T0+3976125241; fill=T0+3976125245
t,p,q,s=load_range('SIRENUSDT', trig-2000, trig+60000)
stop_px=0.3306422  # lot1 stop 33064218e-8
k=np.where(p>=0.33043720)[0]
print('first tick >= lot2 stop 0.3304372:', utc(t[k[0]]), p[k[0]])
k1=np.where(p>=0.33064218)[0]
print('first tick >= lot1 stop 0.33064218:', utc(t[k1[0]]), p[k1[0]])
# ticks by ms from 45.236 to 45.260
a=T0+3976125236; b=T0+3976125262
idx=np.where((t>=a)&(t<=b))[0]
print('ticks in 45.236-45.262:',len(idx))
import collections
byms=collections.OrderedDict()
for i in idx:
    byms.setdefault(t[i],[]).append(i)
for ms,ii in byms.items():
    ps=p[ii]; qs=q[ii]
    print(utc(ms), 'n',len(ii),'px',f'{ps[0]:.5f}->{ps[-1]:.5f} max {ps.max():.5f}','usd',f'{(ps*qs).sum():.0f}','vwap',f'{(ps*qs).sum()/qs.sum():.5f}', 'sells' if s[ii].any() else 'buys only')
# VWAP of ticks from trig to fill and trig..trig+10ms
for dt_ in (0,4,10,50,1000):
    k=np.where((t>=trig)&(t<=trig+dt_))[0]
    print('vwap trig..+',dt_,'ms', (p[k]*q[k]).sum()/q[k].sum(), 'n',len(k),'max',p[k].max(),'last',p[k][-1])
# what price at/after fill ms
k=np.where(t>=fill)[0][:3]; print('first ticks >= fill ms', [(utc(t[i]),p[i]) for i in k])
# price path after: max high, time back below 0.3290/0.3270
for lvl in (0.3306,0.3290,0.3270,0.3250):
    k=np.where((t>fill)&(p<=lvl))[0]
    print('first tick after fill <=',lvl, utc(t[k[0]]) if len(k) else None)
# full sweep extent
k=np.where((t>=T0+3976125240)&(t<=T0+3976125241))[0]
print('sweep ticks at .240-.241:',len(k),'px',p[k].min(),p[k].max(),'usd',(p[k]*q[k]).sum())
# depth consumed up to stop: usd between trigger and fill price
