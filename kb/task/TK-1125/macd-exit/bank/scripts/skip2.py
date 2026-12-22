# where the order of the bounce entry stands against the slow centre of the price; shared / not shared with the ladder
import pandas as pd,numpy as np,pickle,sys
T="/data/tk1125/top-loss/"; A=pd.read_pickle(T+"react9ra.pkl"); e=A[(A.ex=="p12")&(A.life=="e6")&(A.Z==.02)&(A.N==1)].drop_duplicates(["coin","sd","t0"]).reset_index(drop=True); e["px"]=500/e.coins
C=pd.concat([pd.read_csv(f"/data/tk1125/two-set/p{h}/fills.tsv",sep="\t",usecols=["cell","coin","sd","level","centre","t_in_ms","net_usd"]).query("cell==4034").assign(phase=h) for h in (0,250,500,750)]); C=C[~C.coin.str.startswith("LYN")]
G={k:g for k,g in C.groupby(["coin","sd"])}; GC={k:g.sort_values("t_in_ms") for k,g in C.groupby("coin")}
sh=[]
for a in e.itertuples():
    g=G.get((a.coin,a.sd)); sh.append(bool(g is not None and ((g.t_in_ms>=a.t0-2000)&(g.t_in_ms<=a.tf+2000)).any()))
e["shared"]=sh; out=[]; chk=[]
for k in range(3):
    W=pickle.load(open(f"/data/tk1125/critic-blow/win-{k}.pkl","rb"))
    for i,a in e.iterrows():
        w=W.get((a.coin,a.t0//86400000))
        if w is None: continue
        t,p=w[0],w[1]; j=np.searchsorted(t,a.t0)
        def ema(tau,at):
            s=np.arange(at-8*60000,at,250); q=np.searchsorted(t,s,"right")-1; m=q>=0
            if m.sum()<240: return np.nan
            x=p[q[m]]; wg=np.exp(-(at-s[m])/tau/1000); return (x*wg).sum()/wg.sum()
        b=int(a.t0)-1000; c=ema(228.57,b); r=p[max(np.searchsorted(t,b,"right")-1,0)]
        h=p[(t>=a.t0-600000)&(t<b)]; out.append((i,a.sd*(c/a.px-1)*100,a.sd*(r/c-1)*100,a.sd*(r/a.px-1)*100,(h.max()/h.min()-1)*100 if len(h) else np.nan))
    for (c,),g in C[C.phase==0].groupby(["coin"]):
        for z in g.sample(min(3,len(g)),random_state=1).itertuples():
            w=W.get((c,z.t_in_ms//86400000))
            if w is None: continue
            t,p=w[0],w[1]; s=np.arange(z.t_in_ms-480000,z.t_in_ms-1000,250); q=np.searchsorted(t,s,"right")-1
            if (q<0).any(): continue
            wg=np.exp(-(z.t_in_ms-s)/228570.); chk.append(100*((p[q]*wg).sum()/wg.sum()/z.centre-1))
    del W
o=pd.DataFrame(out,columns=["i","dist","off","move","rng"]).set_index("i"); e=e.join(o); print("my centre against the engine's on ladder fills, %:",pd.Series(chk).describe(percentiles=[.1,.5,.9]).round(2).to_dict())
for nm,q in (("shared",e[e.shared]),("not shared",e[~e.shared])): print(nm,len(q),f"{q.usd.sum():+.0f} $ | order against the centre, %: "+" / ".join(f"{x:.2f}" for x in q.dist.quantile([.1,.25,.5,.75,.9]))+" | price a second before the blow against the centre (plus = on the far side): "+" / ".join(f"{x:.2f}" for x in q.off.quantile([.1,.25,.5,.75,.9])))
b=pd.cut(e.dist,[-99,0,2.5,5,10,99]); print(e.groupby([b],observed=True).agg(n=("usd","size"),usd=("usd","sum"),each=("usd","mean"),shared=("shared","mean")).round(2)); print(e.groupby([b,"sd"],observed=True).usd.agg(["size","sum"]).round(0).T.to_string()); print(e.groupby([b,"job"],observed=True).usd.sum().unstack().round())
e.to_pickle(T+"skip2.pkl")
