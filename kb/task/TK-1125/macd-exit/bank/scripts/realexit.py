# TK-1125: exits through the real book, frozen feed removed (last message older than 2 s = the vendor's stream stood still; then the model price stays). Ladder books, the first-scan ladder-free entry, A1
import pandas as pd,numpy as np,bookpx as K
def load(f): b=pd.read_pickle(f).drop_duplicates(["coin","T"]); n=len(b); s=b.age>2000; print(f,"moments",n,"frozen",int(s.sum()),f"({s.mean():.2%})","coins",b[s].coin.value_counts().head(6).to_dict()); b.loc[s,[c for c in b.columns if c not in("coin","T")]]=np.nan; return b.set_index(["coin","T"])
BA=load("obq-out.pkl"); BB=load("obq5-out.pkl"); rng=np.random.default_rng(1)
def say(n,model,real,known,job,sd,t0,dv):
    r=real.where(known,model); b=r.groupby(((t0+14400000)//86400000)//3).sum().values/dv; lo,hi=np.percentile(rng.choice(b,(2000,len(b))).sum(1),[2.5,97.5]); print(f"{n:34s} model {model.sum()/dv:+.0f} -> real {r.sum()/dv:+.0f} [{lo:+.0f}..{hi:+.0f}] ("+" ".join(f"{v/dv:+.0f}" for v in r.groupby(job).sum())+f") L {r[sd==1].sum()/dv:+.0f} S {r[sd==-1].sum()/dv:+.0f}, known {known.mean():.1%}")
K.B=BA
for nm,cells in (("two-set",[4034,4005]),("ladder",[4350,4351,4352])):
    x=pd.concat([pd.read_csv(f"/data/tk1125/{nm}/p{ph}/fills.tsv",sep="\t",usecols=["cell","job","coin","pos","sd","t_in_ms","p_in","t_out_ms","p_out","net_usd"]).assign(phase=ph) for ph in (0,250,500,750)],ignore_index=True); x=x[x.cell.isin(cells)&~x.coin.str.startswith("LYN")]; x["w"]=500/x.p_in
    e=x.groupby(["cell","phase","job","coin","pos","sd","t_out_ms"]).agg(w=("w","sum"),n=("w","size"),t0=("t_in_ms","min"),pout=("p_out","mean"),net=("net_usd","sum")).reset_index(); p=K.px(K.book(e.coin,e.t_out_ms),e.sd.values,e.w.values); e["real"]=e.net+e.sd*(p-e.pout)*e.w; e["ok"]=np.isfinite(p)
    for ce,z in e.groupby("cell"):
        say(f"ladder {ce}",z.net,z.real,z.ok,z.job,z.sd,z.t0,4); g=pd.cut(z.n,[0,1,2,5,10,99]); d=(z.real-z.net).where(z.ok,0); print("      by lots at the exit:"," ".join(f"{k.left+1}-{k.right}: {d[g==k].sum()/4:+.0f} $ ({(d[g==k].sum()/(500*z.n[g==k&z.ok]).sum() if (g==k).any() else 0):+.2%})" if False else f"{k.left+1}-{k.right}: {d[g==k].sum()/4:+.0f} $ {d[g==k].sum()/max(1,(500*z.n)[(g==k)&z.ok].sum()):+.3%}" for k in g.cat.categories))
R=pd.read_pickle("react.pkl")
for X in (.03,.04): z=R[(R["X"]==X)&(R.la==50)&(R.dp==.005)&(R.wait<=1000)].reset_index(drop=True); p=K.px(K.book(z.coin,(z["12|te"]+100).astype("int64")),z.sd.values,500/z.px.values); say(f"A2 first scan X {X:.0%}",z["12|usd"],pd.Series(500*(z.sd*(p/z.px-1)-4.9e-4)),pd.Series(np.isfinite(p)),z.job,z.sd,z.t0,1)
K.B=BB; D=pd.read_pickle("react5.pkl"); D=D[(D.kind=="B")&(D.wt<=5000)&(D.X>=.04)&(D.dp==0)]
for (X,W),z in D.groupby(["X","W"]):
    z=z.reset_index(drop=True); p=K.px(K.book(z.coin,(z.te+100).astype("int64")),z.sd.values,500/z.px.values); say(f"A1 X {X:.0%} W {W}",z.usd,pd.Series(500*(z.sd*(p/z.px-1)-4.9e-4)),pd.Series(np.isfinite(p)),z.job,z.sd,z.t0,1); o=K.book(z.coin,(z.t0+z.W).astype("int64")); opp=np.where(z.sd>0,o.ask,o.bid); ok=np.isfinite(opp); print(f"      order would rest: {(z.sd*(opp/z.px-1)>0)[ok].mean():.1%} of {ok.sum()}, the others {z.usd[ok&~(z.sd*(opp/z.px-1)>0)].sum():+.0f} $")
