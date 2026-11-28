import {Fragment, useEffect, useMemo, useState} from 'react';
import {Table, TableBody, TableCell, TableHead, TableHeader, TableRow} from '@/components/ui/table';
import {ints, money, num, trDT} from '@/lib/fmt';
import {cn} from '@/lib/utils';
import {SetupChart, type SetupMeta} from './SetupChart';
import {Builder} from './Builder';

// ── вкладка «Воронка» (TK-749 v2): какое правило срезало какие сетапы. Данные: data/funnel.json (сводка), data/funnel-setups.json (все сетапы с причиной и значениями правил), data/funnel/<№>.json (минутки сетапа);
// всё строит tk749_report.py. Минута среза — первая минута периода в зоне входа; одна причина на сетап; метка «найдено на этих данных».
type Row = Record<string, any>;
const FILTERS = ['natr', 'vxhr', 't1h', 't24', 'wait', 'touch', 'share', 'close'];
const SHORT: Record<string, string> = {natr: 'NATR', vxhr: 'потолок волатильности / час', t1h: 'оборот за час', t24: 'оборот за сутки', wait: 'ожидание', touch: 'касание', share: 'проторговка', close: 'закрытие у уровня'};
const PAGE = 50;
const pct = (v: number, d = 2) => num(v, d);

const inRule = (r: Row, key: string) => {
  const b = FILTERS.indexOf(key);
  return b >= 0 ? r.c === 's_' + key || (r.c === 'multi' && ((r.m >> b) & 1) === 1) : r.c === key;
};
const others = (r: Row, key: string) => FILTERS.filter((k, b) => k !== key && ((r.m >> b) & 1) === 1).map(k => SHORT[k]);

// значение правила на минуте среза против порога
function valText(key: string, r: Row, thr: Row): string {
  const v = r.v as number[] | null;
  if (!v) return '';
  const [natr, t1h, t24, set, tch, nin, nd, by] = v;
  switch (key) {
    case 'natr': return `NATR ${pct(natr / 1e6)} % < ${pct(thr.natr / 1e6)} %`;
    case 't1h': return `${ints(Math.round(t1h / 1e5))} $ < ${ints(Math.round(thr.t1h / 1e5))} $`;
    case 't24': return `${ints(Math.round(t24 / 1e5))} $ < ${ints(Math.round(thr.t24 / 1e5))} $`;
    case 'wait': return `${set} мин < ${thr.wait} мин`;
    case 'touch': return tch < 0 ? 'касания не было' : `последнее касание ${tch} мин назад (нужно ≤ ${thr.fk} мин)`;
    case 'share': return `${nd ? pct((nin / nd) * 100, 0) : 0} % минут у уровня < ${thr.share} %`;
    case 'close': return `закрытий на уровне или за ним: ${by}`;
    default: return '';
  }
}
function whatText(key: string, r: Row, thr: Row): string {
  if (FILTERS.includes(key)) return valText(key, r, thr);
  if (key === 'd_pp' || key === 'l_pp') return `убит проколом ${r.k ? trDT(r.k) : ''}`;
  if (key.startsWith('l_') && key !== 'l_none') return r.e ? `конец жизни ${trDT(r.e)}` : '';
  if (key === 'l_none') return 'цена не подошла к зоне';
  if (key === 'multi') return FILTERS.filter((k, b) => (r.m >> b) & 1).map(k => `${SHORT[k]}: ${valText(k, r, thr)}`).join('; ');
  if (key === 'trade' && r.tr) return `сделка ${money(r.tr.pnl, 2)} $`;
  return '';
}

function Rules({d, sel, onSel}: {d: Row; sel: string; onSel: (k: string) => void}) {
  const rules = d.rules as Row[];
  const groups: [string, string][] = [['f', 'Фильтры на минуте среза'], ['m', 'Несколько правил сразу'], ['d', 'Уровень умер'], ['c', 'Дошли до кандидата']];
  const zero = rules.filter(r => r.n === 0);
  const line = (r: Row) => (
    <button key={r.key} type="button" data-rule={r.key} title={r.tip} onClick={() => onSel(r.key)}
      className={cn('grid w-full grid-cols-[1fr_auto_auto] items-baseline gap-x-3 rounded px-2 py-1 text-left text-sm hover:bg-accent', sel === r.key && 'bg-accent font-semibold')}>
      <span>{r.name}</span>
      <span className="tabular-nums">{ints(r.n)}</span>
      <span className="w-14 text-right tabular-nums text-muted-foreground">{r.grp === 'f' ? ints(r.only) : ''}</span>
    </button>
  );
  return (
    <div className="space-y-3" data-fn="rules">
      <div className="grid grid-cols-[1fr_auto_auto] gap-x-3 px-2 text-xs text-muted-foreground"><span>Правило</span><span>не прошли</span><span className="w-14 text-right" title="Сетапы, у которых на минуте среза не сдано только это правило">только оно</span></div>
      {groups.map(([g, title]) => {
        const rs = rules.filter(r => r.grp === g && r.n > 0);
        return rs.length ? <div key={g}><div className="mb-1 px-2 text-xs font-semibold uppercase tracking-wide text-muted-foreground">{title}</div>{rs.map(line)}</div> : null;
      })}
      {zero.length ? (
        <details data-fn="zero"><summary className="cursor-pointer px-2 text-sm text-muted-foreground">ещё {zero.length} {zero.length < 5 ? 'правила' : 'правил'} — 0</summary>
          <div className="mt-1">{zero.map(r => <div key={r.key} className="px-2 py-0.5 text-sm text-muted-foreground" title={r.tip}>{r.name}{r.active ? '' : ' — не включено в этой базе'}</div>)}</div>
        </details>
      ) : null}
      <p className="px-2 text-xs text-muted-foreground" data-fn="check">
        Проверка: {ints(d.head.setups)} сетапов = {ints(d.parts.only)} (не сдано одно правило) + {ints(d.parts.multi)} (несколько) + {ints(d.parts.dead_zone)} (убиты в зоне) + {ints(d.parts.dead_before)} (умерли до зоны) + {ints(d.parts.cand)} (кандидаты).
        В строках фильтров сетап с несколькими причинами стоит в каждой из них, поэтому их сумма больше.
      </p>
    </div>
  );
}

function Detail({row, rule, d, dark}: {row: Row; rule: Row; d: Row; dark: boolean}) {
  const [raw, setRaw] = useState<Row | null>(null), [err, setErr] = useState(''), [wide, setWide] = useState(false);
  useEffect(() => {
    let live = true;
    fetch(`data/funnel/${row.i}.json?v=${d.v}`).then(r => { if (!r.ok) throw new Error(`HTTP ${r.status}`); return r.json(); }).then(j => live && setRaw(j)).catch(e => live && setErr(String(e.message || e)));
    return () => { live = false; };
  }, [row.i, d.v]);
  const meta: SetupMeta = useMemo(() => ({ms: row.t, level: row.p, natrThr: d.thr.natr ? d.thr.natr / 1e6 : null, entryLabel: 'здесь был бы вход', killLabel: row.c === 'd_pp' || row.c === 'l_pp' ? 'убит проколом' : 'убит', endLabel: 'конец жизни'}), [row, d.thr]);
  const key = rule.key;
  const info = whatText(FILTERS.includes(key) ? key : row.c, row, d.thr);
  const oth = FILTERS.includes(key) ? others(row, key) : [];
  return (
    <div className="space-y-2 p-2" data-fn="ex">
      <div className="text-sm"><b>{String(row.s).replace(/USDT$/, '')}</b> · минута среза {trDT(row.t)}{row.z ? '' : ' (цена в зону не входила)'} · уровень {num(row.p, row.p >= 1 ? 4 : 6)}{info ? <> · <b>{info}</b></> : null}{oth.length ? <> · ещё не пройдено: {oth.join(', ')}</> : null}
        {row.tr ? <> · сделка {money(row.tr.pnl, 2)} $ {row.tr.i != null ? <a className="underline" href={`#trades/d30/0/${row.tr.i}`}>график сделки №{row.tr.i}</a> : null}</> : null}
      </div>
      <div className="flex gap-2 text-sm">
        <button type="button" className={cn('rounded border px-2 py-0.5 hover:bg-accent', !wide && 'bg-accent font-semibold')} onClick={() => setWide(false)}>минутки ±3 ч</button>
        <button type="button" className={cn('rounded border px-2 py-0.5 hover:bg-accent', wide && 'bg-accent font-semibold')} onClick={() => setWide(true)} data-fn="wide">шире — сутки, 5 мин</button>
      </div>
      {err ? <div className="fan-msg">не загрузилось: {err}</div> : raw ? <SetupChart raw={raw} meta={meta} wide={wide} dark={dark} /> : <div className="fan-msg">загрузка…</div>}
      <div className="text-xs text-muted-foreground">Пунктир — цена уровня от рождения до конца жизни; стрелка — первая минута в зоне входа, где был бы вход; синяя точечная линия — граница зоны входа (цена в ней — можно входить); снизу — NATR монеты, красная линия — порог.</div>
    </div>
  );
}

function Browser({d, all}: {d: Row; all: Row[]}) {
  const first = (d.rules as Row[]).find(r => r.n > 0 && r.grp === 'f')?.key ?? (d.rules as Row[]).find(r => r.n > 0)?.key ?? 'natr';
  const [sel, setSel] = useState<string>(first), [only, setOnly] = useState(false), [page, setPage] = useState(0), [open, setOpen] = useState<number | null>(null);
  const rule = (d.rules as Row[]).find(r => r.key === sel)!;
  const dark = document.documentElement.classList.contains('dark');
  const list = useMemo(() => all.filter(r => (only && FILTERS.includes(sel) ? r.c === 's_' + sel : inRule(r, sel))), [all, sel, only]);
  const pages = Math.max(1, Math.ceil(list.length / PAGE)), pg = Math.min(page, pages - 1);
  const rows = list.slice(pg * PAGE, (pg + 1) * PAGE);
  const choose = (k: string) => { setSel(k); setPage(0); setOpen(null); };
  const isF = FILTERS.includes(sel);
  return (
    <div className="grid gap-4 lg:grid-cols-[minmax(0,340px)_minmax(0,1fr)]" data-fn="cut">
      <Rules d={d} sel={sel} onSel={choose} />
      <div className="min-w-0 space-y-2" data-fn="list">
        <div className="flex flex-wrap items-baseline justify-between gap-2">
          <h3 className="text-base font-semibold" title={rule.tip}>{rule.name}: {ints(list.length)}</h3>
          {isF ? (
            <div className="flex gap-1 text-sm" data-fn="only">
              {[[false, 'все'], [true, 'только это правило']].map(([v, t]) => <button key={String(v)} type="button" className={cn('rounded border px-2 py-0.5 hover:bg-accent', only === v && 'bg-accent font-semibold')} onClick={() => { setOnly(v as boolean); setPage(0); setOpen(null); }}>{t as string}</button>)}
            </div>
          ) : null}
        </div>
        <div className="flex items-center gap-2 text-sm text-muted-foreground" data-fn="pager">
          <button type="button" className="rounded border px-2 py-0.5 hover:bg-accent disabled:opacity-40" disabled={pg === 0} onClick={() => { setPage(pg - 1); setOpen(null); }}>‹</button>
          <span>{list.length ? `${ints(pg * PAGE + 1)}–${ints(Math.min(list.length, (pg + 1) * PAGE))} из ${ints(list.length)}` : '0'}</span>
          <button type="button" className="rounded border px-2 py-0.5 hover:bg-accent disabled:opacity-40" disabled={pg >= pages - 1} onClick={() => { setPage(pg + 1); setOpen(null); }}>›</button>
          <span>по времени, GMT+4 · клик по строке — график</span>
        </div>
        <div className="overflow-x-auto rounded-md border">
          <Table>
            <TableHeader><TableRow className="hover:bg-transparent">
              <TableHead className="whitespace-normal">Монета, время среза</TableHead>
              <TableHead className="whitespace-normal text-right">Цена уровня</TableHead>
              <TableHead className="whitespace-normal">{isF ? 'Значение / порог' : 'Что случилось'}</TableHead>
              {isF ? <TableHead className="whitespace-normal">Ещё не пройдено</TableHead> : null}
              {isF ? <TableHead className="whitespace-normal text-center">Только это</TableHead> : null}
            </TableRow></TableHeader>
            <TableBody>
              {rows.map(r => (
                <Fragment key={r.i}>
                  <TableRow data-i={r.i} className="cursor-pointer" onClick={() => setOpen(open === r.i ? null : r.i)}>
                    <TableCell className="whitespace-normal"><b>{String(r.s).replace(/USDT$/, '')}</b> <span className="text-muted-foreground">{trDT(r.t)}</span></TableCell>
                    <TableCell className="text-right tabular-nums">{num(r.p, r.p >= 1 ? 4 : 6)}</TableCell>
                    <TableCell className="whitespace-normal">{whatText(sel, r, d.thr)}</TableCell>
                    {isF ? <TableCell className="whitespace-normal">{others(r, sel).join(', ') || '—'}</TableCell> : null}
                    {isF ? <TableCell className="text-center">{r.c === 's_' + sel ? 'да' : 'нет'}</TableCell> : null}
                  </TableRow>
                  {open === r.i ? <TableRow className="hover:bg-transparent"><TableCell colSpan={isF ? 5 : 3} className="whitespace-normal bg-muted/30 p-0"><Detail row={r} rule={rule} d={d} dark={dark} /></TableCell></TableRow> : null}
                </Fragment>
              ))}
            </TableBody>
          </Table>
        </div>
      </div>
    </div>
  );
}

function OffTable({d}: {d: Row}) {
  const h = d.head;
  return (
    <section data-fn="off">
      <h3 className="mb-1 text-base font-semibold">Что будет, если снять или добавить правило</h3>
      <p className="mb-2 text-sm text-muted-foreground">Каждое правило меняется одно, остальные — как есть. Сделок и сумма за те же 30 дней; «к базе» — разница числа сделок. Σ в скобках — число сделок, если их меньше 15. Наведите на правило — подсказка.</p>
      <div className="overflow-x-auto rounded-md border">
        <Table>
          <TableHeader><TableRow className="hover:bg-transparent">
            <TableHead className="whitespace-normal">Правило</TableHead><TableHead className="text-right">Сделок</TableHead><TableHead className="text-right">Σ $</TableHead><TableHead className="text-right">к базе</TableHead>
          </TableRow></TableHeader>
          <TableBody>
            <TableRow className="bg-muted/40 font-semibold"><TableCell className="whitespace-normal">Как есть (все правила базы)</TableCell><TableCell className="text-right tabular-nums">{ints(h.trades)}</TableCell><TableCell className="text-right tabular-nums">{money(h.sum, 2)}</TableCell><TableCell /></TableRow>
            {(d.off as Row[]).map(r => (
              <TableRow key={r.kind + r.key} data-off={r.key}>
                <TableCell className="whitespace-normal" title={r.tip}>{r.name}</TableCell>
                <TableCell className="text-right tabular-nums">{ints(r.n)}</TableCell>
                <TableCell className="text-right tabular-nums">{money(r.sum, 2)}{r.n < 15 ? <span className="text-xs text-muted-foreground"> ({r.n})</span> : null}</TableCell>
                <TableCell className="text-right tabular-nums">{r.dn === 0 ? '0' : (r.dn > 0 ? '+' : '−') + ints(Math.abs(r.dn))}</TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </div>
    </section>
  );
}

function BaseFunnel() {
  const [d, setD] = useState<Row | null>(null), [all, setAll] = useState<Row[] | null>(null), [err, setErr] = useState('');
  useEffect(() => {
    const get = (u: string) => fetch(u + '?v=' + Date.now()).then(r => { if (!r.ok) throw new Error(`${u}: HTTP ${r.status}`); return r.json(); });
    get('data/funnel.json').then(setD).catch(e => setErr(String(e.message || e)));
    get('data/funnel-setups.json').then(setAll).catch(e => setErr(String(e.message || e)));
  }, []);
  if (err) return <div className="fan-msg">не загрузилось: {err}</div>;
  if (!d || !all) return <div className="fan-msg">загрузка…</div>;
  const h = d.head, f = d.formation;
  return (
    <div className="space-y-6" data-fn="root">
      <div className="muted small">{d.label} · после комиссий · время GMT+4</div>
      <p className="text-sm" data-fn="head">
        30 дней 26.10–24.11: живых сетапов <b>{ints(h.setups)}</b> → кандидатов <b>{ints(h.cands)}</b> → сделок <b>{ints(h.trades)}</b> ({money(h.sum, 2)} $).
        Фильтр монеты NATR не пройден у <b>{ints(h.natr_fail)}</b> сетапов ({Math.round((h.natr_fail / h.setups) * 100)} %)
        {h.natr_off ? <>; без него — <b>{ints(h.natr_off.n)}</b> сделок, {money(h.natr_off.sum, 2)} $</> : null}. Найдено на этих данных.
        {h.v0 ? <span className="text-muted-foreground"> Раньше (база TK-741): {ints(h.v0.n)} сделок {money(h.v0.sum, 2)} $; без часового фильтра: {h.v1 ? ints(h.v1.n) : '—'}.</span> : null}
      </p>
      <section data-fn="seq">
        <h3 className="mb-1 text-base font-semibold">Срез: выберите правило — справа все сетапы, которые оно срезало</h3>
        <p className="mb-2 text-sm text-muted-foreground">Сетап — уровень на монете. Минута среза — первая минута, когда цена была в зоне входа; на ней видно, какие правила не сданы и с какими значениями. Если уровень убит, пока цена в зоне, а после убийства фильтры были бы сданы, причиной считается убийство.</p>
        <Browser d={d} all={all} />
      </section>
      <OffTable d={d} />
      <details data-fn="more">
        <summary className="cursor-pointer text-sm font-semibold">Подробности счёта</summary>
        <p className="mt-2 text-sm text-muted-foreground">
          Формирование уровней в периоде: пивотов подтверждено {ints(f.pivots)}, присоединилось к живому уровню {ints(f.joined)}, новых попыток {ints(f.tried)}, отброшено пивотов меньше нужного числа {ints(f.small)}, отменено заколом {ints(f.zakol)}, рождено уровней {ints(f.born)}.
          Живых сетапов в периоде {ints(f.alive)}: из них {ints(f.pre)} рождены до 26.10 (в «рождено» не входят).
        </p>
      </details>
    </div>
  );
}

// TK-754: вкладка = конструктор набора правил (Builder, мгновенный счёт по границе Парето) + срез базы v1-own TK-749 (грузится по раскрытию)
export function Funnel() {
  const [base, setBase] = useState(false);
  return (
    <div className="space-y-6" data-fn="shell">
      <div className="eq-h"><h2>Воронка</h2><span className="muted small">набор правил на сетке порогов · после комиссий · время GMT+4</span></div>
      <Builder />
      <details data-fn="base" onToggle={e => setBase((e.currentTarget as HTMLDetailsElement).open)}>
        <summary className="cursor-pointer text-base font-semibold">Срез базы v1-own — как было (TK-749)</summary>
        <div className="mt-3">{base ? <BaseFunnel /> : null}</div>
      </details>
    </div>
  );
}
