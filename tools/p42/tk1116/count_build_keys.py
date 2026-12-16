#!/usr/bin/env python3
"""TK-1116: count the build keys of the 398 first-generation variants (L-129 97, L-130 55, TK-493 246 in the estimate).

A variant is a build when it changes a key the xgrid evaluator cannot evaluate over an existing table; otherwise it is a sweep / mask over one table.
The split is read from CODE, not from titles:
  X   evaluation key  = what `xgrid::spec::check_supported` lets differ from the table's base (exit ladder / stop / breakeven / trail keys + the portfolio keys + `fu`);
                        F = a feature filter (`fa fo fv`, TK-595 `--ftab`): a mask over the signal table made by the feature producer, no engine build.
  B2  exit key OUTSIDE that set (`ls sn sg sb sr sd tt tb rs tj natr_exit_p` ...): the table's exit replay cannot take it -> a table rebuild (phase 2; the signals are the same).
  B1  signal key: LS level-set key (engine block `levels`), CA entry / pool cell key (`e e2 natr_min t1h t24`, the cell axes of `breakout grid`), SIG other signal key
      (`natr_p color f r ban`) -> phase 1 + phase 2.
  V   vacuous: `track` (D >= E on the whole grid, byte-equal to the base, report p42-level-breakout-2026-11-14.md "Ось слежение D").
Sources of the variant lists (no engine run, no network):
  L-129   tools/p42/axes.py (stage 1: 70 one-at-a-time values) + the 26 edge extensions = the values of the report's axis tables that are not in AXES (97 configurations = 71 + 26, PBO line).
  L-130   its step A is the same grid again on 566 coins (protocol 13.1: "тем же скриптами"; report v2: 97 step-A trials) -> same configurations (pooled: no new build on today's base).
  TK-493  docs/research/freeze/tk599-grids.json (pass-1 cells 54 long / 58 short + the short `e` = 0.5 extension = 59); pass 2 repeats pass 1 (no step accepted: report "Конфигурация
          после прохода 1: база", "Проход 2 сошёлся"), the joint grid was not built, the forward folds slice the same runs (protocol 13.24 item 5).
Usage: count_build_keys.py [out_dir]   writes build-keys-398.tsv / .json / -summary.txt
"""
import collections, csv, json, os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, '..', '..', '..'))
sys.path.insert(0, os.path.join(ROOT, 'tools', 'p42'))
from axes import AXES, BASE, VACUOUS, stage1_variants  # noqa: E402

REPORT = os.path.join(ROOT, 'docs', 'archive', 'findings', 'p42-level-breakout-2026-11-14.md')
GRIDS = os.path.join(ROOT, 'docs', 'research', 'freeze', 'tk599-grids.json')
KEYS = os.path.join(ROOT, 'tools', 'p42', 'engine_keys.json')

# src/breakout/xgrid/spec.rs `check_supported` (the fields it copies from the table's base before comparing) + `PORT_KEYS`; engine key of each field (src/breakout/keys.tsv)
X_EXIT = {'s', 'n_tp', 't_low', 't_high', 'q', 'tpg', 'tpk', 'be', 'bm', 'tr', 'a', 'rr', 'rf', 'rk', 'w2'}
X_PORT = {'c', 'm', 'mm', 's_glob', 'w', 'ww', 'p', 'busy', 'reentry', 'fu'}
FEAT = {'fa', 'fo', 'fv'}
CELL_AXES = {'e', 'e2', 'natr_min', 't1h', 't24'}      # `breakout grid` cell_keys(ei, e2i, ni, ti, t24i, wi); the xgrid `en` masks over a superset table
CAT = {r['key']: r for r in json.load(open(KEYS, encoding='utf-8'))['keys']}


def verify_supported():
    """The X sets must equal the fields `check_supported` copies from the base (src/breakout/xgrid/spec.rs): a drift in the code fails here, loudly."""
    src = open(os.path.join(ROOT, 'src', 'breakout', 'xgrid', 'spec.rs'), encoding='utf-8').read()
    body = src.split('pub fn check_supported(', 1)[1].split('if q == *base', 1)[0]
    code = set(re.findall(r'\b(?:e|pq)\.(\w+) = (?:b|pb)\.\1;', body)) | set(re.findall(r'q\.filt\.(fu) = base\.filt\.fu;', body))
    mine = {CAT[k]['field'].split('.')[-1] for k in X_EXIT | X_PORT}
    assert code == mine, ('check_supported drifted from the X sets', sorted(code ^ mine))


def key_class(k):
    if k in VACUOUS:
        return 'V'
    if k in X_EXIT or k in X_PORT:
        return 'X'
    if k in FEAT:
        return 'F'
    r = CAT[k]
    if k in CELL_AXES:
        return 'CA'
    if r['block'] == 'levels':
        return 'LS'
    if r['field'].startswith('sig.'):
        return 'SIG'
    return 'B2'     # exit.* field outside the supported set


def variant_class(changes):
    cl = {key_class(k) for k in changes}
    if cl & {'LS', 'SIG', 'CA'}:
        return 'B1-LS' if 'LS' in cl else ('B1-SIG' if 'SIG' in cl else 'B1-CA')
    if 'B2' in cl:
        return 'B2'
    if cl & {'X', 'F'}:
        return 'F' if 'F' in cl else 'X'
    return 'V'


def build_tuple(changes):
    return tuple(sorted((k, str(v)) for k, v in changes.items() if key_class(k) in ('LS', 'SIG', 'CA', 'B2')))


def num(s):
    return float(s.replace(',', '.'))


def report_axis_values():
    """{axis: set of values} over the long and the short axis table of the L-129 report."""
    txt = open(REPORT, encoding='utf-8').read().split('\n')
    out, sides = collections.defaultdict(set), 0
    for i, line in enumerate(txt):
        if line.startswith('**Оси (лонг)') or line.startswith('**Оси (шорт)'):
            sides += 1
            j = i + 1
            while not txt[j].startswith('| ось'):
                j += 1
            j += 2
            while txt[j].startswith('|'):
                cells = [c.strip() for c in txt[j].strip('|').split('|')]
                for v in cells[1].split(','):
                    out[cells[0]].add(num(v))
                j += 1
    assert sides == 2, sides
    return out


def l129():
    base_values = report_axis_values()
    rows = []
    for vid, ch in stage1_variants()[1:]:
        (ax, v), = ch.items()
        rows.append(('L-129', 'both', vid, ch, 'stage1'))
    n1 = len(rows)
    ext = []
    for ax, vals in AXES.items():
        for v in sorted(base_values.get(ax, ())):
            if not any(abs(v - x) < 1e-9 for x in vals):
                ext.append((ax, v))
    for ax, v in ext:
        rows.append(('L-129', 'both', 'v_%s_%g' % (ax, v), {ax: v}, 'ext'))
    return rows, n1, len(ext)


def tk493():
    g = json.load(open(GRIDS, encoding='utf-8'))
    rows = []
    for side in ('L', 'S'):
        for ax in g['sides'][side]:
            for c in ax['cells']:
                rows.append(('TK-493', side, c['id'], {k: v for k, v in c['patch'].items()}, 'pass1'))
        for f in g['features'][side]:
            for cut in f['cut_pcts']:
                rows.append(('TK-493', side, 'F_%s_%s_%d' % (f['fa'], f['fo'], cut), {'fa': f['fa'], 'fo': f['fo'], 'fv': 'q%d' % cut}, 'pass1'))
    # the short side's registered extension (protocol 13.24: e 0.5, the neighbour of the upper edge) = the record's "59 cells" a pass
    rows.append(('TK-493', 'S', 'e_0.5', {'e': '0.5'}, 'ext'))
    return rows


def main():
    sys.stdout.reconfigure(encoding='utf-8')
    verify_supported()
    out = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, 'kb', 'task', 'TK-1116')
    r129, n1, next_ = l129()
    r493 = tk493()
    rows = r129 + r493
    lines, P = [], None
    lines_add = lines.append
    # per-variant table
    tsv = []
    for grid, side, vid, ch, src in rows:
        c = variant_class(ch)
        tsv.append(dict(grid=grid, side=side, id=vid, source=src, keys=' '.join('%s=%s' % (k, v) for k, v in ch.items()),
                        key_classes=' '.join(sorted({key_class(k) for k in ch})), cls=c, build=('%s|%s|%s' % (grid, side, ';'.join('%s=%s' % kv for kv in build_tuple(ch)))) if build_tuple(ch) else ''))
    with open(os.path.join(out, 'build-keys-398.tsv'), 'w', encoding='utf-8', newline='\n') as f:
        w = csv.DictWriter(f, fieldnames=list(tsv[0]), delimiter='\t', lineterminator='\n')
        w.writeheader(); w.writerows(tsv)
    # counts
    by = collections.defaultdict(collections.Counter)
    builds = collections.defaultdict(set)
    ls_sets = collections.defaultdict(set)
    sup_sets = collections.defaultdict(set)      # builds if the cell axes ride as masks of one superset table
    for r in tsv:
        by[r['grid']][r['cls']] += 1
        if r['build']:
            builds[r['grid']].add(r['build'])
            ks = [kv for kv in r['build'].split('|')[2].split(';') if kv.split('=')[0] not in CELL_AXES]
            if ks:
                sup_sets[r['grid']].add(r['build'].split('|')[0] + '|' + r['build'].split('|')[1] + '|' + ';'.join(ks))
        if r['cls'] == 'B1-LS':
            ls_sets[r['grid']].add(r['build'])
    classes = ('X', 'F', 'V', 'B2', 'B1-CA', 'B1-SIG', 'B1-LS')
    P = lines_add
    P('TK-1116 build keys of the first-generation grids (count over the variant lists; code classes, see the docstring)')
    P('')
    P('L-129: %d stage-1 non-base values (axes.py) + %d edge extensions = %d non-base configurations + the base = %d (report: "97 конфигураций")' % (n1, next_, n1 + next_, n1 + next_ + 1))
    P('TK-493: pass-1 cells L %d + S %d (long 45 + F 9, short 43 + F 15 + extension e 0.5); report m = 108 / 118 = both passes; pass 2 repeats pass 1 -> distinct configurations = cells' %
      (sum(1 for r in tsv if r['grid'] == 'TK-493' and r['side'] == 'L'), sum(1 for r in tsv if r['grid'] == 'TK-493' and r['side'] == 'S')))
    P('')
    P('%-8s %5s | %s | %s' % ('grid', 'cells', ' '.join('%6s' % c for c in classes), 'distinct builds (B1 + B2)'))
    tot = collections.Counter()
    for g in ('L-129', 'TK-493'):
        n = sum(by[g].values())
        P('%-8s %5d | %s | %d' % (g, n, ' '.join('%6d' % by[g][c] for c in classes), len(builds[g])))
        tot.update(by[g])
    P('%-8s %5d | %s | %d' % ('sum', sum(tot.values()), ' '.join('%6d' % tot[c] for c in classes), sum(len(b) for b in builds.values())))
    P('')
    b129, b493 = len(builds['L-129']), len(builds['TK-493'])
    P('L-130 (55 in the estimate): the same 97-configuration grid as L-129 on another universe -> pooled on today\'s base: 0 new builds (unpooled reading: 55 x %d / 97 = %.1f)' % (b129, 55 * b129 / 97))
    P('DISTINCT BUILD KEYS of the 398 charged variants: %d (L-129 %d + L-130 0 + TK-493 %d); the estimate charged 398 builds' % (b129 + b493, b129, b493))
    P('  of them phase-1 (B1): L-129 %d, TK-493 %d; table rebuilds on the same signals (B2): L-129 %d, TK-493 %d' % (
        sum(by['L-129'][c] for c in ('B1-CA', 'B1-SIG', 'B1-LS')), sum(by['TK-493'][c] for c in ('B1-CA', 'B1-SIG', 'B1-LS')), by['L-129']['B2'], by['TK-493']['B2']))
    P('  level-set lines (B1-LS): L-129 %d, TK-493 %d' % (by['L-129']['B1-LS'], by['TK-493']['B1-LS']))
    P('  if e / e2 / natr_min / t1h / t24 ride as masks of one superset table (xgrid `en`, TK-1112; a lever, not the headline): builds %d (L-129 %d, TK-493 %d)' % (
        len(sup_sets['L-129']) + len(sup_sets['TK-493']), len(sup_sets['L-129']), len(sup_sets['TK-493'])))
    # reconciliation with the estimate's variant counts
    P('')
    P('reconciliation of the charged counts: L-129 97 = %d non-base + the base (match); L-130 55 = not reproducible from the record (step A is the L-129 grid: 97 trials, report v2 line 23); '
      'TK-493 246 vs the record: m = 108 + 118 = 226 trials = %d distinct configurations (pass 2 repeats pass 1)' % (n1 + next_, b493 and sum(by['TK-493'].values())))
    # per-axis breakdown, L-129
    P('')
    P('L-129 configurations by changed key (class): ' + ', '.join('%s %s %d' % (k, key_class(k), n) for k, n in collections.Counter(list(r[3])[0] for r in r129).items()))
    P('TK-493 cells by key (class): ' + ', '.join('%s %s %d' % (k, key_class(k), n) for k, n in collections.Counter(k for r in r493 for k in r[3]).items()))
    open(os.path.join(out, 'build-keys-398-summary.txt'), 'w', encoding='utf-8', newline='\n').write('\n'.join(lines) + '\n')
    # json for the estimate (rerun_estimate_v2.py --build-keys)
    g493 = json.load(open(GRIDS, encoding='utf-8'))
    js = {
        # builds = distinct build keys (B1 + B2); base_builds = the grid's own base config(s); calls = lane calls (one a swept / masked variant, the builds' own included)
        'L-129': {'charged': 97, 'cells': n1 + next_ + 1, 'builds': b129, 'base_builds': 1, 'calls': n1 + next_ + 1, 'classes': dict(by['L-129'])},
        'L-130': {'charged': 55, 'builds': 0, 'base_builds': 0, 'builds_unpooled': round(55 * b129 / 97), 'calls': 55, 'same_grid_as': 'L-129'},
        'TK-493': {'charged': 246, 'cells': sum(by['TK-493'].values()), 'builds': b493, 'base_builds': 2, 'calls': sum(by['TK-493'].values()),
                   'feature_families': sum(len(g493['features'][s]) for s in 'LS'), 'feature_values': by['TK-493']['F'] and sum(len(f['cut_pcts']) for s in 'LS' for f in g493['features'][s]),
                   'classes': dict(by['TK-493'])},
        'distinct_builds': b129 + b493,
        'superset_builds': len(sup_sets['L-129']) + len(sup_sets['TK-493']),
    }
    json.dump(js, open(os.path.join(out, 'build-keys-398.json'), 'w', encoding='utf-8', newline='\n'), indent=1)
    print('\n'.join(lines))


if __name__ == '__main__':
    main()
