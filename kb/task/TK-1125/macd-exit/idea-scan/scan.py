import numpy as np,pandas as pd,warnings; warnings.filterwarnings("ignore")
o=pd.read_pickle("/data/tk1125/top-loss/storm.pkl").reset_index(drop=True); cut=pd.Timestamp("2026-11-15 20:00").value//10**6
o["day_"]=(o.t0+4*3600000)//86400000; o["tr"]=o.t0<cut; TR=o.tr.values; print("train/test pos per phase",TR.sum()/4,(~TR).sum()/4,"net",o.net[TR].sum()/4,o.net[~TR].sum()/4)
o["imp_sig"]=o.m5/(o.sig10+1); o["fast"]=o.m1/(o.m60.abs()+5); o["m1_60"]=o.m1/(o.rng60+1); o["m5_60"]=o.m5/(o.rng60+1); o["dep_rng"]=o.depth/(o.rng60+1); o["vburst"]=o.v5s/(o.v60/720+1); o["vb1m"]=o.v1m/(o.v60/60+1); o["hr"]=o.v60/(o.v24/24+1); o["v60rng"]=o.v60/(o.rng60+1); o["big1"]=o.maxtr1/(o.v1s+1); o["pre_rest"]=o.m60-o.m5; o["eff"]=(o.m5/(o.rng60+1)); o["abs3600"]=o.m3600.abs(); o["absday"]=o.day.abs()
feats=["m1","m5","m10","m60","m300","m600","m1800","m3600","m14400","day","abs3600","absday","pre_rest","sig10","rng60","depth","dep_rng","imp_sig","fast","m1_60","m5_60","v24","v60","v1m","v5s","vburst","vb1m","hr","v60rng","agg5","ntr1","maxtr1","big1","gap1","btc5","btc60","hour","secmin","min5","since","prevnet","n1h","mkt10","sd"]
rng=np.random.default_rng(0)
def tday(x,y,d):   # slope t clustered by day on ranks
    m=np.isfinite(x)&np.isfinite(y); x=pd.Series(x[m]).rank().values; x=(x-x.mean())/x.std(); y=np.clip(y[m],-1500,1500); y=y-y.mean(); b=(x*y).mean(); e=(y-b*x)*x; s=pd.Series(e).groupby(d[m]).sum(); return b,b/(np.sqrt((s**2).sum())/m.sum())
R=[]
for f in feats:
    x=o[f].astype(float).values; a=tday(x[TR],o.bps.values[TR],o.day_.values[TR]); b=tday(x[~TR],o.bps.values[~TR],o.day_.values[~TR]); q=np.nanquantile(x[TR],[.2,.4,.6,.8]); k=np.digitize(x,q); usd=lambda m:[round(o.net[(k==i)&m].sum()/4) for i in range(5)]
    R.append((f,a[0],a[1],b[0],b[1],usd(TR),usd(~TR)))
R=pd.DataFrame(R,columns=["f","b_tr","t_tr","b_te","t_te","usd_tr q1..q5","usd_te"]); R["ok"]=(np.sign(R.b_tr)==np.sign(R.b_te)); print(R.reindex(R.t_tr.abs().sort_values(ascending=False).index).round(1).to_string(index=False))
print("\nAFTER EXIT, mean bps in our favour if held longer (train/test), and by winners"); 
for s in(5,10,30,60,120,300):
    v=o[f"af{s}"]; print(s,round(v[TR].mean(),1),round(v[~TR].mean(),1),"$ all lots per phase",round((v*0.05*o.n)[TR].sum()/4),round((v*0.05*o.n)[~TR].sum()/4),"winners",round(v[o.net>0].mean(),1),"losers",round(v[o.net<0].mean(),1),"<=-100$",round(v[o.net<=-100].mean(),1))
print("HOLD from entry fixed s: net $ per phase (fee 4.9)")
for s in(5,10,20,30,60,120,300): z=(o[f"ho{s}"]-4.9)*.05*o.n; print(s,round(z[TR].sum()/4),round(z[~TR].sum()/4),"loss",round(z[z<0].sum()/4),"rule",round(o.net[TR].sum()/4),round(o.net[~TR].sum()/4))
