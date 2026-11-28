import {useEffect, useState} from 'react';
import {Table, TableBody, TableCell, TableHead, TableHeader, TableRow} from '@/components/ui/table';
import {ints, money, num, trDT} from '@/lib/fmt';
import {cn} from '@/lib/utils';

// ── вкладка «Воронка» (TK-749): из-за каких правил срезается сколько сетапов и сделок; данные — data/funnel.json (tk749_report.py). Единица — сетап и сделка; метка «найдено на этих данных».
type Row = Record<string, any>;
const GATE_RU: Record<string, string> = {natr: 'фильтр монеты (NATR)', vxhr: 'потолок / окно часа', t1h: 'оборот за час', t24: 'оборот за сутки', wait: 'ожидание 30 мин', touch: 'касание', share: 'доля проторговки', close: 'закрытие на уровне',
  cand: 'кандидат', pp: 'минутный прокол (pp)', li: 'старение (li)', pierce: 'часовой прокол основного', hclose: 'закрытие часа за уровнем', inner: 'внутренний вышел', none: 'не дошла до зоны', forbid: 'запрет уровня'};
const ru = (xs: string[]) => (xs && xs.length ? xs.map(x => GATE_RU[x] || x).join(' + ') : '—');
const th = 'whitespace-normal text-right';
const td = 'text-right tabular-nums';

function Cell({v, d = 0}: {v: number | null | undefined; d?: number}) {
  return <TableCell className={td}>{v == null ? '' : d ? num(v, d) : ints(v)}</TableCell>;
}
const sgn = (v: number | undefined) => (v == null ? '' : v === 0 ? '0' : (v > 0 ? '+' : '−') + ints(Math.abs(v)));

function Scroll({children}: {children: React.ReactNode}) {
  return <div className="overflow-x-auto rounded-md border [&_table]:min-w-[760px]">{children}</div>;
}

function Ladder({rows, title, note}: {rows: Row[]; title: string; note?: string}) {
  if (!rows.length) return null;
  return (
    <section data-fn="ladder">
      <h3 className="mb-1 text-base font-semibold">{title}</h3>
      {note ? <p className="mb-2 text-sm text-muted-foreground">{note}</p> : null}
      <Scroll>
        <Table>
          <TableHeader><TableRow className="hover:bg-transparent">
            <TableHead className="whitespace-normal">Шаг</TableHead>
            {['Сделок', 'Δ сделок', 'Σ $', 'Δ Σ $', 'Сетапов в периоде', 'дошли до зоны', 'кандидатов', 'торговались'].map(t => <TableHead key={t} className={th}>{t}</TableHead>)}
          </TableRow></TableHeader>
          <TableBody>
            {rows.map(r => (
              <TableRow key={r.id} data-id={r.id}>
                <TableCell className="whitespace-normal"><b>{r.name}</b><div className="text-xs text-muted-foreground">{r.keys || 'без ключей'}</div></TableCell>
                <Cell v={r.n} /><TableCell className={td}>{sgn(r.dn)}</TableCell><TableCell className={td}>{money(r.sum, 2)}{r.n < 15 ? <span className="text-xs text-muted-foreground"> ({r.n})</span> : null}</TableCell>
                <TableCell className={td}>{r.dsum == null ? '' : money(r.dsum, 2)}</TableCell>
                <Cell v={r.setups} /><Cell v={r.zone} /><Cell v={r.cand} /><Cell v={r.traded} />
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </Scroll>
    </section>
  );
}

function Variants({rows, title, note, ref0}: {rows: Row[]; title: string; note?: string; ref0: string}) {
  if (!rows.length) return null;
  return (
    <section data-fn="variants">
      <h3 className="mb-1 text-base font-semibold">{title}</h3>
      {note ? <p className="mb-2 text-sm text-muted-foreground">{note}</p> : null}
      <Scroll>
        <Table>
          <TableHeader><TableRow className="hover:bg-transparent">
            <TableHead className="whitespace-normal">Правило</TableHead>
            {['Сделок', `Δ к ${ref0}`, 'Σ $', 'Δ Σ $', 'впущено сделок', 'их Σ $', 'вытеснено сделок', 'их Σ $', 'кандидатов'].map(t => <TableHead key={t} className={th}>{t}</TableHead>)}
          </TableRow></TableHeader>
          <TableBody>
            {rows.map(r => (
              <TableRow key={r.id} data-id={r.id}>
                <TableCell className="whitespace-normal"><b>{r.name}</b></TableCell>
                <Cell v={r.n} /><TableCell className={td}>{sgn(r.dn)}</TableCell><TableCell className={td}>{money(r.sum, 2)}</TableCell><TableCell className={td}>{money(r.dsum, 2)}</TableCell>
                <Cell v={r.let_n} /><TableCell className={td}>{r.let_n ? money(r.let_sum, 2) : '—'}</TableCell><Cell v={r.lost_n} /><TableCell className={td}>{r.lost_n ? money(r.lost_sum, 2) : '—'}</TableCell>
                <Cell v={r.cand} />
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </Scroll>
    </section>
  );
}

// мини-график примера: свечи шагом step минут, линия уровня, отметки; время — GMT+4
function ExChart({e}: {e: Row}) {
  const W = 720, H = 260, L = 8, R = 62, T = 8, B = 22;
  const n = e.t.length;
  const lo = Math.min(...e.l, e.price), hi = Math.max(...e.h, e.price), pad = (hi - lo) * 0.06 || hi * 0.001;
  const y0 = lo - pad, y1 = hi + pad;
  const tmin = e.t[0] * 60000, tmax = (e.t[n - 1] + e.step) * 60000;
  const X = (ms: number) => L + ((ms - e.t0 - tmin) / (tmax - tmin)) * (W - L - R);
  const Y = (p: number) => T + (1 - (p - y0) / (y1 - y0)) * (H - T - B);
  const bw = Math.max(1, (W - L - R) / n * 0.7);
  const marks: [number | null, string, string][] = [[e.born, 'рождён', '#8884'], [e.start, 'начало', '#6a6a'], [e.zone, 'зона', '#2a8a'], [e.pp, 'прокол', '#d33'], [e.end, 'конец', '#a6a']];
  const tr = e.trade;
  const ticks = [0, 0.25, 0.5, 0.75, 1].map(f => e.t0 + tmin + f * (tmax - tmin));
  return (
    <svg viewBox={`0 0 ${W} ${H}`} className="w-full max-w-3xl" data-fn="chart" role="img" aria-label={`${e.sym}: сетап`}>
      <rect x={L} y={T} width={W - L - R} height={H - T - B} fill="none" stroke="currentColor" strokeOpacity={0.15} />
      {e.t.map((t: number, i: number) => {
        const ms = e.t0 + t * 60000, up = e.c[i] >= e.o[i], col = up ? '#2a9d6f' : '#d9534f', x = X(ms + e.step * 30000);
        return (<g key={i} stroke={col} fill={col}>
          <line x1={x} x2={x} y1={Y(e.h[i])} y2={Y(e.l[i])} />
          <rect x={x - bw / 2} width={bw} y={Math.min(Y(e.o[i]), Y(e.c[i]))} height={Math.max(1, Math.abs(Y(e.o[i]) - Y(e.c[i])))} />
        </g>);
      })}
      <line x1={L} x2={W - R} y1={Y(e.price)} y2={Y(e.price)} stroke="#e8a317" strokeWidth={1.5} strokeDasharray="5 3" />
      <text x={W - R + 4} y={Y(e.price) + 4} fontSize={11} fill="currentColor">{num(e.price, e.price >= 1 ? 4 : 6)}</text>
      {marks.filter(([ms]) => ms != null && ms >= e.t0 + tmin && ms <= e.t0 + tmax).map(([ms, lab, col], i) => (
        <g key={lab}><line x1={X(ms as number)} x2={X(ms as number)} y1={T} y2={H - B} stroke={col} strokeWidth={1.2} strokeDasharray="3 3" /><text x={X(ms as number) + 3} y={T + 11 + i * 11} fontSize={10} fill="currentColor">{lab}</text></g>
      ))}
      {tr ? [[tr.entry, 'вход'], [tr.exit, 'выход']].map(([ms, lab]) => ms >= e.t0 + tmin && ms <= e.t0 + tmax ? (
        <g key={lab as string}><line x1={X(ms as number)} x2={X(ms as number)} y1={T} y2={H - B} stroke="#36c" strokeWidth={1.4} /><text x={X(ms as number) + 3} y={H - B - 4} fontSize={10} fill="#36c">{lab}</text></g>) : null) : null}
      {ticks.map((ms, i) => <text key={i} x={X(ms)} y={H - 6} fontSize={10} textAnchor={i === 0 ? 'start' : i === 4 ? 'end' : 'middle'} fill="currentColor" fillOpacity={0.7}>{trDT(ms)}</text>)}
    </svg>
  );
}

function Examples({ids, ex, open, onOpen}: {ids: number[]; ex: Row[]; open: number | null; onOpen: (i: number | null) => void}) {
  return (
    <span className="inline-flex gap-1">
      {ids.map((i, k) => <button key={i} type="button" data-ex={i} className={cn('rounded border px-1.5 py-0.5 text-xs hover:bg-accent', open === i && 'bg-accent font-semibold')} onClick={() => onOpen(open === i ? null : i)}>{k + 1}</button>)}
    </span>
  );
}

function ExDetail({e}: {e: Row}) {
  const t = e.trade;
  return (
    <div className="space-y-1 p-2 text-sm" data-fn="ex">
      <div><b>{String(e.sym).replace(/USDT$/, '')}</b> · уровень {num(e.price, e.price >= 1 ? 4 : 6)} · окно {e.win} · с {trDT(e.start)}{e.zone ? ` · в зоне с ${trDT(e.zone)}` : ' · в зону не входила'}{e.pp ? ` · убит проколом ${trDT(e.pp)}` : ''}{e.end ? ` · конец жизни ${trDT(e.end)}` : ''}</div>
      <div className="text-muted-foreground">{e.cat === 'trade' || !/^(g_|l_)/.test(e.cat) ? 'на первой минуте в зоне не сданы' : 'первый убийца по времени'}: {ru(e.first)} · единственный убийца: {ru(e.sole)}{e.fail_all && e.fail_all.length ? ` · не сдано на каждой минуте: ${ru(e.fail_all)}` : ''}</div>
      {t ? <div>сделка: {money(t.pnl, 2)} $ · {trDT(t.entry)} → {trDT(t.exit)}{t.i != null ? <> · <a className="underline" href={`#trades/d30/0/${t.i}`}>график сделки №{t.i}</a></> : null}</div> : null}
      <ExChart e={e} />
    </div>
  );
}

function Seq({d}: {d: Row}) {
  const [open, setOpen] = useState<number | null>(null);
  const f = d.formation, cand = d.seq.filter((s: Row) => s.key.startsWith('g_') || s.key.startsWith('l_')), out = d.seq.filter((s: Row) => !s.key.startsWith('g_') && !s.key.startsWith('l_'));
  const line = (s: Row, k: string) => (
    <>
      <TableRow key={k} data-key={s.key}>
        <TableCell className="whitespace-normal">{s.label}</TableCell>
        <Cell v={s.cut} /><Cell v={s.first} /><Cell v={s.sole} /><Cell v={s.fail_all} />
        <TableCell className="text-right"><Examples ids={s.ex} ex={d.examples} open={open} onOpen={setOpen} /></TableCell>
      </TableRow>
      {s.ex.includes(open) ? <TableRow className="hover:bg-transparent"><TableCell colSpan={6} className="whitespace-normal bg-muted/30"><ExDetail e={d.examples[open as number]} /></TableCell></TableRow> : null}
    </>
  );
  return (
    <section data-fn="seq">
      <h3 className="mb-1 text-base font-semibold">Воронка сетапов — вариант C (ключи TK-747)</h3>
      <p className="mb-2 text-sm text-muted-foreground">
        Формирование уровней в периоде: пивотов подтверждено {ints(f.pivots)}, присоединилось к живому уровню {ints(f.joined)}, новых попыток {ints(f.tried)}, отброшено пивотов меньше n в допуске {ints(f.small)}, отменено заколом {ints(f.zakol)},
        рождено уровней {ints(f.born)}. Живых сетапов в периоде: <b>{ints(d.n_setups)}</b>; каждый сетап — ровно в одной строке «срезано» (на лучшей минуте, в порядке проверок движка).
        «Первый убийца» — правило на первой минуте в зоне входа (сетап, не дошедший до зоны, — причина конца жизни); «единственный» — одна минута сетапа прошла бы без этого одного правила; «всегда не сдан» — правило не сдано на каждой минуте в зоне.
      </p>
      <Scroll>
        <Table>
          <TableHeader><TableRow className="hover:bg-transparent">
            <TableHead className="whitespace-normal">Правило</TableHead>
            {['Срезано сетапов', 'первый убийца', 'единственный убийца', 'всегда не сдан', 'примеры'].map(t => <TableHead key={t} className={th}>{t}</TableHead>)}
          </TableRow></TableHeader>
          <TableBody>
            {cand.map((s: Row) => line(s, s.key))}
            <TableRow className="hover:bg-transparent"><TableCell colSpan={6} className="whitespace-normal bg-muted/40 font-semibold">Дошли до кандидата: {ints(d.seq.filter((s: Row) => !s.key.startsWith('g_') && !s.key.startsWith('l_')).reduce((a: number, s: Row) => a + s.cut, 0))} сетапов — чем кончилось</TableCell></TableRow>
            {out.map((s: Row) => line(s, s.key))}
          </TableBody>
        </Table>
      </Scroll>
    </section>
  );
}

function Meaning({d}: {d: Row}) {
  return (
    <section data-fn="meaning">
      <h3 className="mb-1 text-base font-semibold">Что значит «правило выкл.»</h3>
      <ul className="list-disc space-y-1 pl-5 text-sm">
        {Object.entries(d.meaning as Record<string, string>).map(([k, v]) => <li key={k}><code className="text-xs">{k}</code> — {v}</li>)}
      </ul>
    </section>
  );
}

export function Funnel() {
  const [d, setD] = useState<Row | null>(null), [err, setErr] = useState('');
  useEffect(() => {
    fetch('data/funnel.json?v=' + Date.now()).then(r => { if (!r.ok) throw new Error('funnel.json: HTTP ' + r.status); return r.json(); }).then(setD).catch(e => setErr(String(e.message || e)));
  }, []);
  if (err) return <div className="fan-msg">не загрузилось: {err}</div>;
  if (!d) return <div className="fan-msg">загрузка…</div>;
  return (
    <div className="space-y-6" data-fn="root">
      <div className="eq-h"><h2>Воронка</h2><span className="muted small">{d.label} · после комиссий · время GMT+4 · единица — сетап (уровень × монета) и сделка</span></div>
      <Ladder rows={d.base} title="База: сколько сделок было" note="Сделки V0nt и V1 (fh=0) за те же 30 дней, без ключей TK-747." />
      <Ladder rows={d.ladder} title="Лестница: правила добавляются сверху по одному (накопительно)" note="Порядок названий зафиксирован до счёта: V1 → старые убийцы выкл. → lm → lz → pp → li → fw. Δ — к предыдущему шагу; в скобках — число сделок, если их меньше 15." />
      <Seq d={d} />
      <Variants rows={d.off} ref0="C" title="Один выкл.: правило снято при остальных включённых (вариант C)" note={'Δ — к варианту C. «Впущено» — сделки, которых в C нет; «вытеснено» — сделки C, которых нет при снятом правиле (портфель занят другим). Правила дублируют друг друга: ноль в строке не значит, что правило не режет (см. «один вкл.» и пары).'} />
      <Variants rows={d.on} ref0="L2" title="Один вкл.: правило поверх базы без всех новых правил (L2)" note="База L2 = V1 со снятыми старыми убийцами; Δ — к ней." />
      <Variants rows={d.pairs} ref0="C" title="Пары: два самых душащих правила снято вместе" note="Четыре правила с наибольшим числом срезанных сетапов (не по P&L); все шесть пар." />
      <Meaning d={d} />
    </div>
  );
}
