# continuation value: the expected favourable move of the next 5 s given the tape so far; hold while it is positive
import time; T0=time.time()
fl=sd*(bu-se); tot=bu+se; lr=np.diff(np.log(pr),axis=1,prepend=np.log(pr[:,:1]))*1e4*sd
sg=np.sqrt(ema(lr**2,40)); base=ema(tot,480)[:,A-60][:,None]+1; dep=1e4*o.sd.values*(o.ce.values/o.pa.values-1); dep=np.maximum(dep,10)[:,None]
up=1e4*sd*(pr/pa-1); ext=np.where(sd>0,np.minimum.accumulate(np.where(BI>=A-1,bad,1e30),1),np.maximum.accumulate(np.where(BI>=A-1,bad,-1e30),1)); bst=np.where(sd>0,np.maximum.accumulate(np.where(BI>=A,fav,-1e30),1),np.minimum.accumulate(np.where(BI>=A,fav,1e30),1))
F={}
F["prog"]=up/dep; F["from_ext"]=1e4*sd*(pr/ext-1)/dep; F["from_best"]=1e4*sd*(bst/pr-1)/dep
for a in(4,16,64): F[f"flow{a}"]=ema(fl,a)/(ema(tot,a)+1); F[f"mom{a}"]=ema(lr,a)/(sg+.5)
F["int4"]=np.log((ema(tot,4)+1)/base); F["int32"]=np.log((ema(tot,32)+1)/base); F["intr"]=F["int4"]-F["int32"]; F["sig"]=np.log(sg+.5); F["depth"]=np.log(np.repeat(dep,L,1))
F["impact"]=ema(lr,8)-ema(fl,8)/(ema(tot,64)+1)*sg; F["cnt"]=np.log(ema(ct,8)+1)-np.log(ema(ct,64)+1)
m=hist(pr,12,104,42)*sd/pa*1e4; F["macdw"]=m/(sg+.5); F["dmacdw"]=(m-prev(m))/(sg+.5); m2=hist(pr,6,52,21)*sd/pa*1e4; F["macdf"]=m2/(sg+.5); F["dmacdf"]=(m2-prev(m2))/(sg+.5)
F["pre"]=np.repeat((o.pre3600.values/100)[:,None],L,1); F["age"]=np.log1p(np.maximum(BI-A,0)/4.)*np.ones((N,1))
names=list(F); H=20; J=np.arange(A,A+240,2)
def tens(idx): return np.stack([F[k][idx][:,J] for k in names],-1).astype(np.float32)
Y=(1e4*sd*(px[:,J+H]/px[:,J]-1)); Yc=np.clip(Y,-300,300)
tr=np.flatnonzero(TR); X=tens(tr).reshape(-1,len(names)); y=Yc[tr].reshape(-1)
import importlib; ok=importlib.util.find_spec("lightgbm") is not None; print("lightgbm",ok,"rows",len(y),round(time.time()-T0))
mu,s=X.mean(0),X.std(0)+1e-6; Z=np.clip((X-mu)/s,-5,5); C=np.linalg.solve(Z.T@Z+1e3*np.eye(Z.shape[1]),Z.T@(y-y.mean())); pred=np.clip((tens(np.arange(N))-mu)/s,-5,5)@C+y.mean()
print("ridge weights (bps per sd)",{k:round(float(v),2) for k,v in sorted(zip(names,C),key=lambda t:-abs(t[1]))})
P2={"ridge":pred}
if ok:
    import lightgbm as lgb; mdl=lgb.train(dict(objective="regression",learning_rate=.05,num_leaves=15,min_data_in_leaf=3000,feature_fraction=.6,bagging_fraction=.5,bagging_freq=1,verbose=-1,num_threads=4,seed=1),lgb.Dataset(X[::2],y[::2]),150); P2["lgbm"]=mdl.predict(tens(np.arange(N)).reshape(-1,len(names))).reshape(N,-1); print("gain",sorted(zip(names,mdl.feature_importance("gain").round(-3)),key=lambda t:-t[1])[:8])
te=~TR
for nm,pq in P2.items():
    q=np.quantile(pq[TR],[.1,.3,.5,.7,.9]); k=np.digitize(pq[te],q); yy=Yc[te]; print(nm,"test: next 5 s by predicted bucket, bps",[round(float(yy[k==i].mean()),1) for i in range(6)],"corr",round(np.corrcoef(pq[te].ravel(),yy.ravel())[0,1],3))
    for thr in(-3,0,2,5):
        for ps in(1,3):
            a=np.zeros((N,L),bool); b=pq<thr; c=b.copy()
            for u in range(1,ps): c[:,u:]&=b[:,:-u]; c[:,:u]=False
            a[:,J]=c; r=out(a,False); rep(f"{nm} hold while >{thr} ({ps} in a row)",*r)
    a=np.zeros((N,L),bool); a[:,J]=pq<0; rep(f"{nm} >0 calm+imp",*out(a,False),CALM)
