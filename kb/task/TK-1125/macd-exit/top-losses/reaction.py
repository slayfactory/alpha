import pandas as pd, numpy as np
o="/data/tk1125/top-loss/"; p=pd.read_csv(o+"pos.csv"); l=pd.read_csv(o+"lots.csv"); K=["job","coin","pos","sd"]
def S(x): x=np.asarray(x,float); x=x[~np.isnan(x)]; return f"n {len(x):5d} net {x.sum():8.0f} win {x[x>0].sum():7.0f} loss {x[x<0].sum():7.0f} worst50 {np.sort(x)[:50].sum():7.0f}"
print("BOOK",S(p.net)); s=p.sort_values("net"); W=s.head(100).index;B=s.tail(100).index
hold=p.te-p.t0; M=p.job
def months(x): return " ".join(f"{m[-2:]}:{v:.0f}" for m,v in pd.Series(x,index=M.values).groupby(level=0).sum().items())
fee=(1e4*p.sd*(p.pout/p.pavg-1)-p.bps_mean); print("fee bps median",fee.median(),fee.quantile([.05,.95]).round(2).tolist())
print("\nNO-REACTION CUT: at T after first fill, if still worse than -x% from average, close (taker, +100 ms); entries known by then")
for T in(500,1000,2000,3000):
    for x in(0,50,100,200):
        u=1e4*p.sd*(p[f"px{T}"]/p.pavg-1); c=(hold>T+100)&(p.tl<=p.t0+T)&(u<-x); nw=np.where(c,(1e4*p.sd*(p[f"pxd{T}"]/p.pavg-1)-fee)*0.05*p.n,p.net); d=nw-p.net
        print(f"T {T:4d} x {x:3d} cut {c.sum():4d}",S(nw),"d",round(d.sum()),"on worst100",round(d[W].sum()),"best100",round(d[B].sum()),months(d))
print("\nBOUNCE cut: at T, if bounce from the extreme < b bps -> close")
for T in(1000,2000):
    for b in(10,30,60):
        c=(hold>T+100)&(p.tl<=p.t0+T)&(p[f"bounce{T}"]<b); nw=np.where(c,(1e4*p.sd*(p[f"pxd{T}"]/p.pavg-1)-fee)*0.05*p.n,p.net); d=nw-p.net; print(T,b,"cut",c.sum(),S(nw),"d",round(d.sum()),months(d))
print("\nREACTION ENTRY: whole size after a comeback of k of the wick, taker in and out (10 bps), stored exit")
for k in(0.1,0.2,0.3,0.5):
    r=1e4*p.sd*(p.pout/p[f"rp{k}"]-1)-10; one=r*0.05; al=one*p.n; print(k,"even 1 lot",S(one),"| same lots",S(al),"bps",round(r.mean(),1),"delay s",round(p[f"rt{k}"].median()/1e3,2),months(al.fillna(0)))
ok=p["rp0.2"].notna(); print("skipped by k=0.2: net of the stored book",S(p.net[~ok]))
print("\nREALISM: opposing volume at or through the level within 100 ms, per 500$ lot")
l["tl"]=pd.cut(l.thru/500,[-1,.999,3,10,1e9],labels=["<1x","1-3x","3-10x",">10x"]); print(l.groupby("tl",observed=True).net.apply(S).to_string())
q=l.sort_values(["t_in","lot"]).copy(); q["need"]=q.groupby(K).cumcount(); 
p["pusd"]=500*p.n; p["er"]=p.exit_usd1/p.pusd
for nme,i in(("worst100",W),("best100",B),("all",p.index)):
    z=p.loc[i]; print(nme,"exit side volume 1 s / position median",z.er.agg(lambda s: round(float(s.median()),1)),"share <1x",(z.er<1).agg(lambda s: round(float(s.mean()),2)),"<3x",(z.er<3).agg(lambda s: round(float(s.mean()),2)),"vwap after exit bps",z.exit_vwap_bps.agg(lambda s: round(float(s.median()),1)),"mean",z.exit_vwap_bps.agg(lambda s: round(float(s.mean()),1)),"cost $",round((z.exit_vwap_bps*0.05*z.n).sum()),"after 2/5/10 s",[round(z[f'after{t}'].mean(),1) for t in(2000,5000,10000)])
print("\nTHE PLUS: net of best100 lots by thru"); l2=l.merge(p.loc[B,K],on=K); print(l2.groupby("tl",observed=True).net.agg(["size","sum"]).round(0).to_string()); l3=l.merge(p.loc[W,K],on=K); print(l3.groupby("tl",observed=True).net.agg(["size","sum"]).round(0).to_string())
