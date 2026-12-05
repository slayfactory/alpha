import pickle, datetime as dt
c=pickle.load(open('/data/tk888/cells.pkl','rb'))
def idx(v): return {(r[0],r[1],r[2]):r for r in v}
L=idx(c['c5n'])
for name in ('s20','s15'):
    S=idx(c[name]); ch=[]
    for k,r in S.items():
        l=L.get(k)
        if l and abs(l[6]-r[6])>1e-6: ch.append((k[1],r[7],l[5],l[6],r[5],r[6]))
    print(name,'changed trades',len(ch),'Σ line',round(sum(x[3] for x in ch),1),'Σ cell',round(sum(x[5] for x in ch),1))
    by={}
    for x in ch:
        key=(x[2],x[4]); by.setdefault(key,[0,0.0,0.0]); by[key][0]+=1; by[key][1]+=x[3]; by[key][2]+=x[5]
    for k,v in sorted(by.items()): print('   line kind',k[0],'-> cell kind',k[1],': n',v[0],'Σ line',round(v[1],1),'Σ cell',round(v[2],1))
    if name=='s20': print([ (x[0],x[1],x[2],round(x[3],1),x[4],round(x[5],1)) for x in sorted(ch,key=lambda z:z[3]-z[5])][:0])
    print('   trades newly stopped (non-stop in line):',[(x[0],x[1],x[2],round(x[3],1),round(x[5],1)) for x in ch if x[4]=='stop' and x[2]!='stop'])
