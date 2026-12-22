import numpy as np,pandas as pd,warnings; warnings.filterwarnings("ignore")
X=pd.read_pickle("/data/tk1125/idea-scan-critic/lots.pkl"); K=["phase","job","coin","pos","sd"]; cut=pd.Timestamp("2026-11-15 20:00").value//10**6
f=X[X.lot==1].set_index(K)
for c in("pre","m5_fill","m5_lvl","m5_last","t_in_ms"): X["f_"+c]=X.join(f[c].rename("z"),on=K).z.values
X["day"]=(X.t_in_ms+4*3600000)//DAY if (DAY:=86400000) else 0; TR=(X.f_t_in_ms<cut)
P1=X.groupby(K).agg(net=("net_usd","sum"),m5=("f_m5_fill","first"),pre=("f_pre","first"),t0=("f_t_in_ms","first"),m5l=("f_m5_last","first")).reset_index(); P1["tr"]=P1.t0<cut
q=lambda s,p=.4:np.nanquantile(s[P1.tr],p); C=q(P1.m5); print("cut m5 q40",round(C,1),"pos",len(P1)/4)
def show(nm,m):
    Y=X[m]; g=Y.groupby(K).net_usd.sum(); s=g.values; mo=Y.groupby("job").net_usd.sum()/4; ph=Y.groupby("phase").net_usd.sum(); usd=(1e4*Y.net_usd/Y.net_bps).replace([np.inf,-np.inf],np.nan).fillna(500).sum()
    print(f"{nm:44s} pos {len(s)/4:5.0f} lots {len(Y)/4:5.0f} net {s.sum()/4:6.0f} loss {s[s<0].sum()/4:7.0f} w50 {np.sort(s)[:200].sum()/4:6.0f} bps/$ {1e4*s.sum()/usd:5.1f} | {mo.round().astype(int).tolist()} | {ph.round().astype(int).tolist()}")
A=pd.Series(True,index=X.index); show("book",A); show("pre<=300 first lot",X.f_pre<=300); show("m5 fill, first lot",X.f_m5_fill>=C); show("both (README)",(X.f_pre<=300)&(X.f_m5_fill>=C))
print("-- known at the placement second; per position by first lot, then per lot (each rung judged alone)")
show("pre at s0-10s, first lot",X.join(f.pre_s.rename("z"),on=K).z<=300); show("pre at s0-10s, per lot",X.pre_s<=300); show("pre to s0 (impulse in), per lot",X.pre_s0<=300)
Cl=np.nanquantile(f.m5_last[(f.t_in_ms<cut).values],.4); show(f"m5 last print before order, own q40={Cl:.0f}",X.f_m5_last>=Cl); 
for p in(.2,.6): c=np.nanquantile(f.m5_last[(f.t_in_ms<cut).values],p); show(f"m5 last print q{int(p*100)}={c:.0f}",X.f_m5_last>=c)
show("m5 last print, both with pre",(X.f_m5_last>=Cl)&(X.f_pre<=300))
show("LEVEL vs price 5s before s0 >=187, first lot",X.f_m5_lvl>=C); show("LEVEL per lot",X.m5_lvl>=C); show("LEVEL per lot + pre_s per lot",(X.m5_lvl>=C)&(X.pre_s<=300)); show("refused by LEVEL/pre per lot",~((X.m5_lvl>=C)&(X.pre_s<=300)))
show("m5 to last print before the fill, own q40",X.join(f.m5_prev.rename("z"),on=K).z>=np.nanquantile(f.m5_prev[(f.t_in_ms<cut).values],.4))
print("corr rank m5_fill with last/lvl/dist",f[["m5_fill","m5_last","m5_lvl","m5_prev","dist"]].corr("spearman").iloc[0].round(2).to_dict()); print("share of m5 that is the jump after placement (dist/m5) median",(f.dist/f.m5_fill).median().round(2),"m5_last median",f.m5_last.median().round(0))
print("-- 'calm' is signed"); 
for nm,m in(("pre<-300",X.f_pre<-300),("|pre|<=300",X.f_pre.abs()<=300),("300..500",(X.f_pre>300)&(X.f_pre<=500)),("500..800",(X.f_pre>500)&(X.f_pre<=800)),(">800",X.f_pre>800)): show(nm,m)
