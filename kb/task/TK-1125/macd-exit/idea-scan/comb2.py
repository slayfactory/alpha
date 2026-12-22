import numpy as np,pandas as pd,warnings; warnings.filterwarnings("ignore")
K=["phase","job","coin","pos","sd"]; o=pd.read_pickle("/data/tk1125/top-loss/storm.pkl").merge(pd.read_pickle("/data/tk1125/top-loss/exits.pkl"),on=K); cut=pd.Timestamp("2026-11-15 20:00").value//10**6; TR=(o.t0<cut).values; o["day_"]=(o.t0+4*3600000)//86400000
print("n",len(o),"slip bps mean/median",o.slip.mean().__round__(1),round(o.slip.median(),1))
def row(nm,y,m=None):
    m=np.ones(len(o),bool) if m is None else m; y=np.where(m,y,0.); ph=[round(y[(o.phase==h).values].sum()) for h in(0,250,500,750)]; dd=pd.Series(y).groupby(o.day_.values).sum()/4; s=pd.Series(np.where(m,y,np.nan)).dropna(); d79=dd.reindex(range(int(o.day_.min()),int(o.day_.max())+1),fill_value=0); eq=d79.cumsum(); print(f"{nm:34s} pos {m.sum()/4:5.0f} net {y.sum()/4:6.0f} | tr {y[TR].sum()/4:6.0f} te {y[~TR].sum()/4:6.0f} | loss {s[s<0].sum()/4:7.0f} | worst50 {s.nsmallest(200).sum()/4:6.0f} | <=-100: {(s<=-100).sum()/4:4.0f} | sh {d79.mean()/d79.std()*19.1:4.1f} | dd {(eq-eq.cummax()).min():6.0f} | phases {ph}")
row("BOOK rule P",o.net.values)

N=o.net.values; q=lambda f,k:np.nanquantile(o[f][TR],k)
calm=lambda L:(o.pre3600<=L).values; m1=lambda k:(o.m1>=q("m1",k)).values
print("-- calm threshold, 1 h"); 
for L in(0,100,200,300,500,800): row(f"pre3600<={L}",N,calm(L)); 
row("|pre3600|<=300",N,(o.pre3600.abs()<=300).values); row("pre3600<-300 (counter)",N,(o.pre3600<-300).values); row("REST pre3600>300",N,~calm(300))
print("-- both")
for k in(.2,.4,.6): row(f"calm300 + m1>=q{int(k*100)}",N,calm(300)&m1(k))
row("calm300 + m5>=q40",N,calm(300)&(o.m5>=q("m5",.4)).values); row("calm300 + gap1>=q40",N,calm(300)&(o.gap1>=q("gap1",.4)).values)
row("trend>300 + m1>=q40",N,~calm(300)&m1(.4)); row("trend>300 + m1<q40",N,~calm(300)&~m1(.4)); row("calm + m1<q40",N,calm(300)&~m1(.4))
B=calm(300)&m1(.4)
print("-- exits on calm+impulse"); X=[c for c in o if c.startswith("x") and "_" in c]
for c in("x5_0_0","x10_0_0","x20_0_0","x60_0_0","x10_0.5_0","x20_0.5_0","x60_0.5_0","x60_0.3_0","x60_1.0_0","x60_0.5_1.0","x60_1.0_1.0","x300_0.5_0","x300_0.3_0"): row(c,o[c].values,B)
print("-- honesty on calm+impulse"); y=np.where(B,N,0)
d=pd.Series(y-N).groupby(o.day_.values).sum()/4; r=np.random.default_rng(1); b=d.values[r.integers(0,len(d),(4000,len(d)))].sum(1); print("gain vs book",round(d.sum()),"5-95",np.percentile(b,[5,95]).round(),"days up/down",(d>0).sum(),(d<0).sum(),"w/o best 3 days",round(d.sum()-d.nlargest(3).sum()))
e=pd.Series(y).groupby(o.day_.values).sum()/4; b=e.values[r.integers(0,len(e),(4000,len(e)))].sum(1); print("net",round(e.sum()),"5-95",np.percentile(b,[5,95]).round(),"w/o best 3 days",round(e.sum()-e.nlargest(3).sum())); c=pd.Series(y).groupby(o.coin).sum()/4; print("coins +/-",(c>0).sum(),(c<0).sum(),"w/o best 3 coins",round(c.sum()-c.nlargest(3).sum()),c.nlargest(4).round().to_dict())
print("months",pd.Series(y).groupby(o.job).sum().div(4).round().to_dict(),"win rate",round((N[B]>0).mean(),3),"book",round((N>0).mean(),3),"by side",(pd.Series(y).groupby(o.sd).sum()/4).round().to_dict())
# random filter of the same size: how often as good in net and loss (keep/drop shuffled inside day x volatility tercile)
v=pd.qcut(o.rng60,3,labels=False).values; key=o.day_.values*10+v; cnt=0; G=[]
for i in range(500):
    u=r.random(len(o)); od=np.lexsort((u,key)); 
    bs=B[np.lexsort((np.arange(len(o)),key))]; pm=np.empty(len(o),bool); pm[od]=bs; G.append((N[pm].sum()/4,N[pm&(N<0)].sum()/4))
G=np.array(G); print("shuffled inside day x vol: net",G[:,0].mean().round(),np.percentile(G[:,0],[95,99,100]).round(),"loss",G[:,1].mean().round())
print("the 19: kept",((N<=-100)&B&(o.phase==0).values).sum())
