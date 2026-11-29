import {Fragment, useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactNode} from 'react';
import {ints, money, num} from '@/lib/fmt';
import {COLS, KINDS, clone, colOf, diffKeys, enumOf, findBlock, fmtVal, fromConfig, isOff, keysLine, titleOf, type Block, type Col, type Graph, type KeyMeta, type Val} from './graph';

// ── вкладка «Конструктор» (TK-776b, S0): живая стратегия «Сделок» блоками в три колонки, правка параметров блока, «Прогнать» = прогон движка с графом (ручки /api/ctor/*, ctor_api.py).
type Live = {tag: string | null; engine: boolean; busy: string[]; meta?: any; summary?: any; graph?: Graph | null};
type Run = {state: string; name?: string; tag?: string; sec?: number; expect?: number | null; step?: number; steps?: number; pos?: number; cached?: boolean; msg?: string; summary?: any; promoted?: boolean};      // TK-776 M2: /api/ctor/run
type Eq = {n: number; sum: number; days: number; start_ms: number; t: number[]; d: number[]; v: number[]};
const LANE: Record<Col, [string, string]> = {ind: ['Индикаторы', 'var(--c-ind)'], sens: ['Сенсоры', 'var(--c-sen)'], act: ['Действия', 'var(--c-act)']};
const LAYER: Record<Col, string> = {ind: 'индикатор', sens: 'сенсор', act: 'действие'};
const AND = '_and';
const KIND_RU: Record<string, string> = {rt: 'возврат', trail: 'трейл', stop: 'стоп', tx: 'время'};
const getJ = (u: string) => fetch(u, {cache: 'no-cache'}).then(r => (r.ok ? r.json() : null)).catch(() => null);
const now4 = () => { const d = new Date(Date.now() + 4 * 3600e3); const p = (n: number) => String(n).padStart(2, '0'); return `k${p(d.getUTCMonth() + 1)}${p(d.getUTCDate())}-${p(d.getUTCHours())}${p(d.getUTCMinutes())}`; };

// краткое содержание блока: значения ключей жирным
function brief(b: Block): ReactNode[] {
  const p = b.p, V = (k: string) => <b key={k}>{fmtVal(p[k] ?? null)}</b>, on = (k: string) => p[k] != null && p[k] !== 0 && p[k] !== false && p[k] !== '';
  const L = (...xs: ReactNode[]) => xs.filter(x => x !== null && x !== false);
  switch (b.kind) {
    case 'levels': return [L('свечи ', V('tf'), ' мин · k ', V('k'), ' · отскок ', V('d'), ' % · пивотов ', V('n_bounce'), ' · допуск ', V('tau'), ' % · ', V('l_days'), ' сут'),
      [on('lm') && 'ближний', on('lz') && 'закол', on('pp') && 'прокол с допуском', on('li') && 'целостность', on('lr') && 'возврат пивотов', on('pk') && 'прокол убивает'].filter(Boolean).join(' · ')];
    case 'natr': return [L('период ', V('natr_p'), ' мин · выход ', V('natr_exit_p'), ' мин')];
    case 'turnover': return ['окна 1 ч · 24 ч'];
    case 'live': return [L('NATR ≥ ', V('natr_min'), ' %'), L('1 ч ≥ ', V('t1h'), ' млн $ · 24 ч ≥ ', V('t24'), ' млн $')];
    case 'squeeze': return [on('nq') ? L('режим ', V('nq'), ' · r ≤ ', V('nr'), ' ‰') : 'выкл.'];
    case 'hours': return [on('hw') ? L('с ', V('hr'), ' ч UTC · ', V('hw'), ' ч') : 'выкл.'];
    case 'zone': return [L('до уровня ≤ ', V('e'), ' % · слежение ', V('track'), ' %'), on('color') ? 'цвет минутки в сторону пробоя' : ''];
    case 'fresh': return [L(V('fw'), ' ≤ мин от постановки ≤ ', on('fx') ? V('fx') : '∞'), on('fm') ? L('проторговка ', V('fm'), ' % за ', V('fk'), ' мин') : ''];
    case 'consol': return [on('fq') ? L(V('fq'), ' мин в полосе ', V('fqb'), ' %') : 'выкл.'];
    case 'approach': return [on('ra') ? L('резкий ≥ ', V('ra'), ' % за ', V('raw'), ' мин') : on('ap') ? L('сторона ', V('ap')) : 'выкл.'];
    case 'feature': return [on('fa') ? L(V('fa'), ' ', V('fo'), ' ', V('fv')) : 'выкл.'];
    case 'kill_level': return [[on('pb') && 'сделка за уровнем', on('ban') && 'ложный пробой', on('fg') && 'закол прощён'].filter(Boolean).join(' · ') || 'выкл.'];
    case 'entry': return [L('по ленте ≤ ', V('ew'), ' мс · задержка ', V('lat'), ' мс'), on('e2') ? L('второй у уровня ', V('e2'), ' %') : ''];
    case 'stop': return [L(V('s'), ' % от входа'), [on('sn') && 'NATR', on('ls') && 'за зоной', on('sl') && 'от уровня', on('vf') && 'от волатильности'].filter(Boolean).join(' · ')];
    case 'ladder': return [L(V('n_tp'), ' шт · ', V('t_low'), '…', V('t_high'), on('tpp') ? ' %' : ' NATR', ' · ', V('q'), ' % позиции')];
    case 'breakeven': return [on('be') ? L('после тейка · режим ', V('bm')) : 'выкл.'];
    case 'trail': return [on('a') ? L('через ', V('a'), ' NATR · откат ', V('rr'), on('trp') ? ' %' : ' NATR') : 'выкл.'];
    case 'exit': return [L('возврат за уровень ', V('rf'), ' % · держать ', V('rs'), ' с'), [on('rk') && 'после тейка — к уровню', on('tt') && `по времени ${fmtVal(p.tt)} мин`].filter(Boolean).join(' · ')];
    case 'portfolio': return [L('пауза ', V('c'), ' мин · ', V('m'), ' стопа → ', V('mm'), ' мин · позиций ', V('p'))];
    case 'exec': return [L('проскальзывание ', V('slip'), ' bps · выход ', V('latx'), ' мс')];
    default: return [Object.entries(p).slice(0, 4).map(([k, v]) => `${k} ${fmtVal(v)}`).join(' · ')];
  }
}

// сводка прогона по сделкам «Эквити» (data/equity/runs/<метка>.json): Шарп по суткам (годовой, √365), просадка от максимума и самый долгий срок без нового максимума
function eqStats(e: Eq | null) {
  if (!e || !e.v.length) return null;
  const day = new Array(e.days).fill(0);
  e.d.forEach((d, i) => { day[d] += e.v[i]; });
  const m = day.reduce((a, b) => a + b, 0) / day.length, sd = Math.sqrt(day.reduce((a, b) => a + (b - m) ** 2, 0) / Math.max(1, day.length - 1));
  let cum = 0, peak = 0, dd = 0, lastHi = e.start_ms, flat = 0;
  e.t.forEach((t, i) => { cum += e.v[i]; if (cum > peak) { flat = Math.max(flat, t - lastHi); peak = cum; lastHi = t; } dd = Math.max(dd, peak - cum); });
  flat = Math.max(flat, e.start_ms + e.days * 864e5 - lastHi);
  return {sharpe: sd > 0 ? (m / sd) * Math.sqrt(365) : null, dd, flat: flat / 864e5};
}

function Wires({cv, g, sel, h, tick}: {cv: HTMLDivElement | null; g: Graph; sel: string; h: boolean; tick: number}) {
  const [d, setD] = useState<{p: string; c: string; hot: boolean}[]>([]);
  useLayoutEffect(() => {
    if (!cv) return;
    const R = cv.getBoundingClientRect(), el = (id: string) => cv.querySelector<HTMLElement>(`[data-b="${id}"]`);
    const col = (id: string): Col => (id === AND ? 'sens' : colOf(findBlock(g, id)!));
    const color: Record<Col, string> = {ind: '#3b82f6', sens: '#f59e0b', act: '#10b981'};
    const edges: [string, string][] = [];
    const sensOn = new Set(g.sens.filter(b => !isOff(b)).map(b => b.id));
    for (const c of COLS) for (const b of g[c]) for (const s of b.in || []) {
      if (!findBlock(g, s)) continue;
      if (b.kind === 'entry' && col(s) === 'sens') { if (sensOn.has(s)) edges.push([s, AND]); continue; }
      edges.push([s, b.id]);
    }
    const ent = g.act.find(b => b.kind === 'entry');
    if (ent && edges.some(e => e[1] === AND)) edges.push([AND, ent.id]);
    const out: {p: string; c: string; hot: boolean}[] = [];
    for (const [a, b] of edges) {
      const A = el(a), B = el(b);
      if (!A || !B) continue;
      const ra = A.getBoundingClientRect(), rb = B.getBoundingClientRect(), ca = col(a), cb = col(b), same = ca === cb;
      let p: string;
      if (!h) {
        const x1 = ra.right - R.left, y1 = ra.top + ra.height / 2 - R.top, x2 = rb.left - R.left, y2 = rb.top + rb.height / 2 - R.top;
        if (same) { const xb = rb.right - R.left, k = 22 + Math.min(30, Math.abs(y2 - y1) / 12); p = `M${x1},${y1} C${x1 + k},${y1} ${xb + k},${y2} ${xb},${y2}`; }
        else { const dx = Math.max(30, (x2 - x1) / 2); p = `M${x1},${y1} C${x1 + dx},${y1} ${x2 - dx},${y2} ${x2},${y2}`; }
      } else {
        const x1 = ra.left + ra.width / 2 - R.left, y1 = ra.bottom - R.top, x2 = rb.left + rb.width / 2 - R.left, y2 = rb.top - R.top;
        if (same) { const yb = rb.bottom - R.top; p = `M${x1},${y1} C${x1},${y1 + 26} ${x2},${yb + 26} ${x2},${yb}`; }
        else { const dy = Math.max(24, Math.abs(y2 - y1) / 2); p = `M${x1},${y1} C${x1},${y1 + dy} ${x2},${y2 - dy} ${x2},${y2}`; }
      }
      out.push({p, c: a === AND ? '#a78bfa' : color[ca], hot: a === sel || b === sel});
    }
    setD(out);
  }, [cv, g, sel, h, tick]);
  return (
    <svg className="wires">
      {d.map((x, i) => <path key={i} d={x.p} fill="none" stroke={x.c} strokeOpacity={x.hot ? 0.95 : 0.35} strokeWidth={x.hot ? 2 : 1.3} />)}
    </svg>
  );
}

function Field({k, v, m, live, onSet}: {k: string; v: Val; m?: KeyMeta; live: Val; onSet: (v: Val) => void}) {
  const opts = enumOf(m?.allowed || '');
  const [txt, setTxt] = useState(fmtVal(v));
  useEffect(() => setTxt(fmtVal(v)), [v]);
  const bad = !opts && typeof live !== 'string' && txt !== '—' && !/^-?\d+([.,]\d+)?$/.test(txt.trim());
  const commit = (s: string) => {
    s = s.trim();
    if (typeof live === 'string' || (live == null && !/^-?\d/.test(s))) onSet(s === '' || s === '—' ? null : s);
    else if (/^-?\d+([.,]\d+)?$/.test(s)) onSet(Number(s.replace(',', '.')));
  };
  return (
    <div className="f">
      <label className={v !== live ? 'chg' : ''} title={m?.allowed ? 'допустимо: ' + m.allowed : ''}>{m?.note || k}<code>{k}</code></label>
      {opts ? (
        <span className="seg sm wrapseg">
          {opts.map(([o, t]) => <button key={String(o)} type="button" className={v === o || String(v) === String(o) ? 'on' : ''} onClick={() => onSet(o)}>{t ? `${fmtVal(o)} · ${t}` : fmtVal(o)}</button>)}
        </span>
      ) : (
        <div className={'inp' + (bad ? ' bad' : '')}>
          <input data-key={k} value={txt} onChange={e => { setTxt(e.target.value); commit(e.target.value); }} />
          <span className="u">{m?.unit}</span>
        </div>
      )}
    </div>
  );
}

function Editor({b, base, meta, g, onApply, onClose}: {b: Block; base: Block | undefined; meta: Record<string, KeyMeta>; g: Graph; onApply: (p: Block['p']) => void; onClose: () => void}) {
  const [p, setP] = useState(b.p);
  useEffect(() => setP(b.p), [b]);
  const c = colOf(b), known = (KINDS[b.kind]?.keys || []).filter(k => k in b.p), keys = [...known, ...Object.keys(b.p).filter(k => !known.includes(k))];
  const outs = COLS.flatMap(x => g[x]).filter(x => (x.in || []).includes(b.id));
  const dot = (x: Block) => <i style={{background: LANE[colOf(x)][1]}} />;
  const dirty = JSON.stringify(p) !== JSON.stringify(b.p);
  return (
    <aside className="ed" data-editor={b.id}>
      <div className="hd"><span className="tag" style={{background: 'color-mix(in srgb, ' + LANE[c][1] + ' 16%, transparent)', color: LANE[c][1]}}>{LAYER[c]}</span><b>{titleOf(b)}</b></div>
      <div className="sub">{keys.length ? 'ключи ' + keys.join(' ') : 'без параметров'}</div>
      {keys.map(k => <Field key={k} k={k} v={p[k] ?? null} m={meta[k]} live={base?.p[k] ?? null} onSet={v => setP({...p, [k]: v})} />)}
      {(b.in || []).length > 0 && <div className="f"><label>Входы</label><div className="ins">{(b.in || []).map(i => findBlock(g, i)).filter(Boolean).map(x => <span key={x!.id}>{dot(x!)}{titleOf(x!)}</span>)}</div></div>}
      {outs.length > 0 && <div className="f"><label>Выходы</label><div className="ins">{outs.map(x => <span key={x.id}>{dot(x)}{titleOf(x)}</span>)}</div></div>}
      {keys.length > 0 && (
        <>
          <div className="hr" />
          <div className="f"><label>Ключи движка</label><div className="code">{keys.map((k, i) => <Fragment key={k}>{i ? ' ' : ''}{p[k] !== (base?.p[k] ?? null) ? <b>{k}={fmtVal(p[k])}</b> : `${k}=${fmtVal(p[k] ?? null)}`}</Fragment>)}</div></div>
          <div className="ft">
            <button type="button" className="btn" onClick={() => { if (base) { setP(base.p); onApply(base.p); } }}>Сбросить</button>
            <button type="button" className="btn" data-apply="1" disabled={!dirty} onClick={() => onApply(p)}>Применить</button>
          </div>
        </>
      )}
      {!keys.length && <div className="ft"><button type="button" className="btn" onClick={onClose}>Закрыть</button></div>}
    </aside>
  );
}

export function Ctor() {
  const [live, setLive] = useState<Live | null>(null);
  const [meta, setMeta] = useState<Record<string, KeyMeta>>({});
  const [base, setBase] = useState<Graph | null>(null);
  const [g, setG] = useState<Graph | null>(null);
  const [eq, setEq] = useState<Eq | null>(null);
  const [sel, setSel] = useState('');
  const [h, setH] = useState(false);
  const [name, setName] = useState(now4());
  const [run, setRun] = useState<Run | null>(null);
  const [err, setErr] = useState('');
  const [cv, setCv] = useState<HTMLDivElement | null>(null);
  const [tick, setTick] = useState(0);
  const poll = useRef(0);

  useEffect(() => {
    Promise.all([getJ('api/ctor/live'), getJ('data/config/run.json')]).then(([lv, cfg]) => {
      if (!lv) { setErr('нет ответа /api/ctor/live'); return; }
      const rows = (cfg?.rows || []) as any[];
      const m: Record<string, KeyMeta> = {};
      for (const r of rows) if ((r.kind === 'param' || r.kind === 'avail') && !m[r.key]) m[r.key] = r;
      const gr: Graph | null = lv.graph || (rows.length ? fromConfig(rows, lv.tag || 'live') : null);
      if (!gr) { setErr('нет графа и конфига прогона (data/config/run.json)'); return; }
      setLive(lv); setMeta(m); setBase(gr); setG(clone(gr)); setH(gr.ui?.layout === 'horizontal');
      if (lv.tag) getJ(`data/equity/runs/${lv.tag}.json`).then(setEq);
    });
  }, []);
  useEffect(() => {
    if (!cv) return;
    const ro = new ResizeObserver(() => setTick(t => t + 1));
    ro.observe(cv);
    return () => ro.disconnect();
  }, [cv]);

  const watch = useCallback((nm: string) => {
    clearTimeout(poll.current);
    const step = () => getJ('api/ctor/run?name=' + encodeURIComponent(nm)).then((r: Run | null) => {
      if (r) setRun(r);
      if (!r || r.state === 'running' || r.state === 'queued') poll.current = window.setTimeout(step, 2000);
    });
    step();
  }, []);
  useEffect(() => () => clearTimeout(poll.current), []);

  const changed = useMemo(() => (g && base ? diffKeys(base, g) : []), [g, base]);
  const st = useMemo(() => eqStats(eq), [eq]);
  if (err) return <div className="msg">{err}</div>;
  if (!g || !base || !live) return <div className="msg">загрузка…</div>;

  const sb = sel && sel !== AND ? findBlock(g, sel) : undefined;
  const apply = (p: Block['p']) => {
    const ng = clone(g), b = findBlock(ng, sel);
    if (b) b.p = {...p};
    setG(ng);
  };
  const go = () => {
    const body = clone(g);
    body.name = name;
    body.ui = {layout: h ? 'horizontal' : 'vertical'};
    body.src = {keys: keysLine(body)};
    setRun({state: 'running', name, sec: 0, msg: 'отправка'});
    // TK-776 M2: пробный прогон («Сделки» не трогает); тот же граф тем же движком — готовый прогон сразу (cached)
    fetch('api/ctor/run', {method: 'POST', headers: {'Content-Type': 'application/json'}, body: JSON.stringify({name, graph: body, parent: live?.tag || null, label: name})})
      .then(r => r.json()).then((r: Run) => { setRun(r); if (r.tag && (r.state === 'running' || r.state === 'queued')) watch(r.tag); })
      .catch(e => setRun({state: 'error', msg: String(e)}));
  };
  const promote = (tag: string) => {      // TK-776 M2: «Сделать основным» — перевыкладка «Сделок» из этого прогона
    if (!window.confirm(`«Сделки» покажут прогон ${tag}. Сделать основным?`)) return;
    fetch('api/ctor/promote', {method: 'POST', headers: {'Content-Type': 'application/json'}, body: JSON.stringify({tag})})
      .then(r => r.json()).then((r: Run) => { setRun(r); if (r.promoted) getJ('api/ctor/live').then(lv => lv && setLive(lv)); })
      .catch(e => setRun({state: 'error', msg: String(e)}));
  };
  const s = live.summary, busy = live.busy.length > 0, running = run?.state === 'running' || run?.state === 'queued', rt = run?.tag || run?.name || '';
  const kinds = s?.kinds ? Object.entries(s.kinds as Record<string, number>).map(([k, n]) => `${KIND_RU[k] || k} ${n}`).join(' · ') : '';
  const lane = (c: Col) => {
    const bl = g[c];
    const items: ReactNode[] = bl.map(b => {
      const bb = findBlock(base, b.id), ch = bb ? Object.keys(b.p).some(k => b.p[k] !== bb.p[k]) : true;
      const ks = KINDS[b.kind]?.keys.filter(k => k in b.p) || [];
      return (
        <button type="button" key={b.id} data-b={b.id} className={`blk ${c}${isOff(b) ? ' off' : ''}${sel === b.id ? ' sel' : ''}`} onClick={() => setSel(b.id)}>
          {c !== 'ind' && <span className="port in" />}
          {c !== 'act' || b.kind === 'entry' ? <span className="port out" /> : null}
          <div className="t">{ch && <span className="chg" />}{titleOf(b)}{ks.length > 0 && <span className="k">{ks.slice(0, 4).join(' ')}</span>}</div>
          {brief(b).filter(x => x !== '' && !(Array.isArray(x) && !x.length)).map((x, i) => <div className="p" key={i}>{x}</div>)}
        </button>
      );
    });
    if (c === 'sens' && g.act.some(b => b.kind === 'entry')) items.push(
      <button type="button" key={AND} data-b={AND} className={`blk and${sel === AND ? ' sel' : ''}`} onClick={() => setSel(AND)}>
        <span className="port in" /><span className="port out" /><div className="t">И · допуск входа</div>
      </button>);
    return (
      <section className="lane" key={c}>
        <h2><i style={{background: LANE[c][1]}} />{LANE[c][0]}<span className="n">{bl.length}</span></h2>
        <div className="stack">{items}</div>
      </section>
    );
  };
  return (
    <div className={h ? 'h' : ''}>
      <div className="bar">
        <h1>{base.name || live.tag}</h1>
        <span className="chip"><span className="dot" />на «Сделках»</span>
        <span className="chip">{g.side === 'long' ? 'лонг' : 'шорт'}</span>
        {live.meta && <span className="chip">{live.meta.lo?.slice(8, 10)}.{live.meta.lo?.slice(5, 7)}–{live.meta.hi?.slice(8, 10)}.{live.meta.hi?.slice(5, 7)}</span>}
        {changed.length > 0 && <span className="chip ed" data-changed={changed.length}>изменено: {changed.join(' ')}</span>}
        {busy && <span className="chip warn" data-busy="1">занято: {live.busy.join(', ')}</span>}
        <span className="sp" />
        <span className="seg">
          <button type="button" className={!h ? 'on' : ''} onClick={() => setH(false)}>Вертикально</button>
          <button type="button" className={h ? 'on' : ''} onClick={() => setH(true)}>Горизонтально</button>
        </span>
        <input className="name" data-name="1" value={name} onChange={e => setName(e.target.value.replace(/[^A-Za-z0-9_-]/g, '').slice(0, 40))} title="имя прогона" />
        <button type="button" className="btn primary" data-run="1" disabled={running || !name} onClick={go}>▶ Прогнать</button>
      </div>
      <div className="res">
        <div><div className="l">Сделок</div><div className="v">{s ? ints(s.n) : '—'}</div><div className="d">{kinds || '—'}</div></div>
        <div><div className="l">Σ</div><div className={'v ' + (s && s.sum >= 0 ? 'pos' : 'neg')}>{s ? money(s.sum, 2) + ' $' : '—'}</div><div className="d">ставка 500 $</div></div>
        <div><div className="l">Шарп</div><div className="v">{st?.sharpe != null ? num(st.sharpe, 2) : '—'}</div><div className="d">по суткам, год</div></div>
        <div><div className="l">Просадка</div><div className="v">{st ? num(st.dd, 2) + ' $' : '—'}</div><div className="d">{st ? `без максимума ${num(st.flat, 1)} сут` : '—'}</div></div>
        <div className="info">движок {live.meta?.md5?.slice(0, 8) || '—'} · граф {live.graph ? live.tag + '.graph.json' : 'из конфига'} · {live.engine ? 'граф принимает' : 'ждёт движок TK-776a'}</div>
      </div>
      {run && (
        <div className={'run' + (run.state === 'error' ? ' err' : '')} data-run-state={run.state}>
          {run.state === 'running' && <span>{rt}: считает {run.sec ?? 0} с{run.expect ? ` из ~${run.expect}` : ''}{run.steps ? ` · шаг ${run.step ?? 0} из ${run.steps}` : ''}{run.msg ? ' · ' + run.msg : ''}</span>}
          {run.state === 'queued' && <span data-queue={run.pos}>{rt}: {run.msg}</span>}
          {run.state === 'busy' && <span>{run.msg}</span>}
          {run.state === 'wait_engine' && <span>ждёт движок TK-776a</span>}
          {run.state === 'done' && <span>{rt}: {run.summary ? `${ints(run.summary.n)} сд., Σ ${money(run.summary.sum, 2)} $` : 'готово'}{run.cached ? ' · из кэша' : ''} · <a data-trades={rt} href={`#trades/${rt}/0`}>«Сделки» прогона</a>
            {rt && rt !== live.tag ? <> · <button type="button" className="btn" data-promote={rt} onClick={() => promote(rt)}>Сделать основным</button></> : <> · основной</>}</span>}
          {run.state === 'error' && <pre>{run.msg}</pre>}
        </div>
      )}
      <div className="wrap2">
        <div className="canvas" ref={setCv}>
          <Wires cv={cv} g={g} sel={sel} h={h} tick={tick} />
          <div className="lanes">{COLS.map(lane)}</div>
        </div>
        {sb ? <Editor b={sb} base={findBlock(base, sb.id)} meta={meta} g={g} onApply={apply} onClose={() => setSel('')} />
          : <aside className="ed"><div className="sub">{sel === AND ? 'И · допуск входа: вход, когда все включённые сенсоры «да»' : 'блок — клик'}</div></aside>}
      </div>
    </div>
  );
}
