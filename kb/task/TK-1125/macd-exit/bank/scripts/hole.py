# TK-1125, owner: «если это прям механика, то давай туда тоже гипотезы ебанём». The hole: a blow empties one side of the book, the other side stays, and for some tens of ms the tape jumps between the two. Book 4034 / 4005, 4 phases, every position; sides from the taker flag: our side = the prints we trade against when we leave by market (long: sells at the bid), other side = where a resting exit would fill (long: buyers at the ask).
# per window W after the first fill: how far each side has gone, as a share of the extreme (0 = still at the old price, 1 = at the extreme); $ if everything leaves at W+100 ms by market; $ if a resting exit is put Lat ms after the last fill of the first burst at the other side's last price, kept T ms, then the book's own exit
import sys; sys.path.insert(0,"/data/tk1125/top-loss")
import storm as S,numpy as np,pandas as pd,avexit as A
from multiprocessing import Pool
DAY=86400000; WS=(20,50,100,250,500,1000,3000)
def one(a):
    (c,day),x=a; day=int(day); parts=[y for y in (S.rd(c,day),S.rd(c,day+1) if x.t_out_ms.max()>=(day+1)*DAY-70000 else None) if y is not None]; O=[]
    t,p,q,b=[np.concatenate([y[i] for y in parts]) for i in range(4)]; b=b>0; tick=np.diff(np.unique(p[:200000])); tick=tick[tick>1e-12].min()
    for gi,z in x.groupby("g"):
        sd=z.sd.iloc[0]; t0=z.t0.iloc[0]; te=z.t_out_ms.max(); a0=max(np.searchsorted(t,t0-1000,"right")-1,0); p0=p[a0]; tin=z.t_in_ms.values; pin=z.p_in.values; base=z.net_usd.values; out=z.t_out_ms.values
        ie=np.searchsorted(t,max(te,t0+5000)+200,"right"); T=t[a0:ie]; Y=sd*(p[a0:ie]/p0-1); own=b[a0:ie]==(sd>0); U=p[a0:ie]*q[a0:ie]; mk=lambda ta:max(np.searchsorted(T,ta,"right")-1,0)
        def leave(ta,px,fee):
            r=base.copy(); op=(tin<=ta)&(out>ta); r[op]=500*(sd*(px/pin[op]-1)-fee/1e4); r[tin>ta]=0; return r.sum()
        i0=np.searchsorted(T,t0); r=dict(g=gi,base=base.sum(),n1=z.n1.iloc[0],i1=((tin-t0)<=5).sum())
        oth=np.flatnonzero(~own); ow=np.flatnonzero(own)
        for W in WS:
            j=mk(t0+W); m=Y[:j+1].min(); k=np.searchsorted(oth,j,"right"); k2=np.searchsorted(ow,j,"right"); lo=oth[k-1] if k else 0; la=ow[k2-1] if k2 else 0; w=slice(i0,j+1)
            r[f"m{W}"]=m*100; r[f"o{W}"]=Y[lo]/m if m<0 else np.nan; r[f"s{W}"]=Y[la]/m if m<0 else np.nan
            s=oth[(oth>=i0)&(oth<=j)]; r[f"no{W}"]=len(s); r[f"omax{W}"]=(Y[s].max()/m if len(s) and m<0 else np.nan); r[f"uo{W}"]=U[s].sum()/max(U[w].sum(),1)      # how near the old price the other side still traded; its share of the $
            r[f"lv{W}"]=leave(t0+W+100,p0*(1+sd*Y[mk(t0+W+100)])-sd*2*tick,4.9) if t0+W+100<te else base.sum()
        for lat in (5,20,50,100):
            ta=t0+lat; j=mk(t0); k=np.searchsorted(oth,j,"right"); lv=Y[oth[k-1]] if k else 0.
            for sh in (1.,.75,.5):         # the limit at the other side's last price seen at the fill, or 3/4 / 1/2 of the way from the extreme to it
                L_=Y[:j+1].min(); L_=L_+sh*(lv-L_)
                for keep in (200,1000):
                    h=np.flatnonzero((T>=ta)&(T<=ta+keep)&(T<te)&(Y>L_+1e-9)); r[f"mk{lat}_{sh}_{keep}"]=leave(T[h[0]],p0*(1+sd*L_),2.8) if len(h) else base.sum(); r[f"hit{lat}_{sh}_{keep}"]=len(h)>0
        O.append(r)
    return O
if __name__=="__main__":
    d=A.load(); d["day"]=(d.t0-2000)//DAY; L=[]
    with Pool(6) as P:
        for o in P.imap_unordered(one,list(d.groupby(["coin","day"])),chunksize=4): L+=o
    pd.DataFrame(L).merge(d.drop_duplicates("g")[["g","cell","phase","job","coin","sd","t0"]],on="g").to_pickle("hole.pkl"); print("done",len(L))
