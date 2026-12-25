# Glue: part A of the review, the two cells against each other and the delay; stored lots only, no sign of the page H-555, no rule rests on it.
exec(open("pa.py").read().split('print("## months")')[0])
def fl(X,v="money"): c=np.r_[0,X.sort_values("at")[v].cumsum().values]; return (np.maximum.accumulate(c)-c).max()
idx=[b-1 for b in OPEN]; r=np.random.default_rng(1); dr=r.integers(0,14,(3000,14)); A={}
for k,X in (("n",W),("z",Z)):
    for b in idx: q=X[X.blk==b].sort_values("at"); A[k,b]=q.money.values; A[k,b,"d"]=np.array([q.money[q.day==d].sum() for d in days if (d-B0)//3==b])
o=[]
for i in dr:
    e=[]
    for k in "nz":
        c=np.r_[0,np.concatenate([A[k,idx[j]] for j in i]).cumsum()]; d=np.concatenate([A[k,idx[j],"d"] for j in i]); e+= [c[-1],(np.maximum.accumulate(c)-c).max(),d.mean()/d.std()]
    o.append(e)
o=np.array(o); print("redrawn: named $ %.0f fall %.0f p95 %.0f | 2 pushes $ %.0f fall %.0f p95 %.0f"%(o[:,0].mean(),o[:,1].mean(),np.percentile(o[:,1],95),o[:,3].mean(),o[:,4].mean(),np.percentile(o[:,4],95)),"| 2 pushes falls less in %.0f of 100, mean/SD larger in %.0f, $ at an equal fall larger in %.0f"%(100*(o[:,4]<o[:,1]).mean(),100*(o[:,5]>o[:,2]).mean(),100*(o[:,3]/o[:,4]>o[:,0]/o[:,1]).mean())); print("deposit lost once (fall >= 500): named %.1f, 2 pushes %.1f of 100"%(100*(o[:,1]>=500).mean(),100*(o[:,4]>=500).mean()))
print("same rows in both:",len(set(zip(W.coin,W.s))&set(zip(Z.coin,Z.s)))); m=W.merge(Z,on=["coin","s"],suffixes=("","_z")); d=m.money-m.money_z; print("on them named %.3f 2 pushes %.3f, differ %.3f"%(m.money.mean(),m.money_z.mean(),d.mean()))
print("without 23-24 Oct: named",two(W[~W.day.isin([B0+22,B0+23])]),"fall %.0f"%fl(W[~W.day.isin([B0+22,B0+23])]),"| 2 pushes",two(Z[~Z.day.isin([B0+22,B0+23])]),"fall %.0f"%fl(Z[~Z.day.isin([B0+22,B0+23])]))
print("level walk / delay: money",two(W),"| -0.04",W.money.mean()-.04); 
for c in ("money_cut","money_50","money_100","money_print"): print(c,two(W,c),"| paired loss a lot",two(W.assign(q=W.money-W[c]),"q"),"| 2 pushes",two(Z,c))
for thr in (0,.3): 
    a=np.polyfit([0,50,100],[W.money.mean(),W.money_50.mean(),W.money_100.mean()],1); print("straight line: $ a lot per 10 ms",round(a[0]*10,4),"zero at + ms",round(-a[1]/a[0])); break
b=W.groupby("blk")[["money","money_50","money_100"]].mean().round(2); print("blocks above 0: ",(W.groupby("blk").money.sum()>0).sum(),(W.groupby("blk").money_50.sum()>0).sum(),(W.groupby("blk").money_100.sum()>0).sum(),"of",W.blk.nunique())
c=W.groupby("coin").money.agg(["sum","size"]); print("coins above 0",(c["sum"]>0).sum(),"of",len(c),"top 5 coins' $",c["sum"].nlargest(5).round(0).to_dict()); print("top 10 lots",W.money.nlargest(10).sum().round(0),"last quarter of the days (from 30 Nov)",W.money[W.day>=B0+60].sum().round(0),"best month %.0f"%(100*W.groupby("mo").money.sum().max()/W.money.sum()))
