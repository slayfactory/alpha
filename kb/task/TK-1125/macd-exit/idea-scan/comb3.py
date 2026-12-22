import numpy as np,pandas as pd,warnings; warnings.filterwarnings("ignore")
K=["phase","job","coin","pos","sd"]; o=pd.read_pickle("/data/tk1125/top-loss/storm.pkl").merge(pd.read_pickle("/data/tk1125/top-loss/exits.pkl"),on=K); cut=pd.Timestamp("2026-11-15 20:00").value//10**6; TR=(o.t0<cut).values; o["day_"]=(o.t0+4*3600000)//86400000
print("n",len(o),"slip bps mean/median",o.slip.mean().__round__(1),round(o.slip.median(),1))
def row(nm,y,m=None):
    m=np.ones(len(o),bool) if m is None else m; y=np.where(m,y,0.); ph=[round(y[(o.phase==h).values].sum()) for h in(0,250,500,750)]; dd=pd.Series(y).groupby(o.day_.values).sum()/4; s=pd.Series(np.where(m,y,np.nan)).dropna(); d79=dd.reindex(range(int(o.day_.min()),int(o.day_.max())+1),fill_value=0); eq=d79.cumsum(); print(f"{nm:34s} pos {m.sum()/4:5.0f} net {y.sum()/4:6.0f} | tr {y[TR].sum()/4:6.0f} te {y[~TR].sum()/4:6.0f} | loss {s[s<0].sum()/4:7.0f} | worst50 {s.nsmallest(200).sum()/4:6.0f} | <=-100: {(s<=-100).sum()/4:4.0f} | sh {d79.mean()/d79.std()*19.1:4.1f} | dd {(eq-eq.cummax()).min():6.0f} | phases {ph}")
row("BOOK rule P",o.net.values)

N=o.net.values; q=lambda f,k:np.nanquantile(o[f][TR],k)
calm=lambda L:(o.pre3600<=L).values; m1=lambda k:(o.m1>=q("m1",k)).values

r=np.random.default_rng(1); B=calm(300)&(o.m5>=q("m5",.4)).values; A=np.ones(len(o),bool)
def con(nm,y,m,ref):
    g=pd.Series(np.where(m,y,0)-np.where(m,ref,0)).groupby(o.day_.values).sum()/4; b=g.values[r.integers(0,len(g),(4000,len(g)))].sum(1); y2=np.where(m,y,0); c=pd.Series(y2-np.where(m,ref,0)).groupby(o.coin).sum()/4
    print(f"{nm:26s} gain over MACD exit {g.sum():6.0f} 5-95 {np.percentile(b,5):.0f}..{np.percentile(b,95):.0f} days {(g>0).sum()}/{(g<0).sum()} w/o best 3 days {g.sum()-g.nlargest(3).sum():.0f} w/o best 3 coins {c.sum()-c.nlargest(3).sum():.0f} months",(pd.Series(y2).groupby(o.job).sum()/4).round().to_dict())
for m,l in((A,"all"),(B,"calm+impulse")):
    for c in("x5_0_0","x10_0_0","x20_0_0","x20_0.5_0","x60_0.3_0","x300_0.3_0","x300_0.5_0"): con(l+" "+c,o[c].values,m,N)
print("MACD hold s median",round(((o.te-o.t0)/1e3).median(),1)); con("calm+impulse, book exit",N,B,0*N)
y=np.where(B,N,0); e=pd.Series(y).groupby(o.day_.values).sum()/4; b=e.values[r.integers(0,len(e),(4000,len(e)))].sum(1); print("calm+m5 net 5-95",np.percentile(b,[5,95]).round())
print("lots per phase",o.n[B].sum()/4,o.n.sum()/4,"$ per lot",N[B].sum()/o.n[B].sum(),N.sum()/o.n.sum())
