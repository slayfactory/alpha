# exits on the tape from the last fill: target k of the way to the centre (maker), time cap (taker +100 ms, the book's own slippage), adverse stop in units of depth
import idea_scan_feats as S,numpy as np,pandas as pd,sys
from multiprocessing import Pool
CAPS=(5,10,20,60,300); KS=(0,.3,.5,1.0); ST=(0,.5,1.0)
def one(a):
    (c,d),g=a; d=int(d); parts=[x for x in (S.rd(c,d-1) if (g.t_in_ms.min()-d*S.DAY)<3700000 else None,S.rd(c,d),S.rd(c,d+1) if g.t_out_ms.max()+400000>(d+1)*S.DAY else None) if x is not None]; P=[]
    if not parts: return P
    t,p,q,bm=[np.concatenate(x) for x in zip(*parts)]; px=lambda m:p[max(np.searchsorted(t,m,"right")-1,0)]
    for (ph,job,pos,sd),x in g.groupby(["phase","job","pos","sd"]):
        x=x.sort_values("t_in_ms"); t0=int(x.t_in_ms.iloc[0]); tl=int(x.t_in_ms.iloc[-1]); te=int(x.t_out_ms.max()); pa=x.p_in.mean(); po=x.p_out.iloc[-1]; ce=x.centre.iloc[0]; n=len(x)
        slip=max(0,1e4*sd*(px(te)/po-1)); r=dict(phase=ph,job=job,coin=c,pos=pos,sd=sd,slip=slip,tl=tl)
        for h in(300,600,1800,3600): r[f"pre{h}"]=-sd*1e4*(px(t0-10000)/px(t0-h*1000)-1)
        i0=np.searchsorted(t,tl,"right"); i1=np.searchsorted(t,tl+300000,"right"); z=p[i0:i1]; tz=t[i0:i1]; v=1e4*sd*(z/pa-1); dep=1e4*sd*(ce/pa-1)
        def first(m): h=np.flatnonzero(m); return h[0] if len(h) else 10**9
        tg={k:(first(v>k*dep) if k else 10**9) for k in KS}; st={s:(first(v<-s*dep) if s else 10**9) for s in ST}
        for cap in CAPS:
            e=px(tl+cap*1000+100)
            for k in KS:
                for s in ST:
                    a_,b_=tg[k],st[s]; ok=lambda i:i<10**9 and tz[i]<=tl+cap*1000
                    if ok(a_) and a_<=b_: y=k*dep-2.8
                    elif ok(b_): y=1e4*sd*(px(tz[b_]+100)/pa-1)-slip-4.9
                    else: y=1e4*sd*(e/pa-1)-slip-4.9
                    r[f"x{cap}_{k}_{s}"]=y*.05*n
        P.append(r)
    return P
if __name__=="__main__":
    F=pd.concat([(lambda f:f[f.cell==4034])(pd.read_csv(f"/data/tk1125/two-set/{x}/fills.tsv",sep="\t")) for x in("p0","p250","p500","p750")]); F["d"]=F.groupby(["phase","job","coin","pos","sd"]).t_in_ms.transform("min")//S.DAY; P=[]
    with Pool(4) as pool:
        for a in pool.imap_unordered(one,[(k,g) for k,g in F.groupby(["coin","d"])],chunksize=4): P+=a
    pd.DataFrame(P).to_pickle("/data/tk1125/top-loss/exits.pkl"); print("done",len(P))
