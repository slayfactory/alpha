# TK-1125 batch 16: a mark after the fill made into a real exit: at t0+a the middle of the real book stands Y or more beyond the middle 1 s before the blow -> everything filled by then leaves at t0+b through the real depth (taker 3.5 bps), later limits are cancelled; else the position runs as stored. Ladder books: t0 = first fill; entry without a ladder: t0 = the blow
import pandas as pd,numpy as np
B=pd.read_pickle("obq-out.pkl").drop_duplicates(["coin","T"]).set_index(["coin","T"]); BN=np.array([.05,.1,.2,.3,.5,.75,1,1.5,2,3,4,5,7,10])/100; bc=[f"b{v*100:g}" for v in BN]; ac=[f"a{v*100:g}" for v in BN]; rng=np.random.default_rng(1)
def book(c,T): return B.reindex(pd.MultiIndex.from_arrays([c,T]))
def px(z,sd,coins):   # the mean price of selling (sd>0) / buying `coins`
    top=np.where(sd>0,z.bid,z.ask); D=np.where((sd>0)[:,None],z[bc].values,z[ac].values); h=np.concatenate([np.zeros((len(z),1)),D],1); lv=np.concatenate([[0],BN]); usd=coins*top; g=np.clip(usd[:,None]-h[:,:-1],0,np.diff(h,axis=1)); w=np.diff(h,axis=1); c=(g*(lv[:-1]+(lv[1:]-lv[:-1])*np.where(w>0,g/np.maximum(w,1e-9),0)/2)).sum(1)+np.clip(usd-h[:,-1],0,None)*.12; return top*(1-sd*c/np.maximum(usd,1e-9))
def ld(nm,cells):
    L=[]
    for ph in (0,250,500,750): x=pd.read_csv(f"/data/tk1125/{nm}/p{ph}/fills.tsv",sep="\t",usecols=["cell","phase","job","coin","pos","sd","t_in_ms","p_in","t_out_ms","net_usd"]); L.append(x[x.cell.isin(cells)&~x.coin.str.startswith("LYN")].assign(phase=ph))
    return pd.concat(L,ignore_index=True)
def show(nm,P,F,dv,kinds):
    J=sorted(P.job.unique()); b=((P.t0+14400000)//86400000//3).values; print(f"\n#### {nm}: {len(P)/dv:.0f} positions, {P.net.sum()/dv:+.0f} $")
    mid=lambda z:(z.bid+z.ask).values/2; m0=mid(book(P.coin,P.t0-1000))
    for a,c in kinds:
        M=P.sd.values*(mid(book(P.coin,P.t0+a))/m0-1); z=book(P.coin,P.t0+c); f=F[F.t_in_ms<=F.t0+c]; q=f.assign(w=500/f.p_in).groupby("id").agg(w=("w","sum"),n=("w","size")).reindex(P.id); w=q.w.fillna(0).values; n=q.n.fillna(0).values; ex=px(z,P.sd.values,np.maximum(w,1e-12)); early=np.where(w>0,P.sd.values*(ex*w-500*n)-500*n*4.9e-4,0); live=(P.te.values>P.t0.values+c)&np.isfinite(M)&np.isfinite(early); d=np.where(live,early-P.net.values,0)
        O=[]
        for Y in (.01,.02,.03,.04,.05,.06,.08,.1): s=live&(M<=-Y); y=np.where(s,d,0); g=pd.Series(y).groupby(b).sum().values/dv; lo,hi=np.percentile(rng.choice(g,(2000,len(g))).sum(1),[2.5,97.5]); O.append(y); print(f"  look at {a:4d}, out at {c:4d} ms, {Y:4.0%} beyond: {s.sum()/dv:4.0f} left, they were {P.net.values[s].sum()/dv:+6.0f}, become {early[s].sum()/dv:+6.0f} | change {y.sum()/dv:+6.0f} [{lo:+.0f}..{hi:+.0f}] | "+" ".join(f"{y[(P.job==j).values].sum()/dv:+.0f}" for j in J)+f" | L {y[P.sd.values==1].sum()/dv:+.0f} S {y[P.sd.values==-1].sum()/dv:+.0f}")
        t=0; pick=[]
        for j in J: tr=(P.job!=j).values; k=int(np.argmax([y[tr].sum() for y in O])); t+=O[k][~tr].sum() if O[k][tr].sum()>0 else 0; pick.append(k)
        print(f"     threshold from the other two months: {t/dv:+.0f}, picks {pick}")
KD=((50,100),(100,200),(300,500),(500,1000),(1000,2000),(2000,3000))
x=pd.concat([ld("two-set",[4034,4005]),ld("ladder",[4350,4352])],ignore_index=True); kk=["cell","phase","job","coin","pos"]
for ce in (4034,4005,4350,4352):
    f=x[x.cell==ce].copy(); f["id"]=f.groupby(kk).ngroup(); f["t0"]=f.groupby("id").t_in_ms.transform("min"); P=f.groupby("id").agg(job=("job","first"),coin=("coin","first"),sd=("sd","first"),t0=("t0","first"),te=("t_out_ms","max"),net=("net_usd","sum")).reset_index(); show(f"book {ce}",P,f,4,KD)
R=pd.read_pickle("react.pkl")
for X in (.03,.04):
    z=R[(R["X"]==X)&(R.la==50)&(R.dp==.005)&(R.wait<=1000)].reset_index(drop=True); z["id"]=z.index; P=pd.DataFrame(dict(id=z.id,job=z.job,coin=z.coin,sd=z.sd,t0=z.t0,te=z["12|te"]+100,net=z["12|usd"])); f=pd.DataFrame(dict(id=z.id,t0=z.t0,t_in_ms=z.tf if "tf" in z else z.t0+50+z.wait,p_in=z.px if "px" in z else np.nan)); show(f"no ladder, X {X:.0%}",P,f,1,((300,500),(500,1000),(1000,2000),(2000,3000)))
