"""TK-786: приложение — все испытанные настройки одной таблицей (из r1/r2a/r2b/r3/r3b.json)."""
import json, lib
f = lambda x: ('%+.2f' % x).replace('.', ',').replace('-', '−')
n = 0; L = ['| № | раунд | настройка | М1 Δ $ | М2 Δ $ | Σ 83 сделок $ | макс. просадка $ | задетые плюсовые (#) | срезанные минусовые (#) |', '|---|---|---|---|---|---|---|---|---|']
for fn, rd in (('r1.json', '1'), ('r2a.json', '2'), ('r2b.json', '2 (перезаход)'), ('r3.json', '3'), ('r3b.json', '3 (закрытие 1 с)')):
    for k, o in json.load(open(lib.W + fn, encoding='utf-8')).items():
        n += 1; a, b, t = o['1'], o['2'], o['0']
        L.append('| %d | %s | %s | %s | %s | %s | %s | %s | %s |' % (n, rd, k.split(' ', 1)[1] if k[0].isdigit() else k, f(a['sum'] - a['base']), f(b['sum'] - b['base']),
                 f(t['sum']).lstrip('+'), ('%.2f' % t['dd']).replace('.', ','), ', '.join(map(str, t['hurt_n'])) or '—', ', '.join(map(str, t['saved_n'])) or '—'))
open(lib.W + 'appendix.md', 'w', encoding='utf-8').write('\n'.join(L) + '\n')
print(n)
