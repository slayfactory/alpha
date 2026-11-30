#!/usr/bin/env python3
"""TK-798: факты TK-797 (tools/p42/tk797/tk797_facts.py без правок) для 89 сделок прогона /data/p42-review/r2-L050 (25.09–24.11, окна wc + n1, TK-795).
Только srv, stdlib. Сделки — список res/trades.json (номер `i` 1000…1088 = номер TK-795), журнал заявок — 7450001-{setup,orders,trades}.csv окна.
  python3 -I tk798_facts.py <окно wc|n1> <facts.jsonl> <raw.json.gz>
"""
import csv, gzip, json, os, sys

sys.path.insert(0, '/data/p42-tk797/code')
_argv, sys.argv = sys.argv[1:], sys.argv[:1]
import tk797_facts as T  # noqa: E402

RUN = '/data/p42-review/r2-L050'
T.WIN['wc'] = ('2026-09-01', '2026-09-25', '2026-11-24', '/data/p42-tk621/wc/cache')
T.WIN['n1'] = ('2026-10-25', '2026-09-25', '2026-11-24', '/data/p42-tk621/n1/cache')
DIRS = {'wc': RUN + '/trades/r2-L050-sel/wc', 'n1': RUN + '/trades/r2-L050-n1/n1'}


def main():
    win, outp, rawp = _argv
    T0 = T.epoch_ms(T.WIN[win][0]); d = DIRS[win]
    setup, orders = {}, {}
    for r in csv.DictReader(open(os.path.join(d, '7450001-setup.csv'), encoding='utf-8')):
        setup.setdefault((r['sym'], r['level'], r['sig_ms']), []).append(r)
    for r in csv.DictReader(open(os.path.join(d, '7450001-orders.csv'), encoding='utf-8')):
        orders.setdefault((r['sym'], r['level'], r['sig_ms']), []).append(r)
    rows = {(r['sym'], r['level'], r['sig_ms']): r for r in csv.DictReader(open(os.path.join(d, '7450001-trades.csv'), encoding='utf-8'))}
    sel = [t for t in json.load(open(RUN + '/res/trades.json')) if t['win'] == win]
    raw = []
    with open(outp, 'w', encoding='utf-8') as fo:
        for t in sel:
            tr = rows[(t['sym'], str(t['level']), str(t['sig_ms'] - T0))]
            R = T.build(win, tr, setup, orders, T0)
            try:
                f = T.facts(R, t['i'])
            except Exception as ex:
                f = {'id': '%s-%d' % (win, t['i']), 'sym': tr['sym'], 'err': repr(ex), 'pnl': float(tr['net']), 'kind': tr['kind']}
            fo.write(json.dumps(f, ensure_ascii=False) + '\n'); fo.flush()
            R.pop('tsx', None); raw.append(R)
    json.dump(raw, gzip.open(rawp, 'wt', encoding='utf-8'))
    print(win, len(sel))


if __name__ == '__main__':
    main()
