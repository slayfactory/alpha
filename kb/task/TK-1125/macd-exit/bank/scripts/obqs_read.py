# TK-1125: the state-exit live book (B1 .. B2L) with every exit walked through the vendor's real book (frozen feed > 2 s: the model price stays); each cell and its difference to B1 on the same rows
import pandas as pd,numpy as np,bookpx as K
b=pd.concat([pd.read_pickle("obq-out.pkl"),pd.read_pickle("obqs-out.pkl")]).drop_duplicates(["coin","T"]); s=b.age>2000; print("moments",len(b),"frozen",int(s.sum())); b.loc[s,[c for c in b.columns if c not in("coin","T")]]=np.nan; K.B=b.set_index(["coin","T"]); rng=np.random.default_rng(1)
N={4220:"B1 6/52/21",4221:"B2 plus->flow",4222:"B3 plus->3 bars",4223:"B4 plus->12/104/42",4224:"B2z",4225:"B2L"}
x=pd.concat([pd.read_csv(f"/data/tk1125/state-exit/p{ph}/fills.tsv",sep="\t",usecols=["cell","job","coin","pos","sd","t_in_ms","p_in","t_out_ms","p_out","net_usd"]).assign(phase=ph) for ph in (0,250,500,750)],ignore_index=True); x=x[(x.cell>=4220)&~x.coin.str.startswith("LYN")]; x["w"]=500/x.p_in
e=x.groupby(["cell","phase","job","coin","pos","sd","t_out_ms"]).agg(w=("w","sum"),n=("w","size"),t0=("t_in_ms","min"),pout=("p_out","mean"),net=("net_usd","sum")).reset_index(); p=K.px(K.book(e.coin,e.t_out_ms),e.sd.values,e.w.values); ok=np.isfinite(p); e["real"]=np.where(ok,e.net+e.sd*(p-e.pout)*e.w,e.net); e["ok"]=ok; e["blk"]=((e.t0+14400000)//86400000)//3
G=np.arange(e.blk.min(),e.blk.max()+1); I=rng.integers(0,len(G),(4000,len(G)))
def band(v): return np.percentile(v[I].sum(1),[2.5,97.5])
def ser(z,c): return z.groupby("blk")[c].sum().reindex(G,fill_value=0).values/4
for side,q in (("ALL",e),("LONG",e[e.sd==1]),("SHORT",e[e.sd==-1])):
    print("#",side); b1=q[q.cell==4220]
    for c,z in q.groupby("cell"):
        r=ser(z,"real"); d=r-ser(b1,"real"); m=z.groupby("job").real.sum()/4; dm=m-b1.groupby("job").real.sum()/4; lo,hi=band(r); dl,dh=band(d); ph=(z.groupby("phase").real.sum()-b1.groupby("phase").real.sum())
        print(f"{N[c]:20s} model {z.net.sum()/4:+.0f} -> real {r.sum():+.0f} [{lo:+.0f}..{hi:+.0f}] ("+" ".join(f"{v:+.0f}" for v in m)+f"), known {z.ok.mean():.1%}"+("" if c==4220 else f" | minus B1: model {(z.net.sum()-b1.net.sum())/4:+.0f}, real {d.sum():+.0f} [{dl:+.0f}..{dh:+.0f}] ("+" ".join(f"{v:+.0f}" for v in dm)+") phases "+" ".join(f"{v:+.0f}" for v in ph)))
e.to_pickle("obqs-exits.pkl")
