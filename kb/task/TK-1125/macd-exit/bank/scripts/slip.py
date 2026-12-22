# TK-1125: the market exit of a whole position against the depth really standing there (Binance bookDepth, $ within 0.2 / 1 / 2 % of the price, a snapshot every 30 s), for every exit of the stored books and of the ladder run; the model charges last print - 2 ticks whatever the size
# walk: $ spread evenly inside 0..0.2 % and 0.2..1 %, 1..2 % ...; the cost over the model = walk - (2 ticks, already charged)
import sys; sys.path.insert(0,"/data/tk1125/top-loss")
import numpy as np,pandas as pd,datetime as dt,os,zipfile,glob
from multiprocessing import Pool
O="/data/tk1125/micro"; DAY=86400000; DD=lambda k:str(dt.date(1970,1,1)+dt.timedelta(days=int(k))); LV=np.array([0,.2,1,2,3,4,5])/100
def one(a):
    (c,d),x=a; L=[]
    for k in (d,d+1):
        f=f"{O}/bookDepth/{c}-{DD(k)}.zip"
        if os.path.exists(f): z=zipfile.ZipFile(f); L.append(pd.read_csv(z.open(z.namelist()[0])))
    if not L: return x.assign(slip=np.nan)
    b=pd.concat(L); b["t"]=(pd.to_datetime(b.timestamp)-pd.Timestamp(0)).dt.total_seconds()*1000; b=b.pivot_table(index="t",columns="percentage",values="notional",aggfunc="last"); bt=b.index.values; C=[float(v) for v in b.columns]; out=[]
    if .2 not in C or -.2 not in C: return x.assign(slip=np.nan)
    B={s:b[[s*v for v in (.2,1,2,3,4,5)]].values for s in (-1,1)}
    for to,sd,need in zip(x.t_out_ms,x.sd,x.need):
        k=np.searchsorted(bt,to,"right")-1
        if k<0 or to-bt[k]>120000: out.append(np.nan); continue
        h=np.concatenate([[0],B[-1 if sd>0 else 1][k]]); h=np.maximum.accumulate(np.nan_to_num(h)); n=min(need,h[-1]); g=np.minimum(np.diff(h),np.maximum(n-h[:-1],0)); w=np.diff(h); dep=(g*(LV[:-1]+(LV[1:]-LV[:-1])*np.where(w>0,g/np.maximum(w,1e-9),0)/2)).sum()+(need-n)*.05
        out.append(1e4*dep/need)
    return x.assign(slip=out)
def load(paths,cells):
    L=[]
    for ph,p in paths: x=pd.read_csv(p,sep="\t",usecols=lambda c:c in ("cell","job","ep","coin","pos","sd","t_in_ms","p_in","t_out_ms","p_out","net_usd")); L.append(x[x.cell.isin(cells)&~x.coin.str.startswith("LYN")].assign(phase=ph))
    return pd.concat(L,ignore_index=True)
if __name__=="__main__":
    two=load([(p,f"/data/tk1125/two-set/p{p}/fills.tsv") for p in (0,250,500,750)],[4034,4005]); lad=glob.glob("/data/tk1125/ladder/p*/fills.tsv"); print(lad)
    if lad: two=pd.concat([two,load([(int(f.split("/p")[-1].split("/")[0]),f) for f in lad],[4301,4350,4351,4352])],ignore_index=True)
    k=["cell","phase","job","coin","pos","sd","t_out_ms"]; two["w"]=500.; e=two.groupby(k).agg(need=("w","sum"),lots=("w","size"),net=("net_usd","sum"),t0=("t_in_ms","min")).reset_index(); e["d"]=e.t_out_ms//DAY; K=list(e.groupby(["coin","d"]))
    with Pool(6) as P: e=pd.concat(P.imap_unordered(one,K,chunksize=4),ignore_index=True)
    e.to_pickle("slip.pkl"); e["us"]=-e.slip*e.need/1e4
    m=pd.read_pickle("fb-ex.pkl"); 
    for ce,x in e.groupby("cell"):
        s=x.us.sum()/4; print(f"cell {ce}: book {x.net.sum()/4:+.0f} | exits {len(x)//4} a phase, depth known {x.slip.notna().mean():.0%} | cost of size {s:+.0f} $ a phase | "+" ".join(f"{j}: {x.net[x.job==j].sum()/4:+.0f}{x.us[x.job==j].sum()/4:+.0f}" for j in sorted(x.job.unique()))+" | by lots at one exit: "+" ".join(f"{a}-{b_}: {h.slip.mean():.1f} bps {h.us.sum()/4:+.0f} $ (book {h.net.sum()/4:+.0f})" for a,b_ in ((1,1),(2,2),(3,5),(6,99)) for h in [x[x.lots.between(a,b_)]]))
