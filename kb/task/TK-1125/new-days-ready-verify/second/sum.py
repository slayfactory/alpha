import sys,collections
# glue: groups the lines of ks.txt; fields of an hour: rows snap other msgs breaks gap first last null_tx null_pu back
F=["rows","snap","other","msgs","breaks","gap","first","last","null_tx","null_pu","back"]
g=collections.defaultdict(list); cols=collections.Counter()
for l in open("ks.txt",encoding="utf8"):
    p=l.rstrip("\n").split("\t"); lab=p[0].split()[0]
    if len(p)<4: print("bad",l.strip()); continue
    i=2; hs=[]
    while len(hs)<2:
        if p[i]=="none": hs.append(None); i+=1
        else: hs.append(dict(zip(F,map(int,p[i:i+11])))); i+=11
    cols[(lab[:7]>="2026-10",p[i])]+=1
    per="seen" if lab[:7]>="2026-10" else "FebJul"
    for k in ((per,lab[8:]),(lab[:7],"all")): g[k].append((p[0],p[1],hs))
for c,n in cols.items(): print(n,c)
q=lambda v,x: sorted(v)[min(len(v)-1,int(len(v)*x))] if v else None
for k in sorted(g):
    H=[h for _,_,hs in g[k] for h in hs]; A=[h for h in H if h]
    s=collections.Counter(x[1] for x in g[k])
    print(k,"files",len(H),"missing",H.count(None),"with snapshot rows",sum(h["snap"]>0 for h in A),"other kinds",sum(h["other"] for h in A),"| hours with breaks",sum(h["breaks"]>0 for h in A),"breaks",sum(h["breaks"] for h in A),"of msgs",sum(h["msgs"] for h in A),"| msgs an hour half",q([h["msgs"] for h in A],.5),"rows a msg",round(sum(h["rows"]-h["snap"] for h in A)/sum(h["msgs"] for h in A),1),"| gap ms half/90/max",q([h["gap"] for h in A],.5),q([h["gap"] for h in A],.9),max(h["gap"] for h in A),"| null tx/pu",sum(h["null_tx"] for h in A),sum(h["null_pu"] for h in A),"back",sum(h["back"] for h in A),"| seams",dict(s))
