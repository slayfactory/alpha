import json
r = json.load(open('/data/tk986/out/mark_pub.json'))
print(len(r), 'cases')
for c in r:
    n = c['case'].split('|')
    print(n[1], n[3], 'mark gap minutes', c.get('mark_kline_gap_minutes'))
    print('   index gap minutes', c.get('index_kline_gap_minutes'))
    print('   mark_kline', c['mark_kline']['minutes'], c['mark_kline']['high_minus_1hz_max_bps'])
