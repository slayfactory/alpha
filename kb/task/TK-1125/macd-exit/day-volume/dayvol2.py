# TK-1125, owner: «можно срезать дохуищу бессмысленных сделок поставив от 70 лямов дейли вольюм». Volume of the 24 h before the blow, stored positions of 4 phases, $ a phase
import pandas as pd,numpy as np
s=pd.read_pickle("/data/tk1125/top-loss/storm.pkl"); o=s[["phase","coin","sd","t0","v24","v60","n"]]
rng=np.random.default_rng(1)
def book(cell):
    L=[]
    for p in (0,250,500,750):
        d=pd.read_csv(f"/data/tk1125/two-set/p{p}/fills.tsv",sep="\t"); d=d[(d.cell==cell)&~d.coin.str.startswith("LYN")]; d["phase"]=p; L.append(d)
    d=pd.concat(L); g=d.groupby(["phase","job","coin","pos"]).agg(sd=("sd","first"),t0=("t_in_ms","min"),n=("sd","size"),net=("net_usd","sum"),mae=("mae_bps",lambda x:x.sum()*.05),mfe=("mfe_bps",lambda x:x.sum()*.05)).reset_index(); return g
V=o.sort_values("t0")
for cell,nm in ((4034,"site book"),(4005,"exit 12/104/42")):
    g=book(cell).sort_values("t0")
    # the volume of the nearest blow of the coin within 10 min (24-h volume moves little)
    g=pd.merge_asof(g,V[["t0","coin","v24"]].drop_duplicates(["coin","t0"]).sort_values("t0"),on="t0",by="coin",direction="nearest",tolerance=600000); miss=g.v24.isna().sum(); g=g.dropna(subset=["v24"]); g["b"]=(g.t0+4*3600000)//86400000//3; g["v"]=g.v24/1e6
    print(f"\n#### {nm}: {len(g)/4:.0f} positions, {g.net.sum()/4:+.0f} $; no volume {miss/4:.0f}")
    def row(t,m):
        x=g[m]; bl=x.groupby("b").net.sum().reindex(sorted(g.b.unique()),fill_value=0).values/4; q=np.quantile(bl[rng.integers(0,len(bl),(3000,len(bl)))].sum(1),(.025,.975)); e=x.sort_values("t0"); dd=np.mean([(lambda c:(np.maximum.accumulate(c)-c).max())(z.net.cumsum().values) for _,z in e.groupby("phase")])
        print(f"{t:14s} pos {len(x)/4:5.0f} lots {x.n.sum()/4:5.0f} | {x.net.sum()/4:+6.0f} $ [{q[0]:+.0f}..{q[1]:+.0f}] | "+" ".join("%+.0f"%(x[x.job==j].net.sum()/4) for j in sorted(g.job.unique()))+f" | L {x[x.sd>0].net.sum()/4:+.0f} S {x[x.sd<0].net.sum()/4:+.0f} | per lot {x.net.sum()/max(x.n.sum(),1):+.2f} | dd {dd:.0f} | wr {100*(x.net>0).mean():.0f} | MPP {x.mfe.mean():+.1f} MPU {x.mae.mean():+.1f} $ | coins {x.coin.nunique()}")
    row("all",g.v>=0)
    for a in (0,20,70):
        for b in (360,500,700,850,1000,1300): row(f"{a}-{b}",(g.v>=a)&(g.v<=b))
    for a,b in ((360,500),(500,700),(700,850),(850,1200),(1200,1e9),(850,1e9)): row(f"only {a}-{b:.0f}",(g.v>a)&(g.v<=b))
    x=g[g.v>850]; print("coins above 850:",(x.groupby("coin").net.agg(["size","sum"])/4).round(0).sort_values("sum").to_string()); print("worst positions above 850, $:",x.nsmallest(8,"net")[["phase","coin","sd","net"]].round(0).values.tolist())
