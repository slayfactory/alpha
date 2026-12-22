# the axis found after the look: distance of the bounce order from the 4-minute average price; bands, side, neighbours in tau and the real price of the exit
import pandas as pd,numpy as np
e=pd.read_pickle("/data/tk1125/top-loss/skip2.pkl"); d=(e.tf//86400000//3).values; R=np.random.default_rng(3); u=np.unique(d); I=R.integers(0,len(u),(4000,len(u)))
def band(x): g=pd.Series(x).groupby(d).sum().reindex(u).fillna(0).values; s=g[I].sum(1); return f"[{np.percentile(s,2.5):+.0f}..{np.percentile(s,97.5):+.0f}]"
for th in (0,2.5,5,7.5,10,15):
    m=(e.dist>=th).values; q=e[m]; mo=q.groupby("job").usd.sum().round().astype(int).tolist()
    print(f"order at least {th} % beyond the average: n {m.sum()} {q.usd.sum():+.0f} {band(np.where(m,e.usd,0))} each {q.usd.mean():.2f} months {mo} L {q.usd[q.sd>0].sum():+.0f} S {q.usd[q.sd<0].sum():+.0f} | the rest n {(~m).sum()} {e.usd[~m].sum():+.0f} {band(np.where(~m,e.usd,0))} | top coin {q.groupby('coin').usd.sum().max():.0f} without top 10 trades {q.usd.sum()-q.usd.nlargest(10).sum():+.0f}")
print("move of the blow against the distance, correlation",round(e.move.corr(e.dist),2)); m=e.move>=5
for a,b in ((0,0),(0,1),(1,0),(1,1)): q=e[(m==bool(a))&((e.dist>=10)==bool(b))]; print("move >= 5 %:",a,"distance >= 10 %:",b,"n",len(q),round(q.usd.sum()),round(q.usd.mean(),2) if len(q) else "")
