# family-wise permutation on event clusters (4 phases of one wick = one event)
import numpy as np,pandas as pd,warnings; warnings.filterwarnings("ignore")
K=["phase","job","coin","pos","sd"]; o=pd.read_pickle("/data/tk1125/top-loss/storm.pkl").merge(pd.read_pickle("/data/tk1125/top-loss/exits.pkl")[K+["pre300","pre600","pre1800","pre3600"]],on=K)
o=o.sort_values(["coin","sd","t0"]); nw=(o.coin!=o.coin.shift())|(o.sd!=o.sd.shift())|(o.t0-o.t0.shift()>15000); o["ev"]=nw.cumsum(); o["day_"]=(o.t0+4*3600000)//86400000
print("positions",len(o),"events",o.ev.nunique(),"events seen in 4 phases",(o.groupby("ev").phase.nunique()==4).mean().round(2),"money share of them",round(o[o.groupby("ev").phase.transform("nunique")==4].net.sum()/o.net.sum(),2))
o["imp_sig"]=o.m5/(o.sig10+1); o["m1_60"]=o.m1/(o.rng60+1); o["m5_60"]=o.m5/(o.rng60+1); o["dep_rng"]=o.depth/(o.rng60+1); o["vburst"]=o.v5s/(o.v60/720+1); o["vb1m"]=o.v1m/(o.v60/60+1); o["hr"]=o.v60/(o.v24/24+1); o["v60rng"]=o.v60/(o.rng60+1); o["big1"]=o.maxtr1/(o.v1s+1); o["pre_rest"]=o.m60-o.m5; o["abs3600"]=o.m3600.abs(); o["absday"]=o.day.abs()
FE=["m1","m5","m10","m60","m300","m600","m1800","m3600","m14400","day","abs3600","absday","pre_rest","sig10","rng60","depth","dep_rng","imp_sig","m1_60","m5_60","v24","v60","v1m","v5s","vburst","vb1m","hr","v60rng","agg5","ntr1","maxtr1","big1","gap1","btc5","btc60","hour","secmin","min5","since","n1h","mkt10","pre300","pre600","pre1800","pre3600"]
E=o.groupby("ev").agg({**{c:"mean" for c in FE},"net":"sum","day_":"first","coin":"first","sd":"first"}); E["net"]/=4; N=E.net.values
M=[];nm=[]
for c in FE:
    x=E[c].values
    for p in(.2,.4,.6,.8):
        k=np.nanquantile(x,p)
        for s in(1,-1): m=(x>=k) if s>0 else (x<=k); M.append(m); nm.append((c,p,s))
M.append(E.pre3600.values<=300); nm.append(("pre3600<=300",0,0)); b=(E.pre3600.values<=300)&(E.m5.values>=187); M=np.array(M).astype(np.float32); print("filters",M.shape)
vt=pd.qcut(E.rng60.rank(method="first"),3,labels=False).values
def run(lab,key,R=2000):
    r=np.random.default_rng(1); codes=pd.factorize(pd.Series(key))[0]; od0=np.lexsort((np.arange(len(N)),codes)); 
    G=pd.get_dummies(codes).values.astype(np.float32); cnt=G.sum(0); nk=M@G; mu=(G.T@N)/cnt; ss=np.array([N[codes==j].var(ddof=1) if (codes==j).sum()>1 else 0 for j in range(G.shape[1])]); mean=nk@mu; sd=np.sqrt((nk*(cnt-nk)/np.maximum(cnt,1)*ss).sum(1))
    z=(M@N-mean)/sd; mx=[]; Y=np.empty((R,len(N)),np.float32)
    for i in range(R): od=np.lexsort((r.random(len(N)),codes)); v=np.empty(len(N)); v[od0]=N[od]; Y[i]=v
    Z=(Y@M.T-mean)/sd; mx=Z.max(1); j=len(M)-1; o_=np.argsort(-z)[:8]
    print(f"[{lab}] pre3600<=300 z {z[j]:.2f} one-look p {(Z[:,j]>=z[j]).mean():.4f} best-of-{len(M)} p {(mx>=z[j]).mean():.3f}; m5>=q40 z {z[nm.index(('m5',.4,1))]:.2f} p {(Z[:,nm.index(('m5',.4,1))]>=z[nm.index(('m5',.4,1))]).mean():.4f} fam {(mx>=z[nm.index(('m5',.4,1))]).mean():.3f}; best {[(nm[k],round(float(z[k]),2)) for k in o_]}")
    # pair: null of the best pair is approximated by the max over all pairs of 'keep' halves of trend x impulse family
    I=[k for k,x in enumerate(nm) if x[0] in("m1","m5","m10","gap1","v5s","imp_sig","m1_60","m5_60","vburst") and x[2]==1 and x[1] in(.2,.4,.6)]; J=[k for k,x in enumerate(nm) if x[0] in("pre300","pre600","pre1800","pre3600","m3600","day","m14400") and x[2]==-1]+[j]
    Q=np.array([M[a]*M[c] for a in I for c in J]+[b]).astype(np.float32); nk=Q@G; me=nk@mu; s2=np.sqrt((nk*(cnt-nk)/np.maximum(cnt,1)*ss).sum(1)); zq=(Q@N-me)/s2; ZQ=(Y@Q.T-me)/s2; print(f"   both z {zq[-1]:.2f} one-look p {(ZQ[:,-1]>=zq[-1]).mean():.4f} best of {len(Q)} pairs p {(ZQ.max(1)>=zq[-1]).mean():.3f}; actual {(Q[-1]*N).sum():.0f} null mean {me[-1]:.0f}")
share=M.mean(1); ok=(share>=.15)&(share<=.85); ok[-1]=True; nm=[n for n,k in zip(nm,ok) if k]; M=M[ok]; print("filters keeping 15-85 %",len(M))
run("day x vol",E.day_.astype(str).values+"_"+vt.astype(str),1500); run("inside coin",E.coin.values,1500)
o["nph"]=o.groupby("ev").phase.transform("nunique"); b1=(o.pre3600<=300)&(o.m5>=187); print("-- by the number of phases the wick filled in"); print(pd.DataFrame({"pos":o.groupby("nph").size()/4,"net":o.groupby("nph").net.sum()/4,"loss":o[o.net<0].groupby("nph").net.sum()/4,"both pos":o[b1].groupby("nph").size()/4,"both net":o[b1].groupby("nph").net.sum()/4}).round().to_string())
for n_,m in(("pre<-300",o.pre3600<-300),("|pre|<=300",o.pre3600.abs()<=300),("300..500",(o.pre3600>300)&(o.pre3600<=500)),("500..800",(o.pre3600>500)&(o.pre3600<=800)),(">800",o.pre3600>800),("both",b1),("not both",~b1),("m5 only",(o.m5>=187)&(o.pre3600>300)),("pre only",(o.pre3600<=300)&(o.m5<187)),("neither",(o.pre3600>300)&(o.m5<187))):
    x=o[m]; print(f"{n_:12s} pos {len(x)/4:5.0f} net {x.net.sum()/4:6.0f} loss {x.net[x.net<0].sum()/4:7.0f} $/pos {x.net.mean():5.2f} months {(x.groupby('job').net.sum()/4).round().astype(int).tolist()} side {(x.groupby('sd').net.sum()/4).round().astype(int).to_dict()}")
