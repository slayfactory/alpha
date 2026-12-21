// TK-1125 (MACD combo trades; owner: «также на сайте надо чтоб был график гистограммы»): the histogram pane under the price of a lot. The numbers are the engine's own 0.25-s series (`alpha-wickentry retune run --dump-bars`, tools/p42/tk1125/wick_trades_macd.sh);
// nothing is computed here: a bar is a rectangle from zero to its histogram, green above, red below (the exit rules read the colour). Time in ms on the same axis as the price chart (the bucket of a candle [t, t + tf) is one candle wide, a bar of 0.25 s a fraction of it).
// The pane is a line chart of zeros (it owns the time axis and the price scale: ± the largest bar of the lot); the bars and the marks are drawn by a series primitive in ms, as the orders of the price chart are (overlay.ts).
import type {ISeriesApi, ISeriesPrimitive, ISeriesPrimitivePaneRenderer, ISeriesPrimitivePaneView, Logical, SeriesAttachedParameter, Time} from 'lightweight-charts';
import {GMT4, MACD_BAR_MS, MACD_GAP, type Macd} from '@/lib/bars';

/** a vertical mark: the entry, the exit, the end of a grace window of the stop */
export type VMark = {ms: number; color: string; label: string; dash: number[]};
export type HistColors = {up: string; down: string; zero: string; fg: string};
export type HistData = {macd: Macd; b0: number; tfSec: number; marks: VMark[]; colors: HistColors};
export type MarkData = {b0: number; tfSec: number; marks: VMark[]; fg: string};
export type HistDrawn = {frames: number; bars: number; up: number; down: number; marks: number};

/** ms → x in the pane: `logicalToCoordinate` is linear in the whole numbers (x(0), x(1) give the shift and the step), the bucket [t, t + tf) occupies one step around its index */
function xmap(p: SeriesAttachedParameter<Time> | null, b0: number, tfSec: number): ((ms: number) => number) | null {
  if (!p) return null;
  const ts = p.chart.timeScale(), a = ts.logicalToCoordinate(0 as Logical), b = ts.logicalToCoordinate(1 as Logical);
  if (a == null || b == null) return null;
  const c0 = a as number, k = (b as number) - c0;
  return (ms: number) => c0 + ((ms / 1000 + GMT4 - b0) / tfSec - 0.5) * k;
}
/** ms at x (the inverse of `xmap`), for the label under the cursor */
export function msAt(p: SeriesAttachedParameter<Time> | null, b0: number, tfSec: number, x: number): number | null {
  if (!p) return null;
  const ts = p.chart.timeScale(), a = ts.logicalToCoordinate(0 as Logical), b = ts.logicalToCoordinate(1 as Logical);
  if (a == null || b == null || (b as number) === (a as number)) return null;
  const f = (x - (a as number)) / ((b as number) - (a as number)) + 0.5;
  return (f * tfSec + b0 - GMT4) * 1000;
}

function drawMarks(c: CanvasRenderingContext2D, W: number, H: number, x: (ms: number) => number, marks: VMark[], fg: string): number {
  let n = 0;
  c.save();
  c.font = '10px ui-sans-serif, system-ui, sans-serif'; c.textBaseline = 'top';
  for (const m of marks) {
    const xm = x(m.ms);
    if (!(xm >= 0 && xm <= W)) continue;
    c.strokeStyle = m.color; c.lineWidth = 1; c.setLineDash(m.dash);
    c.beginPath(); c.moveTo(Math.round(xm) + 0.5, 0); c.lineTo(Math.round(xm) + 0.5, H); c.stroke();
    if (m.label) { c.setLineDash([]); c.fillStyle = m.color; c.fillText(m.label, xm + 3, 2); }
    n++;
  }
  c.restore();
  void fg;
  return n;
}

const view = (draw: (c: CanvasRenderingContext2D, W: number, H: number) => void): ISeriesPrimitivePaneView => ({
  zOrder: () => 'normal',
  renderer: (): ISeriesPrimitivePaneRenderer => ({draw: (t: any) => t.useMediaCoordinateSpace((s: any) => draw(s.context as CanvasRenderingContext2D, s.mediaSize.width as number, s.mediaSize.height as number))}),
});

/** The histogram: attached to the pane's invisible line series, whose price scale it reads (`priceToCoordinate`). */
export class HistPrim implements ISeriesPrimitive<Time> {
  data: HistData | null = null;
  drawn: HistDrawn = {frames: 0, bars: 0, up: 0, down: 0, marks: 0};
  p: SeriesAttachedParameter<Time> | null = null;
  private series: ISeriesApi<'Line'> | null = null;
  private views: ISeriesPrimitivePaneView[] = [view((c, W, H) => this.paint(c, W, H))];
  attached(p: SeriesAttachedParameter<Time>) { this.p = p; this.series = p.series as ISeriesApi<'Line'>; }
  detached() { this.p = null; this.series = null; }
  updateAllViews() {}
  paneViews() { return this.views; }
  set(d: HistData | null) { this.data = d; this.p?.requestUpdate(); }

  private paint(c: CanvasRenderingContext2D, W: number, H: number) {
    const d = this.data, s = this.series;
    const out: HistDrawn = {frames: this.drawn.frames + 1, bars: 0, up: 0, down: 0, marks: 0};
    this.drawn = out;
    if (!d || !s || !this.p) return;
    const x = xmap(this.p, d.b0, d.tfSec), y0 = s.priceToCoordinate(0);
    if (!x || y0 == null) return;
    const m = d.macd, vr = this.p.chart.timeScale().getVisibleRange();
    const msA = vr ? (+vr.from - GMT4) * 1000 - MACD_BAR_MS : -Infinity, msB = vr ? (+vr.to - GMT4) * 1000 + MACD_BAR_MS : Infinity;
    const i0 = Math.max(0, Math.floor((msA - m.t0) / MACD_BAR_MS)), i1 = Math.min(m.n - 1, Math.ceil((msB - m.t0) / MACD_BAR_MS));
    c.strokeStyle = d.colors.zero; c.lineWidth = 1; c.beginPath(); c.moveTo(0, Math.round(y0 as number) + 0.5); c.lineTo(W, Math.round(y0 as number) + 0.5); c.stroke();
    for (let i = i0; i <= i1; i++) {
      const v = m.h[i];
      if (v === 0 || v === MACD_GAP) continue;
      const xa = x(m.t0 + i * MACD_BAR_MS), xb = x(m.t0 + (i + 1) * MACD_BAR_MS), yv = s.priceToCoordinate(v * m.sc);
      if (yv == null || xb < 0 || xa > W) continue;
      const w = Math.max(1, xb - xa - (xb - xa > 3 ? 1 : 0)), top = Math.min(yv as number, y0 as number);
      c.fillStyle = v > 0 ? d.colors.up : d.colors.down;
      c.fillRect(xa, top, w, Math.max(1, Math.abs((yv as number) - (y0 as number))));
      out.bars++; if (v > 0) out.up++; else out.down++;
    }
    out.marks = drawMarks(c, W, H, x, d.marks, d.colors.fg);
  }
}

/** Vertical marks only, for the price chart (the end of a grace window of the stop): attached to the candles. */
export class VLinePrim implements ISeriesPrimitive<Time> {
  data: MarkData | null = null;
  drawn = {frames: 0, marks: 0};
  private p: SeriesAttachedParameter<Time> | null = null;
  private views: ISeriesPrimitivePaneView[] = [view((c, W, H) => {
    const d = this.data, x = d ? xmap(this.p, d.b0, d.tfSec) : null;
    this.drawn = {frames: this.drawn.frames + 1, marks: d && x ? drawMarks(c, W, H, x, d.marks, d.fg) : 0};
  })];
  attached(p: SeriesAttachedParameter<Time>) { this.p = p; }
  detached() { this.p = null; }
  updateAllViews() {}
  paneViews() { return this.views; }
  set(d: MarkData | null) { this.data = d; this.p?.requestUpdate(); }
}
