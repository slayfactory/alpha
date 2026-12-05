import sys; sys.path.insert(0,'/data/tk888/code')
from tape import *
import numpy as np
T0=1768176000000
e1=T0+3975213610; e2=T0+3975290308; trig=T0+3976125241; fill=T0+3976125245
t,p,q,s=load_range('SIRENUSDT', e1-300000, fill+600000)
print('ticks',len(t))
def show(a,b,maxn=70):
    k=np.where((t>=a)&(t<=b))[0]
    print(f'--- {utc(a)}..{utc(b)} UTC n={len(k)}')
    for i in k[:maxn]:
        print(utc(t[i]), f'{p[i]:.8f}', f'{q[i]:.1f}', f'{p[i]*q[i]:.0f}$', 'SELL' if s[i] else 'BUY')
show(trig-1500, trig+200, 70)
# minute bars
print('min bars UTC: open high low close usd')
ts=(t//60000)
for m in np.unique(ts):
    k=ts==m
    if t[k][0] < e1-120000 or t[k][0] > fill+240000: continue
    print(utc(m*60000)[6:11], f'{p[k][0]:.5f} {p[k].max():.5f} {p[k].min():.5f} {p[k][-1]:.5f}', f'{(p[k]*q[k]).sum():.0f}')
