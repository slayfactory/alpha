import csv, gzip, datetime as dt, collections as C
R = "C:/visual projects/alpha/kb/task/TK-1125/data/wick-only/"
M0 = int(dt.datetime(2026,10,14,tzinfo=dt.timezone.utc).timestamp()*1000); M1 = int(dt.datetime(2026,11,14,tzinfo=dt.timezone.utc).timestamp()*1000)
W = [w for w in csv.DictReader(gzip.open(R+"k1-own-book/windows.csv.gz",'rt',encoding='utf-8')) if M0 <= float(w['D']) < M1]
fl = C.defaultdict(list)
for w in W: fl[w['coin']].append(float(w['floor']))
s = sorted((min(v), max(v), c, len(v)) for c, v in fl.items())
print("coins with month windows", len(s)); print("lowest floors:", [(c, round(a,1), round(b,1), n) for a,b,c,n in s[:8]]); print("highest:", [(c, round(a,1), round(b,1), n) for a,b,c,n in s[-5:]])
print("coins whose floor moved by > 20 % inside the month:", sum(1 for a,b,c,n in s if b > 1.2*a), "of", len(s))
F = [r for r in csv.DictReader(open("fills_in.csv",encoding="utf-8")) if r['set']=='all']
n = C.Counter(r['coin'] for r in F); u = C.defaultdict(float)
for r in F: u[r['coin']] += float(r['usd'])
print("fills on the 4 lowest-floor coins:", [(c, n[c], round(u[c])) for a,b,c,_ in s[:4]], "of", len(F))
# sigma at the 2-bps floor?
low = C.Counter(); tot = C.Counter()
for r in F:
    tot[r['coin']] += 1
    if abs(float(r['sigma'])/float(r['centre']) - 2e-4) < 1e-9: low[r['coin']] += 1
print("fills whose sigma is the 2-bps floor of the code:", sum(low.values()), "of", len(F), low.most_common(6))
