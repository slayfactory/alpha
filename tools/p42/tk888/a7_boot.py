"""TK-888: the longest gap is one realization. Bootstrap of the daily P&L (by exit day, 338 days 01.01-04.12): distribution of the longest days-to-new-high per cell (circular blocks of 7 days and iid days, 5000 draws, seed 888)."""
import pickle, numpy as np, datetime as dt
c=pickle.load(open('/data/tk888/cells.pkl','rb'))
D=86400000
def ms(d): return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp()*1000)
START=ms('2026-01-01'); N=(ms('2026-12-04')+D-START)//D
def daily(rows):
    x=np.zeros(N)
    for r in rows:
        k=(r[4]-START)//D   # exit day (equity moves on exit)
        if 0<=k<N: x[int(k)]+=r[6]
    return x
def longest(x):
    cum=np.cumsum(x); peak=np.maximum.accumulate(np.concatenate([[0],cum]))[1:]
    new=cum>np.concatenate([[0],peak[:-1]])+1e-12
    idx=np.where(new)[0]; last=-1; g=0
    for i in idx: g=max(g,i-last); last=i
    return max(g,N-1-last)
rng=np.random.default_rng(888)
def boot(x,block,B=5000):
    out=np.empty(B)
    n=len(x)
    for b in range(B):
        if block==1: y=x[rng.integers(0,n,n)]
        else:
            k=int(np.ceil(n/block)); st=rng.integers(0,n,k); y=np.concatenate([np.take(x,np.arange(s,s+block),mode='wrap') for s in st])[:n]
        out[b]=longest(y)
    return out
print('cell | realized longest (exit-day grid) | iid days: mean / median / p90 / P(>=35) | 7-day blocks: mean / median / p90 / P(>=35)')
for name in ('c5n','s20','s15','e25','e20','s20e25','w40','w30'):
    x=daily(c[name]); a=boot(x,1); b=boot(x,7)
    print(f"{name:7s} | {longest(x):3d} | {a.mean():5.1f} {np.median(a):5.1f} {np.percentile(a,90):5.1f} {np.mean(a>=35)*100:5.1f}% | {b.mean():5.1f} {np.median(b):5.1f} {np.percentile(b,90):5.1f} {np.mean(b>=35)*100:5.1f}%")

# price of days: same daily noise, drift scaled by k  (Sharpe = 4.28 k)
x=daily(c['c5n']); m=x.mean(); sd=x.std(ddof=1)
print('\nline daily mean',round(m,2),'sd',round(sd,2),'Sharpe',round(m/sd*np.sqrt(365),2))
print('drift x k -> Sharpe | iid bootstrap longest gap: median / p90 / P(>=35)')
for k in (0.8,1.0,1.2,1.4,1.6,2.0):
    y=(x-m)+m*k; a=boot(y,1,3000)
    print(f'x{k:.1f} -> Sh {m*k/sd*np.sqrt(365):.2f} | {np.median(a):5.1f} {np.percentile(a,90):5.1f} {np.mean(a>=35)*100:5.1f}%')
