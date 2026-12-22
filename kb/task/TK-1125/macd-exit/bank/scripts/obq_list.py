# the query list: around every first fill of the stored books and of the ladder run, and of every «no ladder» event of 3 % and more, and at every exit
import pandas as pd,numpy as np,glob
OFF=[-60000,-30000,-10000,-5000,-2000,-1000,-500,-200,-100,-50,-25,0,25,50,75,100,200,300,500,1000,2000,3000,5000,10000,20000,30000]
def ld(p,cells): x=pd.read_csv(p,sep="\t",usecols=["cell","job","coin","pos","sd","t_in_ms","t_out_ms"]); return x[x.cell.isin(cells)&~x.coin.str.startswith("LYN")]
L=[ld(f"/data/tk1125/two-set/p{p}/fills.tsv",[4034,4005]) for p in (0,250,500,750)]+[ld(f"/data/tk1125/ladder/p{p}/fills.tsv",[4301,4350,4351,4352]) for p in (0,250,500,750)]
D=[]; t0=[]
for x in L: D+=[x[["coin","t_out_ms"]].rename(columns={"t_out_ms":"T"})]; t0.append(x.groupby(["cell","job","coin","pos"]).agg(coin=("coin","first"),T=("t_in_ms","min")))
R=pd.read_pickle("react.pkl"); R=R[(R["X"]>=.03)&(R["dp"]<=.01)]; t0.append(R[["coin","t0"]].rename(columns={"t0":"T"}))
for k in ("12","20","6"): D.append(pd.DataFrame({"coin":R.coin,"T":(R[k+"|te"]+100).astype("int64")}))
t0=pd.concat([x[["coin","T"]].reset_index(drop=True) for x in t0]).drop_duplicates(); print("events",len(t0))
for o in OFF: D.append(pd.DataFrame({"coin":t0.coin,"T":t0["T"]+o}))
Q=pd.concat(D,ignore_index=True).drop_duplicates(); Q["T"]=Q["T"].astype("int64"); Q.to_pickle("obq-list.pkl"); print("queries",len(Q),"coin-hours",len(set(zip(Q.coin,Q["T"]//3600000))))
