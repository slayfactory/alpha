# Glue: review tables over stored lots and stored orders; no tape, no book, no rule rests on it.
from base import *
L=pd.read_pickle(P+"lots4.pkl"); z=pd.read_pickle(O+"/z2.pkl"); k=["phase","coin","sd","t_in_ms"]; z["phase"]=z.phase.astype(int)
L=L.merge(z[k+["rep"]].drop_duplicates(k),on=k,how="left"); print("rep",L.rep.value_counts(dropna=False).to_dict())
s=L.arr_since1.notna(); n=L.arr_since1.isna()&L.arr_m0.notna()
print("## a 1%+ row that way in the 60 s before the ARRIVAL (known in time; a row is known 250 ms after its stamp: 'k')"); kn=s&(L.arr_since1>=250)
def dd4(q): return round(np.mean([dd(g) for _,g in q.groupby("phase")]),1)
print("yes",mb(L[s]),"dd",dd4(L[s])); print("no",mb(L[n]),"dd",dd4(L[n])); print("diff no - yes",diff(L[n],L[s])); print("yes, k",mb(L[kn])); print("diff rest - k",diff(L[~kn],L[kn]),"dd of the rest",dd4(L[~kn]))
for w in (5,10,20,30,60): q=L.arr_since1<=w*1000; print("window",w,"yes",mb(L[q]),"| diff",diff(L[~q],L[q]))
s3=L.arr_since03.notna(); print("row 0.3%+ in 60 s: yes",mb(L[s3]),"\n no",mb(L[~s3&L.arr_m0.notna()]))
print("## beside word 3 of the frozen page (first / repeated)"); 
for r in L.rep.dropna().unique(): print(" rep",r,"row yes",mb(L[s&(L.rep==r)]),"\n        row no",mb(L[n&(L.rep==r)]))
print("rep alone",[ (r,mb(L[L.rep==r])) for r in L.rep.dropna().unique()])
b60=L.arr_back60; print("## the mark's own way in the 60 s before, %");
for a,b in ((-99,0),(0,.5),(.5,1),(1,2),(2,4),(4,99)): print(a,b,mb(L[(b60>=a)&(b60<b)]))
c=L.coin.value_counts(); q=L[s]; print("without BTWUSDT: yes",mb(q[q.coin!="BTWUSDT"]),"\n no",mb(L[n&(L.coin!="BTWUSDT")])); print("placebo: the same split by the hour's crowd: not run")
print("## stops: hold over 250 ms, ms of the second"); q=L[(L.how==4)&(L.t_out_ms-L.t_in_ms>250)]; print(len(q)/4,(pd.cut(q.t_out_ms%1000,[0,50,250,500,750,1000],right=False).value_counts(normalize=True,sort=False)*100).round(1).tolist(),"with 1%+ row",mb(q[(q.out_m0>=1)&q.out_dt0.between(50,249)]))
u=q.drop_duplicates(["coin","t_out_ms"]); print("different stops",len(u),"in 50-250:",u.t_out_ms.mod(1000).between(50,249).sum(),"coin-days",u.cd.nunique())
f=L.drop_duplicates(["coin","t_in_ms"]); print("different fills",len(f),"in 50-250:",f.t_in_ms.mod(1000).between(50,249).sum(),"with 1%+ row",(f.fill_m0>=1).sum(),"of them 50-249",((f.fill_m0>=1)&f.fill_dt0.between(50,249)).sum(),"one grid",[len(x) for _,x in L.groupby("phase")])
r=np.random.default_rng(1); 
for nm,x,cc in (("fills",f,"t_in_ms"),("stops",u,"t_out_ms")):
    g=x.assign(h=x[cc].mod(1000).between(50,249)).groupby("cd").h.agg(["sum","size"]).values; i=r.integers(0,len(g),(4000,len(g))); y=g[i].sum(1); print(nm,"share 50-250 %.1f"%(100*g[:,0].sum()/g[:,1].sum()),np.round(np.percentile(100*y[:,0]/y[:,1],[2.5,97.5]),1))
print("## MAE 1R+ but out by the MACD",((-L.mae_bps/100/L.r_pct>=1)&(L.how==30)).sum()/4,"; stop cost R in hours of 20+ coins / others",(L.usd/5)[(L.how==4)&(L.hc>=20)].describe().round(2).to_dict(),(L.usd/5)[(L.how==4)&(L.hc<20)].describe().round(2).to_dict())
print("hours 20+ without 23 Oct 19 h",mb(L[(L.hc>=20)&(L.hr!=L.hr[(L.day==B0+22)&(L.hc>=20)].iloc[0])]),"| all but 20+",mb(L[L.hc<20]),"dd",dd4(L[L.hc<20]),"| 20+",dd4(L[L.hc>=20]))
