# Glue: last review counts over stored lots; the wave lots are of the OPEN HALF ONLY; no tape, no book, no rule rests on it.
from base import *
G=pd.read_pickle(P+"lots4.pkl"); src=open(P+"a9.py").read().split("n=len(G)/4;")[0].replace("from base import *",""); exec(src); GL=GL[GL.usd.notna()].copy(); n=len(GL)/4; say("late set cut to 500",sim(GL,(GL.usd.sum()/4-500)/n,draws=2000))
# how much of the seen money is the look-back's luck, by month; winners that stood 0.5 R and more against
G["maeR"]=-G.mae_bps/100/G.r_pct; w=G[G.usd>0]; print("winners' $",w.usd.sum()/4,"of them stood 0.5R+ against",w.usd[(w.maeR>=.5)].sum()/4,"0.75R+",w.usd[w.maeR>=.75].sum()/4,"lots",(w.maeR>=.5).sum()/4,(w.maeR>=.75).sum()/4)
t=(w.t_out_ms-w.t_in_ms)/1000; h=(G.t_out_ms-G.t_in_ms)/1000; print("hold s: won",t.quantile([.1,.5,.9]).round(1).tolist(),"lost",h[G.usd<=0].quantile([.1,.5,.9]).round(2).tolist(),"longest losing",h[G.usd<=0].max())
print("corr of MAE and hold among winners",np.corrcoef(w.maeR,t)[0,1].round(2))
for a,b in ((0,7),(7,10),(10,13),(13,99)): q=w[(t>=a)&(t<b)]; print(" won, hold",a,b,mb(q),"MAE R median",round(q.maeR.median(),2))
# false positive / negative axes on the seen rule
g=G.sort_values("usd",ascending=False); m=G.groupby("mo").usd.sum()/4; tot=G.usd.sum()/4; print("best month %.0f of 100"%(100*m.max()/tot),"top 10 lots (one grid each)",[round(100*x.usd.nlargest(10).sum()/x.usd.sum()) for _,x in G.groupby("phase")],"last quarter (from 29 Nov) %.0f"%(100*G.usd[G.day>=B0+59].sum()/4/tot))
# frozen-page row: the state of the mark; every contract too?
D=pd.read_csv("/data/tk1125/mark-fade/out/lots.tsv",sep="\t"); D=D[(D.half==0)&(D.rule==1)].copy(); D["wv"]=D.way_of_lot; D["in"]=-D.wv*D.in_pct
for nm,g in (("all",D),("fine",D[D.fine_step==1])):
    ext=np.maximum(g.push_pct,g["in"]); s1=1.25*ext-g["in"]; s2=2*ext-g["in"]; print(nm,"S1 with the extreme at least the entry",s1.quantile([.1,.25,.5,.75,.9]).round(2).tolist(),"at most .82: %.2f"%((s1<=.82).mean()),"S2",s2.quantile([.1,.5,.9]).round(2).tolist(),"risk at 500 $ S1/S2 median",round(5*(s1+.07).median(),2),round(5*(s2+.07).median(),2),"share under 5 $: S1 %.2f S2 %.2f"%((5*(s1+.07)<5).mean(),(5*(s2+.07)<5).mean()),"entry past the + 200 push %.2f"%((g["in"]>g.push_pct).mean()))
f=D[D.fine_step==1].sort_values("stamp_ms"); 
