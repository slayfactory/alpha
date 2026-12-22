import numpy as np,pandas as pd,warnings,glob; warnings.filterwarnings("ignore")
X=pd.read_pickle("/data/tk1125/idea-scan-critic/lots.pkl"); K=["phase","job","coin","pos","sd"]; X["day"]=(X.t_in_ms+4*3600000)//86400000; X["usd"]=(1e4*X.net_usd/X.net_bps).replace([np.inf,-np.inf],np.nan).fillna(500).clip(0,500.01)
print("capital per phase",X.usd.sum()/4,"at 500 a lot",len(X)*125,"tick bps q50/q90",X.tick.quantile([.5,.9]).round(1).tolist())
e=pd.read_pickle("/data/tk1125/top-loss/exits.pkl"); print("README x10",e["x10_0_0"].sum()/4,"x300_.5",e["x300_0.5_0"].sum()/4)
r=np.random.default_rng(1)
def keep(ho):   # a rung is busy until its own exit: later stored fills of the same phase, coin, side, rung are not there
    k=np.zeros(len(X),bool); 
    for _,g in X.assign(te=ho).sort_values("t_in_ms").groupby(["phase","coin","sd","rung"]):
        end=-1
        for i,a,b in zip(g.index,g.t_in_ms,g.te):
            if a>end: k[i]=True; end=b
    return k
X=X.reset_index(drop=True); base=X.net_usd
def line(nm,y,k):
    v=np.where(k,y,0.); g=pd.Series(v-base).groupby(X.day).sum()/4; b=g.values[r.integers(0,len(g),(4000,len(g)))].sum(1); s=pd.Series(v).groupby([X[c] for c in K]).sum(); c=pd.Series(v-base).groupby(X.coin).sum()/4
    print(f"{nm:34s} lots {k.sum()/4:5.0f} net {v.sum()/4:6.0f} loss {s[s<0].sum()/4:7.0f} w50 {np.sort(s.values)[:200].sum()/4:6.0f} gain {g.sum():6.0f} [{np.percentile(b,5):.0f}..{np.percentile(b,95):.0f}] mo {(pd.Series(v).groupby(X.job).sum()/4).round().astype(int).tolist()} gain mo {(pd.Series(v-base).groupby(X.job).sum()/4).round().astype(int).tolist()} w/o 3 coins {c.sum()-c.nlargest(3).sum():.0f} w/o 3 days {g.sum()-g.nlargest(3).sum():.0f}")
al=np.ones(len(X),bool); line("book",base,al)
for n in("5_0_0","10_0_0","20_0_0","60_0_0","60_0_1","300_0_0","300_0_1","300_0.5_0","300_0.5_1","60_0.5_1","10_0.5_0","20_0.5_1"):
    y=X["y"+n]*X.usd/1e4; line(n+" own fill, real size",y,al); line(n+"  + busy rung",y,keep(X["t"+n].values))
yt=X.ytouch*X.usd/1e4; line("300 half, fill on touch",yt,al)
print("how 300_0.5_1",X["h300_0.5_1"].value_counts(normalize=True).round(2).to_dict(),"300_.5_0",X["h300_0.5_0"].value_counts(normalize=True).round(2).to_dict())
C=pd.read_pickle("/data/tk1125/idea-scan-critic/ctrl.pkl"); C=C.join(X[["job","day","coin"]],on="i") if C.i.max()<len(X) else C
print("-- control: random times +-1..30 min, same coin, side; mean bps after the same costs"); 
A=X[X.lot==1]
for a,b in(("c5_0","y5_0_0"),("c10_0","y10_0_0"),("c300_0","y300_0_0"),("c300_0.5","y300_0.5_0")): print(a,"control after",C[C.off>0][a].mean().round(1),"before",C[C.off<0][a].mean().round(1),"actual first lot",A[b].mean().round(1),"by month ctl after",C[C.off>0].groupby("job")[a].mean().round(1).tolist(),"actual",A.groupby("job")[b].mean().round(1).tolist())
print("-- funding"); fu=[]
for c,g in X.groupby("coin"):
    try: fu.append(pd.read_csv(f"/data/p42-daily/funding/{c}/funding.csv").assign(coin=c))
    except Exception: pass
fu=pd.concat(fu) if fu else pd.DataFrame(); print(len(fu),fu.columns.tolist()); print(fu.tail(2).to_string()); 
for h in(1,4,8): z=h*3600000; print(h,"h marks crossed by a 300-s hold: share",((X["t300_0.5_0"]//z)>(X.t_in_ms//z)).mean().round(4),"by MACD",((X.t_out_ms//z)>(X.t_in_ms//z)).mean().round(4))
print("-- peak notional $, positions together, worst position"); 
for nm,te in(("MACD",X.t_out_ms),("10 s",X["t10_0_0"]),("300 half stop",X["t300_0.5_1"]),("300 half no stop",X["t300_0.5_0"])):
    kk=keep(te.values); pk=[];pc=[]
    for ph in(0,250,500,750):
        m=kk&(X.phase==ph).values; ev=pd.concat([pd.DataFrame({"t":X.t_in_ms[m],"u":X.usd[m],"o":1,"coin":X.coin[m]}),pd.DataFrame({"t":te[m],"u":-X.usd[m],"o":0,"coin":X.coin[m]})]).sort_values(["t","o"]); pk.append(ev.u.cumsum().max()); pc.append(ev.groupby("coin").u.cumsum().max())
    print(nm,"peak book",np.round(pk),"peak one coin",np.round(pc))
for n in("10_0_0","300_0.5_0","300_0.5_1"):
    v=pd.Series(np.where(keep(X["t"+n].values),X["y"+n]*X.usd/1e4,0)).groupby([X[c] for c in K]).sum(); print(n,"worst positions $",v.nsmallest(5).round().tolist())
print("MACD worst",base.groupby([X[c] for c in K]).sum().nsmallest(5).round().tolist())
