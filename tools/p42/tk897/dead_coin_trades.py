import os, csv, collections
G='/data/tk886/gate/hist'
dead={}
for w,p in {'wa':'/data/p42-tk621/wa/aggtrades','wb':'/data/p42-tk621/wb/aggtrades','wc':'/data/p42-tk621/wc/aggtrades','n1':'/data/p42-tk700/n1/tree/aggtrades'}.items():
    rp=os.path.realpath(p); c=collections.Counter(); tot=collections.Counter()
    for s in os.listdir(rp):
        d=f'{rp}/{s}'
        if not os.path.isdir(d): continue
        for f in os.listdir(d):
            if not f.endswith('.zip'): continue
            tot[s]+=1
            fp=f'{d}/{f}'
            if os.path.islink(fp) and not os.path.exists(fp): c[s]+=1
    dead[w]=(c,tot)
m06=set(l.split('\t')[1] for l in open('/data/tk893/miss-wj/missing.tsv'))
print('m06 dead coins',len(m06))
for w,(c,tot) in dead.items():
    full=[s for s in c if c[s]==tot[s]]; part=[s for s in c if c[s]!=tot[s]]
    print(w,'coins with dead',len(c),'fully dead',len(full),'partial',len(part),'overlap with m06 set',len(set(c)&m06), 'sample partial',[(s,c[s],tot[s]) for s in part[:3]])
    rows=list(csv.DictReader(open(f'{G}/{w}/c5n/short-trades.csv')))
    n=len(rows); nd=sum(1 for r in rows if r['sym'] in c)
    print('  gate c5n trades',n,'on coins with dead links',nd)
rows=list(csv.DictReader(open(f'{G}/m06/c5n/short-trades.csv')))
print('m06 gate trades',len(rows),'on m06 dead coins',sum(1 for r in rows if r['sym'] in m06))
