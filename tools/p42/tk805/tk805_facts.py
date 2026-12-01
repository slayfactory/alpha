#!/usr/bin/env python3
"""TK-805: факты по каждой сделке R2 периода 01.07–30.09 живого движка (TK-800 out-fix1: окна wa, wb и wc сутки 25–30.09) — сбор и формат TK-797 (`tk797_facts.py`) без правок.
Журнал заявок — прогон `review_loop.sh --winrange …` (часть «sel», файлы `<клетка>-{trades,orders,setup}.csv` окна); здесь они раскладываются ссылками
в вид `<окно>/r2/short-*.csv`, который читает tk797_facts. Только srv, stdlib.

  python3 tk805_facts.py <каталог прогона /data/p42-review/q3-tk805> <окно> <facts.jsonl>
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.environ.get('TK797_CODE', '/data/p42-tk797/code'))
import tk797_facts as F  # noqa: E402

CID = 7450001                                    # клетка review_cells.py
F.WIN['wc'] = ('2026-09-01', '2026-09-25', '2026-09-30', '/data/p42-tk621/wc/cache')      # wc — только сутки 25–30.09 (стык как tk800_run.py)


def main():
    run, win, outp = sys.argv[1:4]
    tag = os.path.basename(run.rstrip('/'))
    src = '%s/trades/%s-sel/%s' % (run, tag, win)
    ord_root = os.path.join(run, 'tk805-orders')
    dst = os.path.join(ord_root, win, 'r2')
    os.makedirs(dst, exist_ok=True)
    for k in ('trades', 'orders', 'setup'):
        p = os.path.join(dst, 'short-%s.csv' % k)
        if os.path.lexists(p):
            os.remove(p)
        os.symlink('%s/%d-%s.csv' % (src, CID, k), p)
    F.ORD = ord_root
    sys.argv = [sys.argv[0], win, outp]
    F.main()


if __name__ == '__main__':
    main()
