# Glue: BLIND counts of the page's signs over the rows; from lots.tsv only coin, moment and cell are read, never a $; no tape, no book, no rule rests on it.
import pandas as pd, numpy as np
S=pd.read_csv("sign.tsv",sep="\t"); L=pd.read_csv("/data/tk1125/mark-fade/trade/lots.tsv",sep="\t",usecols=["cell","coin","s"]); L=L.rename(columns={"s":"sx"})
ks=set(zip(L.coin,L.sx)); k1=set(zip(L.coin[L.cell=="stop 1 push, O1"],L.sx[L.cell=="stop 1 push, O1"]))
F=pd.read_csv("/data/tk1125/mark-fade/out/lots.tsv",sep="\t",usecols=["rule","half","coin","stamp_ms","fine_step"]); f1=set(zip(F.coin[(F.half==0)&(F.rule==1)&(F.fine_step==1)],F.stamp_ms[(F.half==0)&(F.rule==1)&(F.fine_step==1)]))
kk=list(zip(S.coin,S.s)); S["any"]=[k in ks or k in f1 for k in kk]; S["named"]=[k in k1 for k in kk]; print("rows",len(S),"union of lots",len(ks|f1),"found",S["any"].sum(),"named",len(k1),"found",S.named.sum()); print("not in any lot, by coin",S.coin[~S["any"]].value_counts().head(12).to_dict()); m=(ks|f1)-set(kk); print("lots I lack",len(m),list(m)[:3])
