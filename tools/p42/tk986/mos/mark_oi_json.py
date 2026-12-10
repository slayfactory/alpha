import json
for fn in ('/data/tk986/out/mark_oi.json', '/data/tk986/out/mark_oi_calm.json'):
    print('=====', fn)
    r = json.load(open(fn))
    for c in r:
        print('--', c['case'])
        mk = c.get('mark')
        if mk:
            for k, v in mk.items():
                print('   mark.' + k, v)
        else:
            print('   mark: none')
        oi = c.get('oi')
        if oi:
            for k, v in oi.items():
                if k != 'bars':
                    print('   oi.' + k, v)
            print('   oi.bars', oi['bars'][:3], '...', len(oi['bars']))
        else:
            print('   oi: none')
