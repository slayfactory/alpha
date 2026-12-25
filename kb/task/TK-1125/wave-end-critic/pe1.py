# Glue: BLIND counts for H-560 over end.tsv (rows of rule 1, no $ column is read): T, N, where T sits, the wider forms of «owes». No rule rests on it.
import pandas as pd, numpy as np
S=pd.read_csv("end.tsv",sep="\t").sort_values(["coin","s"]).reset_index(drop=True); S["day"]=S.s//86400000; S["blk"]=(S.day-20727)//3; S["cd"]=S.coin+"_"+S.day.astype(str); S["mo"]=pd.to_datetime(S.s,unit="ms").dt.month
sd=pd.read_csv("rows1.tsv",sep="\t",header=None,names=["coin","s","side"]); S=S.merge(sd,on=["coin","s"]); hf=pd.read_csv("heldflag.tsv",sep="\t"); print("rows",len(S),"held mine",int(S.held.sum()),"same flag as the run's",int((S.merge(hf,on=["coin","s"]).held_y==S.held).sum()))
q=lambda x:x.quantile([.1,.25,.5,.75,.9]).round(2).tolist()
T=(S.prev_ok>0)&(S.prev_owes>=.3)&(S.owes.abs()<.05); S["T"]=T
lead={W:set() for W in (10000,60000)}
for c,g in S.groupby("coin"):
    s,h,w=g.s.values,g.held.values,g.side.values
    for i in np.where(h>0)[0]:
        for W in lead:
            k=[j for j in range(i+1,len(s)) if s[j]-s[i]<=W and h[j]==0 and w[j]==w[i]]
            if k: lead[W].add(g.index[k[0]])
S["L"]=S.index.isin(lead[10000]); S["L60"]=S.index.isin(lead[60000]); N=S["T"]&~S.L
def d(m,nm): z=S[m]; print(nm,"| rows",len(z),"coins",z.coin.nunique(),"coin-days",z.cd.nunique(),"blocks",z.blk.nunique(),"months",z.groupby("mo").size().to_dict(),"buy/sell",z.side.value_counts().to_dict(),"top",z.coin.value_counts().head(3).to_dict(),"23-24 Oct",int(z.day.isin([20749,20750]).sum()))
d(S["T"],"T"); d(S.L,"the lead's rows (10 s)"); d(N,"N = T without the lead"); d(S.L60&~S.L,"the 60 s window only"); print("of the lead in T",int((S.L&S["T"]).sum()),"| not in T:",S[S.L&~S["T"]][["coin","s","since_held","prev_ok","prev_held","prev_owes","owes"]].round(2).to_string(index=False)); print("N held themselves",int(S.held[N].sum()),"the held row before N is itself no row of rule 1",len(S[N])); print(S[N][["coin","s","held","since_held","prev_owes","prev_step","step","push"]].round(2).to_string(index=False))
print("## by the border: T at owes under 0.05 / 0.1 / 0.2 / anything not held",[int(((S.prev_ok>0)&(S.prev_owes>=.3)&(S.owes.abs()<b)).sum()) for b in (.05,.1,.2)],"former owed 0.5 / 1 / 2 and more",[int(((S.prev_ok>0)&(S.prev_owes>=b)&(S.owes.abs()<.05)).sum()) for b in (.5,1,2)]); print("rows not held that owe anything among rule 1",int(((S.held==0)&(S.owes.abs()>1e-3)).sum()))
O=~S["T"]&(S.held==0); f=pd.qcut(S.f60.rank(method="first"),5,labels=False); a=pd.qcut(S.run_s.rank(method="first"),3,labels=False); print("## T by fifths of the 60 s way",S["T"].groupby(f).sum().tolist(),"by thirds of the seconds since the run began",S["T"].groupby(a).sum().tolist(),"borders",S.run_s.quantile([.333,.667]).round(1).tolist()); print("seconds since the run began: T",q(S.run_s[S["T"]]),"others",q(S.run_s[O]))
for c in ("step","push","f1","gap","istep","back","f60","big","some","fu"): print("  %-6s T %s others %s"%(c,q(S[c][S["T"]]),q(S[c][O])))
print("## the row after T still 0.3 %% and more the run's way: T %.0f of 100, others not held %.0f, held %.0f"%tuple(100*(S.next[m]>=.3).mean() for m in (S["T"],O,S.held>0)),"| 1 %% and more: %.0f / %.0f / %.0f"%tuple(100*(S.next[m]>=1).mean() for m in (S["T"],O,S.held>0)))
Q=S[(S.held==0)&S.next.notna()]
for c in ("sp","fu"):
    Z=Q[Q[c].notna()]; b=pd.cut(Z[c],[-99,0,.3,1,2,4,99]); print("## owed by",c,"rows",len(Z),"coins",Z.coin.nunique(),"quant",q(Z[c])); print(pd.DataFrame({"n":Z.groupby(b).size(),"next 0.3+":(100*(Z.next>=.3).groupby(b).mean()).round(0),"next 1+":(100*(Z.next>=1).groupby(b).mean()).round(0),"next median":Z.next.groupby(b).median().round(2),"coin-days":Z.groupby(b).cd.nunique()}).T.to_string()); print("   rank corr with the next row",round(Z[c].corr(Z.next,method="spearman"),2),"with push",round(Z[c].corr(Z.push,method="spearman"),2),"with f1",round(Z[c].corr(Z.f1,method="spearman"),2),"run_s",round(Z[c].corr(Z.run_s,method="spearman"),2))
for nm,m in (("E1 spot owes under 0.3 now",S.sp<.3),("E1b spot under 0.3 now, 0.3+ at the row before",(S.sp<.3)&(S.sp_prev>=.3)),("E1c spot under 1 now, 1+ before",(S.sp<1)&(S.sp_prev>=1)),("E1 rows with a tape",S.sp.notna()),("E2 futures' own since the index's age under 0.3",S.fu<.3),("E2b under 0.3, 0.3+ before",(S.fu<.3)&(S.fu_prev>=.3)),("E2c under 1, 1+ before",(S.fu<1)&(S.fu_prev>=1)),("E3 step at most half of the former 1 %+ row",(S.prev_step>=1)&(S.step<=S.prev_step/2)),("E3b step under the former 1 %+ row's",(S.prev_step>=1)&(S.step<S.prev_step)),("E3c former row 1 %+",S.prev_step>=1),("E4 first row of 1 % (no such before)",S.big==1),("E4b 3rd and later",S.big>=3)): d(m,nm)
S[["coin","s","T","L","L60","held","sp","sp_prev","fu","fu_prev","run_s","f60","cd","blk","mo","day","big","step","prev_step","push"]].to_pickle("E.pkl")
