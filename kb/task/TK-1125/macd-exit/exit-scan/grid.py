# 0.25-s grid around every position of cell 4034 (4 phases): 200 s before the last fill .. 180 s after
import storm as S,numpy as np,pandas as pd
from multiprocessing import Pool
A,B,ST=800,720,250
def one(a):
    (c,d),g=a; d=int(d); mn,mx=g.t_in_ms.min(),g.t_in_ms.max(); ds=[d]+([d-1] if mn-d*S.DAY<260000 else [])+([d+1] if mx+200000>(d+1)*S.DAY else []); parts=[x for x in (S.rd(c,k) for k in sorted(ds)) if x is not None]; O=[]
    if not parts: return O
    t,p,q,bm=[np.concatenate(x) for x in zip(*parts)]; u=p*q; cb=np.concatenate([[0],np.cumsum(u*(1-bm))]); cs=np.concatenate([[0],np.cumsum(u*bm)])
    for (ph,job,pos,sd),x in g.groupby(["phase","job","pos","sd"]):
        x=x.sort_values("t_in_ms"); tl=int(x.t_in_ms.iloc[-1]); t0=int(x.t_in_ms.iloc[0]); e0=(tl-125)//ST*ST+125+ST   # end of the bar that holds the last fill
        E=e0+ST*np.arange(-A,B); i=np.searchsorted(t,E,"left"); j=np.searchsorted(t,E+100,"right"); k=np.maximum(i-1,0); pr=p[k]; i0=np.concatenate([[np.searchsorted(t,E[0]-ST,"left")],i[:-1]])
        hi=pr.copy(); lo=pr.copy()
        for m in np.flatnonzero(i>i0): z=p[i0[m]:i[m]]; hi[m]=z.max(); lo[m]=z.min()
        pa=x.p_in.mean(); po=x.p_out.iloc[-1]; te=int(x.t_out_ms.max()); pe=p[max(np.searchsorted(t,te,"right")-1,0)]
        O.append((dict(phase=ph,job=job,coin=c,pos=pos,sd=sd,t0=t0,tl=tl,te=te,e0=e0,n=len(x),net=x.net_usd.sum(),pa=pa,p1=x.p_in.iloc[0],ce=x.centre.iloc[0],slip=max(0,1e4*sd*(pe/po-1))),np.stack([pr,p[np.maximum(j-1,0)],hi,lo,cb[i]-cb[i0],cs[i]-cs[i0],(i-i0).astype(float)]).astype(np.float64)))
    return O
if __name__=="__main__":
    F=pd.concat([(lambda f:f[f.cell==4034])(pd.read_csv(f"/data/tk1125/two-set/{x}/fills.tsv",sep="\t")) for x in("p0","p250","p500","p750")]); F["d"]=F.groupby(["phase","job","coin","pos","sd"]).t_in_ms.transform("min")//S.DAY; M=[];G=[]
    with Pool(6) as pool:
        for a in pool.imap_unordered(one,[(k,g) for k,g in F.groupby(["coin","d"])],chunksize=4):
            for m,g in a: M.append(m);G.append(g)
    pd.DataFrame(M).to_pickle("/data/tk1125/top-loss/gmeta.pkl"); np.save("/data/tk1125/top-loss/grid.npy",np.stack(G)); print("done",len(M))
