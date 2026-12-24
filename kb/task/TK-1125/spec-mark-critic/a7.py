# Glue: the stored lots of the mark-fade study, OPEN HALF ONLY; no tape, no book, no rule rests on it.
import pandas as pd, numpy as np
d=pd.read_csv("/data/tk1125/mark-fade/out/lots.tsv",sep="\t"); d=d[(d.half==0)&(d.rule==1)].copy(); print(len(d),d.columns.tolist()); d["w"]=d.way_of_lot
d["in"]=-d.w*d.in_pct; d["out"]=-d.w*d.out_pct; d["day"]=d.stamp_ms//86400000; d["blk"]=(d.day-20727)//3; d["cd"]=d.coin+"_"+d.day.astype(str)
def q(x): return x.quantile([.1,.25,.5,.75,.9]).round(3).tolist()
for nm,g in (("all",d),("fine",d[d.fine_step==1])):
    print("##",nm,len(g),"mean",round(g.lot_pct.mean()-.0,3)); print("push by +200",q(g.push_pct)); print("entry beyond the last print before the stamp, %",q(g["in"])); 
    s1=1.25*g.push_pct-g["in"]; s2=2*g.push_pct-g["in"]; print("S1 distance, %",q(s1),"under 0: %.1f of 100"%(100*(s1<=0).mean()),"under 0.1: %.1f"%(100*(s1<.1).mean())); print("S2 distance",q(s2),"under 0: %.1f"%(100*(s2<=0).mean()))
    for t,s in (("S1",s1),("S2",s2)): z=s.clip(lower=.01); sz=(5/((z+.07)/100)); print(t,"size by 5 $",q(sz),"over 500 $: %.0f of 100"%(100*(sz>500).mean()),"risk $ at 500 cap",q(np.minimum(sz,500)*(z+.07)/100),"fee in R",q(.07/(z+.07)))
    print("P(MAE>.82)=.5; share of S1 over .82: %.2f, S2 over .82: %.2f; S2 over 3.80: %.3f"%((s1>.82).mean(),(s2>.82).mean(),(s2>3.8).mean()))
    print("O1: gain to the last print before the stamp, less 0.049 fees",q(g["in"]-.049),"past it at + 10 s: %.1f of 100"%(100*(g.out<=0).mean()),"lots with target under the fees %.1f"%(100*(g["in"]<=.07).mean()))
    x=g.lot_pct; o=np.where(g.out<=0,g["in"]-.049,x); print("lot %.3f; cut at O1 when past it at +10 s (bound from below of O1's cap) %.3f"%(x.mean(),o.mean()),"share of the sum from lots past the target %.2f"%(x[g.out<=0].sum()/x.sum())); srt=x.sort_values(); print("sum",round(x.sum(),0),"top 1 %",round(srt.tail(len(x)//100).sum(),0),"worst 1 %",round(srt.head(len(x)//100).sum(),0),"won",round((x>0).mean(),3))
# the crowd, known in time
d=d.sort_values("stamp_ms"); 
for win in (1000,60000):
    c=np.zeros(len(d),int); t=d.stamp_ms.values; w=d.w.values; co=d.coin.values
    for i in range(len(d)): a=np.searchsorted(t,t[i]-win); s=set(co[j] for j in range(a,min(len(d),np.searchsorted(t,t[i]+50))) if w[j]==w[i]); s.discard(co[i]); c[i]=len(s)
    print("## other coins with a lot the same way in the last",win,"ms")
    for a,b in ((0,1),(1,2),(2,4),(4,8),(8,99)):
        g=d[(c>=a)&(c<b)]; 
        if len(g)<20: print(a,b-1,len(g)); continue
        s=g.groupby("cd").lot_pct.agg(["sum","size"]).values; r=np.random.default_rng(1); i=r.integers(0,len(s),(4000,len(s))); y=s[i].sum(1); print(a,b-1,len(g),"%.3f"%g.lot_pct.mean(),np.round(np.percentile(y[:,0]/y[:,1],[2.5,97.5]),3),"fine",(g.fine_step==1).sum(),"%.3f"%g.lot_pct[g.fine_step==1].mean())
print("lots a day fine",(d.fine_step==1).sum()/d.day.nunique(),"days",d.day.nunique())
