import csv, sys
base='/data/tk861/b25/hist/m02/b25'
for f in ('short-lots.csv','short-orders.csv','short-entryrej.csv'):
    rows=list(csv.DictReader(open(f'{base}/{f}')))
    print(f, len(rows), list(rows[0].keys()) if rows else '')
    for r in rows:
        if 'SIREN' in r.get('sym','') :
            print('  ', r)
