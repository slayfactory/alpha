import numpy as np,pandas as pd,warnings; warnings.filterwarnings("ignore")
K=["phase","job","coin","pos","sd"]; o=pd.read_pickle("/data/tk1125/top-loss/storm.pkl").merge(pd.read_pickle("/data/tk1125/top-loss/exits.pkl"),on=K); cut=pd.Timestamp("2026-11-15 20:00").value//10**6; TR=(o.t0<cut).values; o["day_"]=(o.t0+4*3600000)//86400000
print("n",len(o),"slip bps mean/median",o.slip.mean().__round__(1),round(o.slip.median(),1))
def row(nm,y,m=None):
    m=np.ones(len(o),bool) if m is None else m; y=np.where(m,y,0.); ph=[round(y[(o.phase==h).values].sum()) for h in(0,250,500,750)]; dd=pd.Series(y).groupby(o.day_.values).sum()/4; s=pd.Series(np.where(m,y,np.nan)).dropna(); d79=dd.reindex(range(int(o.day_.min()),int(o.day_.max())+1),fill_value=0); eq=d79.cumsum(); print(f"{nm:34s} pos {m.sum()/4:5.0f} net {y.sum()/4:6.0f} | tr {y[TR].sum()/4:6.0f} te {y[~TR].sum()/4:6.0f} | loss {s[s<0].sum()/4:7.0f} | worst50 {s.nsmallest(200).sum()/4:6.0f} | <=-100: {(s<=-100).sum()/4:4.0f} | sh {d79.mean()/d79.std()*19.1:4.1f} | dd {(eq-eq.cummax()).min():6.0f} | phases {ph}")
row("BOOK rule P",o.net.values)
print("-- pre-trend 1 h (my earlier claim)")
for h in(300,600,1800,3600):
    for lim in(300,): row(f"pre{h} <= {lim} bps",o.net.values,(o[f'pre{h}']<=lim).values)
print("-- impulse filters, cut = train quantile")
for f in("m1","m5","gap1","v5s","v60"):
    for q in(.2,.4,.6): c=np.nanquantile(o[f][TR],q); row(f"{f} >= q{int(q*100)} ({c:.0f})",o.net.values,(o[f]>=c).values)
print("-- exits")
X=[c for c in o if c.startswith("x") and "_" in c]; T=sorted(X,key=lambda c:-o[c][TR].sum())
for c in T[:12]: row(c,o[c].values)
print("others"); 
for c in("x5_0_0","x10_0_0","x20_0_0","x60_0_0","x300_0_0","x10_0.5_0","x20_0.5_0","x60_0.5_0","x60_0.5_1.0","x60_1.0_1.0","x20_0.3_0","x60_0.3_0","x300_0.5_0"): row(c,o[c].values)
print("-- best by train net/loss"); g=lambda c:o[c][TR].sum()/-o[c][TR][o[c][TR]<0].sum(); 
for c in sorted(X,key=lambda c:-g(c))[:6]: row(c,o[c].values)
print("-- combos"); 
for f,q in(("m1",.4),("m5",.4),("gap1",.4)):
    m=(o[f]>=np.nanquantile(o[f][TR],q)).values
    for c in T[:2]+sorted(X,key=lambda c:-g(c))[:2]: row(f"{f}>=q{int(q*100)} + {c}",o[c].values,m)
