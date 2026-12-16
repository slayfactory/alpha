#!/usr/bin/env python3
"""TK-1116 rerun estimate v2: per-row wall split into steps, today's speedups applied to the share they touch.

Reads kb/task/TK-1116/rerun-everything-2026-12-16-items.csv (239 items, one per task) and prints / writes
the per-row x per-step hours for three edges (fast / central / slow) and four stages of the chain:
  v1 (scope-table clocks) -> v2 base (rehearsal clocks, before today's landings)
  -> now (list row cache + lean bars + windows at once on the list builds) -> now + phase-2 tail (model).
Steps: LB list build, EW engine window (phase 1 + 2 + native columns), FP feature producer, XG xgrid evaluation,
OT other fixed call overhead (setup, import, plan, answer).  Every clock below is a constant with its source.
No engine run, no network: pure arithmetic over the CSV.  Usage: rerun_estimate_v2.py [out_dir] [--build-keys build-keys-398.json]
With --build-keys (written by count_build_keys.py) a third reading C is printed: the 3 first-generation grids charged by their distinct BUILD KEYS (+ one lane call a
sweep / mask variant) instead of one build a variant (B) or one build a grid (A); A and B stay printed unchanged.
"""
import csv, json, os, sys, collections

HERE = os.path.dirname(os.path.abspath(__file__))
CSV = os.path.join(HERE, '..', '..', '..', 'kb', 'task', 'TK-1116', 'rerun-everything-2026-12-16-items.csv')
STEPS = ('LB', 'EW', 'FP', 'XG', 'OT')
WIN = 16            # seen months = engine windows of a full set (u16)
WIN_PAR = 4         # windows at once in list mode (build_set.sh default, TK-1115 part LS)

# --- clocks ------------------------------------------------------------------------------------------------
# rows 1-6, one call save -> answer (rehearsal 16.12, measured: r1 8.77/8.09, r4 6.91/6.66, r5 7.81/6.90) and its stages
# (first run: setup, feature, import, plan, sweep, answer) -> shares FP / XG / OT
CALL = {'1': 8.43, '2': 8.43, '3': 8.43, '4': 6.785, '5': 7.355, '6': 7.355}
STAGE = {'1': (0.39, 0.36, 1.58, 0.40, 5.50, 0.51), '4': (0.44, 0.45, 1.80, 0.79, 2.85, 0.56), '5': (0.40, 0.46, 2.39, 0.29, 3.85, 0.41)}
STAGE['2'] = STAGE['3'] = STAGE['1']; STAGE['6'] = STAGE['5']


def call_split(p, secs):
    s = STAGE[p]; tot = sum(s)
    return {'FP': secs * s[1] / tot, 'XG': secs * s[4] / tot, 'OT': secs * (s[0] + s[2] + s[3] + s[5]) / tot}


V1_CALL = 10.0                 # v1: one 10 s call (scope table 7.7-11.9 s)
RATE = {'1': 5.4e3, '2': 1.1e4, '3': 5.4e3}   # variants/s on the XG step (v1, scope table)
RATE_1110 = 2.3e6              # TK-1110 sweeps, variants/s (measured R1 104.6 M in 45 s)
STAKE_V1, STAKE_REH = 0.35, 0.67   # s per weight: v1 model / rehearsal batch-20 marginal
FAM_PASS = {'fast': 89.0, 'central': 97.0, 'slow': 105.0}   # row 7 family pass (scope table, модель)
FAM_VAL = {'fast': 1.0, 'central': 3.0, 'slow': 5.0}
BUILD_V1 = 338.8               # key build, scope table (v1)
BUILD = {'fast': 162.9, 'central': 180.8, 'slow': 338.8}   # rehearsal 198.8/162.9/180.7 measured; slow = scope-table clock
BUILD_EXTRA_BATCH = 51.0       # extra key value inside one table pass (rehearsal: (273.9-172.8)/2, модель)
LANE = 7.5                     # lane call after the tables (rehearsal 7-8 s; list lane answer 6-9 s)
LANE_SPLIT = call_split('1', LANE)                          # XG / OT inside a lane call (row-1 stage shares)
GRID = {'TK-790': 521.0 * 4.2, 'TK-792': 840.0 * 4.2}       # breakout grid, own 2 windows x 4.2 (модель), EW step
LIST_V1 = 510.0                # 8.5 min a list (v1, scope table 5-12 min)
LIST_BEFORE = (141.3 + 181.1) / 2   # rehearsal row 9, master binary before the landings (measured: oneday / old stream)
LIST_NOW = {'fast': 45.7, 'central': 92.3, 'slow': 117.2}   # TK-1115 part LS, alone: changed list on a warm cache / cold cache / no cache
CORES, BUSY_LIST = 8, 6.6      # list build cold: 606 CPU-s in 92.3 s -> 6.6 of 8 cores busy
TAIL = {'fast': 1.6, 'central': 0.95, 'slow': 0.3}          # s a window saved by the phase-2 tail (brief: -0.3 ... -1.6, модель)
TAIL_LIST = {'fast': 1.6 * WIN / WIN_PAR, 'central': 0.3 * WIN / WIN_PAR, 'slow': 0.0}   # list build is CPU-bound: serial tail costs less
BASE_SETS, CUBE_PASS, CUBE_S = 2, 2, 106.2
AXES = 85                      # old filter-axis columns of the largest set (v1 догадка)
AXIS = {'fast': 1.02, 'central': 8.43, 'slow': 97.0}        # batched marginal / single idea.sh call / old native family pass (FP)
EDGES = ('fast', 'central', 'slow')
FIRSTGEN = ('L-129', 'L-130', 'TK-493')   # first-generation grids, plane 8*: 398 variants; v2 charged 1 build each (critic FIX 1)
BK = None                      # reading C (--build-keys): {grid: {'builds', 'base_builds', 'calls', ...}}; None = off
FG = True                      # True: count them by variants (v3, upper case: every variant a phase-1 key); False: 1 build each (v2 floor)


def load():
    rows = list(csv.DictReader(open(CSV, encoding='utf-8')))
    for r in rows:
        r['v'] = int(r['variants'] or 0)
        r['h1'] = float(r['hours_on_todays_paths'] or 0)
    return rows


def add(d, step, secs):
    d[step] = d.get(step, 0.0) + secs


def item_cost(r, stage, edge):
    """seconds by step for one item. stage: v1 | base | now | tail"""
    p, v, d = r['plane'], r['v'], {}
    t = r['task_or_entry']
    if p in ('1', '2', '3', '4', '5', '6'):
        calls = max(v, 1) if p in ('5', '6') else 1
        if stage == 'v1':
            add(d, 'OT', 0); secs_call = V1_CALL
            sp = call_split(p, secs_call)
        else:
            secs_call = CALL[p] * (0.5 if edge == 'fast' else 1.0) if edge != 'slow' else V1_CALL
            sp = call_split(p, secs_call)
        for k, s in sp.items():
            add(d, k, s * calls)
        if p == '1' or p == '2':
            add(d, 'XG', v / RATE[p])
        elif p == '3':
            big = v if v > 1e8 else 0
            add(d, 'XG', big / RATE_1110 + (v - big) / RATE['3'])
        elif p == '4':
            add(d, 'XG', v * (STAKE_V1 if stage == 'v1' else STAKE_REH))
    elif p == '7':
        fi = 'central' if stage == 'v1' else edge
        add(d, 'FP', FAM_PASS[fi]); add(d, 'XG', FAM_VAL[fi] * max(v, 1))
    elif p in ('8', '8*'):
        if t in GRID:
            add(d, 'EW', GRID[t])
        elif BK and p == '8*' and stage != 'v1' and t in BK:
            # reading C: one engine build per distinct build key (+ the grid's base builds), one lane call per swept / masked variant, feature passes of group F
            k = BK[t]
            nb = k['builds'] + k.get('base_builds', 0)
            b = BUILD[edge]
            tail = TAIL[edge] * WIN if stage == 'tail' else 0.0
            for _ in range(nb):
                add(d, 'EW', b - LANE - tail); add(d, 'XG', LANE_SPLIT['XG']); add(d, 'OT', LANE_SPLIT['OT'])
            for _ in range(max(k['calls'] - nb, 0)):
                add(d, 'XG', LANE_SPLIT['XG']); add(d, 'OT', LANE_SPLIT['OT'])
            if k.get('feature_families'):
                fi = 'central' if edge == 'slow' else edge
                add(d, 'FP', FAM_PASS[fi] * k['feature_families']); add(d, 'XG', FAM_VAL[fi] * k['feature_values'])
        else:
            n = 1 if (p == '8*' and (stage == 'v1' or not FG)) else max(v, 1)
            if stage == 'v1':
                per = [BUILD_V1] * n
            else:   # the fast edge moves clocks only: the batch lever has no consumer yet (critic FIX 2), so it is a lever row, not an edge
                per = [BUILD[edge]] * n
            tail = TAIL[edge] * WIN if stage == 'tail' else 0.0
            for b in per:
                add(d, 'EW', b - LANE - tail if b > 100 else b); add(d, 'XG', LANE_SPLIT['XG']); add(d, 'OT', LANE_SPLIT['OT'])
                if b <= 100:       # a batched extra value has no lane call of its own: it is table + columns only
                    d['XG'] -= LANE_SPLIT['XG']; d['OT'] -= LANE_SPLIT['OT']
    elif p == '9':
        lists = round(r['h1'] * 3600 / LIST_V1)
        if stage == 'v1':
            per = LIST_V1 - LANE
        elif stage == 'base':
            per = LIST_BEFORE - LANE
        else:
            per = LIST_NOW[edge] - LANE - (TAIL_LIST[edge] if stage == 'tail' else 0.0)
        add(d, 'LB', per * lists); add(d, 'XG', LANE_SPLIT['XG'] * lists); add(d, 'OT', LANE_SPLIT['OT'] * lists)
    return d


def shared(stage, edge):
    d = {}
    b = BUILD_V1 if stage == 'v1' else BUILD[edge if edge != 'fast' else 'fast']
    tail = TAIL[edge] * WIN if stage == 'tail' else 0.0
    for _ in range(BASE_SETS):
        add(d, 'EW', b - tail)
    add(d, 'FP', CUBE_PASS * CUBE_S)
    if stage == 'v1':
        add(d, 'FP', AXES * 97.0)
    else:
        sp = call_split('1', AXIS[edge]) if edge != 'slow' else {'FP': 97.0}
        for k, s in sp.items():
            add(d, k, s * AXES)
    return d


def total(rows, stage, edge):
    by_row, tot = collections.OrderedDict(), {}
    for r in rows:
        if r['plane'] in ('10', 'N'):
            continue
        d = item_cost(r, stage, edge)
        key = r['plane']
        by_row.setdefault(key, {})
        for k, s in d.items():
            add(by_row[key], k, s); add(tot, k, s)
    sh = shared(stage, edge); by_row['shared'] = sh
    for k, s in sh.items():
        add(tot, k, s)
    return by_row, tot


def hrs(d):
    return {k: v / 3600.0 for k, v in d.items()}


def main():
    sys.stdout.reconfigure(encoding='utf-8')
    args = sys.argv[1:]
    bk_path = None
    if '--build-keys' in args:
        i = args.index('--build-keys'); bk_path = args[i + 1]; del args[i:i + 2]
    out = args[0] if args else os.path.join(HERE, '..', '..', '..', 'kb', 'task', 'TK-1116')
    rows = load()
    n_done = sum(1 for r in rows if r['plane'] not in ('10', 'N'))
    global FG, BK
    res, floor, kres = {}, {}, {}
    for stage in ('v1', 'base', 'now', 'tail'):
        for edge in EDGES:
            FG = True; res[(stage, edge)] = total(rows, stage, edge)
            FG = False; floor[(stage, edge)] = total(rows, stage, edge)
    FG = True
    bkj = json.load(open(bk_path, encoding='utf-8')) if bk_path else None
    if bkj:
        for variant, upool in (('pooled', True), ('unpooled', False)):
            BK = {g: dict(bkj[g]) for g in FIRSTGEN}
            if not upool:
                BK['L-130']['builds'] = bkj['L-130']['builds_unpooled']
            for stage in ('base', 'now', 'tail'):
                for edge in EDGES:
                    kres[(variant, stage, edge)] = total(rows, stage, edge)
        BK = None
    lines = []
    P = lines.append
    # self-check: v1 reproduces the 20.1 h of the first estimate
    v1 = sum(res[('v1', 'central')][1].values()) / 3600
    P(f'items rows 1-9: {n_done}; v1 recomputed {v1:.2f} h (first estimate 20.1 h)')
    P('')
    P('chain of totals, hours (fast / central / slow edge; edges move clocks only, never counts, not a confidence interval)')
    P('  A. FLOOR (v2 reading): first-generation grids L-129 / L-130 / TK-493 charged 1 build each')
    for stage, name in (('base', 'rehearsal clocks, before today landings'), ('now', 'now'), ('tail', 'now + phase-2 tail (model)')):
        f, c, s = (sum(floor[(stage, e)][1].values()) / 3600 for e in EDGES)
        P(f'    {name:56s} {f:6.2f} {c:6.2f} {s:6.2f}')
    ewf = floor[('tail', 'central')][1]['EW']; totf = sum(floor[('tail', 'central')][1].values())
    P(f'    EW share {100*ewf/totf:.1f} % of {totf/3600:.2f} h (floor, now + tail, central)')
    P('')
    P('  B. BY COUNT (v3): those 3 grids counted by their variants, one engine build each (upper case: every variant a phase-1 key)')
    for stage, name in (('v1', 'v1 clocks (scope table)'), ('base', 'rehearsal clocks, before today landings'), ('now', 'now: list row cache + lean bars + windows at once'), ('tail', 'now + phase-2 tail (model)')):
        f, c, s = (sum(res[(stage, e)][1].values()) / 3600 for e in EDGES)
        P(f'{name:58s} {f:6.2f} {c:6.2f} {s:6.2f}')
    ewb = res[('tail', 'central')][1]['EW']; totb = sum(res[('tail', 'central')][1].values())
    P(f'    EW share {100*ewb/totb:.1f} % of {totb/3600:.2f} h (by count, now + tail, central)')
    P('')
    nfg0 = sum(r['v'] for r in rows if r['task_or_entry'] in FIRSTGEN)
    nb = sum(max(r['v'], 1) for r in rows if r['plane'] == '8' and r['task_or_entry'] not in GRID)
    if bkj:
        P('  C. BY BUILD KEY (v4): the 3 first-generation grids charged one engine build per DISTINCT build key (+ the grid\'s base builds), one lane call per swept / masked variant,')
        P(f'     feature passes for group F; builds L-129 {bkj["L-129"]["builds"]} + {bkj["L-129"].get("base_builds", 0)} base, L-130 {bkj["L-130"]["builds"]} (same grid as L-129, pooled), TK-493 {bkj["TK-493"]["builds"]} + {bkj["TK-493"].get("base_builds", 0)} base; '
          f'calls {bkj["L-129"]["calls"]} / {bkj["L-130"]["calls"]} / {bkj["TK-493"]["calls"]}')
        for variant, name in (('pooled', 'pooled (L-130 = the L-129 grid: 0 own builds)'), ('unpooled', f'unpooled (L-130 charged {bkj["L-130"]["builds_unpooled"]} builds at L-129\'s build share)')):
            for stage, sname in (('base', 'rehearsal clocks, before today landings'), ('now', 'now'), ('tail', 'now + phase-2 tail (model)')):
                f, c, sl = (sum(kres[(variant, stage, e)][1].values()) / 3600 for e in EDGES)
                P(f'    {variant:8s} {sname:48s} {f:6.2f} {c:6.2f} {sl:6.2f}')
            tk = kres[(variant, 'tail', 'central')][1]; tt = sum(tk.values())
            P(f'    {variant} EW share {100*tk["EW"]/tt:.1f} % of {tt/3600:.2f} h (now + tail, central); {name}')
        for e in EDGES:
            t = kres[('pooled', 'tail', e)][1]; T = sum(t.values())
            P(f'    steps pooled, tail, {e:8s} total {T/3600:6.2f} h  ' + '  '.join(f'{k} {t.get(k,0)/3600:5.2f} h {100*t.get(k,0)/T:4.1f}%' for k in STEPS))
        # levers on the key-count reading (central, tail): the builds that remain, the screen over the phase-1 values, WIN_PAR, batching
        cl = {g: bkj[g]['classes'] for g in ('L-129', 'TK-493')}
        b1 = sum(cl[g].get(c, 0) for g in cl for c in ('B1-CA', 'B1-SIG', 'B1-LS'))
        b2 = sum(cl[g].get('B2', 0) for g in cl)
        bases = bkj['L-129'].get('base_builds', 0) + bkj['TK-493'].get('base_builds', 0)
        nbuild = nb + b1 + b2 + bases          # key-value builds (nb, 76) + the first-generation builds
        ewb_c = ew_now_c = (BUILD['central'] - LANE - TAIL['central'] * WIN)
        P(f'    builds after the count: {nb} key-value + {b1} phase-1 (B1) + {b2} table rebuilds (B2) + {bases} base = {nbuild} (the estimate B charged {nb + nfg0}); EW {nbuild*ew_now_c/3600:.2f} h (B: {(nb + nfg0)*ew_now_c/3600:.2f} h)')
        top = 10 * BUILD['central'] / 3600
        scr = (nb + b1)
        keep = (10 + b2 + bases) * ew_now_c / 3600
        P(f'    lever screen over the phase-1 values ({scr} = {nb} key-value + {b1}; the screen cannot take B2 keys): {scr*8/3600:.2f}-{scr*16/3600:.2f} h + 10 picked table builds + {b2} B2 + {bases} base builds {keep:.2f} h '
          f'= {scr*8/3600+keep:.2f}-{scr*16/3600+keep:.2f} h against {nbuild*ew_now_c/3600:.2f} h: {nbuild*ew_now_c/3600/(scr*16/3600+keep):.1f}-{nbuild*ew_now_c/3600/(scr*8/3600+keep):.1f}x (догадка: the 8-16 s a value is the November wall)')
        P(f'    lever WIN_PAR=4 on key-value builds: EW x 1/1.5 (CPU bound <= 1.8x): {nbuild*ew_now_c/3600:.2f} h -> {nbuild*ew_now_c/3600/1.5:.2f} h (saves {nbuild*ew_now_c/3600*(1-1/1.5):.2f} h)')
        items_b = 15
        P(f'    lever batched values (all items, 15 batches): {nbuild} builds x {BUILD_EXTRA_BATCH:.0f} s + {items_b} x {BUILD["central"]-LANE-TAIL["central"]*WIN-BUILD_EXTRA_BATCH:.0f} s = {(nbuild*BUILD_EXTRA_BATCH + items_b*(ew_now_c-BUILD_EXTRA_BATCH))/3600:.2f} h against {nbuild*ew_now_c/3600:.2f} h')
        kc = kres[('pooled', 'tail', 'central')][0]
        P('    rows x steps, pooled, tail, central, hours: row 8* ' + '  '.join(f'{k} {kc["8*"].get(k, 0)/3600:6.3f}' for k in STEPS) + f'  sum {sum(kc["8*"].values())/3600:6.3f}')
        P('')
    for stage in ('now', 'tail'):
        P(f'steps, stage {stage}: hours and % of total (fast / central / slow)')
        for e in EDGES:
            t = res[(stage, e)][1]; T = sum(t.values())
            P(f'  {e:8s} total {T/3600:6.2f} h  ' + '  '.join(f'{k} {t.get(k,0)/3600:5.2f} h {100*t.get(k,0)/T:4.1f}%' for k in STEPS))
    P('')
    P('rows x steps, stage tail, central, hours')
    rb = res[('tail', 'central')][0]
    for key, d in rb.items():
        P(f'  row {key:7s} ' + '  '.join(f'{k} {d.get(k,0)/3600:6.3f}' for k in STEPS) + f'  sum {sum(d.values())/3600:6.3f}')
    # levers on row 8 builds (central, stage tail)
    items8 = [r for r in rows if r['plane'] == '8' and r['task_or_entry'] not in GRID]   # the 79 key-value builds of the floor (8* counted apart)
    nb = sum(max(r['v'], 1) for r in items8)
    ew_now = (BUILD['central'] - LANE - TAIL['central'] * WIN)
    lv1 = sum(max(max(r['v'], 1) - 1, 0) for r in items8) * (BUILD['central'] - LANE - TAIL['central'] * WIN - BUILD_EXTRA_BATCH) / 3600
    P('')
    nfg = sum(r['v'] for r in rows if r['task_or_entry'] in FIRSTGEN)
    nfg = sum(r['v'] for r in rows if r['task_or_entry'] in FIRSTGEN)
    P(f'first-generation grids: {nfg} variants x {ew_now:.1f} s = {nfg*ew_now/3600:.1f} h of EW (модель; upper case)')
    P(f'row 8 builds: {nb} key-value builds in {len(items8)} items (+3 first-generation grids = 79 in the floor); EW per build now+tail {ew_now:.1f} s')
    P(f'lever batch values (no consumer yet, a lever row only, not in any edge): saves {lv1:.2f} h on the {nb} builds (model: extra value {BUILD_EXTRA_BATCH:.0f} s instead of {BUILD["central"]:.1f} s)')
    P(f'lever entry-grid pass as a SCREEN (cell summary, no per-signal table; condition: grid takes the K0N line and passes the gate): 8-16 s a value (0.5-1 s a window x 16, догадка), table builds only for the top 10 values')
    top = 10 * BUILD['central'] / 3600
    P(f'  {nb} key-value builds (79 in the floor with the 3 first-generation grids at 1 each): EW {nb*ew_now/3600:.2f} h -> screen {nb*8/3600:.2f}-{nb*16/3600:.2f} h + top-10 builds {top:.2f} h')
    P(f'  398 first-generation variants: EW {nfg*ew_now/3600:.2f} h -> screen {nfg*8/3600:.2f}-{nfg*16/3600:.2f} h + top-10 builds {top:.2f} h')
    f76 = (nb*8/3600 + top, nb*16/3600 + top); f398 = (nfg*8/3600 + top, nfg*16/3600 + top)
    P(f'  factor of the screen with the top-10 builds: 76 builds {nb*ew_now/3600/f76[1]:.1f}-{nb*ew_now/3600/f76[0]:.1f}x ({f76[0]:.2f}-{f76[1]:.2f} h); '
      f'398 variants {nfg*ew_now/3600/f398[1]:.1f}-{nfg*ew_now/3600/f398[0]:.1f}x ({f398[0]:.2f}-{f398[1]:.2f} h)')
    # TK-790 / TK-792 conditional (critic FIX 3)
    g = sum(GRID.values()) / 3600
    P(f'TK-790 / TK-792 (breakout grid, own 2 windows, November walls): {g:.2f} h = walls x 4.2 (догадка); x8 by window count (16 / 2) = {g*8/4.2:.2f} h; '
      f'CONDITIONAL on `breakout grid` taking the K0N line (no --ftab, e axis hardcoded 0.05-0.3, bails on reentry / zn / sre / pr / pw / keep_orders; не проверено)')
    P(f'  if the grid cannot take K0N: 480 level sets (384 + 96) by engine builds = {480*ew_now/3600:.1f} h before the e x e2 cells (модель)')
    # item accounting
    cn = collections.Counter(r['plane'] for r in rows)
    P(f'items: {len(rows)} in the table = {n_done} in the hours + {cn["N"]} plane N (not charged) + {cn["10"]} row 10 (not in any hour)')
    # two runs sharing srv (engine lock shared mode): speedup of a step = min(2, cores / cores busy of one run)
    cores_busy = {'EW': 4.6, 'LB': BUSY_LIST, 'FP': 6.7, 'XG': 6.7, 'OT': 6.7}   # EW: whole-process cores of 4 windows (profile, измерено); LB 606 CPU-s / 92.3 s; lane calls: 8 threads, idle share 8-25 %
    t = res[('tail', 'central')][1]
    sp = {k: min(2.0, CORES / cores_busy[k]) for k in STEPS}
    tsh = sum(t[k] / sp[k] for k in STEPS) / 3600
    P('')
    P('two runs share srv (stage tail, central): speedup per step ' + ', '.join(f'{k} {sp[k]:.2f}x' for k in STEPS)
      + f' -> {sum(t.values())/3600:.2f} h -> {tsh:.2f} h; edges: no gain (CPU-bound) {sum(t.values())/3600:.2f} h, cap 2x {sum(t.values())/7200:.2f} h')
    if bkj:
        tc = kres[('pooled', 'tail', 'central')][1]
        P(f'two runs share srv, reading C (pooled, stage tail, central): {sum(tc.values())/3600:.2f} h -> {sum(tc[k] / sp[k] for k in STEPS)/3600:.2f} h; edges: no gain {sum(tc.values())/3600:.2f} h, cap 2x {sum(tc.values())/7200:.2f} h')
    # row 10: shapes whose engine mechanism has a name in src/breakout/params.rs (grep, 16.12) vs none
    r10 = [r for r in rows if r['plane'] == '10']
    NONE = ('order book', 'other (liquidations)')
    OTHER = ('other project (G-016, DEX to CEX)',)
    a = [r for r in r10 if r['row10_shape'] in NONE]
    o = [r for r in r10 if r['row10_shape'] in OTHER]
    b = [r for r in r10 if r['row10_shape'] not in NONE + OTHER]
    hb = (len(b) * CALL['1'] + sum(r['v'] for r in b) / RATE['1']) / 3600
    P('')
    P(f'row 10: {len(r10)} items = {len(a)} no engine mechanism (order book / liquidations: code + data, days each) + {len(b)} with a Params name '
      f'(machine time if the switch does what the title needs: {hb:.2f} h, {sum(r["v"] for r in b)} variants) + {len(o)} other project')
    P('row 10 by shape: ' + str(dict(collections.Counter(r['row10_shape'] for r in r10))))
    with open(os.path.join(out, 'rerun-v2-model-output.txt'), 'w', encoding='utf-8', newline='\n') as f:
        f.write('\n'.join(lines) + '\n')
    # csv: stage, edge, row, step -> hours
    with open(os.path.join(out, 'rerun-v2-steps.csv'), 'w', encoding='utf-8', newline='') as f:
        w = csv.writer(f, lineterminator='\n'); w.writerow(['stage', 'edge', 'row'] + list(STEPS) + ['hours'])
        for (stage, edge), (by_row, tot) in res.items():
            for key, d in by_row.items():
                w.writerow([stage, edge, key] + [f'{d.get(k,0)/3600:.4f}' for k in STEPS] + [f'{sum(d.values())/3600:.4f}'])
    print('\n'.join(lines))


if __name__ == '__main__':
    main()
