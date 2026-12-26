// Glue: TK-1125 week 19 - 25.12, the page's own statistics (`<script id="pure">` of ../macd_site/index.html, unchanged) over the trades of
// a book for the periods of `kb/task/TK-1125/week-dec25.md`; computes nothing of its own but the windows and the mean of the four grids.
// usage: node stats.mjs <index.html> <dir with index-<book>.json and lots-<book>-<counting>.tsv>
import { readFileSync, existsSync } from "node:fs";

const [page, dir] = process.argv.slice(2);
const src = readFileSync(page, "utf8").split('<script id="pure">')[1].split("</script>")[0];
const { stats, DAY, utcDay } = new Function(src + ";return{stats,DAY,utcDay}")();
const PERIODS = [["19-25.12", "2026-12-19", "2026-12-25"], ["1-25.12", "2026-12-01", "2026-12-25"], ["1.10-25.12", "2026-10-01", "2026-12-25"]];
const SIDES = [["all", () => true], ["long", (e) => e.lg === 1], ["short", (e) => e.lg === 0]];
const days = (a, b) => (utcDay(b) - utcDay(a)) / DAY + 1;
const inside = (list, a, b) => list.filter((e) => e.close_ms >= utcDay(a) && e.close_ms < utcDay(b) + DAY);
const f = (x, d = 1) => (x == null ? "-" : x.toFixed(d));
const rows = (cols, r) => Object.fromEntries(cols.map((c, i) => [c, r[i]]));

// grid 0 as the page shows it; `pairs` = the four countings of «Мелкий шаг» (the page's switches)
function shown(book) {
  const j = JSON.parse(readFileSync(`${dir}/index-${book}.json`, "utf8"));
  const T = new Map(j.trades.map((r) => [r[0], rows(j.cols, r)]));
  const E = j.episodes.rows.map((r) => rows(j.episodes.cols, r)).map((e) => ({
    ...e, lots: e.fills.map((i) => ({ ...T.get(i) })), usd: e.maxsz,
  }));
  if (!j.pairs) return [["1x", E]];
  return Object.entries(j.pairs.rows).map(([k, list]) => {
    const P = new Map(list.map((r) => [r[0], rows(j.pairs.cols, r)]));
    const of = E.filter((e) => e.fills.some((i) => P.has(i))).map((e) => {
      const l = e.fills.map((i) => P.get(i)).filter(Boolean);
      return { ...e, pnl: l.reduce((a, x) => a + x.pnl, 0), usd: l.reduce((a, x) => a + x.size, 0), lots: l.map((x) => ({ mfe: x.mfe, mae: x.mae })) };
    });
    return [k, of];
  });
}

// all four grids of the reader's lots
function grids(book, k) {
  const file = `${dir}/lots-${book}-${k}.tsv`;
  if (!existsSync(file)) return null;
  const [head, ...body] = readFileSync(file, "utf8").trimEnd().split("\n").map((l) => l.split("\t"));
  const by = new Map();
  for (const r of body.map((r) => rows(head, r))) {
    if (!by.has(r.phase)) by.set(r.phase, []);
    by.get(r.phase).push({ pnl: +r.usd_real, open_ms: +r.t_in_ms, close_ms: +r.t_out_ms, lg: +r.sd > 0 ? 1 : 0, lots: [] });
  }
  if (by.size !== 4) throw new Error(`${file}: ${by.size} grids`);
  return [...by.values()];
}

const mean = (a) => (a.some((x) => x == null) ? null : a.reduce((s, x) => s + x, 0) / a.length);
const line = (s) => `$ ${f(s.net)} (${f(s.net / 5)} %) | n ${f(s.n, Number.isInteger(s.n) ? 0 : 1)} | won ${f(s.winRate)} % | +/- ${f(s.ratio, 2)} | dd $ ${f(s.dd)} | Sharpe ${f(s.sharpe, 2)} | worst $ ${f(s.worst)}`;
const mm = (s) => ` | MPP med/max $ ${f(s.mfeMed)}/${f(s.mfeMax)} | MPU med/worst $ ${f(s.maeMed)}/${f(s.maeMin)}`;

for (const [book, counts] of [["wk-step", ["f1", "r1", "f2", "r2"]], ["wk-line4", ["1x"]]]) {
  if (!existsSync(`${dir}/index-${book}.json`)) continue;
  const G0 = new Map(shown(book));
  for (const k of counts) {
    const E = G0.get(k);
    const four = grids(book, k);
    console.log(`\n== ${book} ${k} (grid 0: MPP/MPU from the page's index; "4g" = mean of four grids)`);
    for (const [name, a, b] of PERIODS) {
      for (const [side, keep] of SIDES) {
        const acc = k[0] === "r" ? E : undefined;
        const s = stats(inside(E, a, b).filter(keep), utcDay(a), days(a, b), 500, acc);
        console.log(`${name} ${side}: g0 ${line(s)}${mm(s)}`);
        if (four) {
          const S = four.map((g) => stats(inside(g, a, b).filter(keep), utcDay(a), days(a, b), 500, acc ? g : undefined));
          const m = Object.fromEntries(["net", "n", "winRate", "ratio", "dd", "sharpe", "worst"].map((c) => [c, mean(S.map((x) => x[c]))]));
          console.log(`${name} ${side}: 4g ${line(m)}`);
        }
      }
    }
    // the week among the 7-day windows of 1.10 - 18.12, and its days
    for (const [label, sets] of [["g0", [E]], ["4g", four]]) {
      if (!sets) continue;
      const at = (list, a, n) => { const q = list.filter((e) => e.close_ms >= a && e.close_ms < a + n * DAY); return [q.reduce((s, e) => s + e.pnl, 0), q.length, q.filter((e) => e.pnl > 0).length]; };
      const avg = (a, n) => [0, 1, 2].map((i) => mean(sets.map((g) => at(g, a, n)[i])));
      const week = avg(utcDay("2026-12-19"), 7);
      const W = [];
      for (let a = utcDay("2026-10-01"); a + 7 * DAY <= utcDay("2026-12-19"); a += DAY) W.push(avg(a, 7));
      const share = (i) => (100 * W.filter((w) => w[i] < week[i]).length) / W.length;
      console.log(`${label}: ${W.length} windows of 7 days; less $ than the week: ${f(share(0))} %; fewer trades: ${f(share(1))} %`);
      console.log(`${label} days: ` + [19, 20, 21, 22, 23, 24, 25].map((d) => { const [u, n, w] = avg(utcDay(`2026-12-${d}`), 1); return `${d}: $ ${f(u)} / ${f(n, label === "g0" ? 0 : 1)} tr / ${f(w, label === "g0" ? 0 : 1)} won`; }).join("; "));
    }
    if (k === "f1" || k === "1x") {
      console.log(`trades of the week (grid 0, GMT+4):`);
      for (const e of [...inside(E, "2026-12-19", "2026-12-25")].sort((a, b) => a.open_ms - b.open_ms))
        console.log(`  ${new Date(e.open_ms + 4 * 36e5).toISOString().slice(5, 19).replace("T", " ")} ${e.sym} ${e.lg ? "long" : "short"} $ ${f(e.pnl, 2)}`);
    }
  }
}
