# Glue: BLIND counts of the page's signs over the lots' rows (which rows are lots is read, never their $); no tape, no book, no rule rests on it.
import pandas as pd, numpy as np, json, glob, os
src=open("pc0.py").read().split('print("rows"')[0]; exec(src); S=S[S["any"]].copy(); B0=20727
S["day"]=S.s//86400000; S["mo"]=pd.to_datetime(S.s,unit="ms").dt.month; S["cd"]=S.coin+"_"+S.day.astype(str); S["blk"]=(S.day-B0)//3
q=lambda x:x.quantile([.05,.1,.25,.5,.75,.9,.95]).round(2).tolist(); rk=lambda x:x.rank(pct=True); sp=lambda a,b:round(a.rank().corr(b.rank()),2)
S["B"]=S.i60/S.f60; S["Bs"]=S.i60/S.f175; S["age"]=S.f2/S.f60; S["H"]=S.hr/S.hmed; S["gap"]=S.f60-S.i60; S["gaps"]=S.f175-S.i60; S["B10"]=S.i10/S.f10; S["B600"]=S.i600/S.f600; S["dp"]=S.prem-S.prem60
print("## the row itself: does the index move in the row of the mark? n",len(S)); print("mark row",q(S.row.abs()),"index of that row, along",q(S.irow)); 
for t in (0,.25,.5,1): print("  index moved over",t,"%% in the same second: %.1f of 100"%(100*(S.irow>t).mean()))
print("  index way over the last 10 s, along",q(S.i10),"over 1 %%: %.1f, over 0.5: %.1f, at or under 0.25: %.1f"%(100*(S.i10>=1).mean(),100*(S.i10>=.5).mean(),100*(S.i10<=.25).mean()),"| 60 s",q(S.i60),"at or under 0.25: %.1f, at or under 0: %.1f"%(100*(S.i60<=.25).mean(),100*(S.i60<=0).mean()))
print("## B",q(S.B),"undefined / futures' 60 s way under 0.5 %%: %d, under 0: %d, over 1 %d"%((S.f60<.5).sum(),(S.f60<=0).sum(),(S.B>1).sum()),"| B under 0.25: %.1f, 0.25 - 0.5: %.1f, 0.5 - 0.8: %.1f, over 0.8: %.1f"%tuple(100*((S.B>=a)&(S.B<b)).mean() for a,b in ((-99,.25),(.25,.5),(.5,.8),(.8,99)))); print("nan 60 s",S.i60.isna().sum(),"nan f60",S.f60.isna().sum())
print("## the age: the futures at the age of the row (stamp - 1.75 s) in place of the send: Bs",q(S.Bs),"under 0.5: %.1f, 0.8 - 1.2: %.1f"%(100*(S.Bs<.5).mean(),100*S.Bs.between(.8,1.2).mean())); print("share of the 60 s way made in the last 2 s before the send",q(S.age)); print("rank corr B with: age",sp(S.B,S.age),"Bs",sp(S.B,S.Bs),"push",sp(S.B,S.push),"the way of 60 s",sp(S.B,S.f60),"f2",sp(S.B,S.f2),"| Bs with age",sp(S.Bs,S.age),"push",sp(S.Bs,S.push)); lo=S.B<=S.B.median(); print("low half by B: same half by Bs %.0f of 100; low half by B that is the old half by age %.0f"%(100*(lo==(S.Bs<=S.Bs.median())).mean(),100*(lo==(S.age>=S.age.median())).mean()))
X=np.column_stack([rk(S.age),rk(S.f60),rk(S.push)]); ok=~np.isnan(X).any(1)&S.B.notna().values; A=np.column_stack([np.ones(ok.sum()),X[ok]]); y=rk(S.B)[ok]; b,*_=np.linalg.lstsq(A,y,rcond=None); print("rank of B told by age, 60 s way and push: R2 %.2f"%(1-((y-A@b)**2).sum()/((y-y.mean())**2).sum()))
print("room (gap in %, futures over the index since 60 s)",q(S.gap),"same-age gap",q(S.gaps),"| premium now less premium 60 s before",q(S.dp),"| corr gap with push",sp(S.gap,S.push),"f2",sp(S.gap,S.f2),"B",sp(S.gap,S.B),"Bs with same-age gap",sp(S.Bs,S.gaps))
print("## H: rows an hour before",S.hr.notna().sum(),"of",len(S),"| hours of the day before with rows: 0: %d, 1-5: %d, 6-11: %d, 12-23: %d, 24: %d"%tuple(((S.hours>=a)&(S.hours<=b)).sum() for a,b in ((0,0),(1,5),(6,11),(12,23),(24,24))),"| both an hour and 12+ hours",(S.hr.notna()&(S.hours>=12)).sum(),"all 24 and an hour",(S.hr.notna()&(S.hours>=24)).sum()); 
G=S[S.H.notna()]; print("H",q(G.H),"by month n / median",G.groupby("mo").H.agg(["size","median"]).round(2).to_dict("index"),"| coins",G.coin.nunique(),"coin-days",G.cd.nunique()); 
def icc(d,v,key): d=d[d[v].notna()]; r=rk(d[v]); g=r.groupby(d[key]); return round(1-((r-g.transform("mean"))**2).sum()/((r-r.mean())**2).sum(),2)
for v in ("B","Bs","age","gap","H"): print("share of the rank's variance between: coins",icc(S,v,"coin"),"coin-days",icc(S,v,"cd"),"days",icc(S,v,"day"),"blocks",icc(S,v,"blk"),"months",icc(S,v,"mo"),v)
print("lots by coin",S.coin.value_counts().head(6).to_dict(),"coin-days",S.cd.nunique(),"coin-days of one or two lots",(S.cd.value_counts()<=2).sum())
for v in ("B","H","Bs","gap"): m=S[v].median(); print("high half by",v,"by month, of 100",(100*(S[S[v].notna()].groupby("mo")[v].apply(lambda z:(z>m).mean()))).round(0).to_dict())
a,b=pd.Timestamp("2026-10-23 18:30").value//10**6,pd.Timestamp("2026-10-24 01:29:59").value//10**6; Z=S[S.named&(S.s>=a)&(S.s<=b)]; print("## the stretch 23.10 18:30 - 24.10 01:29: lots",len(Z),Z.coin.value_counts().to_dict())
for v in ("B","H","Bs","age","gap","push","f60"): 
    m=S[v].median(); print(" ",v,"median of all",round(m,2),"of the stretch",round(Z[v].median(),2),"| over the median, of 100: all of it %.0f"%(100*(Z[v]>m).sum()/max(1,Z[v].notna().sum())),"known",Z[v].notna().sum(),{c:(int((z[v]>m).sum()),int(z[v].notna().sum())) for c,z in Z.groupby("coin") if len(z)>5})
R=S[~S.index.isin(Z.index)]; print("IRYSUSDT all days: lots",(S.coin=="IRYSUSDT").sum(),"H known",S.H[S.coin=="IRYSUSDT"].notna().sum(),"high by H",(S.H[S.coin=="IRYSUSDT"]>S.H.median()).sum(),"high by B",(S.B[S.coin=="IRYSUSDT"]>S.B.median()).sum())
# our own futures in the index, today's weights
W={}
for f in glob.glob("/data/tk1125/constituents-20261224/*.json"):
    try: j=json.load(open(f))
    except Exception: continue
    W[j.get("symbol",os.path.basename(f)[:-5])]=[(c["exchange"],c["symbol"],float(c["weight"])) for c in j.get("constituents",[])]
ex=pd.Series([c[0] for v in W.values() for c in v]).value_counts(); print("## venues in the index",ex.head(20).to_dict())
own=lambda c:sum(w for e,s_,w in W.get(c,[]) if e.lower() in ("binance_futures","binancefutures","binance_future","binance-futures")); S["own"]=[own(c) for c in S.coin]; print("rows without a composition",(~S.coin.isin(W)).sum(),"own futures 0: %d, under 0.25: %d, 0.25 and more: %d"%((S.own==0).sum(),((S.own>0)&(S.own<.25)).sum(),(S.own>=.25).sum()),S[S.own>=.25].coin.value_counts().head(8).to_dict()); print("B by own weight, median: 0:",round(S.B[S.own==0].median(),2),"0.25+",round(S.B[S.own>=.25].median(),2))
h=pd.read_csv("/data/tk1125/mark-spot/hours.tsv",sep="\t"); hs=set(zip(h.coin,h.hour)); so=pd.read_csv("/data/tk1125/mark-spot/sources.tsv",sep="\t"); cv=so[(so.venue!="-")&~so.venue.str.contains("fut")].groupby("coin").weight.sum(); S["sp"]=[(c,t//3600000) in hs for c,t in zip(S.coin,S.s)]; S["cv"]=S.coin.map(cv).fillna(0); print("## spot tapes on disk for the lot's hour",S.sp.sum(),"of",len(S),"; of them half the weight and more on tape",(S.sp&(S.cv>=.5)).sum(),"0.3 and more",(S.sp&(S.cv>=.3)).sum(),"| by month",(100*S.groupby("mo").sp.mean()).round(0).to_dict(),"| venues",so.venue.value_counts().to_dict())
S.to_pickle("S.pkl")
