# Glue: review tables over stored lots; no tape, no book, no rule rests on it.
from base import *
print("## 1%+ row within x ms before the fill, that way; and next row")
for a,b in ((0,50),(50,250),(250,1000),(1000,5000),(5000,60001)): print(a,b,mb(L[(L.fill_since1>=a)&(L.fill_since1<b)]))
print("none in 60 s",mb(L[L.fill_since1.isna()&L.fill_m0.notna()]))
print("## the next row's move that way (known only afterwards)")
for a,b in ((-99,-.3),(-.3,.3),(.3,1),(1,99)): print(a,b,mb(L[(L.fill_m1>=a)&(L.fill_m1<b)]))
L["wv"]=.27/100*L["size"]; W=(L.fill_m0>=1)&(L.fill_dt0>=50)&(L.fill_dt0<250)
print("the wave's own part at 0.27 % of the size: $ a grid on wave lots",L.wv[W].sum()/4,"of their",L.usd[W].sum()/4,"; on every lot of a 1%+ row's second",L.wv[L.fill_m0>=1].sum()/4,"of",L.usd[L.fill_m0>=1].sum()/4,"mean size",L["size"].mean())
print("## the blow print: row 1%+ in its second or the one before")
for nm,m in (("row 1%+ less than 1 s before the blow",L.blow_since1<1000),("1 - 60 s before",(L.blow_since1>=1000)),("none in 60 s",L.blow_since1.isna()&L.blow_m0.notna())): print(nm,mb(L[m]))
print("## the way out against the row (that way = the blow's way, against our lot)")
for nm,m in (("stop",L.how==4),("macd",L.how==30),("36",L.how==36)):
    q=L[m]; print(nm,mb(q)); print("   out + 50..250 of a 1%+ row that way: a grid",((q.out_m0>=1)&q.out_dt0.between(50,249)).sum()/4,"| 1%+ row that way, any ms",(q.out_m0>=1).sum()/4,"| ms share",(pd.cut(q.t_out_ms%1000,[0,50,250,500,750,1000],right=False).value_counts(normalize=True,sort=False)*100).round(1).tolist())
s=L[(L.how==4)]; w=(s.out_m0>=1)&s.out_dt0.between(50,249); print("stops in the wave",mb(s[w])); print("stops out of it",mb(s[~w])); print("their hold ms",(s[w].t_out_ms-s[w].t_in_ms).describe(percentiles=[.25,.5,.75]).round(0).to_dict())
print("## hold time");L["hold"]=L.t_out_ms-L.t_in_ms
for a,b in ((0,9),(9,250),(250,1000),(1000,5000),(5000,10000),(10000,99999)): print(a,b,mb(L[(L.hold>=a)&(L.hold<b)]))
print("## MFE MAE in R at the stop; r_pct"); L["mfeR"]=L.mfe_bps/100/L.r_pct; L["maeR"]=-L.mae_bps/100/L.r_pct
print(L.r_pct.describe(percentiles=[.1,.5,.9]).round(2).to_dict()); 
for nm,q in (("won",L[L.usd>0]),("lost",L[L.usd<=0]),("all",L)): print(nm,len(q)/4,"MAE R",q.maeR.quantile([.1,.5,.9]).round(2).tolist(),"MFE R",q.mfeR.quantile([.1,.5,.9]).round(2).tolist(),"R",q.R.quantile([.1,.5,.9]).round(2).tolist())
for a,b in ((-9,.1),(.1,.25),(.25,.5),(.5,.75),(.75,1.0),(1.0,99)): q=L[(L.maeR>=a)&(L.maeR<b)]; print("MAE",a,b,mb(q),"won %.0f"%(100*(q.usd>0).mean()))
q=L[(L.usd>0)&(L.maeR>=1)]; print("won though at or past the stop",len(q)/4,q.usd.sum()/4,q.groupby("how").usd.agg(["size","sum"]).div(4).to_dict(),(q.t_out_ms-q.t_in_ms).describe().round(0).to_dict())
print("given back: MFE less result, R", (L.mfeR-L.R)[L.usd>0].quantile([.1,.5,.9]).round(2).tolist(), "lots with MFE 1R+ that lost", ((L.mfeR>=1)&(L.usd<=0)).sum()/4, L.usd[(L.mfeR>=1)&(L.usd<=0)].sum()/4)
