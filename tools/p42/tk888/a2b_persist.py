"""TK-888 step 2b: is trade quality persistent in time (could the line detect a bad regime causally)? previous-N-exits features and BTC daily features vs the next trade's P&L."""
import numpy as np, pandas as pd
from scipy.stats import spearmanr
d=pd.read_csv('/data/tk888/line.csv').sort_values('ent_ms').reset_index(drop=True)
d['pnl']=d.pnl_line; d['ns']=d.kind!='stop'; d['trail']=(d.kind=='trail').astype(int)
b=pd.read_csv('/data/tk888/btc_daily.csv',index_col=0,parse_dates=True)
b['r3']=(b.c/b.c.shift(3)-1)*100; b['r7']=(b.c/b.c.shift(7)-1)*100; b['rng3']=b.rng.rolling(3).mean(); b['rng7']=b.rng.rolling(7).mean()
ex=d.sort_values('ext_ms')
out=[]
for i,r in d.iterrows():
    prev=ex[ex.ext_ms<r.ent_ms]
    rec={}
    for N in (5,10,20):
        p=prev.tail(N)
        rec[f'm{N}']=p.pnl.mean() if len(p)==N else np.nan
        rec[f'mns{N}']=p[p.ns].pnl.mean() if len(p)==N else np.nan
        rec[f'tr{N}']=p.trail.mean() if len(p)==N else np.nan
    day=pd.Timestamp(r.ent_ms,unit='ms').normalize()-pd.Timedelta(days=1)
    if day in b.index:
        for c in ('ret','rng','r3','r7','rng3','rng7'): rec['btc_'+c]=b.loc[day,c]
    out.append(rec)
f=pd.concat([d,pd.DataFrame(out)],axis=1)
f['half']=np.where(pd.to_datetime(f.ent_ms,unit='ms')<'2026-07-01','A1','A2')
print('n',len(f))
for c in [c for c in f.columns if c.startswith(('m5','m10','m20','mns','tr','btc_'))]:
    for tgt in ('pnl',):
        x=f[[c,tgt,'ns','half']].dropna()
        rho,p=spearmanr(x[c],x[tgt])
        rhs=[spearmanr(x[x.half==h][c],x[x.half==h][tgt])[0] for h in ('A1','A2')]
        print(f'{c:10s} vs pnl: rho {rho:+.3f} p {p:.3f} | A1 {rhs[0]:+.3f} A2 {rhs[1]:+.3f} | n {len(x)}')
# bucket: prev10 mean pnl terciles -> next trade stats
x=f.dropna(subset=['m10']).copy(); x['q']=pd.qcut(x.m10,3,labels=['low','mid','high'])
print(x.groupby('q',observed=True).agg(n=('pnl','size'),mean=('pnl','mean'),sum=('pnl','sum'),stops=('ns',lambda s:(~s).sum()),win=('pnl',lambda s:(s>0).mean()*100)).round(2))
x=f.dropna(subset=['tr20']).copy(); x['q']=pd.qcut(x.tr20.rank(method='first'),3,labels=['low','mid','high'])
print(x.groupby('q',observed=True).agg(n=('pnl','size'),mean=('pnl','mean'),sum=('pnl','sum'),stops=('ns',lambda s:(~s).sum()),win=('pnl',lambda s:(s>0).mean()*100)).round(2))
# weekly autocorr of non-stop sums
d['wk']=pd.to_datetime(d.ext_ms,unit='ms').dt.to_period('W')
w=d[d.ns].groupby('wk').pnl.sum()
print('weekly non-stop P&L lag1 autocorr', round(w.autocorr(1),3), 'n weeks',len(w))
w2=d.groupby('wk').pnl.sum(); print('weekly all P&L lag1 autocorr', round(w2.autocorr(1),3))
# runs of 14d blocks
d['blk']=((pd.to_datetime(d.ext_ms,unit='ms')-pd.Timestamp('2026-01-01')).dt.days//14)
w=d[d.ns].groupby('blk').pnl.sum(); print('14d block non-stop P&L lag1 autocorr', round(w.autocorr(1),3), list(w.round(0).astype(int)))
