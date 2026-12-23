# TK-1125 batch 15: the second prick and the ladder books: the same blows or additional ones? and the overlap of A1 with A2; days correlation
import pandas as pd,numpy as np; from gtag import tag
A=pd.read_pickle("react5.pkl"); A=A[(A.X==.04)&(A.kind=="B")&(A.dp==0)&(A.W==300)&(A.wt<=5000)]
R=tag(pd.read_pickle("react3.pkl")); R=R[R.gate&(R.X==.04)&(R.la==50)&(R.dp==.005)]
k=lambda D:set(zip(D.coin,D.sd,D.t0)); a,b=k(A),k(R); both=a&b; print("A1 blows",len(a),"A2 blows",len(b),"both",len(both))
for n,s in (("A1 where A2 filled too",[x in both for x in zip(A.coin,A.sd,A.t0)]),("A1 only",[x not in both for x in zip(A.coin,A.sd,A.t0)])): x=A[s]; print(n,len(x),f"{x.usd.mean():+.2f} {x.usd.sum():+.0f}",x.groupby("job").usd.sum().round(0).to_dict())
for n,s in (("A2 where A1 filled too",[x in both for x in zip(R.coin,R.sd,R.t0)]),("A2 only",[x not in both for x in zip(R.coin,R.sd,R.t0)])): x=R[s]; print(n,len(x),f"{x['12|usd'].mean():+.2f} {x['12|usd'].sum():+.0f}",x.groupby("job")["12|usd"].sum().round(0).to_dict())
