# Glue: why signs dealt at random see too well: the spread of a lot's $ by fifths of the run's way and of the push (SD only, no mean, no sign of the page). No rule rests on it.
import pandas as pd, numpy as np
S=pd.read_csv("end.tsv",sep="\t"); L=pd.read_csv("/data/tk1125/mark-fade/held/rows.tsv",sep="\t",usecols=["coin","s","ours"]).dropna(); S=S.merge(L,on=["coin","s"]); T=(S.prev_ok>0)&(S.prev_owes>=.3)&(S.owes.abs()<.05); B=(S.held==0)&(S.fu<.3)
for c in ("f60","push","back"):
    f=pd.qcut(S[c].rank(method="first"),5,labels=False); v=S.ours.groupby(f).var(); print(c,"SD of a lot by fifths",np.sqrt(v).round(2).tolist(),"| SD to expect from the mix of fifths: T %.2f, held %.2f, futures' own under 0.3 %.2f, all %.2f"%tuple(np.sqrt((v*f[m].value_counts(normalize=True).reindex(range(5),fill_value=0)).sum()) for m in (T,S.held>0,B,S.held>=0)))
