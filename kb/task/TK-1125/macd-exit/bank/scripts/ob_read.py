# TK-1125 batch 11: the vendor's full book around every blow. (1) the market exit walked through the real depth with the whole position; (2) marks of the book before the blow, and just after it, for the ladder books and for the entry without a ladder
import pandas as pd,numpy as np,sys
B=pd.read_pickle("obq-out.pkl").drop_duplicates(["coin","T"]).set_index(["coin","T"]); BN=np.array([.05,.1,.2,.3,.5,.75,1,1.5,2,3,4,5,7,10])/100; bc=[f"b{v*100:g}" for v in BN]; ac=[f"a{v*100:g}" for v in BN]
print("queries answered",len(B),"with a book",B.bid.notna().mean().round(3),"crossed",(B.bid>=B.ask).mean().round(4),"age of the last message, ms: median",B.age.median(),"99 %",B.age.quantile(.99)); rng=np.random.default_rng(1)
def ld(nm,cells):
    L=[]
    for ph in (0,250,500,750): x=pd.read_csv(f"/data/tk1125/{nm}/p{ph}/fills.tsv",sep="\t"); L.append(x[x.cell.isin(cells)&~x.coin.str.startswith("LYN")].assign(phase=ph))
    return pd.concat(L,ignore_index=True)
x=pd.concat([ld("two-set",[4034,4005]),ld("ladder",[4350,4351,4352])],ignore_index=True); x["w"]=500/x.p_in
k=["cell","phase","job","coin","pos","sd","t_out_ms"]; e=x.groupby(k).agg(need=("w","sum"),lots=("w","size"),pout=("p_out","mean"),net=("net_usd","sum")).reset_index(); e=e.join(B[["bid","ask"]+bc+ac],on=["coin","t_out_ms"])
top=np.where(e.sd>0,e.bid,e.ask); D=np.where((e.sd>0).values[:,None],e[bc].values,e[ac].values); h=np.concatenate([np.zeros((len(e),1)),D],1); lv=np.concatenate([[0],BN]); usd=(e.need*top).values; g=np.clip(usd[:,None]-h[:,:-1],0,np.diff(h,axis=1)); w=np.diff(h,axis=1); c=(g*(lv[:-1]+(lv[1:]-lv[:-1])*np.where(w>0,g/np.maximum(w,1e-9),0)/2)).sum(1)+np.clip(usd-h[:,-1],0,None)*.12; e["walk"]=c/np.maximum(usd,1e-9); e["real"]=top*(1-e.sd*e.walk); e["dif"]=e.sd*(e.real/e.pout-1); e["us"]=e.dif*usd
print("\n(1) exits walked through the real book against the model's price (last print - 2 ticks)")
for ce,z in e.groupby("cell"): print(f" cell {ce}: book {z.net.sum()/4:+.0f} → {(z.net+z.us.fillna(0)).sum()/4:+.0f} $ ({z.us.sum()/4:+.0f}; known for {z.us.notna().mean():.0%}) | "+" ".join(f"{j}: {(z.net+z.us.fillna(0))[z.job==j].sum()/4:+.0f}" for j in sorted(z.job.unique()))+" | by lots: "+" ".join(f"{a}-{b}: {y.dif.mean()*100:+.2f} % {y.us.sum()/4:+.0f} $" for a,b in ((1,1),(2,2),(3,5),(6,10),(11,99)) for y in [z[z.lots.between(a,b)]] if len(y)))
def feats(E):      # E: coin sd t0
    def at(o): z=B.reindex(pd.MultiIndex.from_arrays([E.coin,E.t0+o])); z.index=E.index; return z
    F=pd.DataFrame(index=E.index); up=(E.sd>0).values
    def sd_(z,l,near): b=z[f"b{l}"].values; a=z[f"a{l}"].values; return np.where(up==near,b,a)
    z1=at(-1000); z60=at(-60000); z10=at(-10000); z2=at(-200); z05=at(-50); z0=at(0); p50=at(50); p100=at(100); p500=at(500); p1=at(1000); m=lambda z:(z.bid+z.ask).values/2; sg=E.sd.values
    for l in ("0.2","0.5","1","2","5","10"): F["near"+l]=sd_(z1,l,True); F["far"+l]=sd_(z1,l,False)
    F["spread"]=1e4*(z1.ask/z1.bid-1); F["imb0.5"]=F["near0.5"]/(F["near0.5"]+F["far0.5"]); F["imb2"]=F["near2"]/(F["near2"]+F["far2"]); F["imb10"]=F["near10"]/(F["near10"]+F["far10"]); F["steep"]=F["near5"]/F["near0.5"]
    F["pull60"]=F["near1"]/sd_(z60,"1",True); F["pull10"]=F["near1"]/sd_(z10,"1",True); F["pull5_60"]=F["near5"]/sd_(z60,"5",True); F["pull200ms"]=sd_(z2,"1",True)/F["near1"]; F["pull50ms"]=sd_(z05,"1",True)/F["near1"]; F["farpull200"]=sd_(z2,"1",False)/sd_(z1,"1",False)
    for nm,z in (("50",p50),("100",p100),("500",p500),("1000",p1)): F["A_spread"+nm]=1e4*(z.ask/z.bid-1); F["A_near"+nm]=sd_(z,"1",True)/F["near1"]; F["A_far"+nm]=sd_(z,"1",False)/F["far1"]; F["A_imb"+nm]=sd_(z,"1",True)/(sd_(z,"1",True)+sd_(z,"1",False)); F["A_mid"+nm]=1e4*sg*(m(z)/m(z1)-1); F["A_near5_"+nm]=sd_(z,"5",True)/F["near5"]
    return F
def scan(nm,E,v,n1,dv):
    F=feats(E); b=((E.t0+4*3600000)//86400000//3).values; bs=np.unique(b); ix=rng.integers(0,len(bs),(1000,len(bs))); J=sorted(E.job.unique()); print(f"\n#### {nm}: {len(E)/dv:.0f} trades, {v.sum()/dv:+.0f} $"); O=[]
    ec=E.coin.values
    for f in F.columns:
        a=F[f].values.astype(float); ok=np.isfinite(a)
        if ok.mean()<.5: continue
        q=np.quantile(a[ok],[.2,.4,.6,.8]); g=np.where(ok,np.searchsorted(q,a),-1); fv=[v[g==i].sum()/dv for i in range(5)]; av=[v[(g==i)&(n1>=6)].sum()/dv for i in range(5)]
        # threshold from the other two months, side and size of the cut (5..40 %)
        y=np.zeros(len(E))
        for j in J:
            tr=ok&(E.job!=j).values; te=ok&(E.job==j).values; best=(0,None)
            for s in (-1,1):
                for c in (.05,.1,.2,.3,.4):
                    th=np.quantile(s*a[tr],1-c); G=-v[tr&(s*a>=th)].sum()
                    if G>best[0]: best=(G,(s,th))
            if best[1]: s,th=best[1]; y[te&(s*a>=th)]=-v[te&(s*a>=th)]
        # the same procedure on the mark shuffled between COINS (whole coin blocks move together is not possible; shuffle inside a day keeps the calendar)
        d=pd.Series(y).groupby(b).sum().reindex(bs,fill_value=0).values/dv; qq=np.quantile(d[ix].sum(1),(.025,.975)); O.append((y.sum()/dv,f"  {f:12s} fifths "+" ".join(f"{x:+.0f}" for x in fv)+" | 6+ "+" ".join(f"{x:+.0f}" for x in av)+f" | cut {np.mean(y!=0):.0%} gain {y.sum()/dv:+.0f} [{qq[0]:+.0f}..{qq[1]:+.0f}] "+" ".join(f"{y[(E.job==j).values].sum()/dv:+.0f}" for j in J)))
    for g,s in sorted(O,key=lambda z:-z[0]): print(s)
kk=["cell","phase","job","coin","pos"]; x["t0"]=x.groupby(kk).t_in_ms.transform("min"); x["e"]=(x.t_in_ms-x.t0<=1000).astype(int); P=x.groupby(kk).agg(sd=("sd","first"),t0=("t0","first"),n1=("e","sum"),net=("net_usd","sum")).reset_index()
for ce in (4034,4350): z=P[P.cell==ce].reset_index(drop=True); scan(f"book {ce}",z,z.net.values,z.n1.values,4)
R=pd.read_pickle("react.pkl")
for X in (.03,.04): z=R[(R["X"]==X)&(R.la==50)&(R.dp==.005)&(R.wait<=1000)].reset_index(drop=True); scan(f"no ladder, X {X:.0%}, 50 ms, 0.5 % deeper",z,z["12|usd"].values,np.ones(len(z)),1)
