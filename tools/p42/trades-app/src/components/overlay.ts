// TK-745: все заявки сделки и все уровни сетапа — примитив серии свечей (lightweight-charts 4.2): рисуется на холсте графика по времени в мс, не по свечам.
// Заявка = отрезки по цене от выставления до исполнения / снятия (пересчёт цены — новый отрезок), отметка исполнения — круг размером по доле ставки; уровни сетапа — линии со времени рождения / пивота.
import type {ISeriesPrimitivePaneRenderer, ISeriesPrimitivePaneView, ISeriesApi, ISeriesPrimitive, Logical, SeriesAttachedParameter, Time} from 'lightweight-charts';
import {GMT4} from '@/lib/bars';
import {trDTs, trPx, trPxF} from '@/lib/fmt';
import {FILL_SHORT, GRPS, lvLabel, lvTip, ordTip, type Grp, type Lv, type Ord} from '@/lib/orders';
import {lowerBound, type Book} from '@/lib/book';
import type {Centre, LimitRaw, SignalRaw} from '@/lib/bars';
import {rungSeries, type Band} from '@/lib/bands';

export type OvColors = {grp: Record<Grp, string>; setup: string; pivot: string; card: string; fg: string; buy: string; sell: string; ctr: string; band: string; kal: string; sig: string};      // buy / sell — цвета агрессора на ленте (TK-753)
export const ovColors = (dark: boolean): OvColors => dark
  ? {grp: {e1: '#22d3ee', e2: '#f472b6', take: '#4ade80', stop: '#f87171', rt: '#facc15', other: '#94a3b8'}, setup: '#94a3b8', pivot: '#2dd4bf', card: '', fg: '', buy: '#4ade80', sell: '#f87171', ctr: '#fbbf24', band: '#a78bfa', kal: '#38bdf8', sig: '#f5f5f4'}
  : {grp: {e1: '#0891b2', e2: '#db2777', take: '#16a34a', stop: '#dc2626', rt: '#ca8a04', other: '#64748b'}, setup: '#64748b', pivot: '#0f766e', card: '', fg: '', buy: '#16a34a', sell: '#dc2626', ctr: '#b45309', band: '#7c3aed', kal: '#0284c7', sig: '#18181b'};

// TK-753: book — тики и bid/ask окна сделки (null — не загружены); tick — секундный таймфрейм (1с / 10с / тики): рисуем bid/ask и спред; dots — режим «тики»: точки по сделкам ленты
// arrows — стрелка входа позиции (TK-1125): в секундных таймфреймах рисуется здесь по времени в мс (маркер серии привязан к свече); px — кромка свечи секунды входа, от неё стрелка отступает наружу
export type Arrow = {ms: number; px: number; lg: boolean; text: string; color: string};
export type OvData = {ords: Ord[]; lvs: Lv[]; show: Record<string, boolean>; b0: number; tfSec: number; exitMs: number; colors: OvColors; book?: Book | null; tick?: boolean; dots?: boolean; ctr?: Centre | null; bd?: Band | null; arrows?: Arrow[]; kal?: [number, number][] | null; sigs?: SignalRaw[] | null; lims?: LimitRaw[] | null};      // TK-1125 UX: kal / sigs / lims — the wk-rh per-trade keys (UTC ms), drawn only when present; show.kal / show.sig / show.lim — legend buttons
export type Drawn = {seg: Record<string, number>; fill: Record<string, number>; cancel: Record<string, number>; lv: Record<string, number>; frames: number; book: {dots: number; buy: number; sell: number; steps: number; range: number}; ctr: number; bd: number; kal: number; sig: number; lim: number};
export type Hit = {title: string[]; d: number};

const rgba = (hex: string, a: number) => { const m = /^#?([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(hex); return m ? `rgba(${parseInt(m[1], 16)},${parseInt(m[2], 16)},${parseInt(m[3], 16)},${a})` : hex; };
const R_FILL = (pm: number) => 3 + 5 * Math.sqrt(Math.min(1, pm / 500));      // радиус отметки исполнения: доля ставки 500 ‰ = 8 px, тейк 31 ‰ ≈ 4,2 px
const isBuySide = (s: unknown) => /^(b|buy|bid|long|l|1|\+1)$/i.test(String(s));      // сторона лимитки: buy / b / bid / long / 1 — покупка, остальное — продажа
const MINW = 5;                                                                  // минимальная длина отрезка на экране (рыночные заявки живут миллисекунды)

type Seg2 = {o: Ord; si: number; x0: number; x1: number; y: number};
type Fill2 = {o: Ord; x: number; y: number; r: number};
type Line2 = {l: Lv; x0: number; x1: number; y: number; y2?: number; y3?: number};
type Lay = {W: number; H: number; segs: Seg2[]; fills: Fill2[]; ends: Fill2[]; lines: Line2[]};

export class Overlay implements ISeriesPrimitive<Time> {
  data: OvData | null = null;
  drawn: Drawn = {seg: {}, fill: {}, cancel: {}, lv: {}, frames: 0, book: {dots: 0, buy: 0, sell: 0, steps: 0, range: 0}, ctr: 0, bd: 0, kal: 0, sig: 0, lim: 0};
  private p: SeriesAttachedParameter<Time> | null = null;
  private series: ISeriesApi<'Candlestick'> | null = null;
  private W = 0;
  private bandBuf = new Float64Array(0);
  private H = 0;
  private views: ISeriesPrimitivePaneView[];
  constructor() {
    const mk = (z: 'bottom' | 'normal', f: (ctx: CanvasRenderingContext2D) => void): ISeriesPrimitivePaneView => ({zOrder: () => z, renderer: (): ISeriesPrimitivePaneRenderer => ({draw: (t: any) => t.useMediaCoordinateSpace((s: any) => { this.W = s.mediaSize.width; this.H = s.mediaSize.height; f(s.context); })})});
    this.views = [mk('bottom', c => this.paintBands(c)), mk('normal', c => this.paintMain(c))];
  }
  attached(p: SeriesAttachedParameter<Time>) { this.p = p; this.series = p.series as ISeriesApi<'Candlestick'>; }
  detached() { this.p = null; this.series = null; }
  updateAllViews() {}
  paneViews() { return this.views; }
  set(d: OvData | null) { this.data = d; this.p?.requestUpdate(); }

  /** x по времени в мс. Минутные и старшие таймфреймы — центр свечи, в которую время попадает (TK-748: отметки не встают между свечами).
   *  Секундные таймфреймы с тиками (1с / 10с / тики; TK-1125, owner: «у нас вход по секундным агрегатам? или че») — само время в мс на непрерывной шкале ленты, как точки сделок:
   *  заявка и исполнение стоят там, где прошёл тик, а не в середине секундной свечи.
   *  `logicalToCoordinate` (lightweight-charts 4.2.3) даёт 0 для нецелого индекса, поэтому берём целый номер свечи (он же проверка «время внутри данных») и сдвиг от него на долю свечи */
  private x(ms: number | null, edge: number): number {
    const d = this.data!, ts = this.p!.chart.timeScale();
    if (ms == null) return edge;
    const f = (ms / 1000 + GMT4 - d.b0) / d.tfSec, c = ts.logicalToCoordinate(Math.floor(f) as Logical);
    if (c == null) return edge;
    if (!d.tick) return c as number;
    const lin = this.lin();
    return lin ? lin.c0 + (f - 0.5) * lin.k : (c as number);
  }
  private y(px: number): number | null { const c = this.series!.priceToCoordinate(px); return c == null ? null : (c as number); }

  /** x (пиксели области цены) для времени в мс эпохи — для клик-теста; null — вне данных */
  xms(ms: number): number | null { return this.data && this.p ? this.x(ms, NaN) : null; }

  /** TK-753: непрерывная шкала времени для секундных таймфреймов: бакет свечи [t, t + tf) занимает ширину свечи, середина бакета — её центр
   *  (`logicalToCoordinate` линейна по целым номерам: x(0), x(1) задают сдвиг и шаг; нецелые номера библиотека не считает) */
  private lin(): {c0: number; k: number} | null {
    if (!this.p) return null;
    const ts = this.p.chart.timeScale(), a = ts.logicalToCoordinate(0 as Logical), b = ts.logicalToCoordinate(1 as Logical);
    return a == null || b == null ? null : {c0: a as number, k: (b as number) - (a as number)};
  }

  /** лучшие bid / ask на момент ms (последнее изменение ≤ ms) или null — для подсказки и клик-теста */
  bookAt(ms: number): {bid: number; bs: number; ask: number; as: number} | null {
    const k = this.data?.book?.bk; if (!k) return null;
    const i = lowerBound(k.t, ms + 1) - 1; if (i < 0) return null;
    return {bid: k.b[i], bs: k.bs[i], ask: k.a[i], as: k.as[i]};
  }

  private paintBook(c: CanvasRenderingContext2D, W: number): Drawn['book'] {
    const d = this.data!, b = d.book!, out = {dots: 0, buy: 0, sell: 0, steps: 0, range: 0}, lin = this.lin();
    if (!lin) return out;
    const col = d.colors, ts = this.p!.chart.timeScale(), vr = ts.getVisibleRange();
    const pad = 3 * d.tfSec * 1000, msA = vr ? (+vr.from - GMT4) * 1000 - pad : -Infinity, msB = vr ? (+vr.to - GMT4) * 1000 + pad : Infinity;
    const xt = (ms: number) => Math.max(-60, Math.min(W + 60, lin.c0 + ((ms / 1000 + GMT4 - d.b0) / d.tfSec - 0.5) * lin.k));
    const k = b.bk;
    if (k) {      // спред: заливка между ask и bid, края — ступени (цена держится до следующего изменения); и в режиме «тики» (TK-1125: с c75161020 пропадал вместе с «диапазонами»)
      const i0 = Math.max(0, lowerBound(k.t, msA) - 1), i1 = Math.min(k.n, lowerBound(k.t, msB) + 1);
      c.fillStyle = rgba(col.setup, 0.18);
      for (let i = i0; i < i1; i++) {
        const ya = this.y(k.a[i]), yb = this.y(k.b[i]); if (ya == null || yb == null) continue;
        const x0 = xt(k.t[i]), x1 = i + 1 < k.n ? xt(k.t[i + 1]) : W + 60;
        c.fillRect(x0, ya, Math.max(1, x1 - x0), Math.max(1, yb - ya));
      }
      c.strokeStyle = rgba(col.setup, 0.95); c.lineWidth = 1.4;
      for (const side of [k.b, k.a]) {
        c.beginPath(); let started = false, py = 0;
        for (let i = i0; i < i1; i++) {
          const y = this.y(side[i]); if (y == null) continue;
          const x0 = xt(k.t[i]), x1 = i + 1 < k.n ? xt(k.t[i + 1]) : W + 60;
          if (!started) { c.moveTo(x0, y); started = true; } else c.lineTo(x0, py === y ? y : py);
          c.lineTo(x0, y); c.lineTo(x1, y); py = y; out.steps++;
        }
        c.stroke();
      }
    }
    if (d.dots) {      // «тики» (TK-1125, owner: «зачем тики сделаны так сложно?»): цена по времени — тонкая линия через сделки ленты и мелкие точки, без размера и цвета агрессора; buy / sell только считаются
      const T = b.tr, j0 = lowerBound(T.t, msA), j1 = lowerBound(T.t, msB), i0 = Math.max(0, j0 - 1), i1 = Math.min(T.n, j1 + 1), pts = new Path2D();
      if (!k) {      // нет bid / ask (слои wk-*: только сделки ленты): диапазон каждой секунды — от самой низкой до самой высокой цены сделок секунды (как «мин / макс за сек» прежней страницы фитилей)
        c.fillStyle = rgba(col.setup, 0.16);
        let i = i0;
        while (i < i1) {
          const sec = Math.floor(T.t[i] / 1000); let lo = T.p[i], hi = T.p[i], j = i + 1;
          while (j < i1 && Math.floor(T.t[j] / 1000) === sec) { if (T.p[j] < lo) lo = T.p[j]; if (T.p[j] > hi) hi = T.p[j]; j++; }
          const ya = this.y(hi), yb = this.y(lo);
          if (ya != null && yb != null) { c.fillRect(xt(sec * 1000), ya, Math.max(1, xt(sec * 1000 + 1000) - xt(sec * 1000)), Math.max(1, yb - ya)); out.range++; }
          i = j;
        }
      }
      c.strokeStyle = rgba(col.setup, 0.85); c.lineWidth = 1; c.lineJoin = 'round'; c.beginPath();
      let on = false;
      for (let i = i0; i < i1; i++) {
        const y = this.y(T.p[i]); if (y == null) continue;
        const x = xt(T.t[i]);
        if (on) c.lineTo(x, y); else { c.moveTo(x, y); on = true; }
        pts.rect(x - 1, y - 1, 2, 2);
        if (i >= j0 && i < j1) { out.dots++; if (T.s[i]) out.sell++; else out.buy++; }
      }
      c.stroke(); c.fillStyle = rgba(col.fg || col.setup, 0.9); c.fill(pts);
    }
    return out;
  }

  /** TK-1125 R1: событийный центр (слой без секундной сетки) — ломаная через узлы: центр на печатях, обновляется на каждой печати, не слит в секунды */
  private paintCentreEvents(c: CanvasRenderingContext2D, W: number): number {
    const d = this.data!, k = d.ctr!, lin = this.lin(); if (!lin || !k.tt) return 0;
    const ts = this.p!.chart.timeScale(), vr = ts.getVisibleRange();
    const msA = vr ? (+vr.from - GMT4) * 1000 - 3000 : -Infinity, msB = vr ? (+vr.to - GMT4) * 1000 + 3000 : Infinity;
    const xt = (ms: number) => Math.max(-60, Math.min(W + 60, lin.c0 + ((ms / 1000 + GMT4 - d.b0) / d.tfSec - 0.5) * lin.k));
    const tt = k.tt, nk = tt.length;
    let lo = 0, hi = nk;
    while (lo < hi) { const mid = (lo + hi) >> 1; if (tt[mid] < msA) lo = mid + 1; else hi = mid; }
    c.strokeStyle = d.colors.ctr; c.lineWidth = 1.8; c.lineJoin = 'round'; c.beginPath();
    let on = false, n = 0;
    for (let s = Math.max(0, lo - 1); s < nk; s++) {
      const y = this.y(k.v[s]); if (y == null) { on = false; continue; }
      const x = xt(tt[s]);
      if (on) c.lineTo(x, y); else { c.moveTo(x, y); on = true; }
      n++;
      if (tt[s] > msB) break;
    }
    c.stroke();
    return n;
  }

  /** TK-1125: центр Калмана движка по секундам — ступенчатая линия (уровень, решённый на секунде, держится до следующей), по непрерывному времени на любом таймфрейме; возвращает число нарисованных секунд */
  private paintCentre(c: CanvasRenderingContext2D, W: number): number {
    const d = this.data!, k = d.ctr!, lin = this.lin(); if (!lin) return 0;
    if (k.tt) return this.paintCentreEvents(c, W);
    const ts = this.p!.chart.timeScale(), vr = ts.getVisibleRange();
    const msA = vr ? (+vr.from - GMT4) * 1000 - 3000 : -Infinity, msB = vr ? (+vr.to - GMT4) * 1000 + 3000 : Infinity;
    const xt = (ms: number) => Math.max(-60, Math.min(W + 60, lin.c0 + ((ms / 1000 + GMT4 - d.b0) / d.tfSec - 0.5) * lin.k));
    const s0 = Math.max(0, Math.floor((msA - k.t0) / 1000)), s1 = Math.min(k.v.length, Math.ceil((msB - k.t0) / 1000) + 1);
    c.strokeStyle = d.colors.ctr; c.lineWidth = 1.8; c.lineJoin = 'round'; c.beginPath();
    let on = false, n = 0;
    for (let s = s0; s < s1; s++) {
      const y = this.y(k.v[s]); if (y == null) continue;
      const xa = xt(k.t0 + s * 1000), xb = xt(k.t0 + (s + 1) * 1000);
      if (on) c.lineTo(xa, y); else { c.moveTo(xa, y); on = true; }
      c.lineTo(xb, y); n++;
    }
    c.stroke();
    return n;
  }

  /** TK-1125 R1: «диапазоны» слоя на событиях — лестница на каждой печати, открывшей ворота: отрезок каждого уровня от печати + задержка до конца удержания; ступень (сторона, множитель) этой сделки толще и подписана, лестница сделки ярче */
  private paintPlacements(c: CanvasRenderingContext2D, W: number): number {
    const d = this.data!, b = d.bd!, lin = this.lin(); if (!lin || !b.pt || !b.lv || !b.nr) return 0;
    const ts = this.p!.chart.timeScale(), vr = ts.getVisibleRange(), col = d.colors;
    const msA = vr ? (+vr.from - GMT4) * 1000 - 3000 : -Infinity, msB = vr ? (+vr.to - GMT4) * 1000 + 3000 : Infinity;
    const xt = (ms: number) => Math.max(-60, Math.min(W + 60, lin.c0 + ((ms / 1000 + GMT4 - d.b0) / d.tfSec - 0.5) * lin.k));
    const nr = b.nr, nk = 2 * nr, lat = b.lat ?? 4, hd = b.hd ?? 8000;
    let n = 0;
    c.lineJoin = 'round';
    for (const pass of [0, 1]) for (let p = 0; p < b.n; p++) {      // сначала чужие ступени, поверх — ступень сделки
      const t0 = b.pt[p] + lat, t1 = t0 + hd; if (t1 < msA || t0 > msB) continue;
      const xa = xt(t0), xb = xt(t1), mine = p === b.fp;
      for (let key = 0; key < nk; key++) {
        const sd = key < nr ? 1 : -1, m = b.m[key % nr], ownKey = b.fs === sd && b.fm === m;
        if ((pass === 1) !== ownKey) continue;
        const L = b.lv[p * nk + key], y = L === L ? this.y(L) : null; if (y == null) continue;
        c.strokeStyle = rgba(sd > 0 ? col.buy : col.sell, ownKey && mine ? 0.95 : ownKey ? 0.75 : mine ? 0.7 : 0.4); c.lineWidth = ownKey && mine ? 2.5 : ownKey ? 1.6 : 1;
        c.beginPath(); c.moveTo(xa, y); c.lineTo(xb, y); c.stroke(); n++;
        if (ownKey && mine && xb > 0 && xb < W && y > 0 && y < this.H) { c.fillStyle = rgba(sd > 0 ? col.buy : col.sell, 0.95); c.font = '11px sans-serif'; c.fillText('j ' + m + ' · V₁₀', Math.max(4, xb - 74), y - 3); }
      }
    }
    return n;
  }

  /** TK-1125: «диапазоны» — ступени-лимиты слоя по секундам (формулы — lib/bands.ts rungSeries): покупки ниже, продажи выше; ступень этой сделки толще и подписана. Возвращает число нарисованных секунд-отрезков */
  private paintBand(c: CanvasRenderingContext2D, W: number): number {
    const d = this.data!, b = d.bd!, k = d.ctr!, lin = this.lin(); if (!lin) return 0;
    const ts = this.p!.chart.timeScale(), vr = ts.getVisibleRange(), col = d.colors;
    const msA = vr ? (+vr.from - GMT4) * 1000 - 3000 : -Infinity, msB = vr ? (+vr.to - GMT4) * 1000 + 3000 : Infinity;
    const xt = (ms: number) => Math.max(-60, Math.min(W + 60, lin.c0 + ((ms / 1000 + GMT4 - d.b0) / d.tfSec - 0.5) * lin.k));
    const s0 = Math.max(0, Math.floor((msA - b.t0) / 1000)), s1 = Math.min(b.n, Math.ceil((msB - b.t0) / 1000) + 1);
    if (s1 <= s0) return 0;
    if (this.bandBuf.length < b.n) this.bandBuf = new Float64Array(b.n);
    const buf = this.bandBuf; let n = 0;
    const own = (sd: number, m: number) => b.fs === sd && b.fm === m;
    for (const pass of [0, 1]) for (const sd of [1, -1]) for (const m of b.m) {      // сначала чужие ступени, поверх — ступень сделки
      if ((pass === 1) !== own(sd, m)) continue;
      rungSeries(b, k.v, sd, m, s0, s1, buf);
      c.strokeStyle = rgba(sd > 0 ? col.buy : col.sell, pass ? 0.95 : 0.5); c.lineWidth = pass ? 2 : 1; c.lineJoin = 'round'; c.beginPath();
      let on = false, lx = 0, ly = 0;
      for (let s = s0; s < s1; s++) {
        const L = buf[s], y = L === L ? this.y(L) : null;
        if (y == null) { on = false; continue; }
        const xa = xt(b.t0 + s * 1000), xb = xt(b.t0 + (s + 1) * 1000);
        if (on) c.lineTo(xa, y); else { c.moveTo(xa, y); on = true; }
        c.lineTo(xb, y); lx = xb; ly = y; n++;
      }
      c.stroke();
      if (pass && n && lx > 0 && lx < W && ly > 0 && ly < this.H) { c.fillStyle = rgba(sd > 0 ? col.buy : col.sell, 0.95); c.font = '11px sans-serif'; c.fillText((b.kind === 'V' ? 'j ' : 'm ') + m + (b.kind === 'V' ? ' · V₁₀' : b.kind === 'E' ? ' · отход' : ' σ'), Math.max(4, lx - 74), ly - 3); }
    }
    return n;
  }

  /** TK-1125 UX: x по непрерывному времени (мс UTC) на любом таймфрейме — как центр; null — шкала ещё не готова */
  private xc(ms: number, W: number): number | null {
    const d = this.data!, lin = this.lin(); if (!lin) return null;
    return Math.max(-60, Math.min(W + 60, lin.c0 + ((ms / 1000 + GMT4 - d.b0) / d.tfSec - 0.5) * lin.k));
  }

  /** TK-1125 UX: линия «Калман» — ломаная по точкам [t_ms, цена]; возвращает число нарисованных точек */
  private paintKal(c: CanvasRenderingContext2D, W: number): number {
    const d = this.data!, k = d.kal!; let n = 0, on = false;
    c.strokeStyle = d.colors.kal; c.lineWidth = 1.8; c.lineJoin = 'round'; c.beginPath();
    for (const [t, px] of k) {
      const x = this.xc(t, W), y = this.y(px); if (x == null || y == null) { on = false; continue; }
      if (x < -50 || x > W + 50) { on = false; continue; }
      if (on) c.lineTo(x, y); else { c.moveTo(x, y); on = true; }
      n++;
    }
    c.stroke();
    return n;
  }

  /** TK-1125 UX: лимитные заявки — отрезок от t_from до t_to по своей цене (покупка зелёным, продажа красным), точка там, где заявка исполнилась */
  private limXY(q: LimitRaw, W: number, exitMs: number) {
    const y = this.y(q.price), x0 = this.xc(q.t_from_ms, W), x1 = this.xc(q.t_to_ms == null || !(q.t_to_ms > 0) ? exitMs : q.t_to_ms, W);
    return y == null || x0 == null || x1 == null ? null : {y, x0, x1: Math.max(x1, x0 + MINW), xf: q.filled_t_ms != null ? this.xc(q.filled_t_ms, W) : null};
  }
  private paintLims(c: CanvasRenderingContext2D, W: number): number {
    const d = this.data!, col = d.colors; let n = 0;
    for (const q of d.lims!) {
      const g = this.limXY(q, W, d.exitMs); if (!g) continue;
      const color = isBuySide(q.side) ? col.buy : col.sell;
      c.strokeStyle = rgba(color, 0.85); c.lineWidth = 2; c.setLineDash(q.filled_t_ms != null ? [] : [6, 3]); c.beginPath(); c.moveTo(g.x0, g.y); c.lineTo(g.x1, g.y); c.stroke(); c.setLineDash([]);
      c.fillStyle = color; c.beginPath(); c.arc(g.x0, g.y, 2, 0, Math.PI * 2); c.fill();      // начало отрезка — где лимитка выставлена
      if (g.xf != null) { c.fillStyle = color; c.strokeStyle = col.card; c.lineWidth = 1.5; c.beginPath(); c.arc(g.xf, g.y, 4.5, 0, Math.PI * 2); c.fill(); c.stroke(); }
      n++;
    }
    return n;
  }

  /** TK-1125 UX: сигнал — вертикаль на весь график: «сигнал» на arm, бледнее «снят» на disarm */
  private paintSigs(c: CanvasRenderingContext2D, W: number, H: number): number {
    const d = this.data!, col = d.colors, base = col.sig || col.setup; let n = 0;
    c.font = '11px Inter, ui-sans-serif, system-ui, sans-serif'; c.textAlign = 'left'; c.textBaseline = 'top'; c.lineJoin = 'round';
    for (const q of d.sigs!) {
      const x = this.xc(q.t_ms, W); if (x == null || x < -4 || x > W + 4) continue;
      const arm = q.kind !== 'disarm';
      c.strokeStyle = rgba(base, arm ? 0.85 : 0.4); c.lineWidth = arm ? 1.6 : 1; c.setLineDash(arm ? [] : [4, 3]); c.beginPath(); c.moveTo(x, 0); c.lineTo(x, H); c.stroke(); c.setLineDash([]);
      const text = arm ? 'сигнал' : 'снят', tx = x + 4 + c.measureText(text).width > W ? x - 4 - c.measureText(text).width : x + 4;
      c.strokeStyle = col.card; c.lineWidth = 3; c.strokeText(text, tx, 4); c.fillStyle = rgba(base, arm ? 1 : 0.6); c.fillText(text, tx, 4);
      n++;
    }
    return n;
  }

  /** все цены заявок и уровней сетапа — для автомасштаба цены; НЕ зависят от кнопок групп (TK-752: переключение кнопок не двигает масштаб цены) */
  prices(): number[] {
    const d = this.data; if (!d) return [];
    const out: number[] = [];
    for (const o of d.ords) { for (const s of o.segs) out.push(s.px); if (o.kind === 'f') out.push(o.endPx); }
    for (const l of d.lvs) { if (l.k === 'L' || l.k === 'T') out.push(l.px); else if (l.k === 'Z') out.push(l.px, l.x.entry, l.x.far); }
    for (const q of d.lims || []) if (q.filled_t_ms != null) out.push(q.price);      // only the filled limit orders widen the price scale (they lie in the trade's own price range); resting rungs far from the price must not flatten the candles
    return out.filter(v => Number.isFinite(v) && v > 0);
  }

  private layout(): Lay | null {
    const d = this.data; if (!d || !this.p || !this.series || !this.W) return null;
    const W = this.W, segs: Seg2[] = [], fills: Fill2[] = [], ends: Fill2[] = [], lines: Line2[] = [];
    for (const o of d.ords) {
      if (!d.show[o.grp]) continue;
      o.segs.forEach((s, si) => {
        const y = this.y(s.px); if (y == null) return;
        const x0 = this.x(s.t0, 0), x1 = Math.max(this.x(Number.isNaN(s.t1) ? d.exitMs : s.t1, W), x0 + MINW);
        segs.push({o, si, x0, x1, y});
      });
      if (o.kind === 'f' || o.kind === 'c') {
        const y = this.y(o.kind === 'f' ? o.endPx : o.segs[o.segs.length - 1].px);
        if (y != null) (o.kind === 'f' ? fills : ends).push({o, x: this.x(o.end, 0), y, r: o.kind === 'f' ? R_FILL(o.fpm) : 3});
      }
    }
    if (d.show.lv) {
      const lend = (d.lvs.find(l => l.k === 'L') || {b: null}).b;
      for (const l of d.lvs) {
        const y = this.y(l.px); if (y == null) continue;
        let a = l.a, b = l.b;
        if (l.k === 'T' || l.k === 'G') { const t = (b as number); a = (a as number); b = l.k === 'T' ? lend : t; }      // пивот: от бара пивота до конца уровня
        const x0 = this.x(a, -4), x1 = this.x(b, W + 4);
        lines.push({l, x0, x1, y, y2: l.k === 'Z' ? this.y(l.x.entry) ?? undefined : undefined, y3: l.k === 'Z' ? this.y(l.x.far) ?? undefined : undefined});
      }
    }
    return {W, H: this.H, segs, fills, ends, lines};
  }

  private paintBands(c: CanvasRenderingContext2D) {
    const L = this.layout(); if (!L) return;
    const col = this.data!.colors;
    for (const n of L.lines) if (n.l.k === 'Z' && n.y3 != null) {
      c.fillStyle = rgba(col.setup, 0.13); c.fillRect(n.x0, Math.min(n.y, n.y3), Math.max(0, n.x1 - n.x0), Math.abs(n.y3 - n.y));
      if (n.y2 != null) { c.strokeStyle = rgba(col.setup, 0.7); c.lineWidth = 1; c.setLineDash([2, 3]); c.beginPath(); c.moveTo(n.x0, n.y2); c.lineTo(n.x1, n.y2); c.stroke(); c.setLineDash([]); }
    }
  }

  private paintMain(c: CanvasRenderingContext2D) {
    const L = this.layout(), d = this.data;
    const dr: Drawn = {seg: {}, fill: {}, cancel: {}, lv: {}, frames: this.drawn.frames + 1, book: {dots: 0, buy: 0, sell: 0, steps: 0, range: 0}, ctr: 0, bd: 0, kal: 0, sig: 0, lim: 0};
    if (!L || !d) { this.drawn = dr; return; }
    const col = d.colors, inc = (m: Record<string, number>, k: string) => { m[k] = (m[k] || 0) + 1; };
    c.save(); c.beginPath(); c.rect(0, 0, L.W, L.H); c.clip();
    if (d.tick && d.book) dr.book = this.paintBook(c, L.W);      // TK-753: спред, bid/ask и точки ленты — под уровнями и заявками
    if (d.bd && d.show.bd && d.bd.kind === 'P') dr.bd = this.paintPlacements(c, L.W);      // слой на событиях: ступени не зависят от центра и секундной сетки
    else if (d.bd && d.ctr && d.show.bd) dr.bd = this.paintBand(c, L.W);      // TK-1125: диапазоны (ступени слоя) — над лентой, под центром и заявками
    if (d.sigs && d.show.sig) dr.sig = this.paintSigs(c, L.W, L.H);      // TK-1125 UX: сигналы — под линиями, над лентой
    if (d.ctr && d.show.ctr) dr.ctr = this.paintCentre(c, L.W);      // TK-1125: живой центр Калмана — над лентой, под заявками
    if (d.kal && d.show.kal) dr.kal = this.paintKal(c, L.W);
    if (d.lims && d.show.lim) dr.lim = this.paintLims(c, L.W);
    // уровни сетапа (под заявками)
    const labels: {y: number; x: number; text: string; color: string}[] = [];
    for (const n of L.lines) {
      const k = n.l.k; inc(dr.lv, k);
      if (k === 'Z') continue;
      const color = k === 'T' || k === 'G' ? col.pivot : col.setup;
      c.strokeStyle = k === 'L' ? col.setup : rgba(color, k === 'O' ? 0.45 : 0.9);      // торгуемый уровень — цветом прежней линии «уровень» (та же цена, не перекрашивает её)
      c.lineWidth = k === 'L' ? 2 : 1;
      c.setLineDash(k === 'L' ? [7, 3] : k === 'T' ? [1, 3] : k === 'G' ? [4, 3] : k === 'X' ? [1, 4] : k === 'V' ? [3, 3] : [2, 2]);
      c.beginPath(); c.moveTo(n.x0, n.y); c.lineTo(n.x1, n.y); c.stroke(); c.setLineDash([]);
      if (k === 'T' || k === 'G') {      // пивот — ромб в середине бара пивота
        const px = this.x(((n.l.a as number) + (n.l.b as number)) / 2, n.x0);
        c.fillStyle = color; c.beginPath(); c.moveTo(px, n.y - 4.5); c.lineTo(px + 4.5, n.y); c.lineTo(px, n.y + 4.5); c.lineTo(px - 4.5, n.y); c.closePath(); c.fill();
      }
      if (n.x1 > 30 && n.x0 < L.W) labels.push({y: n.y, x: Math.min(n.x1, L.W - 4), text: lvLabel(n.l), color: k === 'L' ? col.fg : color});
    }
    // заявки
    const segsBy = new Map<Ord, Seg2[]>();
    for (const s of L.segs) { inc(dr.seg, s.o.grp); (segsBy.get(s.o) || segsBy.set(s.o, []).get(s.o)!).push(s); }
    const stopSeen = new Set<string>();
    for (const [o, ss] of segsBy) {
      const color = col.grp[o.grp];
      if (o.role === 'stop') {      // TK-771: стоп подписан ценой и исходом — линия живёт, пока заявка стоит, даже если её не задело
        const l = ss[ss.length - 1], px = trPxF(o.segs[o.segs.length - 1].px), key = px + o.kind;
        if (!stopSeen.has(key)) { stopSeen.add(key); labels.push({y: l.y, x: Math.min(l.x1, L.W - 4), text: 'стоп ' + px + (o.kind === 'f' ? ' · сработал' : ' · не сработал'), color}); }
      }
      ss.forEach((s, i) => {
        c.strokeStyle = color; c.lineWidth = o.kind === 'f' ? 1.8 : o.role === 'stop' ? 1.6 : 1.2;
        c.setLineDash(o.kind === 'f' || i + 1 < ss.length ? [] : o.kind === 'c' ? [5, 3] : [2, 3]);
        c.beginPath(); c.moveTo(s.x0, s.y); c.lineTo(s.x1, s.y); c.stroke(); c.setLineDash([]);
        if (i + 1 < ss.length) {      // пересчёт цены: тонкая вертикаль к следующему отрезку
          const n = ss[i + 1]; c.strokeStyle = rgba(color, 0.4); c.lineWidth = 1; c.beginPath(); c.moveTo(s.x1, s.y); c.lineTo(n.x0, n.y); c.stroke();
        }
      });
    }
    for (const e of L.ends) {      // снятие — короткая засечка
      inc(dr.cancel, e.o.grp); c.strokeStyle = col.grp[e.o.grp]; c.lineWidth = 1.2; c.beginPath(); c.moveTo(e.x, e.y - 4); c.lineTo(e.x, e.y + 4); c.stroke();
    }
    // подписи уровней: справа, без наложения по высоте; под отметками исполнения (на узком экране подпись с обводкой иначе закрывает круги тейков — TK-748)
    labels.sort((a, b) => a.y - b.y);
    c.font = '10.5px Inter, ui-sans-serif, system-ui, sans-serif'; c.textAlign = 'right'; c.textBaseline = 'middle'; c.lineJoin = 'round';
    let last = -99;
    for (const t of labels) {
      const y = Math.max(t.y - 7, last + 11); last = y;
      c.strokeStyle = col.card; c.lineWidth = 3; c.strokeText(t.text, t.x, y); c.fillStyle = t.color; c.fillText(t.text, t.x, y);
    }
    // исполнение — круг, размер по доле исполненного; второй вход e2 — кольцо вокруг (e1 и e2 исполняются в секундах друг от друга у одной цены), мелкие сверху
    const fills = L.fills.slice().sort((a, b) => (a.o.grp === 'e2' ? 0 : 1) - (b.o.grp === 'e2' ? 0 : 1) || b.r - a.r);
    for (const f of fills) {
      inc(dr.fill, f.o.grp); const color = col.grp[f.o.grp];
      c.beginPath();
      if (f.o.grp === 'e2') { c.fillStyle = rgba(color, 0.15); c.strokeStyle = color; c.lineWidth = 2.5; c.arc(f.x, f.y, f.r + 2.5, 0, Math.PI * 2); c.fill(); c.stroke(); }
      else { c.fillStyle = color; c.strokeStyle = col.card; c.lineWidth = 1.5; c.arc(f.x, f.y, f.r, 0, Math.PI * 2); c.fill(); c.stroke(); }
    }
    // TK-771: подпись у каждого исполнения (вход, тейк N, возврат за уровень, стоп / трейл…): справа от круга, при тесноте — выше / ниже; не налезает на уже поставленные подписи
    c.font = '10.5px Inter, ui-sans-serif, system-ui, sans-serif'; c.textAlign = 'left'; c.textBaseline = 'middle'; c.lineJoin = 'round';
    type Bx = {x0: number; x1: number; y0: number; y1: number};
    const boxes: Bx[] = [], free = (b: Bx) => !boxes.some(q => b.x0 < q.x1 && b.x1 > q.x0 && b.y0 < q.y1 && b.y1 > q.y0);
    for (const f of fills.slice().sort((a, b) => a.x - b.x || a.y - b.y)) {
      const text = FILL_SHORT(f.o), w = c.measureText(text).width, gap = f.r + 5, left = f.x + gap + w > L.W - 2 && f.x - gap - w > 2, x0 = left ? f.x - gap - w : f.x + gap;
      const dys = [0, -12, 12, -24, 24, -36, 36, -48, 48];
      const dy = dys.find(d => free({x0, x1: x0 + w, y0: f.y + d - 6, y1: f.y + d + 6})) ?? 0;
      boxes.push({x0, x1: x0 + w, y0: f.y + dy - 6, y1: f.y + dy + 6});
      c.strokeStyle = col.card; c.lineWidth = 3; c.strokeText(text, x0, f.y + dy); c.fillStyle = col.grp[f.o.grp]; c.fillText(text, x0, f.y + dy);
    }
    if (d.tick && d.arrows) {      // стрелка входа позиции: остриём к кромке свечи секунды входа (лонг — снизу, вверх; шорт — сверху, вниз), подпись за стрелкой
      c.font = '11px Inter, ui-sans-serif, system-ui, sans-serif'; c.textAlign = 'center'; c.textBaseline = 'middle';
      for (const a of d.arrows) {
        const x = this.x(a.ms, NaN), y0 = this.y(a.px); if (!Number.isFinite(x) || y0 == null) continue;
        const s = a.lg ? 1 : -1, tip = y0 + s * 5, hy = tip + s * 9, by = hy + s * 9;      // s = +1: стрелка под ценой (остриё вверх)
        c.fillStyle = a.color; c.beginPath(); c.moveTo(x, tip); c.lineTo(x + 6, hy); c.lineTo(x + 2.5, hy); c.lineTo(x + 2.5, by); c.lineTo(x - 2.5, by); c.lineTo(x - 2.5, hy); c.lineTo(x - 6, hy); c.closePath(); c.fill();
        c.strokeStyle = col.card; c.lineWidth = 3; c.strokeText(a.text, x, by + s * 9); c.fillStyle = a.color; c.fillText(a.text, x, by + s * 9);
      }
    }
    c.restore();
    this.drawn = dr;
  }

  /** что под курсором (x, y — пиксели области цены): заявки, отметки исполнения, уровни сетапа */
  hit(px: number, py: number): Hit[] {
    const L = this.layout(), out: Hit[] = [];
    if (!L) return out;
    for (const f of L.fills) { const dd = Math.hypot(px - f.x, py - f.y); if (dd <= f.r + 3) out.push({title: ordTip(f.o, f.o.segs[f.o.segs.length - 1], f.o.segs.length - 1, true), d: dd - 6}); }
    for (const s of L.segs) { const dy = Math.abs(py - s.y); if (dy <= 5 && px >= s.x0 - 3 && px <= s.x1 + 3) out.push({title: ordTip(s.o, s.o.segs[s.si], s.si, false), d: dy}); }
    const dd0 = this.data!;
    if (dd0.lims && dd0.show.lim) for (const q of dd0.lims) { const g = this.limXY(q, L.W, dd0.exitMs); if (!g) continue; const dy = Math.abs(py - g.y); if (dy <= 5 && px >= g.x0 - 3 && px <= g.x1 + 3) out.push({title: [`лимитка ${isBuySide(q.side) ? 'на покупку' : 'на продажу'} ${trPx(q.price)}`, `ступень ${q.rung ?? '—'}`, `стоит: ${trDTs(q.t_from_ms)} – ${q.t_to_ms > 0 ? trDTs(q.t_to_ms) : 'до выхода'}`, q.filled_t_ms != null ? `исполнена: ${trDTs(q.filled_t_ms)}` : 'не исполнена'], d: dy}); }
    for (const n of L.lines) {
      if (n.l.k === 'Z') { if (n.y3 != null && px >= n.x0 && px <= n.x1 && py >= Math.min(n.y, n.y3) - 3 && py <= Math.max(n.y, n.y3) + 3) out.push({title: lvTip(n.l), d: 8}); continue; }
      const dy = Math.abs(py - n.y); if (dy <= 4 && px >= n.x0 - 3 && px <= n.x1 + 3) out.push({title: lvTip(n.l), d: dy + 2});
    }
    return out.sort((a, b) => a.d - b.d);
  }

  /** счёт по данным (видимые группы) — для клик-теста: заявки, отрезки, исполнения, снятия по группам и уровни по видам */
  counts() {
    const d = this.data, o = {ord: {} as Record<string, number>, seg: {} as Record<string, number>, fill: {} as Record<string, number>, cancel: {} as Record<string, number>, lv: {} as Record<string, number>};
    if (!d) return o;
    const inc = (m: Record<string, number>, k: string, n = 1) => { m[k] = (m[k] || 0) + n; };
    for (const g of GRPS) { o.ord[g] = 0; o.seg[g] = 0; o.fill[g] = 0; o.cancel[g] = 0; }
    for (const r of d.ords) { inc(o.ord, r.grp); inc(o.seg, r.grp, r.segs.length); if (r.kind === 'f') inc(o.fill, r.grp); else if (r.kind === 'c') inc(o.cancel, r.grp); }
    for (const l of d.lvs) inc(o.lv, l.k);
    return o;
  }
  pxLabel(v: number) { return trPx(v); }
}
