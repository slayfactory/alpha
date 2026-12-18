import csv, collections as C
F = [r for r in csv.DictReader(open("fills_in.csv",encoding="utf-8")) if r['set']=='all']
for r in F:
    for k in ("sd","t_in","t_out","usd","level","centre","sigma","unit","p_in","p_out"): r[k]=float(r[k])
    r['d'] = r['sd']*(r['centre']-r['p_in']); r['cap'] = r['sd']*(r['p_out']-r['p_in'])/r['d'] if r['d']>0 else float('nan'); r['hold']=(r['t_out']-r['t_in'])/1000
by = C.defaultdict(list)
for r in F: by[r['coin']].append(r)
q = lambda a,p: sorted(a)[min(len(a)-1,int(p*len(a)))] if a else float('nan')
print("share of the entry-to-centre distance captured at the exit (exit - entry)/(centre at entry - entry): coin | all fills p25 p50 p75 | fills with capture >= 0.9 | fills with capture < 0 (centre crossed the entry) n/$ | their hold p50 s")
for c in sorted(by, key=lambda c:-len(by[c]))[:20]:
    L=[r for r in by[c] if r['cap']==r['cap']]; cp=[r['cap'] for r in L]; ng=[r for r in L if r['cap']<0]
    print(f"{c:13s} {q(cp,.25):+5.2f} {q(cp,.5):+5.2f} {q(cp,.75):+5.2f} | {sum(1 for x in cp if x>=0.9)/len(cp):4.0%} | {len(ng):3d} {sum(r['usd'] for r in ng):+7.0f} | {q([r['hold'] for r in ng],.5):5.0f}")
tot = [r['cap'] for r in F if r['cap']==r['cap']]
print("coins where the median fill captures < 50 % of the distance:", sum(1 for c,L in by.items() if len(L)>=10 and q([r['cap'] for r in L if r['cap']==r['cap']],.5) < 0.5), "of", sum(1 for c,L in by.items() if len(L)>=10))
