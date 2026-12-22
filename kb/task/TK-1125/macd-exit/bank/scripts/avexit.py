# TK-1125, owner: «тут надо конкретно разобраться как убрать лавины». What to DO with an avalanche once it is seen: known live at the K-th limit filled within 1 s of the first (tk), acted on 100 ms later. Lots of the position filled after the act are cancelled. Stored lots, 4 phases, the tape for prices.
# market = all out by market | back s = a reduce limit at the share s of the blow back (maker, the tape must trade through it; already past it = by market), else the book's own exit | new low = by market when the price goes 0.1 % beyond the extreme seen by the act | weak T = by market at T s if less than 35 % is back (a timer: control only)
import sys; sys.path.insert(0,"/data/tk1125/top-loss")
import storm as S,numpy as np,pandas as pd
from multiprocessing import Pool
DAY=86400000; CE=[int(x) for x in sys.argv[2].split(",")]; SRC=sys.argv[1]; KS=(3,4,6)
def load():
    L=[]
    for p in (0,250,500,750):
        d=pd.read_csv(f"{SRC}/p{p}/fills.tsv",sep="\t"); d=d[d.cell.isin(CE)&~d.coin.str.startswith("LYN")]; d["phase"]=p; L.append(d)
    d=pd.concat(L,ignore_index=True); k=["cell","phase","job","coin","pos"]; d=d.sort_values(k+["t_in_ms","rung"]).reset_index(drop=True); g=d.groupby(k); d["i"]=g.cumcount()+1; d["t0"]=g.t_in_ms.transform("min"); d["g"]=g.ngroup(); d["n1"]=((d.t_in_ms-d.t0)<=1000).groupby(d.g).transform("sum"); return d
def one(a):
    (c,day),x=a; day=int(day); parts=[y for y in (S.rd(c,day),S.rd(c,day+1) if x.t_out_ms.max()>=(day+1)*DAY-70000 else None) if y is not None]; O=[]
    t,p=[np.concatenate([y[i] for y in parts]) for i in (0,1)]; tick=np.diff(np.unique(p[:200000])); tick=tick[tick>1e-12].min()
    for gi,z in x.groupby("g"):
        sd=z.sd.iloc[0]; t0=z.t0.iloc[0]; te=z.t_out_ms.max(); i0=np.searchsorted(t,t0); a0=max(np.searchsorted(t,t0-1000,"right")-1,0); p0=p[a0]; tin=z.t_in_ms.values; pin=z.p_in.values; base=z.net_usd.values; out=z.t_out_ms.values
        ie=np.searchsorted(t,te+1000,"right"); T=t[a0:ie]; Y=sd*(p[a0:ie]/p0-1); mk=lambda ta:max(np.searchsorted(T,ta,"right")-1,0)
        def leave(ta,px,fee):      # every lot open at ta leaves at px; later ones never were; earlier-closed ones stay
            r=base.copy(); op=(tin<=ta)&(out>ta); r[op]=500*(sd*(px/pin[op]-1)-fee/1e4); r[tin>ta]=0; return r.sum()
        mkt=lambda ta:leave(ta,p0*(1+sd*Y[mk(ta)])-sd*2*tick,4.9)
        for K in KS:
            if (tin-t0<=1000).sum()<K: continue
            tk=np.sort(tin)[K-1]; ta=tk+100; j=mk(ta); r=dict(g=gi,K=K,base=base.sum(),dep=Y[:j+1].min()*100)
            for q in (0,150,400,900,2900): r[f"market {q+100} ms"]=mkt(ta+q) if ta+q<te else base.sum()
            for s in (.2,.35,.5,.65,.8):
                lv=(1-s)*Y[:j+1].min()
                if Y[j]>=lv: v=mkt(ta)
                else:
                    h=np.flatnonzero((Y>lv+1e-9)&(T>ta)&(T<te)); v=leave(T[h[0]],p0*(1+sd*lv),2.8) if len(h) else base.sum()
                r[f"back {s:.2f}"]=v
            for w in (0,400,900):   # stop beyond the extreme seen by the act + w
                j2=mk(ta+w); lv=Y[:j2+1].min()-.001; h=np.flatnonzero((Y<=lv)&(T>ta+w)&(T<te)); r[f"new low, extreme by {w+100} ms"]=mkt(T[h[0]]+100) if len(h) and T[h[0]]+100<te else base.sum()
            for T_ in (1,2,3,5,10):
                j3=mk(t0+T_*1000); r[f"weak {T_} s"]=mkt(t0+T_*1000+100) if t0+T_*1000+100<te and 1-Y[j3]/Y[:j3+1].min()<.35 else base.sum()
            O.append(r)
    return O
if __name__=="__main__":
    d=load(); d["day"]=(d.t0-2000)//DAY
    e=1e4*d.sd*(d.p_out/d.p_in-1)-d.net_bps; print("cost between p_out and net, bps:",e.quantile([.05,.5,.95]).round(2).tolist(),"usd per bps",(d.net_usd/d.net_bps).median())
    a=d[d.n1>=min(KS)]; L=[]
    with Pool(6) as P:
        for o in P.imap_unordered(one,list(a.groupby(["coin","day"])),chunksize=2): L+=o
    r=pd.DataFrame(L).merge(d.drop_duplicates("g")[["g","cell","phase","job","coin","sd","t0"]],on="g"); r.to_pickle(f"avexit-{'-'.join(map(str,CE))}.pkl"); r["b"]=(r.t0+4*3600000)//DAY//3; bs=sorted(((d.t0+4*3600000)//DAY//3).unique()); ix=np.random.default_rng(1).integers(0,len(bs),(3000,len(bs)))
    V=[c for c in r if c.split()[0] in ("market","back","new","weak")]
    for ce in CE:
        B=d[d.cell==ce]; print(f"\n#### cell {ce}: book {B.net_usd.sum()/4:+.0f} $ a phase")
        for K in KS:
            x=r[(r.cell==ce)&(r.K==K)]; print(f"\n{K}+ limits within 1 s: {len(x)/4:.0f} a phase, the book's own exit {x.base.sum()/4:+.0f} $")
            for v in V:
                D=x[v]-x.base; f=D.groupby(x.b).sum().reindex(bs,fill_value=0).values/4; q=np.quantile(f[ix].sum(1),(.025,.975)); s=lambda m:D[m].sum()/4
                print(f"  {v:28s} {x[v].sum()/4:+6.0f} | gain {s(D==D):+6.0f} [{q[0]:+.0f}..{q[1]:+.0f}] | "+" ".join(f"{s(x.job==j):+.0f}" for j in sorted(B.job.unique()))+f" | L {s(x.sd>0):+.0f} S {s(x.sd<0):+.0f} | phases "+" ".join(f"{D[x.phase==p].sum():+.0f}" for p in (0,250,500,750))+f" | worst {x[v].min():.0f}")
