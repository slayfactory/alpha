import pandas as pd, numpy as np
o="/data/tk1125/top-loss/"; p=pd.read_csv(o+"pos.csv"); l=pd.read_csv(o+"lots.csv"); K=["job","coin","pos","sd"]
l=l.merge(p[K+["t0","v24","v60","net","n"]].rename(columns={"net":"pnet"}),on=K); l["dt"]=l.t_in-l.t0; l=l.sort_values(["t_in","lot"])
l["day"]=(l.t0+4*3600000)//86400000; idx=l.groupby(K).ngroup(); P=l.pnet.groupby(idx).first()
W=set(P.sort_values().index[:100]); B=set(P.sort_values().index[-100:])
rng=np.random.default_rng(1)
def rep(nm,keep):
    k=l[keep]; x=k.net.groupby(idx[keep]).sum(); dr=l[~keep]
    d=-dr.groupby("job").net.sum(); dd=-dr.groupby("day").net.sum(); cc=-dr.groupby("coin").net.sum()
    boot=dd.values[rng.integers(0,len(dd),(4000,len(dd)))].sum(1) if len(dd) else np.zeros(1)
    print(f"{nm:34s} lots {keep.sum():4d} net {k.net.sum():6.0f} win {x[x>0].sum():6.0f} loss {x[x<0].sum():7.0f} worst50 {x.sort_values().head(50).sum():6.0f} | cut lots {len(dr):4d} d {-dr.net.sum():6.0f} by month {[round(v) for v in d]} days up/down {(dd>0).sum()}/{(dd<0).sum()} coins {(cc>0).sum()}/{(cc<0).sum()} w/o best coin {cc.sum()-cc.max():.0f} w/o best day {dd.sum()-dd.max():.0f} boot5-95 {np.percentile(boot,5):.0f}..{np.percentile(boot,95):.0f}")
al=pd.Series(True,index=l.index); rep("book",al)
print("late lots by delay after the first fill"); b=pd.cut(l.dt,[-1,0,100,250,500,1000,2000,5000,1e12]); print(l.groupby(b,observed=True).agg(n=("net","size"),net=("net","sum"),win=("net",lambda s:s[s>0].sum()),loss=("net",lambda s:s[s<0].sum()),bps=("bps","mean")).round(1).to_string())
for T in(100,250,500,1000,2000): rep(f"cancel the rest after {T} ms",l.dt<=T)
for v in(20e6,40e6,82e6,180e6): rep(f"day volume >= {v/1e6:.0f}M",l.v24>=v)
for v in(1e6,2.4e6,5.7e6): rep(f"hour volume >= {v/1e6:.1f}M",l.v60>=v)
rep("day>=82M + cancel 500",(l.v24>=82e6)&(l.dt<=500)); rep("day>=82M + cancel 100",(l.v24>=82e6)&(l.dt<=100))
o_=l.groupby(K).cumcount()
for c in(1,2,3,4,5,6): rep(f"at most {c} lots",o_<c)
rep("cancel 500 + at most 5",(l.dt<=500)&(o_<5)); rep("day>=82M + cancel 500 + max 5",(l.v24>=82e6)&(l.dt<=500)&(o_<5))
d=pd.Series(l.v24.values,index=l.coin).groupby(level=0).median(); print("worst coins median day volume M",(d[["AKEUSDT","PTBUSDT","PORTALUSDT","QUSDT","AGTUSDT","AINUSDT","POWERUSDT"]]/1e6).round(0).to_dict())
