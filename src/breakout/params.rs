//! Config of a П-42 variant (§5.2): base = the showcase rules; variant = base + `ключ=значение` overrides.
//!
//! References `§N` / `§13.N` in the code are the sections of the П-42 protocol in the Chronicle (TK-646): `python tools/chron.py psec show <раздел>`;
//! `docs/research/P-42-level-breakout.md` is a stub.
//!
//! Keys (unit, section, allowed values, hint) — `keys.tsv`, presets — `presets.json`; printed by `alpha breakout keys --json`
//! (`graph/keys.rs`, TK-804). The key's unit in the variant line is the `unit` field of the table; storage: percents are thousandths
//! of a percent (`*_pm`: 0.3 % = 300), NATR multiples and shares are thousandths (`*_m`: `nr=0.7` = 700), hours are minutes (`fh`, `hr`, `hw`),
//! turnovers are cache units (1e-5 of the quote currency; the key is in M $). Input is strict (TK-804, D7): an unsigned key < 0, a fractional one
//! or one larger than its type, a flag not 0/1 — an error, not a silent rounding. Variant line: `<id> ключ=значение ключ=значение…`.

use super::data::{ColSpec, NATR_PERIODS, VOL_COL, VOL_PERIODS};
use anyhow::{bail, Context, Result};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LevelCfg {
    pub tf_min: usize,
    pub k: usize,
    pub d_pm: i64,
    pub n: usize,
    pub tau_pm: i64,
    pub l_days: usize,
    /// §13.11: a level dies from a pierce since the first pivot (a minute high/low beyond the price > τ; the history and
    /// the re-check on a price-version change). Only `breakout tick`.
    pub pk: bool,
    /// TK-668 (`lx`): level source — 0 pivots (as before); 1 `D` (yesterday's high / low of the day UTC); 2 `W` (the last calendar UTC week);
    /// 3 `P` (the centre of the highest-turnover bin of the volume profile of yesterday). With `lx = 1, 2, 3` levels are built only from the source over closed hourly bars
    /// (`k`, `d`, `n_bounce`, the `tau` grouping, `l_days` do not apply), the «fresh level» rule (`fh/fk/fm/fb`) does not apply. Only `breakout tick`.
    /// TK-697 D № 1: 4 — a sloped line (`levels::build_line_levels`) over the `lk` latest reversals of the side (a reversal — as for `lx = 0`: keys `k`, `d`, candles `tf` 30 / 60 / 240;
    /// `n_bounce`, `tau`, `l_days` do not apply, the age limit — `ld`), the slope against the breakout, the slope limit `lsl`; the «fresh level» does not apply.
    pub lx: u8,
    /// TK-668 (`lw`): for `lx = 2` — days from the grid start to the first Monday of the window (0…6); set by the driver from the date `T0`.
    pub lw: usize,
    /// TK-697 D № 1 (`lk`): for `lx = 4` — the number of the latest confirmed reversals of the side through which the line runs (2…8; 0 — not set, with `lx ≠ 4` only 0).
    pub lk: usize,
    /// TK-697 D № 1 (`ld`): for `lx = 4` — the age limit of the oldest point of the line, days (1…30): the line lives while the age of the oldest point ≤ `ld` days (0 — not set, with `lx ≠ 4` only 0).
    pub ld: usize,
    /// TK-697 D № 1 (`lsl`): for `lx = 4` — the slope limit of the line, NATR60 ×1000 per hour (0 — no limit); measured once, at the birth of the line.
    pub lsl_m: i64,
    /// TK-747 (`lm`, В-194, В-197, «model without average levels», owner's word «уходим от среднего», «не дальний, ближний»): 0 — as before (the level price is the average of the pivot prices, `tau` from the average);
    /// 1 — there is no average anywhere: the level price is the pivot of the setup NEAREST to the price (short — the highest of the minima, long — the lowest of the maxima), the `tau` tolerance of the group (birth, joining
    /// of a pivot) is measured from the price of this pivot; the other members lie farther along the breakout and keep their own price (the `--keep-orders` log, role `touch`). The killers «close beyond the price» and `pk` are counted
    /// from the bar of the pivot that gave the level price. Only `breakout tick`, only `lx = 0`.
    pub lm: u8,
    /// TK-747 (`lz`, В-194, В-196, «zakol (a stab through the level)»): a level of exactly two pivots, where the later pivot is farther than the earlier one along the breakout (short — a lower minimum, long — a higher maximum,
    /// strictly), is not born — «второй перебивает первый, сценарий отменён». The pivots stay free: with a third they give a cascade (≥ 3 pivots), which is not cancelled.
    /// Only with `n_bounce = 2`, only `breakout tick`, only `lx = 0`.
    pub lz: bool,
    /// TK-747 (`pp`, В-197, «минутный прокол любой, допустимый заход на 1 тик, если не больше 0,05 %»; replaces `pk` and `pb`): after the price version is set, the level is killed as soon as a minute went beyond the price
    /// farther than the tolerance — 1 price tick if the tick ≤ 0.05 % of the price, otherwise 0 (the coin tick — `Sym::tick`, from the minute-bar prices). Acts on the same minute as `pk`: the level is forbidden from the next. A bar close beyond the price
    /// farther than the tolerance kills the level at the construction too. Overshoots inside a cascade before the setting do not count. Incompatible with `pk`. Only `breakout tick`.
    pub pp: bool,
    /// TK-747 (`li`, В-197, critic 11–18, «setup integrity»): with `lm = 1` the pivots of the setup do not age by `l` days from the oldest; the setup lives while intact (the main is not pierced, the inner ones hold by hourly closes)
    /// and while `l` days have not passed since the confirmation of the last joined pivot — at the minute «confirmation + `l` days» it is cancelled, with no resurrection. The joining of a pivot re-checks `tau` from the new nearest over all members.
    /// Free pivots age `l` days from the confirmation. Requires `lm = 1`. Only `breakout tick`.
    pub li: bool,
    /// TK-747 (`lr`, loop critic Д3, owner's word «ненормально только когда основной уровень переколот. внутренние в каскаде могут колоться, но структура каскада должна сохраняться»): on a pierce of the main
    /// level the scenario is cancelled from this main, but the unpierced members (those that have not left by an hourly close) return to the free pivots (age — as for the free ones, per `li`) and may enter a setup
    /// with a new pivot; without `lr` a cancelled setup takes all the pivots with it. Requires `lm = 1`. Only `breakout tick`.
    pub lr: bool,
    /// TK-751 (`bt`, В-172 «data as on the exchange»): the price tick for the tolerance of a pierce, zakol, touch and consolidation is the exchange tick (Binance USD-M) in force at the minute (`Sym::tick_at`; the file `tick-sizes.csv`
    /// next to `.b42`, `tools/p42/tk751_binance_ticks.py`), not the GCD of the minute-bar prices. A coin absent from the file keeps the previous tick. Off — byte-for-byte as before. Only `breakout tick`.
    pub bt: bool,
    /// TK-774 (`kd`, owner 29.11 «почему пивоты строятся сквозь пробитый уровень? не должно было быть сделки»): a pivot that the price broke through (a pierce beyond the tolerance `pierce_tol` or a close of an hourly bar beyond it) is a dead zone:
    /// a group (new pivot + free ones) that contains the broken pivot does not give birth to a level — a new pivot at the same price does not revive the broken level; a cascade with a broken member is dead as a whole. The zone is dead for `l` days from the breakout minute
    /// (the broken pivot stays among the free ones until «breakout + `l` days», instead of «confirmation + `l` days»). A level that ended with a pierce / a close of the main leaves the broken members as zone markers. Off — byte-for-byte as before.
    /// TK-787 (В-237, owner 30.11 «у нас не может быть стратегии где первый пивот существует, дальше пробоина и потом второй пивот. нечего отключать просто убери вариант где включается вариант с пробоиной»):
    /// `0` — the base, always (the former `kd = 2`, TK-783): a broken pivot (the same feature) is only thrown out — from the free ones
    /// and from the members of live levels; it does not enter groups and does not cancel them, a setup of fresh pivots after the pierce is built as usual. The former `kd = 0` (a broken pivot stays an inner member) is removed; `1` — a ban of the zone for `l` days (above).
    /// The value `2` is accepted as `0` (old graphs and variant lines). The base acts with `lm != 0` (pivot statuses), `kd = 1` requires `lm = 1`. Only `breakout tick`.
    pub kd: u8,
    /// TK-776 V3 (`ulsl`, arch-776v3 §3 № 6): the source of the unit of the slope limit `lsl` (slot «Уровни: наклонная · slope»); `None` — NATR60 (as before).
    /// Requires `lx = 4`, `lsl > 0`. Only `breakout tick`.
    pub ulsl: Option<ColSpec>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SigCfg {
    pub lv: LevelCfg,
    pub natr_p: usize,
    pub natr_min_pm: i64,
    pub t1h_u: i64,
    /// 0 — no filter.
    pub t24_u: i64,
    /// TK-847 (`nc24`, PS-1145, L-680): the coin's activity — the number of aggTrades in the 1 440 closed minutes before the candidate minute `t` (`[(t − 1440)·60 000, t·60 000)`, the same window as `t24`)
    /// is not below; 0 — off (the default: a run is the same byte for byte). Counted from the day arrays of trades in `signals_for_coin` (no per-minute count in the minute cache). Only `breakout tick`.
    pub nc24: u64,
    pub track_pm: i64,
    pub e_pm: i64,
    pub color: bool,
    pub f_pm: i64,
    pub r_min: usize,
    pub ban: bool,
    /// §13.13: approach to the level from the right side — 0 off; 1 — reject a signal that came into the zone from above (backward over trades:
    /// the first one that reached the level decides «from above», the first one below the zone — «from below»); 2 — only mark (`ws`). Only `breakout tick`.
    pub ap: u8,
    /// §13.13: a trade at the level or beyond it (high ≥ the version price) kills the level from the next minute. Only `breakout tick`.
    pub pb: bool,
    /// §13.14 «fresh level», (а): H in minutes — the last touch of the level is not older than H; 0 — (а) is off. Only `breakout tick`.
    pub fr_h_min: usize,
    /// §13.14, (б) «consolidation»: window K in minutes.
    pub fr_k: usize,
    /// §13.14, (б): share of K in % — the minimum of close minutes in the approach band; 0 — (б) is off.
    pub fr_share: usize,
    /// §13.14, (б): width of the approach band b in thousandths of a percent.
    pub fr_b_pm: i64,
    /// TK-669 (`fg`, «закол прощаем после отката»): X ×1000 NATR (0 — off): the minute killers of the level `pk`, `pb`, `ban` in `tick::candidates` suspend the level instead of
    /// killing it; the suspension is lifted at the first minute strictly after the suspension minute whose low beyond the level ≤ `L − L·NATR[t−1]·X`. Only `breakout tick`.
    pub fg_m: i64,
    /// TK-832 (`sw`, В-246 «re-breakout after zakol»): a mask of the cases where a minute pierce of the nearest level (`pp`) does not kill the setup but opens the window `swr` (0 — off, the setup as in R2):
    /// 1 = (б) zakol of cascade steps while the first (the earliest) level is intact, 2 = (в) zakol of the whole setup, 4 = (а) the zakol extremum itself became a confirmed pivot. Only `breakout tick`.
    pub sw: u8,
    /// TK-832 (`swr`): the return deadline — a minute close on our side of the nearest level no later than `swr` minutes from the pierce minute; 60 — by default.
    pub swr: usize,
    /// TK-832 (`swd`): the greatest zakol depth beyond the farthest member of the setup, thousandths of the NATR of the pierce minute (2000 = 2 NATR); deeper — the setup is dead, as now.
    pub swd_m: i64,
    /// TK-832 (`swt`): the re-breakout price — 0 the zakol extremum `E`, 1 the nearest level (the entry zone is built from it).
    pub swt: u8,
    /// TK-832 (`swf`, PS-1135): 1 — the born re-breakout level does not wait for the freshness `fw` (the whole rule `fw`: waiting, window `fx`, touch `ft`, close `fc`, share `fm`): signals — from the minute after the return (for (а) — from the confirmation of the pivot); 0 — as in the first attempt.
    pub swf: u8,
    /// TK-832 (`swc`, PS-1135): 1 — the born level has its own trade count (one trade per born level, a trade on the stabbed level does not occupy it); 0 — the common key of the level, as in the first attempt.
    pub swc: u8,
    /// TK-832 (`swb`, PS-1136): the third attempt — for the born level the breakout of `E` is an entry, not a death: 1 — stop `max(H, N) + 1 шаг цены` (`H` — the highest price since the return, `N` — the stabbed level of the setup nearest to `E`), 2 — stop R2 `s` from `E`; 0 — the second attempt (entry on the approach).
    pub swb: u8,
    /// TK-681 (`nf`): the source of the pool liveness filter — 0 NATR `natr_p` (as before); 1–8 — codes `vs` (`Sym::vol_for`: NATR 5 / 15 / 30 / 60,
    /// realized volatility 5 / 15 / 30 / 60 minutes); the threshold — `natr_min`, percent of the price, the closed minute bar `t−1`. Only `breakout tick`.
    pub nf: u8,
    /// TK-681 (`ev`): the entry zone from volatility — the source `V` (codes `vs`; 0 — off, zone = `e`): `e = clamp(ea·V[t−1], el, eh)`, then as before
    /// `min(e, track)`; no value of `V` — no candidate. Only `breakout tick`.
    pub ev: u8,
    /// TK-681 (`ea`): the coefficient `k` at `V`, ×1000.
    pub ea_m: i64,
    /// TK-681 (`el`, `eh`): the clamp of the entry zone, thousandths of a percent (defaults 0.05 % and 1 %).
    pub el_pm: i64,
    pub eh_pm: i64,
    /// TK-738 (`vx`): the cap of `V` = RV60 (realized volatility of 60 minutes, code `vs = 8`) of the closed minute bar `t−1`, thousandths of a percent of the price (as `natr_min`);
    /// a signal with `V > vx` gives no candidate, no value of `V` — no candidate; 0 — off. Only `breakout tick`.
    pub vx_pm: i64,
    /// TK-738 (`hr`, `hw`): the UTC hour window of the signal minute `t`: the start `hr` and the width `hw`, in minutes of the day (the keys are hours, fractions allowed); minute `m = t mod 1440`
    /// passes if `(m − hr) mod 1440 < hw` (the window wraps around the day); `hw = 0` — off, `hw ≥ 1440` — the window covers the whole day (everything passes). Only `breakout tick`.
    pub hr_min: i64,
    pub hw_min: i64,
    /// TK-747 (`fw`, В-195, В-196, owner freshness): minutes — 0 off; with `fw > 0` the owner's rule acts instead of (а) / (б) §13.14: an entry at minute `t` is allowed only if
    /// (1) from the pivot itself (the extremum minute of the last joined pivot of the price version, `Level::ext_at`, TK-787; owner 30.11: «мы не считаем от подтверждения») at least `fw` minutes have passed, and before the confirmation (`Level::fresh_at`) there is no entry; (2) consolidation: in the closed minutes `[max(постановка, t − fk), t)` at least
    /// `fm` % of the closes are strictly below the level and not farther than `fb` % from it, and not a single close at the level or beyond it; (3) after the setting there was a touch — a minute `[постановка, t)` with a high not below `уровень − допуск прокола` (1 price tick if it is ≤ 0.05 %).
    /// Requires `fm > 0`, `fh = 0` ((а) «touch within 4 h» is off), `fw ≤ fk`. Source levels (`lx ≠ 0`) are always allowed. Only `breakout tick`.
    pub fw_min: usize,
    /// TK-747 (`ft`, part of `fw`, loop critic Д1, В-197 «touch of a fresh level» = a new level that «noticed» the old ones): 1 — as before (a touch after the setting: a high not below `уровень − допуск прокола`
    /// in `[max(постановка, t − fk), t)`); 2 — the band `τ` instead of the price tick, and a touch in any minute `[постановка, t)`; 0 — no separate touch (a touch is the joining of a new pivot to the setup, which already gives the setting).
    /// Acts with `fw > 0`.
    pub ft: u8,
    /// TK-747 (`fc`, part of `fw`): a ban on a close near the level in the window `[t − fk, t)` — 1 as before (not a single close at the level and beyond it); 2 — only a close farther than `уровень + допуск прокола`; 0 — off. Acts with `fw > 0`.
    pub fc: u8,
    /// TK-768 (`fx`, owner 29.11 «ОТ 30 минут и ДО 5 часов»): the maximum minutes from the pivot (the extremum minute of the last joined pivot, `Level::ext_at`; TK-787 — not from the confirmation) to the entry minute; 0 — off.
    /// An entry at minute `t` with `t > экстремум + fx` is rejected; the level for this pivot is dead, it is allowed again only after a new pivot (a new setting). `fw` is the minimum, `fx` the maximum; requires `fw > 0`, `fx ≥ fw`. Only `breakout tick`.
    pub fx_min: usize,
    /// TK-756 (`nq`, NATR squeeze instead of an absolute threshold): 0 — off (default); 1 — `r24`/`r72`: `r = ATR30(t−1) / ATR базы` (the base of `nb` minutes, ends 30 minutes before `t`);
    /// 2 — `rlife`: `r = ATR30(t−1) / ATR30(t_set−1)`, `t_set` — the setting of the level's price version (`Level::fresh_at`). The «coin» rule = `r ≤ nr` and `NATR ≥ natr_min`. Only `breakout tick`.
    pub nq: u8,
    /// TK-756 (`nr`): the threshold `R` ×1000 (`r ≤ nr`, `r ×1000` — rounded down); mandatory with `nq > 0`, otherwise 0.
    pub nr_m: i64,
    /// TK-756 (`nb`): the length of the base in minutes with `nq = 1`: 1440 (default) or 4320.
    pub nb: usize,
    /// TK-761 (`fq`, В-233 «проторговка у уровней длиной минимум 30 минут … от пробойных уровней она не должна отрываться далеко»): minutes, 0 — off.
    /// An entry at minute `t` is allowed only if the last `fq` minutes with data before `t` (ending with minute `t − 1`) are all not earlier than the setting of the price version
    /// (`Level::fresh_at`) and each of their closes is on our side of the level (not beyond it: `s·c ≤ lp`) and not farther than `fqb` from it. Empty minutes are not counted and do not break the chain.
    /// Longer is allowed; a close beyond the level resets the chain; a close on our side farther than `fqb` after the setting (a break-away; owner 29.11 «если цена ушла выше 2% то все»)
    /// kills the level for good, from the next minute. Source levels (`lx ≠ 0`) are always allowed. Only `breakout tick`.
    pub fq_min: usize,
    /// TK-761 (`fqb`): the width of the `fq` consolidation band, thousandths of a percent of the level price; mandatory (> 0) with `fq > 0`.
    pub fq_b_pm: i64,
    /// TK-761 (`ra`, В-233 «sharp approach»): the threshold, thousandths of a percent, 0 — off: the candidate of minute `t` is rejected if `(c(t−1)/c(t−1−raw) − 1)` toward the level
    /// (long — a rise, short — a fall) ≥ `ra`. The close of an empty minute is the last close with data not earlier than 60 minutes; no value — not rejected. Only `breakout tick`.
    pub ra_pm: i64,
    /// TK-761 (`raw`): the window of the sharp approach, minutes; mandatory (> 0) with `ra > 0`. `raw > 0` with `ra = 0` — no filtering, only the approach print in `setup.csv`.
    pub ra_w: usize,
    /// TK-773b (`jw`, В-235 «попытка найти наклонную линию и в нее пихнуть треть»): the share of the line, % of the stake; 0 — off. With `jw > 0` phase 1 builds a sloped line
    /// on minute bars (pivots `jk`, points not closer than `jg` min, the oldest not older than `ja` min, slope ≤ `jx` %/h, the line farther than the zone and closer than `jd` % to the level)
    /// and emits the line signal — the first trade beyond the line (`TSig::lx`). Only `breakout tick`.
    pub jw_pct: i64,
    pub jk: usize,
    pub jg_min: usize,
    pub ja_min: usize,
    /// Thousandths of a percent per hour / thousandths of a percent of the level price.
    pub jx_pm: i64,
    pub jd_pm: i64,
    /// TK-813 (`jt`, owner 01.12 «можно поразвивать наклонку»): the line over `jt`-minute bars (1 — minute bars, the previous path); pivots — on bars
    /// (half-width `jk` bars), points — the extremum minute of the bar, `jg`, `ja` — in minutes, the trigger — a minute bar beyond the line. Only with `jw > 0` or `pl = 1`.
    pub jt: usize,
    /// TK-814 (`jv`, owner 01.12 «отрабатывать ее там где она есть в хорошем виде»): a line breakout on volume — the turnover of 15 min before the breakout minute
    /// ≥ `jv` % of the average per-minute turnover over the 1 425 min before them × 15; failed — no line signal, the level is traded by the zone `e`. 0 — off. Only with `jw > 0` or `pl = 1`.
    pub jv_pct: i64,
    /// TK-814 (`jn`): the line at the breakout is not younger than `jn` minutes (`t − P1`); otherwise — as `jv`. 0 — off.
    pub jn_min: usize,
    /// TK-808 (`pl`, owner 01.12 «нужно подумать над размещением первой пачки внутри проторговки»): the place of the first lot — 0 off (zone `e`),
    /// 1 a sloped line (`jk`…`jd`, the band from the edge `e2`), 2 a share of the consolidation height (`pf`), 3 the POC of the consolidation by trades (`pv`). Requires `e2 > 0`. Only `breakout tick`.
    pub pl: u8,
    /// TK-808 (`pn`): the consolidation is not shorter than, minutes with data (`pl = 2, 3`).
    pub pn_min: usize,
    /// TK-808 (`ph`): the consolidation band above the level, thousandths of a percent of the level price (`pl = 2, 3`).
    pub ph_pm: i64,
    /// TK-808 (`pf`): the threshold of the first lot — a share of the consolidation height from the level, % (`pl = 2`).
    pub pf_pct: i64,
    /// TK-808 (`pv`): the width of the volume-profile bin, thousandths of a percent of the level price (`pl = 3`).
    pub pv_pm: i64,
    /// TK-808 (`pz`): a minute without a usable threshold — 0 no candidate, 1 zone `e` (`pl > 0`).
    pub pz: u8,
    /// TK-808: the second entry `e2` (thousandths of a percent) with `pl > 0` — the first lot is farther than the second (the line band `pl = 1`, the validity of the threshold); 0 with `pl = 0`.
    pub pe2_pm: i64,
    /// TK-811 (`kc`, owner 28.11 «если в сетапе закалываются каскады - признак слабого пробоя»): the number of cascade steps stabbed below the level is not less than `kc` — a weak breakout; 0 — off.
    /// Steps, zakol, band — `weak.rs`. Only `breakout tick`.
    pub kc: u8,
    /// TK-811 (`kl`, `kh`): the band of the cascade steps below the level, thousandths of a percent of the level price (`kc > 0`).
    pub kl_pm: i64,
    pub kh_pm: i64,
    /// TK-811 (`kk`): the half-width of the pivot of a step, minutes (`kc > 0`).
    pub kk: usize,
    /// TK-811 (`kt`): zakol — the pierce of a step is not less than, thousandths of a percent (not less than the price tick; `kc > 0`).
    pub kt_pm: i64,
    /// TK-811 (`kw`): zakols are counted over the last `kw` minutes (`kc > 0`).
    pub kw_min: usize,
    /// TK-811 (`ov`, owner 28.11 «заход объема с ростом монеты трендовым, остановка для формирования пробоя и продолжение»): the turnover of the leg per minute to the turnover of the day before it
    /// is not less than `ov` (×1000), otherwise a weak breakout; 0 — off. Only `breakout tick`.
    pub ov_m: i64,
    /// TK-811 (`ow`, `ob`): the leg — `ow` minutes, ended `ob` minutes before the signal (`ov > 0`).
    pub ow_min: usize,
    pub ob_min: usize,
    /// TK-811 (`om`): the move of the leg toward the level is not less than, thousandths of a percent; 0 — no condition (`ov > 0`).
    pub om_pm: i64,
    /// TK-811 (`wm`): weak breakout — 1 skip the candidate minute, 2 mark (`weak` in `detail.jsonl` and in the order log, the trades as before).
    pub wm: u8,
    /// TK-776 V1 (`ug`, arch-776v3 §4.3): the liveness unit — the `vol` source of the liveness filter (`natr_min`, the threshold as before), of the early exit «no series»,
    /// `fg` and of the NATR column of `sigsx.csv`; `None` — NATR `natr_p` (as before). Incompatible with `nf ≠ 0`. Only `breakout tick`.
    pub ug: Option<ColSpec>,
    /// TK-776 V3: the source of the entry zone `ev` not from the codes 1…8 (then `ev = VOL_COL`); `None` — the code `ev`.
    pub evc: Option<ColSpec>,
    /// TK-776 V3 (`uvx`): the source of the cap `vx` (slot «Потолок волатильности · mera»); `None` — RV60 (as before). Requires `vx > 0`.
    pub uvx: Option<ColSpec>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ExitCfg {
    pub natr_p: usize,
    pub n_tp: usize,
    pub t_low_m: i64,
    pub t_high_m: i64,
    pub q_pct: i64,
    pub be: bool,
    pub a_m: i64,
    pub r_m: i64,
    pub s_pm: i64,
    pub slip_bps: i64,
    /// The best order within the minute bar (for reference, not for a verdict).
    pub best_order: bool,
    /// Entry latency, ms (only step B by trades; the 1m run does not use it).
    pub lat_ms: i64,
    /// Execution latency of an exit by stop/trail/breakeven, ms (§13.6, for reference): the exit — at the first trade not earlier than
    /// the trigger + latency; takes remain limit orders. 0 — the exit at the trigger trade (as in §13.2).
    pub lat_exit_ms: i64,
    /// §13.12: skew of the take-ladder price — step i stands at `t_low + (t_high − t_low)·(i/(n−1))^γ` (γ ×1000; 1000 — equal steps).
    /// Only `breakout tick`.
    pub tp_gamma_m: i64,
    /// §13.12: volume skew — the weight of a step ∝ `1 + κ·i/(n−1)` (κ ×1000; 0 — equal shares); the sum of the shares stays q. Only `breakout tick`.
    pub tp_kappa_m: i64,
    /// §13.12: the source of the exit NATR: 0 — the closed minute bar t−1 (30 bars before the signal one, §13.2); 1 — including the signal minute t
    /// (look-ahead, for reference). Only `breakout tick`.
    pub natr_src: u8,
    /// §13.16: entry by the tape «as at the moment of the signal + `lat`»: W, ms — the maximum age of the last trade of the side; 0 — the previous entry
    /// (the next trade of the side after `сигнал + lat`). Only `breakout tick`.
    pub ent_w_ms: i64,
    /// §13.16: the allowed overshoot of the substitute price beyond the level, bps (0 — strictly beyond the level is rejected). Acts with `ent_w_ms > 0`.
    pub ent_x_bp: i64,
    /// §13.19 (`ls`): the stop beyond the far edge of the zone + k·NATR (k ×1000; 0 — off): `max(e − S%, min(e, P_far) − nat(k))`. Only `breakout tick`.
    pub ls_m: i64,
    /// §13.19 (`tt`): the exit by time — T min from the first «crossed»; 0 — off.
    pub tx_min: i64,
    /// §13.19 (`tb`): a «breakout» of depth X (thousandths of a percent of the level) cancels the exit by time.
    pub tx_x_pm: i64,
    /// §13.19 (`rf`): the exit on return — depth f (thousandths of a percent of the level); 0 — off.
    pub rt_f_pm: i64,
    /// §13.19 (`rs`): the duration of the return, s.
    pub rt_s: i64,
    /// §13.19 (`bm`): breakeven — 0 as before; 1 off; 2 after the 2nd take; 3 beyond the level.
    pub be_mode: u8,
    /// §13.19 (`e2`): the second entry 50/50 when approaching the level closer than d (thousandths of a percent of the level); 0 — off. Requires `ew > 0`.
    pub e2_pm: i64,
    /// §13.21 (`sn`): the stop in NATR — k0 ×1000 (0 — off): `d = clamp(k0·NATR·g, 0,5 %, S_жёсткий)`, stop = the entry price of the lot ∓ `d`; NATR — the closed
    /// minute bar `t−1`, frozen at the entry. Only `breakout tick`.
    pub sn_m: i64,
    /// §13.21 (`sg`): the family of the multiplier `g` — 0 a constant (`g = 1`); 1 linear in the holding time (`g = 1 + β·Δt_ч`, recomputed on every trade);
    /// 2 geometric in the number of executed takes `j` (`g = ρ^j`); 3 a step in `j` (`g = 1 + δ·j`).
    pub sg: u8,
    /// §13.21 (`sb`): β of the family `sg = 1`, 1/h ×1000.
    pub sb_m: i64,
    /// §13.21 (`sr`): ρ of the family `sg = 2`, ×1000.
    pub sr_m: i64,
    /// §13.21 (`sd`): δ of the family `sg = 3`, ×1000.
    pub sd_m: i64,
    /// §13.21 (`tj`): the step of the take ladder δ ×1000 (0 — off): after takes are executed, the remaining steps stand at `mult_i·(1 + δ·j)` NATR, `j` — the number
    /// of executed takes; the recomputed ladder acts from the next trade. Only `breakout tick`.
    pub tj_m: i64,
    /// v22 (`tl`, TK-603): the trail by a limit order — 0 off (the trail by a taker at the trade price, as in v21); 1 — a limit order for the remainder at the trail price, maker,
    /// without slippage, executed by a trade «reached or passed» (at the order price, also when by the time the order arrives the price is already beyond it); 2 — the same, but an order
    /// that arrives with the price already strictly beyond it is executed as a market exit of v21. Stops and breakeven stay market. Only `breakout tick`.
    pub tl: u8,
    /// §13.31 (`nx`): the exit «scenario cancelled» before the touch — the price moved away from the level against the position by X·NATR (X ×1000; 0 — off): while there has been no trade
    /// `p ≥ L`, the first trade `p ≤ L − X·NATR` (not above `e − 1`) closes the remainder; after the touch it does not act. The exit kind `nt`, not «stop».
    /// Only `breakout tick`.
    pub nx_m: i64,
    /// §13.31 (`sl`): the rubber stop from the level — `L − k·NATR` (k ×1000; 0 — off), not above `e − 1`; the hard stop `s` remains the cap on the loss.
    /// Only `breakout tick`.
    pub sl_m: i64,
    /// TK-773 (`zs`): the short stop — the level price ± zs % (thousandths of a %; 0 — off), one price for all lots; `s` remains the cap on the loss. Only `breakout tick`.
    pub zs_pm: i64,
    /// §13.31 (`cw`): the stop beyond the consolidation — a window of W closed minutes before the signal one (0 — off).
    pub cs_w: i64,
    /// §13.31 (`cl`, `ch`): the allowed width of the consolidation in NATR ×1000 — `cl ≤ ширина ≤ ch`; outside the range — the fallback stop `sl`.
    pub cs_lo_m: i64,
    pub cs_hi_m: i64,
    /// §13.31 (`cm`): the offset of the stop beyond the far edge of the consolidation, NATR ×1000.
    pub cs_m_m: i64,
    /// TK-649 (`tu`): the exit «level not touched within T minutes of the entry» (0 — off): while there has been no trade `p ≥ L`, the first trade not earlier than `вход + T`
    /// closes the remainder with a market exit; after the touch it does not act. The exit kind `tu`. Only `breakout tick`.
    pub tu_min: i64,
    /// TK-669 (`tpp`): the ladder takes in percent of the entry price (`t_low`, `t_high` — percents, not NATR); requires `tj = 0`. Only `breakout tick`.
    pub tpp: bool,
    /// TK-669 (`trp`): trail v11 — a pullback `rr` in percent of the entry price, switched on by the first executed take (not by a move of `+a` NATR). Only `breakout tick`.
    pub trp: bool,
    /// TK-676 (`vf`): the stop from volatility — the form of the distance `d` (percent of the entry price), frozen at the entry: 0 off; 1 `a·V`; 2 `b + a·V`; 3 `a·V^p`;
    /// 4 `a·ln(1 + V/v0)`, `V` — in percent of the price; the result is clamped to `[vm, s]` and works as «the tightest» together with `s`, `ls`, `sl`. Only `breakout tick`.
    pub vf: u8,
    /// TK-676 (`vs`): the source of `V` (the closed minute bar `t−1`): 1–4 NATR 5 / 15 / 30 / 60 bars, 5–8 realized volatility 5 / 15 / 30 / 60 minutes.
    pub vs: u8,
    /// TK-676 (`va`): the coefficient `a` ×1000.
    pub va_m: i64,
    /// TK-676 (`vb`): the shift `b`, thousandths of a percent (form 2).
    pub vb_pm: i64,
    /// TK-676 (`vp`): the power `p` ×1000 (form 3).
    pub vp_m: i64,
    /// TK-676 (`v0`): the scale `v0`, thousandths of a percent (form 4).
    pub v0_pm: i64,
    /// TK-676 (`vm`): the lower clamp of the distance, thousandths of a percent (default 500 = 0.5 %); the upper — `s`.
    pub vm_pm: i64,
    /// TK-676 (`vz`, `vr`): the regime multiplier `(V_z / V)^ρ` — the source `V_z` (codes `vs`; 0 off) and ρ ×1000.
    pub vz: u8,
    pub vr_m: i64,
    /// TK-681 (`sm`): the lower clamp of the stops from the level (`sl`, `cw`) and of the threshold `nx` — not closer than `sm` % of the entry price; thousandths of a percent, 0 — off.
    pub sm_pm: i64,
    /// TK-677 (`w2`): the share of the second lot (the one nearer the level), % of the stake; the first lot is the remainder. 50 — the previous 50/50; only with the second entry switched on.
    pub w2_pct: i64,
    /// TK-773b (`jw`): the share of the line lot, % of the stake (0 — off); the remainder is split between e1 (a conditional entry at the zone edge `je`) and e2 by `w2`.
    pub jw_pct: i64,
    /// TK-773b: the edge of the entry zone (`e` of the signal), thousandths of a percent — the distance of the conditional e1 on a line signal; 0 with `jw = 0`.
    pub je_pm: i64,
    /// TK-773b (`jm`): the lots of a line signal — 1: line + e1 + e2 (the only one implemented).
    pub jm: u8,
    /// TK-808 (`pl`): the place of the first lot (a copy of `SigCfg::pl` for the exit: for a signal with `TSig::lx` — the threshold of the first lot, not the line lot).
    pub pl: u8,
    /// TK-808 (`gk`, owner 01.12 «на 4 лимитки разделить первую пачку на уменьшение»): the number of ladder steps of the first lot, 0 — off, 2…8.
    /// Step 1 — the entry of the first lot by the tape; steps 2…K — limit orders against the move at `(j−1)·gs` % of the stop distance `s` from the entry (`flot`).
    pub gk: u8,
    /// TK-808 (`gs`): the ladder step size, % of the stop distance `s`; `(gk − 1)·gs < 100`.
    pub gs_pct: i64,
    /// TK-808 (`gp`): the sizes of the steps — 0 grow 1:2:…:K, 1 equal, 2 doubling 1:2:4:…, 3 decrease K:…:2:1 (TK-812)
    pub gp: u8,
    /// TK-852 (`e1b`, owner 03.12 «а что если пачку делить надвое, одну на 0.3, другую на 0.25, третью на 0.2?»): the first lot is split into equal parts; the first part enters at the signal (`e`), the
    /// second part — at market by the tape when the price has come within `e1b` of the level (thousandths of a percent, `e2`-style conditional entry, `lot2_decision`); 0 — off.
    pub e1b_pm: i64,
    /// TK-852 (`e1c`): the third part of the first lot — the same rule at `e1c` (`e1b > e1c > e2`); 0 — two parts (`e1b`) or off.
    pub e1c_pm: i64,
    /// TK-936 (`lq`, owner 07.12 «вход по каждому уровню … делим позу натрое и в каждом стоит лимитка кроме нижнего, в нём отложка»): the entry ladder — the position is split into
    /// `lq` rungs (2…8): rungs 1…lq−1 are touch entries spaced evenly from `lqt` above the level down to the level (the `e2` rule: market by the tape when the price comes within the
    /// rung distance; at distance 0 — on the touch of the level), rung `lq` is a stop-entry `lqx` bps beyond the deepest pivot of the setup. The orders live while the base first lot
    /// (entry at the signal) would be open. 0 — off.
    pub lq: u8,
    /// TK-936 (`lqt`): the distance of rung 1 above the level, thousandths of a percent of the level price (0 — every touch rung at the level); `lqt ≤ e`.
    pub lqt_pm: i64,
    /// TK-936 (`lqx`): the stop-entry rung — bps of the level price beyond the deepest pivot of the setup (1…500).
    pub lqx_bp: i64,
    /// TK-936 (`lqw`): the rung weights — 0 equal; 1 heavier at the nearest rung (3 rungs 50/30/20, 5 rungs 30/25/20/15/10); 2 heavier at the stop-entry (the reverse).
    pub lqw: u8,
    /// TK-936 (`lqe`): an extra early part — a touch entry `lqe` thousandths of a percent before the level (0 — none); `lqe ≤ e`.
    pub lqe_pm: i64,
    /// TK-936 (`lqf`): the share of the early part, % of the stake (1…90); the ladder takes the rest by `lqw`.
    pub lqf_pct: i64,
    /// TK-951 (`xe`, owner 07.12 «тут попробуй еще по частичному снятию, динамике снятия или ускорению снятия»): the external entry time — cell `xe` of the file `P42_XE`
    /// (`cell,sym,sig_ms,t_ms`, epoch ms). A setup with a row enters the whole stake at market at `t_ms + lat` (fill — the worse of the last entry-side print and the last print
    /// within 1 s, `tick::xe::fill`) with its own exits from its own fill; the base first lot at the signal is only the anchor (the setup lives until its exit): an order arriving before
    /// the anchor's entry or at / after its exit — no trade. No row — no trade. 0 — off.
    pub xe: u16,
    /// TK-1044 (`xea`, critic on the TK-1044 protocol FIX 1): the external entry `xe` WITHOUT the anchor gate. 0 — as TK-951 (an order arriving at or after the base anchor's exit —
    /// no trade, `xe[2]`); 1 — the order is not gated by the anchor's exit (the anchor is not simulated) and fills by the first entry-side print at or after the arrival within 1 s,
    /// else the last before (`xe::fill_next`, as `x2q = 0`): the entry of a trigger that has no base trade behind it (H-394 as the trader reads it). Only with `xe > 0`.
    pub xea: u8,
    /// TK-951 (`xx`): the external exit time — cell `xx` of the file `P42_XE`: every lot of the setup's position exits at market (kind `tx`) on the first trade not earlier than `t_ms`
    /// (the earlier exits stand). No row — the trade as before. 0 — off.
    pub xx: u16,
    /// TK-954 (`xk`, owner 07.12 «добавь в лайт на проверку весь парк существующих роботов оказывающих давление»): skip — a setup with a row of cell `xk` of the file
    /// `P42_XE` is not traded (no order, no slot; the row's `t_ms` is the decision moment, ≤ the base entry, written by the exporter). No row — the trade as before. 0 — off.
    pub xk: u16,
    /// TK-954 (`x2c`): cut lot 2 — a row of cell `x2c` cancels the second-lot order when the cancel arrives (`t_ms + lat`) not later than the moment lot 2 would fill;
    /// a later row or no row — lot 2 as before. 0 — off.
    pub x2c: u16,
    /// TK-968 (`xbe`, Fable 3.2 (a): the stop-coming fire used for the stop itself; the name `xs` is taken by TK-800 `x_side`): a row of cell `xbe` of the file `P42_XE` moves the stop of
    /// every lot that is OPEN at the row's arrival (`t_ms + lat`; a lot filled at or after it is not open, a lot already exited is gone) to its own entry price (break-even, kind `be`),
    /// from the first trade not earlier than the arrival; the stop only tightens. A position already beyond its entry price exits at that first trade (a stop-market
    /// placed through the price triggers at once). No row — the trade as before. 0 — off.
    pub xbe: u16,
    /// TK-968 (`xbm`, critic on PS-1291 FIX 1): mode of `xbe`. 0 — every row is armed (a lot already at or beyond its entry price exits at the first print: the exit `xx` at the fire);
    /// 1 — the first trade at or after the arrival decides per lot: a lot whose print is at or beyond its own entry price (frame `p ≤ e`) DROPS the row (its base stop stays, no exit),
    /// otherwise the row is armed. Only with `xbe > 0`.
    pub xbm: u8,
    /// TK-1038 (`rw`, owner «для ретестов на время можно выключить или ослабить выход по возврату за уровень»): the return exit `rt` is paused / loosened for `rw` minutes counted from the BREAK print
    /// (the first print of the lot beyond the level by `rwd`, not from the touch); 0 — off. Requires `rf > 0`. Only `breakout tick`.
    pub rw_min: i64,
    /// TK-1038 (`rwd`): the break depth for `rw`, thousandths of a percent of the level (default 1000 = 1 %, as `tb`); only with `rw > 0`.
    pub rw_d_pm: i64,
    /// TK-1038 (`rwt`): inside the `rw` window the return threshold is the level + `rwt` (thousandths of a percent; default 500 = L × 1.005 for a short), never tighter than `rf`; negative — `rt` is OFF inside the window.
    pub rw_t_pm: i64,
    /// TK-1038 (`rre`): the re-sell on the retest of the broken level after the lot's exit. 0 — off; 1 — a NEW lot (the whole stake) by a maker limit at the level + `rrd`, living `rrw` minutes from the break print
    /// (`rrb` beyond the level, within `RRE_BREAK_MIN` of the base lot's fill), filled by the first print strictly through the limit, maker fee, no slippage; 2 — the same trigger, a taker band entry (fill at the first print
    /// `lat` after the trigger print, taker fee, slippage `slip`). The new lot has its own stop (`rrz` / `rrn`), the return exit OFF, the base ladder and trail; it opens only if the base position is closed by the fill moment.
    /// Only `breakout tick`; with `pw = 0`, `zn = 0`, `sre = 0`.
    pub rre: u8,
    /// TK-1038 (`rrd`): the retest limit distance from the level, thousandths of a percent (default 300 = L × 0.997 for a short; 0 — the limit AT the level).
    pub rre_d_pm: i64,
    /// TK-1038 (`rrw`): life of the retest limit, minutes from the break print (default 15).
    pub rre_w_min: i64,
    /// TK-1038 (`rrb`): the break depth that arms the retest, thousandths of a percent of the level (default 1000 = 1 %).
    pub rre_b_pm: i64,
    /// TK-1038 (`rrz`): the stop of the retest lot at the level + `rrz` (thousandths of a percent; `zs` style, replaces the base `zs` for this lot); 0 — none.
    pub rre_z_pm: i64,
    /// TK-1038 (`rrn`): the stop of the retest lot at the level + `rrn` NATR (×1000; `sl` style, replaces the base `sl` for this lot); 0 — none.
    pub rre_n_m: i64,
    /// TK-953 (`x2`, coordinator's add-on idea after TK-951: keep the base entry, put the second part at the fire): lot 2 at an external time — cell `x2` of the file `P42_XE`.
    /// The order arrives at `t_ms + lat` while lot 1 is open (not before its entry, before its exit), fill by `x2q`, lot 2's own exits from its own fill (as the base lot 2).
    /// Mode `x2m`. 0 — off.
    pub x2: u16,
    /// TK-953 (`x2m`): 0 — lot 2 only at the row (no row → no lot 2; the `e2` limit is not placed); 1 — the row replaces the `e2` limit, no row → the limit as before (look-ahead:
    /// whether a row comes is known later); 2 — the first of the `e2` limit and the row (causal); 3 — add-on: lots 1, 2 as before + an extra lot of `x2f` % of lot 1 at the row.
    pub x2m: u8,
    /// TK-953 (`x2f`): the add-on lot size, % of lot 1 (1…200); only `x2m = 3`.
    pub x2f: i64,
    /// TK-953 (`x2q`): the fill of the external order — 0: the first entry-side print at or after the arrival within 1 s, else the last entry-side print within 1 s before
    /// (fixes the stale last-print fill of TK-951); 1 — the TK-951 `xe` rule (the worse of the last entry-side print and the last print within 1 s before the arrival).
    pub x2q: u8,
    /// TK-893 (`l2s`, owner 02.12 / TK-888 screen): the lot-2-only tighter stop — from the fill of lot 2 BOTH lots of the position stand at `l2s` (thousandths of a percent) from their own entry
    /// price instead of `s` (never looser than the earlier stops); before lot 2 fills lot 1 stands as before. 0 — off.
    pub l2s_pm: i64,
    /// TK-985 (`s1`, owner 10.12 «покрутить там стопы на снижение»): lot 1's hard stop while lot 2 is pending — `s1` (thousandths of a percent) from lot 1's entry
    /// instead of `s` until lot 2 fills (the whole life if it never fills); from the lot-2 fill both lots stand at `s` from their own entry (lot 1's stop moves back out).
    /// A lot 1 stopped at `s1` cancels lot 2 as any lot-1 exit. 0 — off.
    pub s1_pm: i64,
    /// TK-813 (`ps`): the idea-cancel stop of the first lot `pl` — `pl = 1` the line at the entry, `pl = 2, 3` the top of the consolidation chain, plus `ps` more thousandths of a percent
    /// of the level price; «the tightest» together with `s`, `zs`, `cw`, `sl` (the stop `s` is the cap). The second lot — the previous stop. 0 — off.
    pub ps_pm: i64,
    /// TK-813 (`jq`): the share of the second lot `w2` on line signals `pl = 1` (the first lot is the remainder), %; 0 — `w2` (off).
    pub jq_pct: i64,
    /// TK-677 (`e2t`): the second entry N ticks before the level (`p ≥ L − N·tick`, tick — `tick_at` at the entry of lot 1); 0 — off. Instead of `e2`, requires `ew > 0`.
    pub e2t: i64,
    /// TK-815 (`e2x`, owner 01.12 «провести исследование на вытягивание рр»): the second lot — a stop order beyond the level instead of the limit order `e2`: enters at market by the tape
    /// when the price went beyond the level by `e2x` bps of the level price (`p ≥ L + X`, frame); if it did not reach `X` — there is no lot 2 (the limit order `e2` caught false touches). The size — `w2`. 0 — off.
    pub e2x_bp: i64,
    /// TK-827 (`rnt`, В-242 «movement to round numbers»): a target at a round number — a take near which a round number (grid gd2, two significant digits) lies within 0.3 % along the trade — is moved
    /// to `R·(1 ± rnt)` in front of it (thousandths of a percent: 100 = 0.10 %); computed once at the entry and after the `tj` recomputation; the `tn` take is not touched. 0 — off.
    pub rnt_pm: i64,
    /// TK-827 (`rns`): the trail anchor behind a passed round number — the trade passed the round `R` toward profit by ≥ 0.05 % → the stop of the lot «the tightest» with `R·(1 ∓ rns)` (thousandths of a percent), only if
    /// the anchor is in the plus (beyond the entry price); the exit kind `rn`. 0 — off.
    pub rns_pm: i64,
    /// TK-827 (`lvs`): the same for levels — `nxt` and the live levels of the same frame beyond the entry level (up to the 8 nearest, `LevelCtx::lv`); the exit kind `lv`. 0 — off.
    pub lvs_pm: i64,
    /// TK-865 (`fp`, owner 05.12 «нижнюю часть трейла сильно ниже подвинуть»): the far part of every lot — `fp` % of the lot's money is a separate lot with its own exit (`fz`, `fza`, `fzr`, `fzf`, `fzt`); the rest
    /// (`100 − fp` %) keeps the ladder with the absolute take sizes unchanged (`q·100/(100 − fp)`, requires `(q·100) % (100 − fp) == 0` and `≤ 100`). 0 — off (the earlier exit, byte for byte).
    pub fp_pct: i64,
    /// TK-865 (`fz`): the far take of the far part — NATR ×1000 below the entry (a limit order, filled by a trade strictly through); 0 — none (the far part leaves by its rules or the stop).
    pub fz_m: i64,
    /// TK-865 (`fza`): the trail of the far part — the arming distance `a`, NATR ×1000: 0 — as the lot (`a`), −1 — no trail.
    pub fza_m: i64,
    /// TK-865 (`fzr`): the pullback `rr` of the far part's trail, NATR ×1000: 0 — as the lot (`rr`).
    pub fzr_m: i64,
    /// TK-865 (`fzf`): the return depth of the far part, thousandths of a percent above the level: 0 — as the lot (`rf`), −1 — no return exit.
    pub fzf_pm: i64,
    /// TK-865 (`fzt`): the far part leaves by time — T minutes after the entry (a market exit, kind `tx`); 0 — off.
    pub fzt_min: i64,
    /// TK-918 (`fzs`): the hard stop of the far part, thousandths of a percent of its entry price (as `s`; the other stops of the lot still tighten it); 0 — as the lot (`s`).
    pub fzs_pm: i64,
    /// TK-929 (`fpl`): which lots get the far split — 0 every lot; 2 — only lot 2 (lot 1, line and ladder lots run as the base lot).
    pub fpl: i64,
    /// TK-929 (`fzb`): once the far part's best price is `fzb` NATR ×1000 (take unit) beyond its entry, its hard stop moves to `fzbl` NATR ×1000 beyond the entry (0 — the entry); 0 — off.
    pub fzb_m: i64,
    pub fzbl_m: i64,
    /// TK-929 (`fzy`): the far part exits at the market when the alt index (`P42_ALT`) bounces `fzy` thousandths of a percent from its low since the entry; 0 — off.
    pub fzy_pm: i64,
    /// TK-929 (`fzm`): the far split only when the alt market's median 24 h return before the entry (`P42_ALT`) ≤ `fzm` thousandths of a percent (< 0); else the base lot; 0 — off.
    pub fzm_pm: i64,
    /// TK-918: the denominator of `q_pct` (internal, not a key): the take ladder takes `q_pct / q_den` of the lot. 100 — as before; the main part of a far split (`fp`) gets
    /// `q_den = 100 − fp`, so the absolute take sizes stay equal for any `fp ≤ 100 − q` (TK-865 required `q·100/(100 − fp)` to be whole).
    pub q_den: i64,
    /// TK-870 (`rm`, H1): the return exit `rt` as a maker order — when the return rule triggers, a reduce-only limit at the return threshold (the level after a take, the level + `rf` before it, rounded to the
    /// tick towards the safe side) is placed instead of the market exit; it is filled by a trade strictly through it by `rm` ticks (price-time queue is not modelled), at the limit price, maker fee, no slippage;
    /// when the price is already strictly through it by the arrival of the order (the last trade before `lat_exit_ms` has passed) the order is marketable — the market exit as without `rm` (as the limit trail `tl = 2`).
    /// 0 — off (the market exit, byte for byte).
    pub rm: u8,
    /// TK-870 (`rx`): the give-up distance of the maker return exit, thousandths of a percent of the level price beyond the threshold: the price trades that far against the position without a fill — the order is
    /// cancelled and the position leaves at the market (as without `rm`). Requires `rm > 0`.
    pub rx_pm: i64,
    /// TK-677 (`s2`): 1 — a common stop of the position: the hard stop of lot 2 stands at the stop price of lot 1; 0 — each lot has its own stop from its own entry price.
    pub s2: bool,
    /// TK-688 (`e1t`): the whole stake by one limit order N ticks before the level (limit `L − N·tick`, В-178 «исключительно до уровня, никогда не после»);
    /// 0 — off. Maker, like `mk`; requires `ew > 0`, incompatible with `mk`, `ek`, `xb`, `e2`, `e2t`, `pw`. `e1_decision` understands the sign (< 0 — beyond the level), the key rejects it.
    pub e1t: i64,
    /// TK-697 (`tn`, bank № 9 «take at the next level»; only `breakout tick`): the share of the position, %, closed by the FIRST take placed at the next level
    /// (0 — off, default; 1…100, sweep 25 / 50 / 100). The definition (checked by the critic, change only together with the card `kb/task/TK-697.md`):
    /// - the next level — the level of the same coin nearest in price STRICTLY beyond the one being broken along the trade (higher — long, lower — short) from the SAME set of levels
    ///   that gave the signal (the same `lx`, the same `tf`: the set `build_levels_far(sym, &lv, сторона)`), and only from the levels known at the signal minute `t` and alive at it
    ///   (`Level::born ≤ t < Level::end`, price — the version `segs` of minute `t`). Phase 1 computes it once per signal (`TSig::nxt`); the entry is not earlier than the signal, so
    ///   a level born after the signal is not seen (there is no look-ahead);
    /// - the take price = the next level − `tno`·NATR (long; short mirrored), integer prices 1e-8, like the ladder takes (`tps`);
    /// - the take replaces step 1 of the ladder: lot = `tn` % of the position. The remaining (100 − `tn`) % — the position on which the ladder works as usual: steps 2…n with a price strictly
    ///   above the take `tn` (the steps below it and step 1 are removed), `q` % of the remainder goes into takes, the weights of the steps (`tpk`) are normalised anew over the remaining steps, the remainder
    ///   is divided across the steps with the remainder of the integer division on the last one; whatever did not go into takes is an ordinary exit (stop, breakeven, trail, exits from the level). `tn = 100` —
    ///   the whole position is closed by this take; with `q = 0` the ladder steps carry no lots, as without `tn`;
    /// - the fallback to the ordinary ladder (the key does not act on this trade): there is no next level; the take ≤ the entry price of the lot (not on that side, zero distance after the offset);
    ///   the take is farther than the outer ladder step (`t_high`: the distance of the take from the entry is greater than the distance of the outer step; the ladder is always in the config — `validate` requires
    ///   `n_tp ≥ 2`, `t_low < t_high`).
    pub tn_pct: i64,
    /// TK-697 (`tno`): the offset of the `tn` take from the next level inward, NATR ×1000 (0 — exactly at the level, default; sweep 0 / 0.1 / 0.25); meaningful only with `tn > 0`.
    pub tno_m: i64,
    /// TK-772 (`rk`, owner 29.11 «если уже взяли тейки любые то возврат считается к уровню пробоя»): after any take of the position is executed, the return threshold `rt` is the level itself
    /// (distance 0: the price returned beyond the level), not the level minus `rf`; before the first take — as before. The duration `rs` does not change. Requires `rf > 0`. Only `breakout tick`.
    pub rt_k: bool,
    /// TK-787 (`rp`, owner 30.11 «пробитие же было. значит работает возврат к уровню»): 1 — a trade beyond the level between the signal and the fill of the entry (by the tape, time ≥ the signal and ≤ the fill moment) counts as a touch:
    /// at the fill `touched_ms` — the time of this trade, further `rt`, `tt`, `tu`, `nx` as after a touch; 0 — a touch only by trades after the fill (before TK-800). TK-800 (B2, «a lot that entered at the touch or after arms `rt`»): by default 1;
    /// for lot 2 the tape is read from the signal to its fill. Only `breakout tick`.
    pub rt_p: bool,
    /// TK-800 (`rd`, D1; the owner did not decide — default 0): with `rk` the return threshold `rt` is the level itself after any take of the **position** (of any of its lots),
    /// not only of its own lot; the time of the first take of the other lot comes in `LevelCtx::tk_ext`. 0 — per lot (as before). Only `breakout tick`; in the fingerprint (`fingerprint.rs`) — only `true`.
    pub rt_d1: bool,
    /// TK-800 (`xs`, the execution-side rule): 1 (default) — a market exit (stop, breakeven, trail, `rt`, `tt`, `tu`, `nx`) is executed only by a trade of the side
    /// of the exit: for a short the exit is a buy order, executed by the first trade of the buyer-aggressor (`is_buyer_maker = false`, the ask price) not earlier than the arrival of the order; for a long — of the seller.
    /// 0 — the first trade of either side (before TK-800). Limit takes and the limit trail (`tl`) do not change. In the fingerprint — only `false`.
    pub x_side: bool,
    /// TK-834 (`xc`, В-247; PS-1132): the trigger by the side opposite to the exit order — a bit mask of kinds: 1 — return to level (`rt`), 2 — trail (and the anchors `rn`, `lv`),
    /// 4 — stop (hard, NATR, breakeven). For a marked kind the condition is checked only on trades of the opposite side (short: seller-aggressor, `bm = true`, the bid price);
    /// trades of the exit side do not trigger it and neither start nor reset the hold `rs`. The trail maximum, the level touch, the takes — over all trades. 0 — as before. Only `breakout tick`.
    pub xc: i64,
    /// TK-834 (`xp`): the price of a market exit at the moment the order arrives `срабатывание + latx`: 0 — the first trade of the exit side with time ≥ the arrival (as before); 1 — the last trade of the side
    /// of the exit with time ≤ the arrival; 2 — the worse for us of it and the last trade of the opposite side with time ≤ the arrival. The exit time with 1, 2 is the arrival. The limit trail (`tl > 0`) does not change.
    pub xp: i64,
    /// TK-800 (`ez`, the top of the zone): the substitute price of the entry of lot 1 of a zone signal (`lx = 0`) is farther than the upper edge of the zone (`TSig::zone`, the distance from the level is greater than the width
    /// of the signal's zone): 0 — no check (before TK-800); 1 — a rejection `zone`; 2 (default; > 2 — as 2) — the substitute is stale, entry by the first trade of the entry side not earlier than the arrival
    /// of the order (no cap by time; `ew` — only the age of the substitute backward), if it is in the zone, otherwise a rejection (`tick::zone_top`). The paths `mk`/`ek`/`xb`/`e1t`, lot 2 — no check.
    /// In the fingerprint — only with `ez ≠ 2`.
    pub ez: u8,
    /// TK-743 (`--keep-orders`, not a key of the variant line): keep the order log of the trade (`TickOut::ord`); does not affect the run and `trades.csv`. Not part of the fingerprint (meta.json as before).
    pub keep_orders: bool,
    /// TK-776 V1 (`ue`, arch-776v3 §4.4): the exit unit — the `vol` source of the number «exit NATR» at the entry (ladder, trail, stops in units, `xb` …, `exit_natr`);
    /// `None` — NATR `natr_exit_p` (as before). Only `breakout tick`.
    pub ue: Option<ColSpec>,
    /// TK-776 V2 (`tr`, arch-776v3 §4.5): the trail is on (default); `false` — the trail is never armed (the «Trail» block is removed from the graph).
    /// In the fingerprint — only `false`. Only `breakout tick`.
    pub tr: bool,
    /// TK-776 V3: the source of `vs` / `vz` not from the codes 1…8 (then the code = `VOL_COL`); `None` — the code.
    pub vsc: Option<ColSpec>,
    pub vzc: Option<ColSpec>,
    /// TK-776 V3 (arch-776v3 §4.4, keys `UNIT_KEYS`): the unit of each exit mechanic (indices `U_*`); `None` — the exit unit `ue` / NATR `natr_exit_p`.
    pub um: [Option<ColSpec>; N_UNITS],
    /// TK-799 (`tw`): the adaptive trail mode (arming — as before: `a` NATR or the first take with `trp`; the trail only tightens, a «ratchet»):
    /// 0 — the previous (`макс − rr·NATR`); 1 — giving back a share of the move: `макс − max(rr·NATR, tg·(макс − вход))`; 2 — by structure: at arming `макс − rr·NATR`
    /// (once, does not follow the maximum), then — behind each pivot confirmed after arming of bars of `tbm` min (the strength of `tk` bars on each side)
    /// plus `tsx`·NATR; 3 — the «chandelier» from
    /// the live ATR: `макс − rr·ATR`, ATR — the Wilder average of the true ranges of bars of `tbm` min over `tan` bars by trades after the entry, the start — the NATR
    /// of the entry; 4 — a step by takes: `макс − rr·NATR·(1 + tsd·j)`, `j` — the number of executed takes of the lot. Bars — from trades after the entry, closed only (no
    /// look-ahead). Only `breakout tick`; in the fingerprint — only with `tw ≠ 0`.
    pub tw: u8,
    /// TK-799 (`tg`): the share of the move given back, ×1000 (mode 1).
    pub tg_m: i64,
    /// TK-799 (`tbm`): the bar length, min (modes 2, 3; 0 — 1 min).
    pub tbm: i64,
    /// TK-799 (`tk`): the pivot strength — bars on each side, 1…10 (mode 2).
    pub tk: i64,
    /// TK-799 (`tsx`): the trail offset beyond the pivot, NATR ×1000 (mode 2).
    pub tsx_m: i64,
    /// TK-799 (`tan`): the ATR period, bars (mode 3; 0 — 30).
    pub tan: i64,
    /// TK-799 (`tsd`): the distance step per take, ×1000 (mode 4; < 0 — narrowing, not less than 0.1·rr).
    pub tsd_m: i64,
    /// TK-789 (`lt`, stop protection; P-42 §13.88): before the level is touched the price is continuously on the loss side of the entry of the lot (short: every trade strictly above the entry)
    /// for T min → exit (kind `lt`, market); a trade at the entry or better resets the countdown; after the touch it does not act. 0 — off. Only `breakout tick`.
    pub lt_min: i64,
    /// TK-789 (`av`, `aw`): before the level is touched the price moved against from its best value over the last `aw` s (since the entry) by `av` bps of the entry price → exit
    /// (kind `av`, market; the speed of the move against). `av = 0` — off; `aw` by default 60 s. Only `breakout tick`.
    pub av_bps: i64,
    pub aw_s: i64,
    /// TK-789 (`ax`, «thesis cancelled»): before the level is touched the price moved against from the entry of the lot by `ax` % (thousandths of a %; short: a trade above the entry by X %) → exit
    /// (kind `ax`, market); after the touch it does not act. 0 — off. Only `breakout tick`.
    pub ax_pm: i64,
    /// TK-789 (`sx`, `sxk`, `sxw`; the situational stop TK-786): at the entry the price is farther than `sx` % from the 24 h extremum of the closed minutes before the signal one against the direction
    /// of the trade (short: above the 24 h minimum; long: below the maximum) and in the first `sxw` min after the entry the close of a 1-s bar by trades is farther than `sxk`·NATR of the exit from the entry
    /// against the position → exit at the first trade of the next second (kind `sx`, market); a touch of the level does not cancel. `sx = 0` — off (thousandths of a %);
    /// `sxk` ×1000 (by default 3 NATR), `sxw` min (by default 10). Only `breakout tick`.
    pub sx_pm: i64,
    pub sxk_m: i64,
    pub sxw_min: i64,
    /// TK-999 (`sk`, `skf`; owner 11.12 «капитулировать быстро при локальной отмене сценария»): the stuck-position exit on a busy coin. With `ke` the UTC second of the position's
    /// first fill and `N = sk` seconds, at the first trade at or after `(ke + N + 1)·1000` ms the position exits at market (kind `sb`) iff the level was never touched, every 1-s close of the bars
    /// `ke + 1 … ke + N` is NOT 10 bps or more in our favour, the close of bar `ke + N` is not under the entry price, and (`skf = 1`) the coin is busy: the taker-flow notional of those `N` bars
    /// (the aggressor on the trade's side — sellers for a short) is at least the median of the rolling `N`-s sums over the 30 min before the fill second (that second excluded; `X > 0`; fewer than
    /// one window — not busy). `skf = 0` — the state alone (the twin). The reference is the position's first lot (lots 2, 3 follow it). `sk` seconds, 0 — off, else 10…600; `skf` default 1.
    /// Only `breakout tick`.
    pub sk: i64,
    pub skf: u8,
}

/// TK-776 V3: the exit mechanics with their own unit — ladder (+ `tj`), trail, stop in units, stop beyond the zone (+ breakeven `bm = 3`), stop from the level,
/// stop beyond the sideways range, take at the next level, «moved against», entry beyond the level `xb`.
pub const N_UNITS: usize = 9;
pub const U_TP: usize = 0;
pub const U_TR: usize = 1;
pub const U_SN: usize = 2;
pub const U_LS: usize = 3;
pub const U_SL: usize = 4;
pub const U_CW: usize = 5;
pub const U_TNO: usize = 6;
pub const U_NX: usize = 7;
pub const U_XB: usize = 8;
pub const UNIT_KEYS: [&str; N_UNITS] = [
    "utp", "utr", "usn", "uls", "usl", "ucw", "utno", "unx", "uxb",
];

/// §13.21: the filter of candidates by a feature (`fa=<имя> fo=lo|hi fv=<число>`): a candidate is dropped BEFORE the portfolio if the value of the feature
/// is less than `fv` (`fo=lo`) or greater than `fv` (`fo=hi`); no row in the table or the value is empty/NaN — the candidate passes. The table — `--ftab`.
/// Only `breakout tick`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FilterCfg {
    /// The name of the column of the features table; empty — no filter.
    pub name: String,
    /// `fo`: `Some(false)` — `lo` (drop the values below `fv`), `Some(true)` — `hi` (above `fv`).
    pub hi: Option<bool>,
    pub v: Option<f64>,
    /// TK-870 (`fu`, H4): a dropped candidate that would have been traded (passes the portfolio checks and has an entry) uses up its level exactly as a traded one does (the level
    /// stays dead for the later candidates of the same level); `false` (default) — a dropped candidate leaves the level alive (the earlier behaviour).
    pub fu: bool,
}

impl FilterCfg {
    pub fn on(&self) -> bool {
        !self.name.is_empty()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PortCfg {
    pub cool_min: usize,
    pub m_stops: usize,
    pub mm_min: usize,
    pub s_glob: usize,
    pub w_min: usize,
    pub ww_min: usize,
    pub p: usize,
    /// §13.5: 0 — one trade per level (any exit uses up the level); 1 — re-entry after takes/breakeven/
    /// trail, the level is used up only by the hard stop; 2 — exits do not use up the level at all (a false and a true breakout —
    /// as before). Only `breakout tick`.
    pub reentry: u8,
    /// TK-773 (`zn`): re-entries on a level after the hard stop (0 — off, maximum 1; requires `reentry = 0`). Only `breakout tick`.
    pub zn: u8,
    /// TK-999 (`sre`): re-entry after a stuck-position exit (`sk`, kind `sb`): 0 none; 1 — ONE re-entry within 60 min of the exit (the way — `srm`), the second trade runs without the rule;
    /// 2 — the same, the second trade has the rule once more; never a third entry. Requires `sk > 0`, `reentry = 0`, `zn = 0`. Only `breakout tick`.
    pub sre: u8,
    /// TK-999 (`srm`, with `sre > 0`): the way of the re-entry. 0 (default) — AT THE ENTRY LINE AT ONCE: the first trade after the exit that comes back into the signal's entry zone from outside it
    /// (a fresh approach: the price was beyond the zone line `E` after the exit, then a trade at or inside `E`, the level not reached) is a signal of the same level; no cooldown `c`; entered as any
    /// signal (the tape entry), the portfolio checks except «level spent» and the cooldown apply. 1 — the level is released for the engine's own later zone signals (the first trade of a later minute in
    /// the zone) and the cooldown `c` applies (the description variant). With `srm = 0` no collection window (`pw = 0`).
    pub srm: u8,
    /// §13.21 (`busy`): `true` (default) — a coin with an open position rejects new signals (the «busy» rejection); `false` — a second signal
    /// of another level of the same coin enters with the position open (the signal mode: one trade per level, the portfolio limits — `p`, `c`, `m`, `s_glob`,
    /// `ww` — are switched off by their own values). Only `breakout tick`.
    pub busy: bool,
    /// TK-679 (`pr`): which of the candidates takes the place when not all can be taken: 0 — as before (the distance to the level, the coin in alphabetical order);
    /// 1 — the higher NATR(30) of the closed minute `t−1`; 2 — the higher turnover over 15 closed minutes; 3 — over 60. A tie — the previous order. Only `breakout tick`.
    pub pr: u8,
    /// TK-679 (`pw`): the candidate collection window, ms. 0 — the rule `pr` acts only among signals with the same time (ms). `> 0` — a candidate
    /// that would take the last free place opens the window `[t0, t0 + pw]`; the candidates of the window that passed the checks are collected, at `T = t0 + pw`
    /// they are ranked by `pr` and enter by the tape at `T + lat` (a candidate whose trade in `(сигнал, T]` reached the level is dropped). With two or more
    /// free places the entry is immediate, as before. Requires `ew > 0`, incompatible with `mk`, `ek`, `xb`. Only `breakout tick`.
    pub pw_ms: i64,
    /// TK-776 V3 (`upr`, slot «Места и очередь · prio»): the source of the priority `pr = 1`; `None` — NATR30 (as before). Requires `pr = 1`.
    pub upr: Option<ColSpec>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Params {
    pub sig: SigCfg,
    pub exit: ExitCfg,
    pub port: PortCfg,
    /// §13.21: the filter of candidates by a feature (`fa/fo/fv`); off by default.
    pub filt: FilterCfg,
    /// §13.28 (`mk`): entry by a limit order — 0 off (the taker path), 1 — mk1, 2 — mk2 (a retest at the level); requires `ew > 0`. Only `breakout tick`.
    pub mk: u8,
    /// TK-660 (`ek`): entry on the confirmation E(k) — k, bps (0 — off, entry at the signal); requires `ew > 0`, incompatible with `mk`. Only `breakout tick`.
    pub ek: i64,
    /// TK-669 (`xb`): entry beyond the level — X ×1000 NATR (0 — off): a conditional order on the breakout `p ≥ L + L·NATR·X`, lifetime 60 min, the whole stake by one entry;
    /// requires `ew > 0`, `e2 = 0`, incompatible with `mk`, `ek`. Only `breakout tick`.
    pub xb: i64,
}

impl Params {
    fn set_unit(&mut self, i: usize, key: &str, val: &str) -> Result<()> {
        self.exit.um[i] = Some(parse_col(val).with_context(|| format!("{key}={val}"))?);
        Ok(())
    }

    /// TK-776: all `vol` sources of the variant (`ug`, `ue`, `u*`, `ev`/`vs`/`vz` outside the codes, `uvx`, `upr`, `ulsl`) — for `ColTable`.
    pub fn col_specs(&self) -> impl Iterator<Item = ColSpec> + '_ {
        [
            self.sig.ug,
            self.exit.ue,
            self.sig.evc,
            self.exit.vsc,
            self.exit.vzc,
            self.sig.uvx,
            self.port.upr,
            self.sig.lv.ulsl,
        ]
        .into_iter()
        .chain(self.exit.um)
        .flatten()
    }

    /// TK-776 V3: V3 sources are set (`u*`, `uvx`, `upr`, `ulsl`, `ev`/`vs`/`vz` as text) — only `breakout tick` computes them.
    pub fn has_v3_units(&self) -> bool {
        self.col_specs().count()
            > usize::from(self.sig.ug.is_some()) + usize::from(self.exit.ue.is_some())
    }
}

pub(crate) fn pm(x: f64) -> i64 {
    (x * 1000.0).round() as i64
}

/// TK-804 (audit D6): `nr` — a share (the threshold R: r ≤ R, `nr=0.7`), stored ×1000 like the other `_m`. A transitional rule: a value ≥ 10 —
/// the previous notation ×1000 (`nr=700` = 0.7; the rows of the TK-756 cells), an integer only; shares ≥ 10 make no sense (r is the ratio of NATR to the base).
fn nr_value(key: &str, val: &str, f: f64) -> Result<i64> {
    if f < 0.0 {
        bail!("{key}={val}: доля ≥ 0");
    }
    if f >= 10.0 {
        if f.fract() != 0.0 {
            bail!("{key}={val}: прежняя запись ×1000 — только целое (доля — меньше 10, например nr=0.7)");
        }
        return Ok(f as i64);
    }
    Ok(pm(f))
}

/// TK-776 V1 (§4.1): the text of the `vol` source → `ColSpec`: `natr<p>` (p 5/15/30/60), `rv<p>` (5/15/30/60), `atrw<p>` (2…1440), `bbw<n>k<k>` (n 2…1440, k > 0, ×1000 like `pm`),
/// `rng<n>` (1…1440).
pub fn parse_col(s: &str) -> Result<ColSpec> {
    let num = |t: &str| -> Result<u16> {
        if t.is_empty() || !t.bytes().all(|b| b.is_ascii_digit()) {
            bail!("источник {s}: ожидалось целое окно, есть «{t}»");
        }
        t.parse::<u16>().with_context(|| format!("источник {s}"))
    };
    let within = |v: u16, lo: u16, hi: u16| -> Result<u16> {
        if !(lo..=hi).contains(&v) {
            bail!("источник {s}: окно {v} вне {lo}…{hi}");
        }
        Ok(v)
    };
    let natr_p = |v: u16| -> Result<u16> {
        if !VOL_PERIODS.contains(&usize::from(v)) {
            bail!("источник {s}: период из {VOL_PERIODS:?}");
        }
        Ok(v)
    };
    Ok(if let Some(t) = s.strip_prefix("natr") {
        ColSpec::Natr(natr_p(num(t)?)?)
    } else if let Some(t) = s.strip_prefix("rv") {
        ColSpec::Rv(natr_p(num(t)?)?)
    } else if let Some(t) = s.strip_prefix("atrw") {
        ColSpec::AtrW(within(num(t)?, 2, 1440)?)
    } else if let Some(t) = s.strip_prefix("bbw") {
        let Some((n, k)) = t.split_once('k') else {
            bail!("источник {s}: ожидалось bbw<n>k<k>, например bbw20k2");
        };
        let n = within(num(n)?, 2, 1440)?;
        let kf: f64 = k.parse().with_context(|| format!("источник {s}: k"))?;
        let k_m = pm(kf);
        if !(kf.is_finite() && k_m > 0 && k_m <= 1_000_000) {
            bail!("источник {s}: k > 0 (до 1000)");
        }
        ColSpec::BbW { n, k_m: k_m as u32 }
    } else if let Some(t) = s.strip_prefix("rng") {
        ColSpec::Range(within(num(t)?, 1, 1440)?)
    } else {
        bail!("неизвестный источник «{s}» (natr<p>, rv<p>, atrw<p>, bbw<n>k<k>, rng<n>)");
    })
}

impl SigCfg {
    /// The rule §13.14 «fresh level» is on (at least one of the branches (а), (б)) or the owner freshness TK-747 (`fw`).
    pub fn fresh_on(&self) -> bool {
        self.fr_h_min > 0 || self.fr_share > 0 || self.fw_min > 0
    }

    /// TK-681 (`ev`): the entry zone at a minute with volatility `v` (a share of the price ×1e8, −1 — no value) — a share of the price ×1e8, already with `min(·, track)`;
    /// `None` — no zone (no value of `V`). With `ev = 0` — the previous `min(e, track)`.
    pub fn zone_e8(&self, v: i64) -> Option<i64> {
        let track = self.track_pm * 1000;
        if self.ev == 0 {
            return Some((self.e_pm * 1000).min(track));
        }
        if v < 0 {
            return None;
        }
        let e = (i128::from(v) * i128::from(self.ea_m) / 1000)
            .max(i128::from(self.el_pm) * 1000)
            .min(i128::from(self.eh_pm) * 1000) as i64;
        Some(e.min(track))
    }
}

impl ExitCfg {
    /// Entry by the tape §13.16 is on (`ew > 0`).
    pub fn tape_entry(&self) -> bool {
        self.ent_w_ms > 0
    }

    /// The options §13.19 that depend on the level price (`ls`, `tt`, `rf`, `bm = 3`) are on — `lp` and `P_far` are needed.
    pub fn level_opts(&self) -> bool {
        self.ls_m > 0
            || self.tx_min > 0
            || self.rt_f_pm > 0
            || self.be_mode == 3
            || self.stop_redesign_opts()
            || self.tu_min != 0
            || self.guard_opts()
    }

    /// TK-789: the stop protections (`lt`, `av`, `ax`, `sx`) and TK-999 (`sk`) are on — the level context is needed (touch, 24 h extremum).
    pub fn guard_opts(&self) -> bool {
        self.lt_min != 0 || self.av_bps != 0 || self.ax_pm != 0 || self.sx_pm != 0 || self.sk != 0
    }

    /// TK-1038 (`rre`): the exit config of the retest lot — one lot, the return exit OFF (`rf`, `rs`, `rk`, `rm`, `rw`), no approach rules (`tu`, `nx`, `sk`), no add-on lots, the stop `rrz` / `rrn` instead of `zs` / `sl`;
    /// the rest (ladder, trail, `s`, breakeven, latency, fees) is the base cell's.
    pub fn rre_lot(&self) -> ExitCfg {
        ExitCfg {
            rt_f_pm: 0,
            rt_s: 0,
            rt_k: false,
            rt_d1: false,
            rm: 0,
            rw_min: 0,
            rre: 0,
            tu_min: 0,
            nx_m: 0,
            sk: 0,
            e2_pm: 0,
            e2t: 0,
            x2: 0,
            xx: 0,
            xk: 0,
            x2c: 0,
            xbe: 0,
            xbm: 0,
            zs_pm: self.rre_z_pm,
            sl_m: self.rre_n_m,
            ..self.clone()
        }
    }

    /// The options §13.31 (`nx`, `sl`, `cw`, `cl`, `ch`, `cm`) are on — `breakout tick` only.
    pub fn stop_redesign_opts(&self) -> bool {
        self.nx_m != 0
            || self.sl_m != 0
            || self.zs_pm != 0
            || self.cs_w != 0
            || self.cs_lo_m != 0
            || self.cs_hi_m != 0
            || self.cs_m_m != 0
            || self.sm_pm != 0
    }

    /// TK-827: the targets and anchors by round numbers and levels (`rnt`, `rns`, `lvs`) are on (`breakout tick` only).
    pub fn pos_tools_opts(&self) -> bool {
        self.rnt_pm != 0 || self.rns_pm != 0 || self.lvs_pm != 0
    }

    /// TK-865: the far part of the lot (`fp`, `fz`, `fza`, `fzr`, `fzf`, `fzt`) is on (`breakout tick` only).
    pub fn far_opts(&self) -> bool {
        self.fp_pct != 0
            || self.fz_m != 0
            || self.fza_m != 0
            || self.fzr_m != 0
            || self.fzf_pm != 0
            || self.fzt_min != 0
            || self.fzs_pm != 0
            || self.fpl != 0
            || self.fzb_m != 0
            || self.fzbl_m != 0
            || self.fzy_pm != 0
            || self.fzm_pm != 0
    }

    /// Any option §13.19 is on (`breakout tick` only).
    pub fn lvl_exit_opts(&self) -> bool {
        self.far_opts()
            || self.level_opts()
            || self.be_mode != 0
            || self.split()
            || self.pos_tools_opts()
            || self.xc != 0
            || self.xp != 0
    }

    /// A position of two lots: the second entry is on (`e2` or `e2t`).
    pub fn split(&self) -> bool {
        self.e2_pm > 0 || self.e2t > 0
    }

    /// The sizes of lots 1 and 2 (micro-USD) at the stake `notional`: without the second entry — the whole stake is in lot 1.
    pub fn lots(&self, notional: i64) -> (i64, i64) {
        if !self.split() {
            return (notional, 0);
        }
        let b = notional * self.w2_pct / 100;
        (notional - b, b)
    }

    /// TK-813 (`jq`): the lots of a signal — for a signal with the line threshold of the first lot (`pl = 1`, `lx ≠ 0`) the second lot is `jq` % of the stake, otherwise `lots` (`w2`).
    pub fn lots_sig(&self, notional: i64, lx: bool) -> (i64, i64) {
        if self.jq_pct > 0 && self.pl == 1 && lx && self.split() {
            let b = notional * self.jq_pct / 100;
            return (notional - b, b);
        }
        self.lots(notional)
    }

    /// The options §13.21 (NATR stop `sn/sg/sb/sr/sd`, take step `tj`) are on — `breakout tick` only.
    pub fn natr_stop_opts(&self) -> bool {
        self.sn_m != 0
            || self.sg != 0
            || self.sb_m != 0
            || self.sr_m != 0
            || self.sd_m != 0
            || self.tj_m != 0
    }

    /// The options §13.12 not at the defaults (a take ladder with a skew or NATR from another minute bar) — only `breakout tick`.
    pub fn take_grid_opts(&self) -> bool {
        self.tp_gamma_m != 1000 || self.tp_kappa_m != 0 || self.natr_src != 0
    }
}

impl Params {
    /// The base of the showcase (§5.2).
    pub fn base() -> Params {
        Params {
            sig: SigCfg {
                lv: LevelCfg {
                    tf_min: 60,
                    k: 2,
                    d_pm: pm(0.5),
                    n: 2,
                    tau_pm: pm(0.2),
                    l_days: 7,
                    pk: false,
                    lx: 0,
                    lw: 0,
                    lk: 0,
                    ld: 0,
                    lsl_m: 0,
                    lm: 0,
                    lz: false,
                    pp: false,
                    li: false,
                    lr: false,
                    bt: false,
                    kd: 0,
                    ulsl: None,
                },
                natr_p: 30,
                natr_min_pm: pm(0.4),
                t1h_u: 500_000 * 100_000,
                t24_u: 0,
                nc24: 0,
                track_pm: pm(2.0),
                e_pm: pm(0.3),
                color: true,
                f_pm: pm(0.1),
                r_min: 15,
                ban: true,
                ap: 0,
                pb: false,
                fr_h_min: 0,
                fr_k: 120,
                fr_share: 0,
                fr_b_pm: pm(0.5),
                fg_m: 0,
                sw: 0,
                swr: 60,
                swd_m: 2000,
                swt: 0,
                swf: 0,
                swc: 0,
                swb: 0,
                nf: 0,
                ev: 0,
                ea_m: 0,
                el_pm: 50,
                eh_pm: 1000,
                vx_pm: 0,
                hr_min: 0,
                hw_min: 0,
                fw_min: 0,
                ft: 1,
                fc: 1,
                fx_min: 0,
                nq: 0,
                nr_m: 0,
                nb: 1440,
                fq_min: 0,
                fq_b_pm: 0,
                ra_pm: 0,
                ra_w: 0,
                jw_pct: 0,
                jk: 2,
                jg_min: 15,
                ja_min: 120,
                jx_pm: 1000,
                jd_pm: 1000,
                jt: 1,
                jv_pct: 0,
                jn_min: 0,
                pl: 0,
                pn_min: 15,
                ph_pm: 1000,
                pf_pct: 50,
                pv_pm: 50,
                pz: 1,
                pe2_pm: 0,
                kc: 0,
                kl_pm: 200,
                kh_pm: 600,
                kk: 5,
                kt_pm: 100,
                kw_min: 120,
                ov_m: 0,
                ow_min: 60,
                ob_min: 30,
                om_pm: 1000,
                wm: 1,
                ug: None,
                evc: None,
                uvx: None,
            },
            exit: ExitCfg {
                natr_p: 30,
                n_tp: 8,
                t_low_m: 1000,
                t_high_m: 5000,
                q_pct: 50,
                be: true,
                a_m: 2000,
                r_m: 2000,
                s_pm: pm(5.0),
                slip_bps: 1,
                best_order: false,
                lat_ms: 0,
                lat_exit_ms: 0,
                tp_gamma_m: 1000,
                tp_kappa_m: 0,
                natr_src: 0,
                ent_w_ms: 0,
                ent_x_bp: 0,
                ls_m: 0,
                tx_min: 0,
                tx_x_pm: 0,
                rt_f_pm: 0,
                rt_s: 0,
                be_mode: 0,
                e2_pm: 0,
                sn_m: 0,
                sg: 0,
                sb_m: 0,
                sr_m: 0,
                sd_m: 0,
                tj_m: 0,
                tl: 0,
                nx_m: 0,
                sl_m: 0,
                zs_pm: 0,
                cs_w: 0,
                cs_lo_m: 0,
                cs_hi_m: 0,
                cs_m_m: 0,
                tu_min: 0,
                tpp: false,
                trp: false,
                vf: 0,
                vs: 0,
                va_m: 0,
                vb_pm: 0,
                vp_m: 0,
                v0_pm: 0,
                vm_pm: 500,
                vz: 0,
                vr_m: 0,
                sm_pm: 0,
                w2_pct: 50,
                jw_pct: 0,
                je_pm: 0,
                jm: 1,
                pl: 0,
                gk: 0,
                gs_pct: 25,
                gp: 0,
                e1b_pm: 0,
                e1c_pm: 0,
                lq: 0,
                lqt_pm: 0,
                lqx_bp: 0,
                lqw: 0,
                lqe_pm: 0,
                lqf_pct: 0,
                xe: 0,
                xea: 0,
                xx: 0,
                xk: 0,
                x2c: 0,
                xbe: 0,
                xbm: 0,
                rw_min: 0,
                rw_d_pm: 1000,
                rw_t_pm: 500,
                rre: 0,
                rre_d_pm: 300,
                rre_w_min: 15,
                rre_b_pm: 1000,
                rre_z_pm: 0,
                rre_n_m: 0,
                x2: 0,
                x2m: 0,
                x2f: 0,
                x2q: 0,
                l2s_pm: 0,
                s1_pm: 0,
                ps_pm: 0,
                jq_pct: 0,
                e2t: 0,
                e2x_bp: 0,
                rnt_pm: 0,
                rns_pm: 0,
                lvs_pm: 0,
                fp_pct: 0,
                fz_m: 0,
                fza_m: 0,
                fzr_m: 0,
                fzf_pm: 0,
                fzt_min: 0,
                fzs_pm: 0,
                fpl: 0,
                fzb_m: 0,
                fzbl_m: 0,
                fzy_pm: 0,
                fzm_pm: 0,
                q_den: 100,
                rm: 0,
                rx_pm: 0,
                s2: false,
                e1t: 0,
                tn_pct: 0,
                tno_m: 0,
                rt_k: false,
                rt_p: true,
                rt_d1: false,
                x_side: true,
                xc: 0,
                xp: 0,
                ez: 2,
                keep_orders: false,
                ue: None,
                tr: true,
                vsc: None,
                vzc: None,
                um: [None; N_UNITS],
                tw: 0,
                tg_m: 0,
                tbm: 0,
                tk: 0,
                tsx_m: 0,
                tan: 0,
                tsd_m: 0,
                lt_min: 0,
                av_bps: 0,
                aw_s: 60,
                ax_pm: 0,
                sx_pm: 0,
                sxk_m: 3000,
                sxw_min: 10,
                sk: 0,
                skf: 1,
            },
            port: PortCfg {
                cool_min: 5,
                m_stops: 3,
                mm_min: 60,
                s_glob: 4,
                w_min: 10,
                ww_min: 60,
                p: 3,
                reentry: 0,
                zn: 0,
                sre: 0,
                srm: 0,
                busy: true,
                pr: 0,
                pw_ms: 0,
                upr: None,
            },
            filt: FilterCfg::default(),
            mk: 0,
            ek: 0,
            xb: 0,
        }
    }

    /// Applies one override; the keys and their units — `keys.tsv` (`alpha breakout keys --json`).
    pub fn set(&mut self, key: &str, val: &str) -> Result<()> {
        // §13.21: string values of the features filter — before the numeric parsing
        match key {
            "fa" => {
                self.filt.name = val.to_string();
                return Ok(());
            }
            // TK-776 V1: the liveness and exit units — the text of the source (`natr30`, `atrw30`, `bbw20k2`, `rng60`, `rv60`)
            "ug" => {
                self.sig.ug = Some(parse_col(val).with_context(|| format!("ug={val}"))?);
                return Ok(());
            }
            "ue" => {
                self.exit.ue = Some(parse_col(val).with_context(|| format!("ue={val}"))?);
                return Ok(());
            }
            // TK-776 V3: the unit of each exit mechanic and the sources of the slots `slope`, `vx`, `prio`
            "utp" => return self.set_unit(U_TP, key, val),
            "utr" => return self.set_unit(U_TR, key, val),
            "usn" => return self.set_unit(U_SN, key, val),
            "uls" => return self.set_unit(U_LS, key, val),
            "usl" => return self.set_unit(U_SL, key, val),
            "ucw" => return self.set_unit(U_CW, key, val),
            "utno" => return self.set_unit(U_TNO, key, val),
            "unx" => return self.set_unit(U_NX, key, val),
            "uxb" => return self.set_unit(U_XB, key, val),
            "ulsl" => {
                self.sig.lv.ulsl = Some(parse_col(val).with_context(|| format!("{key}={val}"))?);
                return Ok(());
            }
            "uvx" => {
                self.sig.uvx = Some(parse_col(val).with_context(|| format!("{key}={val}"))?);
                return Ok(());
            }
            "upr" => {
                self.port.upr = Some(parse_col(val).with_context(|| format!("{key}={val}"))?);
                return Ok(());
            }
            // TK-776 V3: `ev`/`vs`/`vz` — a code 0…8 or the text of the source (`atrw30`); a source with a code is written by the code (the previous text)
            "ev" | "vs" | "vz" if val.parse::<f64>().is_err() => {
                let sp = parse_col(val).with_context(|| format!("{key}={val}"))?;
                let (code, c) = match sp.vol_code() {
                    Some(k) => (k, None),
                    None => (VOL_COL, Some(sp)),
                };
                // not `match`: the lines `"ключ" =>` in `set` — the list of keys of the catalog tests
                if key == "ev" {
                    (self.sig.ev, self.sig.evc) = (code, c);
                } else if key == "vs" {
                    (self.exit.vs, self.exit.vsc) = (code, c);
                } else {
                    (self.exit.vz, self.exit.vzc) = (code, c);
                }
                return Ok(());
            }
            "fo" => {
                self.filt.hi = Some(match val {
                    "lo" => false,
                    "hi" => true,
                    _ => bail!("fo ∈ {{lo, hi}}: {val}"),
                });
                return Ok(());
            }
            _ => {}
        }
        let f: f64 = val.parse().with_context(|| format!("{key}={val}"))?;
        if !f.is_finite() {
            bail!("{key}={val}: ожидалось конечное число");
        }
        // TK-804 (D7): unsigned values and flags — without a silent rounding and truncation
        let u = || -> Result<usize> {
            if f < 0.0 || f.fract() != 0.0 || f > u32::MAX as f64 {
                bail!("{key}={val}: ожидалось целое ≥ 0");
            }
            Ok(f as usize)
        };
        let u8v = || -> Result<u8> {
            if f < 0.0 || f.fract() != 0.0 || f > 255.0 {
                bail!("{key}={val}: ожидалось целое 0…255");
            }
            Ok(f as u8)
        };
        let b = || -> Result<bool> {
            if f.fract() != 0.0 || !(0.0..=1.0).contains(&f) {
                bail!("{key}={val}: флаг — 0 или 1");
            }
            Ok(f != 0.0)
        };
        match key {
            "natr_p" => self.sig.natr_p = u()?,
            "natr_min" => self.sig.natr_min_pm = pm(f),
            "t1h" => self.sig.t1h_u = (f * 1e6 * 1e5).round() as i64,
            "t24" => self.sig.t24_u = (f * 1e6 * 1e5).round() as i64,
            "nc24" => self.sig.nc24 = u()? as u64,
            "natr_exit_p" => self.exit.natr_p = u()?,
            "tf" => self.sig.lv.tf_min = u()?,
            "k" => self.sig.lv.k = u()?,
            "d" => self.sig.lv.d_pm = pm(f),
            "n_bounce" => self.sig.lv.n = u()?,
            "tau" => self.sig.lv.tau_pm = pm(f),
            "l_days" => self.sig.lv.l_days = u()?,
            "pk" => self.sig.lv.pk = b()?,
            "lx" => self.sig.lv.lx = u8v()?,
            "lw" => self.sig.lv.lw = u()?,
            "lk" => self.sig.lv.lk = u()?,
            "ld" => self.sig.lv.ld = u()?,
            "lsl" => self.sig.lv.lsl_m = pm(f),
            "lm" => self.sig.lv.lm = u8v()?,
            "lz" => self.sig.lv.lz = b()?,
            "pp" => self.sig.lv.pp = b()?,
            "li" => self.sig.lv.li = b()?,
            "lr" => self.sig.lv.lr = b()?,
            "bt" => self.sig.lv.bt = b()?,
            // TK-787 (В-237): 2 — the former name of the base (TK-783), accepted as 0
            "kd" => {
                self.sig.lv.kd = match u8v()? {
                    2 => 0,
                    v => v,
                }
            }
            "track" => self.sig.track_pm = pm(f),
            "e" => {
                self.sig.e_pm = pm(f);
                if self.exit.jw_pct > 0 {
                    self.exit.je_pm = self.sig.e_pm;
                }
            }
            "color" => self.sig.color = b()?,
            "f" => self.sig.f_pm = pm(f),
            "r" => self.sig.r_min = u()?,
            "ban" => self.sig.ban = b()?,
            "ap" => self.sig.ap = u8v()?,
            "pb" => self.sig.pb = b()?,
            "fh" => {
                if f < 0.0 {
                    bail!("{key}={val}: ожидалось ≥ 0 (часы)");
                }
                self.sig.fr_h_min = (f * 60.0).round() as usize
            }
            "fk" => self.sig.fr_k = u()?,
            "fm" => self.sig.fr_share = u()?,
            "fb" => self.sig.fr_b_pm = pm(f),
            "fw" => self.sig.fw_min = u()?,
            "ft" => self.sig.ft = u8v()?,
            "fc" => self.sig.fc = u8v()?,
            "fx" => self.sig.fx_min = u()?,
            "fq" => self.sig.fq_min = u()?,
            "fqb" => self.sig.fq_b_pm = pm(f),
            "ra" => self.sig.ra_pm = pm(f),
            "raw" => self.sig.ra_w = u()?,
            "jw" => {
                let w = f.round() as i64;
                self.sig.jw_pct = w;
                self.exit.jw_pct = w;
                self.exit.je_pm = if w > 0 { self.sig.e_pm } else { 0 };
            }
            "jm" => self.exit.jm = u8v()?,
            "pl" => {
                let v = u8v()?;
                self.sig.pl = v;
                self.exit.pl = v;
                self.sig.pe2_pm = if v > 0 { self.exit.e2_pm } else { 0 };
            }
            "pn" => self.sig.pn_min = u()?,
            "ph" => self.sig.ph_pm = pm(f),
            "pf" => self.sig.pf_pct = f.round() as i64,
            "pv" => self.sig.pv_pm = pm(f),
            "pz" => self.sig.pz = u8v()?,
            "kc" => self.sig.kc = u8v()?,
            "kl" => self.sig.kl_pm = pm(f),
            "kh" => self.sig.kh_pm = pm(f),
            "kk" => self.sig.kk = u()?,
            "kt" => self.sig.kt_pm = pm(f),
            "kw" => self.sig.kw_min = u()?,
            "ov" => self.sig.ov_m = pm(f),
            "ow" => self.sig.ow_min = u()?,
            "ob" => self.sig.ob_min = u()?,
            "om" => self.sig.om_pm = pm(f),
            "wm" => self.sig.wm = u8v()?,
            "gk" => self.exit.gk = u8v()?,
            "gs" => self.exit.gs_pct = f.round() as i64,
            "gp" => self.exit.gp = u8v()?,
            "e1b" => self.exit.e1b_pm = pm(f),
            "e1c" => self.exit.e1c_pm = pm(f),
            "lq" => self.exit.lq = u8v()?,
            "lqt" => self.exit.lqt_pm = pm(f),
            "lqx" => self.exit.lqx_bp = f.round() as i64,
            "lqw" => self.exit.lqw = u8v()?,
            "lqe" => self.exit.lqe_pm = pm(f),
            "lqf" => self.exit.lqf_pct = f.round() as i64,
            "xe" => self.exit.xe = u16::try_from(u()?).context("xe ≤ 65535")?,
            "xea" => self.exit.xea = u8v()?,
            "xx" => self.exit.xx = u16::try_from(u()?).context("xx ≤ 65535")?,
            "xk" => self.exit.xk = u16::try_from(u()?).context("xk ≤ 65535")?,
            "x2c" => self.exit.x2c = u16::try_from(u()?).context("x2c ≤ 65535")?,
            "xbe" => self.exit.xbe = u16::try_from(u()?).context("xbe ≤ 65535")?,
            "xbm" => self.exit.xbm = u8v()?,
            "rw" => self.exit.rw_min = u()? as i64,
            "rwd" => self.exit.rw_d_pm = pm(f),
            "rwt" => self.exit.rw_t_pm = pm(f),
            "rre" => self.exit.rre = u8v()?,
            "rrd" => self.exit.rre_d_pm = pm(f),
            "rrw" => self.exit.rre_w_min = u()? as i64,
            "rrb" => self.exit.rre_b_pm = pm(f),
            "rrz" => self.exit.rre_z_pm = pm(f),
            "rrn" => self.exit.rre_n_m = pm(f),
            "x2" => self.exit.x2 = u16::try_from(u()?).context("x2 ≤ 65535")?,
            "x2m" => self.exit.x2m = u8v()?,
            "x2f" => self.exit.x2f = f.round() as i64,
            "x2q" => self.exit.x2q = u8v()?,
            "l2s" => self.exit.l2s_pm = pm(f),
            "s1" => self.exit.s1_pm = pm(f),
            "ps" => self.exit.ps_pm = pm(f),
            "jq" => self.exit.jq_pct = f.round() as i64,
            "jt" => self.sig.jt = u()?,
            "jv" => self.sig.jv_pct = f.round() as i64,
            "jn" => self.sig.jn_min = u()?,
            "jk" => self.sig.jk = u()?,
            "jg" => self.sig.jg_min = u()?,
            "ja" => self.sig.ja_min = u()?,
            "jx" => self.sig.jx_pm = pm(f),
            "jd" => self.sig.jd_pm = pm(f),
            "n_tp" => self.exit.n_tp = u()?,
            "t_low" => self.exit.t_low_m = pm(f),
            "t_high" => self.exit.t_high_m = pm(f),
            "q" => self.exit.q_pct = f.round() as i64,
            "be" => self.exit.be = b()?,
            "a" => self.exit.a_m = pm(f),
            "rr" => self.exit.r_m = pm(f),
            "s" => self.exit.s_pm = pm(f),
            "slip" => self.exit.slip_bps = f.round() as i64,
            "best" => self.exit.best_order = b()?,
            "lat" => self.exit.lat_ms = f.round() as i64,
            "latx" => self.exit.lat_exit_ms = f.round() as i64,
            "tpg" => self.exit.tp_gamma_m = pm(f),
            "tpk" => self.exit.tp_kappa_m = pm(f),
            "ns" => self.exit.natr_src = u8v()?,
            "ew" => self.exit.ent_w_ms = f.round() as i64,
            "ex" => self.exit.ent_x_bp = f.round() as i64,
            "ls" => self.exit.ls_m = pm(f),
            "tt" => self.exit.tx_min = f.round() as i64,
            "tb" => self.exit.tx_x_pm = pm(f),
            "rf" => self.exit.rt_f_pm = pm(f),
            "rs" => self.exit.rt_s = f.round() as i64,
            "bm" => self.exit.be_mode = u8v()?,
            "e2" => {
                self.exit.e2_pm = pm(f);
                // TK-808: `pl` knows `e2` (the order of the keys is arbitrary)
                if self.sig.pl > 0 {
                    self.sig.pe2_pm = self.exit.e2_pm;
                }
            }
            "sn" => self.exit.sn_m = pm(f),
            "sg" => self.exit.sg = u8v()?,
            "sb" => self.exit.sb_m = pm(f),
            "sr" => self.exit.sr_m = pm(f),
            "sd" => self.exit.sd_m = pm(f),
            "tj" => self.exit.tj_m = pm(f),
            "tl" => self.exit.tl = u8v()?,
            "nx" => self.exit.nx_m = pm(f),
            "sl" => self.exit.sl_m = pm(f),
            "zs" => self.exit.zs_pm = pm(f),
            "zn" => self.port.zn = u8v()?,
            "sm" => self.exit.sm_pm = pm(f),
            "cw" => self.exit.cs_w = f.round() as i64,
            "cl" => self.exit.cs_lo_m = pm(f),
            "ch" => self.exit.cs_hi_m = pm(f),
            "cm" => self.exit.cs_m_m = pm(f),
            "tu" => self.exit.tu_min = f.round() as i64,
            "tpp" => self.exit.tpp = b()?,
            "trp" => self.exit.trp = b()?,
            "tr" => self.exit.tr = b()?,
            "tw" => self.exit.tw = u8v()?,
            "tg" => self.exit.tg_m = pm(f),
            "tbm" => self.exit.tbm = f.round() as i64,
            "tk" => self.exit.tk = f.round() as i64,
            "tsx" => self.exit.tsx_m = pm(f),
            "tan" => self.exit.tan = f.round() as i64,
            "tsd" => self.exit.tsd_m = pm(f),
            "lt" => self.exit.lt_min = f.round() as i64,
            "av" => self.exit.av_bps = f.round() as i64,
            "aw" => self.exit.aw_s = f.round() as i64,
            "ax" => self.exit.ax_pm = pm(f),
            "sx" => self.exit.sx_pm = pm(f),
            "sxk" => self.exit.sxk_m = pm(f),
            "sxw" => self.exit.sxw_min = f.round() as i64,
            "sk" => self.exit.sk = u()? as i64,
            "skf" => self.exit.skf = u8::from(b()?),
            "sre" => self.port.sre = u8v()?,
            "srm" => self.port.srm = u8v()?,
            "vf" => self.exit.vf = u8v()?,
            "vs" => (self.exit.vs, self.exit.vsc) = (u8v()?, None),
            "va" => self.exit.va_m = pm(f),
            "vb" => self.exit.vb_pm = pm(f),
            "vp" => self.exit.vp_m = pm(f),
            "v0" => self.exit.v0_pm = pm(f),
            "vm" => self.exit.vm_pm = pm(f),
            "vz" => (self.exit.vz, self.exit.vzc) = (u8v()?, None),
            "vr" => self.exit.vr_m = pm(f),
            "w2" => self.exit.w2_pct = f.round() as i64,
            "e2t" => self.exit.e2t = f.round() as i64,
            "e2x" => self.exit.e2x_bp = f.round() as i64,
            "rnt" => self.exit.rnt_pm = f.round() as i64,
            "rns" => self.exit.rns_pm = f.round() as i64,
            "lvs" => self.exit.lvs_pm = f.round() as i64,
            "fp" => self.exit.fp_pct = f.round() as i64,
            "fz" => self.exit.fz_m = f.round() as i64,
            "fza" => self.exit.fza_m = f.round() as i64,
            "fzr" => self.exit.fzr_m = f.round() as i64,
            "fzf" => self.exit.fzf_pm = f.round() as i64,
            "fzt" => self.exit.fzt_min = f.round() as i64,
            "fzs" => self.exit.fzs_pm = pm(f),
            "fpl" => self.exit.fpl = f.round() as i64,
            "fzb" => self.exit.fzb_m = f.round() as i64,
            "fzbl" => self.exit.fzbl_m = f.round() as i64,
            "fzy" => self.exit.fzy_pm = pm(f),
            "fzm" => self.exit.fzm_pm = pm(f),
            "rm" => self.exit.rm = u8v()?,
            "rx" => self.exit.rx_pm = pm(f),
            "s2" => self.exit.s2 = b()?,
            "e1t" => self.exit.e1t = f.round() as i64,
            "tn" => self.exit.tn_pct = f.round() as i64,
            "tno" => self.exit.tno_m = pm(f),
            "rk" => self.exit.rt_k = b()?,
            "rp" => self.exit.rt_p = b()?,
            "rd" => self.exit.rt_d1 = b()?,
            "xs" => self.exit.x_side = b()?,
            "xc" => self.exit.xc = f.round() as i64,
            "xp" => self.exit.xp = f.round() as i64,
            "ez" => self.exit.ez = u8v()?,
            "fg" => self.sig.fg_m = pm(f),
            "sw" => self.sig.sw = u8v()?,
            "swr" => self.sig.swr = u()?,
            "swd" => self.sig.swd_m = pm(f),
            "swt" => self.sig.swt = u8v()?,
            "swf" => self.sig.swf = u8v()?,
            "swc" => self.sig.swc = u8v()?,
            "swb" => self.sig.swb = u8v()?,
            "nf" => self.sig.nf = u8v()?,
            "ev" => (self.sig.ev, self.sig.evc) = (u8v()?, None),
            "ea" => self.sig.ea_m = pm(f),
            "el" => self.sig.el_pm = pm(f),
            "eh" => self.sig.eh_pm = pm(f),
            "vx" => self.sig.vx_pm = pm(f),
            "nq" => self.sig.nq = u8v()?,
            "nr" => self.sig.nr_m = nr_value(key, val, f)?,
            "nb" => self.sig.nb = u()?,
            "hr" => self.sig.hr_min = (f * 60.0).round() as i64,
            "hw" => self.sig.hw_min = (f * 60.0).round() as i64,
            "fv" => self.filt.v = Some(f),
            "fu" => self.filt.fu = b()?,
            "c" => self.port.cool_min = u()?,
            "m" => self.port.m_stops = u()?,
            "mm" => self.port.mm_min = u()?,
            "s_glob" => self.port.s_glob = u()?,
            "w" => self.port.w_min = u()?,
            "ww" => self.port.ww_min = u()?,
            "p" => self.port.p = u()?,
            "reentry" => self.port.reentry = u8v()?,
            "busy" => self.port.busy = b()?,
            "pr" => self.port.pr = u8v()?,
            "pw" => self.port.pw_ms = f.round() as i64,
            "mk" => self.mk = u8v()?,
            "ek" => self.ek = f.round() as i64,
            "xb" => self.xb = pm(f),
            _ => bail!("неизвестный ключ {key}"),
        }
        Ok(())
    }

    /// TK-799: the keys of the adaptive trail (`tw` and its parameters).
    fn validate_trail(&self) -> Result<()> {
        let x = &self.exit;
        if x.tw > 4 {
            bail!("tw ∈ {{0, 1, 2, 3, 4}}");
        }
        if x.tw != 0 && x.trp {
            bail!("tw ≠ 0 несовместим с trp (откат в процентах цены)");
        }
        if x.tbm < 0 || x.tbm > 60 || x.tan < 0 || x.tan > 1000 {
            bail!("0 ≤ tbm ≤ 60, 0 ≤ tan ≤ 1000");
        }
        match x.tw {
            1 if x.tg_m <= 0 || x.tg_m >= 1000 => bail!("tw = 1: 0 < tg < 1"),
            2 if x.tk < 1 || x.tk > 10 || x.tsx_m < 0 => bail!("tw = 2: 1 ≤ tk ≤ 10, tsx ≥ 0"),
            4 if x.tsd_m <= -1000 => bail!("tw = 4: tsd > −1"),
            _ => Ok(()),
        }
    }

    pub fn validate(&self) -> Result<()> {
        // TK-681: window 5 — only for the liveness filter (`natr_p`); the exit NATR — the previous periods
        if !(NATR_PERIODS.contains(&self.sig.natr_p) || self.sig.natr_p == 5)
            || !NATR_PERIODS.contains(&self.exit.natr_p)
        {
            bail!("период NATR должен быть из {NATR_PERIODS:?} (natr_p — ещё 5)");
        }
        if !super::data::TF_MINUTES.contains(&self.sig.lv.tf_min) {
            bail!("tf должен быть из {:?}", super::data::TF_MINUTES);
        }
        if self.exit.t_low_m >= self.exit.t_high_m {
            bail!("t_low должен быть меньше t_high (лестница тейков идёт вверх)");
        }
        if self.sig.ap > 2 {
            bail!("ap ∈ {{0, 1, 2}}");
        }
        if self.sig.lv.lx > 4 {
            bail!("lx ∈ {{0, 1, 2, 3, 4}}");
        }
        if self.sig.lv.lw > 6 {
            bail!("lw ∈ 0…6 (дни от начала сетки до первого понедельника)");
        }
        if matches!(self.sig.lv.lx, 1..=3) && self.sig.lv.tf_min != 60 {
            bail!("lx = 1, 2, 3 требует tf = 60 (уровни источника — по часовым барам)");
        }
        self.validate_line()?;
        self.validate_owner_rules()?;
        self.validate_jline()?;
        self.validate_first_lot()?;
        self.validate_slant_dev()?;
        self.validate_weak()?;
        if self.exit.tp_gamma_m <= 0 || self.exit.tp_kappa_m <= -1000 {
            bail!("tpg > 0, tpk > −1");
        }
        if self.sig.fr_share > 100 || self.sig.fr_k == 0 || self.sig.fr_k > 1440 {
            bail!("fm ≤ 100, 1 ≤ fk ≤ 1440");
        }
        if self.exit.natr_src > 1 {
            bail!("ns ∈ {{0, 1}}");
        }
        self.validate_trail()?;
        // TK-776 V1: the liveness unit `ug` replaces NATR `natr_p` and `nf` — two liveness sources at once are not allowed
        if self.sig.ug.is_some() && self.sig.nf != 0 {
            bail!("ug (единица живости) и nf ≠ 0 несовместимы: источник живости — один");
        }
        // TK-776 V3: a source of a slot without its own mechanic is a typo, not «off»
        if self.sig.uvx.is_some() && self.sig.vx_pm == 0 {
            bail!("uvx (источник потолка) требует vx > 0");
        }
        if self.port.upr.is_some() && self.port.pr != 1 {
            bail!("upr (источник приоритета) требует pr = 1");
        }
        if self.sig.lv.ulsl.is_some() && (self.sig.lv.lx != 4 || self.sig.lv.lsl_m == 0) {
            bail!("ulsl (единица наклона) требует lx = 4 и lsl > 0");
        }
        if self.exit.ent_w_ms < 0 || self.exit.ent_x_bp < 0 {
            bail!("ew ≥ 0, ex ≥ 0");
        }
        if self.exit.ls_m < 0
            || self.exit.tx_min < 0
            || self.exit.tx_x_pm < 0
            || self.exit.rt_f_pm < 0
            || self.exit.rt_s < 0
            || self.exit.e2_pm < 0
        {
            bail!("ls, tt, tb, rf, rs, e2 ≥ 0");
        }
        if self.exit.be_mode > 3 {
            bail!("bm ∈ {{0, 1, 2, 3}}");
        }
        if self.exit.e2_pm > 0 && !self.exit.tape_entry() {
            bail!("e2 требует ew > 0 (вход по ленте)");
        }
        if self.mk > 2 {
            bail!("mk ∈ {{0, 1, 2}}");
        }
        if self.mk > 0 && !self.exit.tape_entry() {
            bail!("mk требует ew > 0 (вход по ленте)");
        }
        if self.ek < 0 {
            bail!("ek ≥ 0");
        }
        if self.ek > 0 && !self.exit.tape_entry() {
            bail!("ek требует ew > 0 (вход по ленте)");
        }
        if self.ek > 0 && self.mk > 0 {
            bail!("ek несовместим с mk");
        }
        if self.xb < 0 || self.sig.fg_m < 0 {
            bail!("xb ≥ 0, fg ≥ 0");
        }
        // TK-832: re-breakout after zakol
        if self.sig.sw > 7 || self.sig.swt > 1 || !(1..=1440).contains(&self.sig.swr) {
            bail!("sw ∈ [0, 7] (маска 1 (б), 2 (в), 4 (а)), swr ∈ [1, 1440] мин, swt ∈ {{0, 1}}");
        }
        if !(0..=100_000).contains(&self.sig.swd_m) {
            bail!("swd ∈ [0, 100] NATR");
        }
        if self.sig.sw > 0 && !(self.sig.lv.pp || self.sig.lv.pk) {
            bail!("sw — вход после минутного прокола уровня: требует pp = 1 или pk = 1");
        }
        if self.sig.swf > 1 || self.sig.swc > 1 {
            bail!("swf, swc ∈ {{0, 1}}");
        }
        if (self.sig.swf > 0 || self.sig.swc > 0) && self.sig.sw == 0 {
            bail!("swf, swc — части перепробоя после закола: требуют sw > 0");
        }
        if self.sig.swb > 2 {
            bail!("swb ∈ {{0, 1, 2}}");
        }
        if self.sig.swb > 0 && (self.sig.sw == 0 || self.sig.swc == 0) {
            bail!("swb — вход по пробою экстремума закола: требует sw > 0 и swc = 1");
        }
        if self.sig.swb > 0 && (!self.sig.lv.pp || self.sig.swt != 0) {
            bail!("swb — допуск пробоя `E` — допуск прокола: требует pp = 1 и swt = 0 (цена перепробоя — экстремум закола)");
        }
        if self.sig.swf > 0 && self.sig.fw_min == 0 {
            bail!("swf — снимает ожидание правила fw: требует fw > 0");
        }
        if self.sig.sw > 0 && self.sig.lv.lx != 0 {
            bail!("sw считается по членам пивотного сетапа: не с источником уровней lx");
        }
        if self.xb > 0 && !self.exit.tape_entry() {
            bail!("xb требует ew > 0 (вход по ленте)");
        }
        if self.xb > 0 && (self.mk > 0 || self.ek > 0) {
            bail!("xb несовместим с mk и ek");
        }
        if self.xb > 0 && self.exit.split() {
            bail!("xb несовместим с e2 / e2t (вся ставка одним входом на срабатывании)");
        }
        if self.sig.swb > 0
            && (!self.exit.tape_entry()
                || self.mk > 0
                || self.ek > 0
                || self.xb > 0
                || self.exit.e1t != 0
                || self.port.pw_ms > 0)
        {
            bail!("swb требует ew > 0 (вход по ленте) и несовместим с mk, ek, xb, e1t, pw");
        }
        self.validate_split()?;
        self.validate_e1t()?;
        if self.exit.rt_k && self.exit.rt_f_pm == 0 {
            bail!("rk (возврат к уровню после тейка) требует rf > 0");
        }
        self.validate_rw_rre()?;
        self.validate_tn()?;
        if self.exit.tpp && self.exit.tj_m > 0 {
            bail!("tpp (тейки в процентах) несовместим с tj (шаг лестницы в NATR)");
        }
        if self.port.reentry > 2 {
            bail!("reentry ∈ {{0, 1, 2}}");
        }
        if self.port.zn > 1 || (self.port.zn > 0 && self.port.reentry != 0) {
            bail!("zn ∈ {{0, 1}} и требует reentry = 0");
        }
        if self.port.pr > 3 {
            bail!("pr ∈ {{0, 1, 2, 3}}");
        }
        if !(0..=60_000).contains(&self.port.pw_ms) {
            bail!("pw ∈ [0, 60000] мс (признаки кандидата берутся на минуте сигнала)");
        }
        if self.port.pw_ms > 0
            && (!self.exit.tape_entry()
                || self.mk > 0
                || self.ek > 0
                || self.xb > 0
                || self.exit.e1t != 0)
        {
            bail!("pw требует ew > 0 (вход по ленте) и несовместим с mk, ek, xb, e1t");
        }
        self.validate_v21()?;
        self.validate_stops()?;
        self.validate_vol()?;
        self.validate_zone()?;
        if self.exit.n_tp < 2 || self.port.p == 0 || self.sig.lv.k == 0 || self.sig.lv.n == 0 {
            bail!("n_tp ≥ 2, p ≥ 1, k ≥ 1, n_bounce ≥ 1");
        }
        Ok(())
    }

    /// §13.31: `nx`, `sl`, `cw/cl/ch/cm` ≥ 0; the consolidation keys are set only together with `cw` (a key without `cw` is a typo, not «off»); `cl < ch`.
    fn validate_stops(&self) -> Result<()> {
        let e = &self.exit;
        if e.nx_m < 0
            || e.sl_m < 0
            || e.zs_pm < 0
            || e.cs_w < 0
            || e.cs_lo_m < 0
            || e.cs_hi_m < 0
            || e.cs_m_m < 0
            || e.sm_pm < 0
            || e.tu_min < 0
        {
            bail!("nx, sl, cw, cl, ch, cm, tu ≥ 0");
        }
        if e.cs_w == 0 && (e.cs_lo_m != 0 || e.cs_hi_m != 0 || e.cs_m_m != 0) {
            bail!("cl/ch/cm требуют cw > 0 (проторговка)");
        }
        if e.cs_w > 0 && e.cs_lo_m >= e.cs_hi_m {
            bail!("cw требует ch > cl (допустимая ширина проторговки)");
        }
        if e.sm_pm > 0 && e.nx_m == 0 && e.sl_m == 0 && e.cs_w == 0 {
            bail!("sm требует nx, sl или cw (нижний зажим цен от уровня)");
        }
        // TK-789: stop protections
        if e.lt_min < 0 || e.av_bps < 0 || e.ax_pm < 0 || e.sx_pm < 0 {
            bail!("lt, av, ax, sx ≥ 0");
        }
        if e.av_bps > 0 && e.aw_s <= 0 {
            bail!("av требует aw > 0 с");
        }
        if e.sx_pm > 0 && (e.sxk_m <= 0 || e.sxw_min <= 0) {
            bail!("sx требует sxk > 0 и sxw > 0 мин");
        }
        self.validate_stuck()
    }

    /// TK-999: the stuck-position exit `sk` (+ `skf`) and its re-entry `sre`. The rule is a decision of the POSITION clocked by the first lot's fill: lots 2, 3 and the far parts follow lot 1,
    /// so the entry structures with lots that are not followers of lot 1 (ladders `lq`, `gk`, `e1b`; the external entries `xe`, `x2`) are refused.
    fn validate_stuck(&self) -> Result<()> {
        let (e, o) = (&self.exit, &self.port);
        if e.sk != 0 && !(10..=600).contains(&e.sk) {
            bail!("sk: 0 (off) or 10…600 seconds");
        }
        if e.sk == 0 && e.skf != 1 {
            bail!("skf requires sk > 0");
        }
        if e.sk > 0 && (e.lq != 0 || e.xe != 0 || e.x2 != 0 || e.gk != 0 || e.e1b_pm != 0) {
            bail!("sk is incompatible with lq, xe, x2, gk, e1b (lots that do not follow lot 1)");
        }
        if o.sre > 2 {
            bail!("sre ∈ {{0, 1, 2}}");
        }
        if o.sre > 0 && (e.sk == 0 || o.reentry != 0 || o.zn != 0) {
            bail!("sre requires sk > 0, reentry = 0 and zn = 0");
        }
        if o.srm > 1 {
            bail!("srm ∈ {{0, 1}}");
        }
        if o.srm != 0 && o.sre == 0 {
            bail!("srm requires sre > 0");
        }
        if o.sre > 0 && o.srm == 0 && o.pw_ms != 0 {
            bail!("sre with srm = 0 does not support a collection window (pw)");
        }
        Ok(())
    }

    /// TK-773b: the sloped line (`jw`, `jk`, `jg`, `ja`, `jx`, `jd`): three lots — the line, e1 at the zone edge, e2; a key without `jw` is a typo.
    fn validate_jline(&self) -> Result<()> {
        let s = &self.sig;
        // TK-808 (`pl = 1`): the line keys — for the line of the first lot (checked in `validate_first_lot`)
        if s.jw_pct == 0 && s.pl == 1 {
            if self.exit.jm != 1 {
                bail!("jm — часть правила линии jw: требует jw > 0");
            }
            return Ok(());
        }
        if s.jw_pct == 0 {
            if (s.jk, s.jg_min, s.ja_min, s.jx_pm, s.jd_pm, self.exit.jm)
                != (2, 15, 120, 1000, 1000, 1)
            {
                bail!("jk, jg, ja, jx, jd, jm — части правила линии: требуют jw > 0");
            }
            return Ok(());
        }
        if self.exit.jm != 1 {
            bail!("jm ∈ {{1}} (линия + e1 + e2; jm = 2 не реализован)");
        }
        if !(1..=98).contains(&s.jw_pct) {
            bail!("jw ∈ [1, 98] (% ставки в лоте линии)");
        }
        if self.exit.e2_pm <= 0 || self.exit.e2t != 0 {
            bail!("jw требует e2 > 0 (три пачки: линия, e1, e2)");
        }
        if self.mk > 0 || self.ek > 0 || self.xb > 0 || self.exit.e1t != 0 || self.port.pw_ms > 0 {
            bail!("jw несовместим с mk, ek, xb, e1t, pw");
        }
        if s.ev != 0 {
            bail!("jw требует ev = 0 (постоянная зона входа)");
        }
        if !(1..=10).contains(&s.jk) || s.jg_min == 0 || s.ja_min <= s.jg_min || s.jx_pm < 0 {
            bail!("jk ∈ [1, 10], jg ≥ 1, ja > jg, jx ≥ 0");
        }
        if s.jd_pm <= s.e_pm {
            bail!("jd > e (линия выше зоны входа и ближе jd % от уровня)");
        }
        Ok(())
    }

    /// TK-808: the place of the first lot (`pl`, `pn`, `ph`, `pf`, `pv`, `pz`) and the ladder of the first lot (`gk`, `gs`, `gp`); a key without `pl` / `gk` is a typo.
    /// TK-811: the weak-breakout keys (`kc`… cascade zakol, `ov`… the leg with volume, `wm`); the parts of a switched-off feature — only the defaults.
    fn validate_weak(&self) -> Result<()> {
        let s = &self.sig;
        if s.kc == 0 {
            if (s.kl_pm, s.kh_pm, s.kk, s.kt_pm, s.kw_min) != (200, 600, 5, 100, 120) {
                bail!("kl, kh, kk, kt, kw — части закола каскада: требуют kc > 0");
            }
        } else {
            if s.kc > 5 {
                bail!("kc ∈ [0, 5] (заколото ступеней, шт)");
            }
            if s.kl_pm < 50 || s.kh_pm <= s.kl_pm || (s.track_pm >= 0 && s.kh_pm > s.track_pm) {
                bail!("kl ≥ 0,05 %, kh > kl, kh ≤ track");
            }
            if !(1..=30).contains(&s.kk) {
                bail!("kk ∈ [1, 30] мин");
            }
            if !(0..=500).contains(&s.kt_pm) {
                bail!("kt ∈ [0, 0,5] %");
            }
            if !(5..=1440).contains(&s.kw_min) {
                bail!("kw ∈ [5, 1440] мин");
            }
        }
        if s.ov_m == 0 {
            if (s.ow_min, s.ob_min, s.om_pm) != (60, 30, 1000) {
                bail!("ow, ob, om — части ноги с объёмом: требуют ov > 0");
            }
        } else {
            if !(1000..=20_000).contains(&s.ov_m) {
                bail!("ov ∈ [1, 20] (объём ноги к среднему за сутки, раз)");
            }
            if !(5..=240).contains(&s.ow_min) || s.ob_min > 240 {
                bail!("ow ∈ [5, 240] мин, ob ∈ [0, 240] мин");
            }
            if s.om_pm != 0 && !(100..=10_000).contains(&s.om_pm) {
                bail!("om = 0 или om ∈ [0,1, 10] %");
            }
        }
        match s.wm {
            1 => Ok(()),
            2 if s.kc > 0 || s.ov_m > 0 => Ok(()),
            2 => bail!("wm = 2 (пометка) требует kc > 0 или ov > 0"),
            _ => bail!("wm ∈ {{1, 2}} (1 пропуск, 2 пометка)"),
        }
    }

    /// TK-813: the development of the sloped line — the line bars (`jt`), the idea-cancel stop of the first lot (`ps`), the share of the second lot on line signals (`jq`).
    fn validate_slant_dev(&self) -> Result<()> {
        let (s, e) = (&self.sig, &self.exit);
        if !(1..=15).contains(&s.jt) {
            bail!("jt ∈ [1, 15] (минут в баре линии)");
        }
        if s.jt != 1 && s.jw_pct == 0 && s.pl != 1 {
            bail!("jt — часть линии: требует jw > 0 или pl = 1");
        }
        // TK-814: the shape of the line breakout
        if !(0..=10_000).contains(&s.jv_pct) {
            bail!("jv ∈ [0, 10000] (% среднего оборота за 24 ч; 0 выкл.)");
        }
        if s.jn_min > 1440 {
            bail!("jn ∈ [0, 1440] мин");
        }
        if (s.jv_pct > 0 || s.jn_min > 0) && s.jw_pct == 0 && s.pl != 1 {
            bail!("jv, jn — форма пробоя линии: требуют jw > 0 или pl = 1");
        }
        if !(0..=10_000).contains(&e.ps_pm) {
            bail!("ps ∈ [0, 10] %");
        }
        if e.ps_pm > 0 && s.pl == 0 {
            bail!("ps — стоп первой пачки места: требует pl > 0");
        }
        if !(0..=99).contains(&e.jq_pct) {
            bail!("jq ∈ [0, 99] (% ставки во втором лоте на сигналах линии)");
        }
        if e.jq_pct > 0 && s.pl != 1 {
            bail!("jq — доля на сигналах линии: требует pl = 1");
        }
        Ok(())
    }

    fn validate_first_lot(&self) -> Result<()> {
        let (s, e) = (&self.sig, &self.exit);
        let other = self.mk > 0
            || self.ek > 0
            || self.xb > 0
            || e.e1t != 0
            || s.jw_pct > 0
            || self.port.pw_ms > 0;
        if s.pl == 0 {
            if (s.pn_min, s.ph_pm, s.pf_pct, s.pv_pm, s.pz) != (15, 1000, 50, 50, 1) {
                bail!("pn, ph, pf, pv, pz — части места первой пачки: требуют pl > 0");
            }
        } else {
            if s.pl > 3 {
                bail!("pl ∈ {{0, 1, 2, 3}} (зона e, линия, доля высоты, POC)");
            }
            if e.e2_pm <= 0 || e.e2t != 0 {
                bail!("pl требует e2 > 0 (первая пачка дальше второй)");
            }
            if other {
                bail!("pl несовместим с jw, mk, ek, xb, e1t, pw");
            }
            if s.ev != 0 {
                bail!("pl требует ev = 0 (постоянная зона входа)");
            }
            let line_keys = (s.jk, s.jg_min, s.ja_min, s.jx_pm, s.jd_pm);
            if s.pl != 1 && line_keys != (2, 15, 120, 1000, 1000) {
                bail!("jk, jg, ja, jx, jd — линия первой пачки: требуют pl = 1 или jw > 0");
            }
            if s.pl == 1 {
                if !(1..=10).contains(&s.jk) || s.jg_min == 0 || s.ja_min <= s.jg_min || s.jx_pm < 0
                {
                    bail!("jk ∈ [1, 10], jg ≥ 1, ja > jg, jx ≥ 0");
                }
                if s.jd_pm <= e.e2_pm {
                    bail!("pl = 1: jd > e2 (линия дальше второго входа)");
                }
            }
            if !(3..=1440).contains(&s.pn_min) {
                bail!("pn ∈ [3, 1440] мин");
            }
            if s.ph_pm <= e.e2_pm || (s.track_pm >= 0 && s.ph_pm > s.track_pm) {
                bail!("ph > e2 и ph ≤ track");
            }
            if !(5..=95).contains(&s.pf_pct) {
                bail!("pf ∈ [5, 95] (% высоты проторговки)");
            }
            if !(10..=500).contains(&s.pv_pm) {
                bail!("pv ∈ [0.01, 0.5] %");
            }
            if s.pz > 1 {
                bail!("pz ∈ {{0, 1}}");
            }
        }
        // TK-852 (`e1b`, `e1c`): the first lot in equal parts at the zone edge `e`, `e1b`, `e1c` (each — a conditional market entry like `e2`)
        if e.e1b_pm < 0 || e.e1c_pm < 0 {
            bail!("e1b, e1c ≥ 0");
        }
        if e.e1b_pm == 0 && e.e1c_pm > 0 {
            bail!("e1c — третья часть первой пачки: требует e1b > 0");
        }
        if e.e1b_pm > 0 {
            if other || e.gk != 0 || s.pl != 0 || e.e2x_bp > 0 {
                bail!("e1b несовместим с jw, mk, ek, xb, e1t, pw, gk, pl, e2x");
            }
            if s.ev != 0 {
                bail!("e1b требует ev = 0 (постоянная зона входа)");
            }
            if !e.tape_entry() || e.e2_pm <= 0 || e.e2t != 0 {
                bail!("e1b требует ew > 0 и e2 > 0 (первая пачка — часть до второго входа)");
            }
            if e.e1b_pm >= s.e_pm || e.e1b_pm <= e.e2_pm {
                bail!("e > e1b > e2 (части первой пачки — между краем зоны и вторым входом)");
            }
            if e.e1c_pm > 0 && (e.e1c_pm >= e.e1b_pm || e.e1c_pm <= e.e2_pm) {
                bail!("e1b > e1c > e2 (третья часть — ближе второй, дальше второго входа)");
            }
        }
        // TK-936 (`lq`): the entry ladder — rungs by touch over the zone + a stop-entry beyond the deepest pivot (+ an optional early part)
        if e.lq == 0 {
            if e.lqt_pm != 0 || e.lqx_bp != 0 || e.lqw != 0 || e.lqe_pm != 0 || e.lqf_pct != 0 {
                bail!("lqt, lqx, lqw, lqe, lqf — ключи лесенки входа: требуют lq > 0");
            }
        } else {
            if !(2..=8).contains(&e.lq) {
                bail!("lq ∈ 2…8 (ступени лесенки входа, последняя — отложка)");
            }
            if other
                || e.split()
                || e.gk != 0
                || e.e1b_pm != 0
                || e.e2x_bp != 0
                || e.s2
                || s.pl != 0
                || e.l2s_pm != 0
                || e.rt_d1
            {
                bail!("lq несовместим с e2, e2t, e2x, gk, e1b, s2, l2s, rd, pl, jw, mk, ek, xb, e1t, pw");
            }
            if !e.tape_entry() || s.ev != 0 {
                bail!("lq требует ew > 0 и ev = 0");
            }
            if e.lqt_pm < 0 || e.lqt_pm > s.e_pm {
                bail!("0 ≤ lqt ≤ e (ступени касания — внутри зоны входа)");
            }
            if !(1..=500).contains(&e.lqx_bp) {
                bail!("lqx ∈ 1…500 bps (отложка за самым глубоким пивотом)");
            }
            if e.lqw > 2 || (e.lqw != 0 && !matches!(e.lq, 2..=5)) {
                bail!("lqw ∈ {{0, 1, 2}}; веса 1, 2 — только при lq ≤ 5");
            }
            if (e.lqe_pm > 0) != (e.lqf_pct > 0)
                || e.lqe_pm < 0
                || e.lqe_pm > s.e_pm
                || !(0..=90).contains(&e.lqf_pct)
            {
                bail!("lqe и lqf — вместе: 0 < lqe ≤ e, lqf 1…90 %");
            }
        }
        // TK-951 (`xe`): the external entry time — one lot (the whole stake), the base first lot is only the anchor
        if e.xe > 0 {
            if other
                || e.split()
                || e.lq > 0
                || e.gk != 0
                || e.e1b_pm != 0
                || e.e2x_bp != 0
                || e.s2
                || s.pl != 0
                || e.l2s_pm != 0
                || e.rt_d1
                || e.xx > 0
                || e.xbe > 0
            {
                bail!("xe несовместим с e2, e2t, e2x, lq, gk, e1b, s2, l2s, rd, pl, jw, mk, ek, xb, e1t, pw, xx, xbe");
            }
            if !e.tape_entry() || s.ev != 0 {
                bail!("xe требует ew > 0 и ev = 0");
            }
        }
        // TK-1044 (`xea`): the external entry without the anchor gate
        if e.xea > 1 || (e.xea > 0 && e.xe == 0) {
            bail!("xea ∈ 0…1 и только вместе с xe > 0");
        }
        // TK-968 (`xbm`): the mode of `xbe`
        if e.xbm > 1 || (e.xbm > 0 && e.xbe == 0) {
            bail!("xbm ∈ 0…1 и только вместе с xbe > 0");
        }
        // TK-954 (`xk`, `x2c`): skip a setup / cancel lot 2 at an external moment — on the plain two-lot entry
        if e.xk > 0 && (e.xe > 0 || e.lq > 0) {
            bail!("xk несовместим с xe, lq");
        }
        if e.x2c > 0
            && (!e.split() || e.e2x_bp != 0 || self.mk > 0 || e.lq > 0 || e.xe > 0 || e.x2 > 0)
        {
            bail!("x2c требует e2 или e2t; не с e2x, mk, lq, xe, x2");
        }
        // TK-953 (`x2`): lot 2 / an add-on lot at an external time — on top of the plain `e2` second entry
        if e.x2 > 0 {
            if other
                || !e.split()
                || e.lq > 0
                || e.gk != 0
                || e.e1b_pm != 0
                || e.e2x_bp != 0
                || e.s2
                || s.pl != 0
                || e.l2s_pm != 0
                || e.rt_d1
                || e.xe > 0
            {
                bail!("x2 требует e2 > 0 или e2t > 0; несовместим с e2x, lq, gk, e1b, s2, l2s, rd, pl, jw, mk, ek, xb, e1t, pw, xe");
            }
            if !e.tape_entry() || s.ev != 0 {
                bail!("x2 требует ew > 0 и ev = 0");
            }
            if e.x2m > 3 || e.x2q > 1 {
                bail!("x2m ∈ 0…3, x2q ∈ 0…1");
            }
            if (e.x2m == 3) != (e.x2f > 0) || e.x2f > 200 {
                bail!("x2f 1…200 — только и обязательно при x2m = 3");
            }
        } else if e.x2m != 0 || e.x2f != 0 || e.x2q != 0 {
            bail!("x2m, x2f, x2q требуют x2 > 0");
        }
        // TK-893 (`l2s`): the lot-2-only tighter stop of the position's two lots — a plain `e2` second entry, the stop of each lot from its own entry price
        if e.l2s_pm < 0 {
            bail!("l2s ≥ 0");
        }
        if e.l2s_pm > 0 {
            if !e.split()
                || e.e2x_bp > 0
                || e.s2
                || e.gk != 0
                || e.e1b_pm != 0
                || s.pl != 0
                || other
            {
                bail!("l2s требует e2 > 0 или e2t > 0; несовместим с s2, e2x, gk, e1b, pl, jw, mk, ek, xb, e1t, pw");
            }
            if e.l2s_pm >= e.s_pm {
                bail!("l2s < s (тоньше стопа первой пачки, иначе ключ ничего не меняет)");
            }
        }
        // TK-985 (`s1`): lot 1's stop while lot 2 is pending — a plain `e2` second entry; lot 1 alone carries it, the lot-2 fill ends it
        if e.s1_pm < 0 {
            bail!("s1 ≥ 0");
        }
        if e.s1_pm > 0 {
            if !e.split()
                || e.e2x_bp > 0
                || e.s2
                || e.gk != 0
                || e.e1b_pm != 0
                || e.l2s_pm != 0
                || e.rt_d1
                || e.lq != 0
                || e.xe != 0
                || e.x2 != 0
                || e.x2c != 0
                || s.pl != 0
                || other
            {
                bail!("s1 требует e2 > 0 или e2t > 0; несовместим с s2, e2x, gk, e1b, l2s, rd, lq, xe, x2, x2c, pl, jw, mk, ek, xb, e1t, pw");
            }
            if e.s1_pm >= e.s_pm {
                bail!("s1 < s (тоньше стопа первой пачки, иначе ключ ничего не меняет)");
            }
        }
        if e.gk == 0 {
            if (e.gs_pct, e.gp) != (25, 0) {
                bail!("gs, gp — части лесенки первой пачки: требуют gk > 0");
            }
            return Ok(());
        }
        if !(2..=8).contains(&e.gk) {
            bail!("gk ∈ [2, 8] (ступеней лесенки)");
        }
        if !(1..=99).contains(&e.gs_pct) || i64::from(e.gk - 1) * e.gs_pct >= 100 {
            bail!("gs ∈ [1, 99] и (gk − 1)·gs < 100 (ступени ближе стопа)");
        }
        if e.gp > 3 {
            bail!("gp ∈ {{0, 1, 2, 3}} (растут, поровну, удвоение, убывают)");
        }
        if other {
            bail!("gk несовместим с jw, mk, ek, xb, e1t, pw");
        }
        if !e.tape_entry() {
            bail!("gk требует ew > 0 (вход по ленте)");
        }
        if !e.split() {
            bail!("gk требует второй вход (e2 > 0 или e2t > 0): лесенка — у первой пачки");
        }
        if e.s_pm <= 0 {
            bail!("gk требует s > 0 (шаг ступени — доля стопа)");
        }
        Ok(())
    }

    /// TK-677: `e2t` — instead of `e2`, by the tape; `w2`, `s2` — only with the second entry switched on (a key without it is a typo, not «off»).
    fn validate_split(&self) -> Result<()> {
        let e = &self.exit;
        if e.e2t < 0 {
            bail!("e2t ≥ 0");
        }
        if e.e2t > 0 && e.e2_pm > 0 {
            bail!("e2t несовместим с e2 (одно правило второго входа)");
        }
        if e.e2t > 0 && !e.tape_entry() {
            bail!("e2t требует ew > 0 (вход по ленте)");
        }
        if !(0..=500).contains(&e.e2x_bp) {
            bail!("e2x ∈ [0, 500] bps (лот 2 — стоп-заявка за уровнем)");
        }
        if !(0..=7).contains(&e.xc) || !(0..=2).contains(&e.xp) {
            bail!("xc ∈ [0, 7] (маска: 1 возврат, 2 трейл, 4 стоп), xp ∈ [0, 2]");
        }
        if !(0..=1000).contains(&e.rnt_pm)
            || !(0..=1000).contains(&e.rns_pm)
            || !(0..=1000).contains(&e.lvs_pm)
        {
            bail!("rnt, rns, lvs ∈ [0, 1000] тысячных процента (0 — выкл.; 100 = 0,10 %)");
        }
        if !(0..=95).contains(&e.fp_pct) {
            bail!("fp ∈ [0, 95] % лота (0 — выкл.)");
        }
        if e.fp_pct == 0 && e.far_opts() {
            bail!("fz, fza, fzr, fzf, fzt, fzs, fpl, fzb, fzbl, fzy, fzm требуют fp > 0 (дальняя часть лота)");
        }
        if e.fp_pct > 0 {
            if e.q_pct > 100 - e.fp_pct {
                bail!("fp: q ≤ 100 − fp (тейки основной части сохраняют абсолютные размеры)");
            }
            if !(0..=100_000).contains(&e.fzs_pm) {
                bail!("fzs ∈ [0, 100] % (0 — стоп лота)");
            }
            if !(0..=1_000_000).contains(&e.fz_m)
                || !(-1..=1_000_000).contains(&e.fza_m)
                || !(0..=1_000_000).contains(&e.fzr_m)
                || !(-1..=100_000).contains(&e.fzf_pm)
                || !(0..=100_000).contains(&e.fzt_min)
            {
                bail!("fz, fzr ∈ [0, 1 000 000] тысячных NATR; fza ∈ [−1, 1 000 000] (−1 — без трейла); fzf ∈ [−1, 100 000] тыс. % (−1 — без возврата); fzt ∈ [0, 100 000] мин");
            }
            // TK-929
            if !matches!(e.fpl, 0 | 2)
                || !(0..=1_000_000).contains(&e.fzb_m)
                || !(0..=1_000_000).contains(&e.fzbl_m)
                || (e.fzbl_m > 0 && e.fzbl_m >= e.fzb_m)
                || !(0..=100_000).contains(&e.fzy_pm)
                || !(-100_000..=0).contains(&e.fzm_pm)
            {
                bail!("fpl ∈ {{0, 2}}; fzb, fzbl ∈ [0, 1 000 000] тысячных NATR, fzbl < fzb; fzy ∈ [0, 100] %; fzm ∈ [−100, 0] %");
            }
            if e.fza_m > 0 && e.fzr_m == 0 && e.r_m <= 0 {
                bail!("fza > 0 требует fzr > 0 или rr > 0");
            }
            if self.mk > 0 || e.tn_pct != 0 || e.tj_m != 0 || e.tpp || e.trp || e.tl != 0 {
                bail!("fp несовместим с mk, tn, tj, tpp, trp, tl (дальняя часть — отдельный лот со своим тейком по NATR и трейлом в NATR)");
            }
        }
        // TK-870 (`rm`, `rx`): the maker return exit
        if e.rm > 5 || e.rx_pm < 0 {
            bail!("rm ∈ [0, 5] тиков сквозь цену; rx ≥ 0");
        }
        if e.rm == 0 && e.rx_pm != 0 {
            bail!("rx требует rm > 0");
        }
        if e.rm > 0 {
            if e.rx_pm == 0 || e.rt_f_pm == 0 {
                bail!("rm требует rx > 0 и rf > 0 (возврат за уровень)");
            }
            if e.tl != 0 || e.xp != 0 || e.fp_pct != 0 || self.mk != 0 {
                bail!("rm несовместим с tl, xp, fp, mk");
            }
        }
        if e.e2x_bp > 0 {
            if e.e2_pm <= 0 || e.e2t != 0 {
                bail!("e2x заменяет лимитку e2: требует e2 > 0 и e2t = 0");
            }
            if self.mk > 0 || e.e1t != 0 || e.gk != 0 || e.jw_pct != 0 || self.sig.pl != 0 {
                bail!("e2x несовместим с mk, e1t, gk, jw, pl (второй лот — стоп-заявка, не лимитка у уровня)");
            }
        }
        if !e.split() && (e.w2_pct != 50 || e.s2) {
            bail!("w2, s2 требуют второй вход (e2 > 0 или e2t > 0)");
        }
        if !(5..=95).contains(&e.w2_pct) {
            bail!("w2 ∈ [5, 95] (% ставки во втором лоте)");
        }
        if e.s2 && e.sn_m != 0 {
            bail!("s2 (общий стоп позиции) несовместим с sn (NATR-стоп лота)");
        }
        Ok(())
    }

    /// TK-688: `e1t` — entry by one limit order before the level (В-178): `0 ≤ e1t ≤ 1000` ticks, beyond the level it is not registered.
    fn validate_e1t(&self) -> Result<()> {
        let e = &self.exit;
        if !(0..=1000).contains(&e.e1t) {
            bail!("e1t ∈ [0, 1000] (тики до уровня; за уровнем не регистрируется, В-178)");
        }
        if e.e1t != 0 && !e.tape_entry() {
            bail!("e1t требует ew > 0 (вход по ленте)");
        }
        if e.e1t != 0 && (self.mk > 0 || self.ek > 0 || self.xb > 0 || e.split()) {
            bail!("e1t несовместим с mk, ek, xb, e2, e2t (вся ставка одной лимитной заявкой)");
        }
        Ok(())
    }

    /// TK-747: `lm`, `lz` (levels without averaging, zakol), `pp` (any minute pierce) and `fw` (owner freshness); a key without its prerequisite is a typo, not «off».
    fn validate_owner_rules(&self) -> Result<()> {
        let (lv, s) = (&self.sig.lv, &self.sig);
        if lv.lm > 1 {
            bail!("lm ∈ {{0, 1}} (0 — среднее пивотов, 1 — ближний непроколотый пивот)");
        }
        if lv.lm != 0 && lv.pk {
            bail!("lm = 1 несовместим с pk: прокол основного уровня — ключ pp");
        }
        if (lv.lm != 0 || lv.lz) && lv.lx != 0 {
            bail!("lm, lz действуют на пивотные уровни: требуют lx = 0");
        }
        if lv.lz && lv.n != 2 {
            bail!("lz (закол двух пивотов) требует n_bounce = 2");
        }
        if lv.li && lv.lm == 0 {
            bail!("li (целостность сетапа) требует lm = 1");
        }
        if lv.pp && lv.pk {
            bail!("pp (любой прокол) заменяет pk: ключи несовместимы");
        }
        if lv.lr && lv.lm == 0 {
            bail!("lr (непроколотые пивоты возвращаются в свободные) требует lm = 1");
        }
        if lv.kd > 1 {
            bail!(
                "kd: 0 база (пробитый пивот выбрасывается; 2 — то же) | 1 запрет зоны на l суток"
            );
        }
        if lv.kd != 0 && lv.lm == 0 {
            bail!("kd = 1 (проколотый пивот — уровня нет) требует lm = 1");
        }
        if lv.bt && !(lv.pp || lv.lm != 0 || lv.lz || s.fw_min > 0) {
            bail!("bt (шаг цены биржи (Binance USD-M)) влияет только на допуски lm, lz, pp, fw: нужен один из них");
        }
        if (s.fq_min > 0) != (s.fq_b_pm > 0) || s.fq_b_pm < 0 {
            bail!("fq (проторговка у уровня, мин) и fqb (полоса, %) задаются вместе: оба > 0 или оба 0");
        }
        if (s.ra_pm > 0 && s.ra_w == 0) || s.ra_pm < 0 {
            bail!("ra (резкий подход, %) требует raw > 0 (окно, мин); ra ≥ 0");
        }
        if s.ra_w > 1440 || s.fq_min > 1440 {
            bail!("fq, raw ≤ 1440 мин");
        }
        if s.ft > 2 || s.fc > 2 {
            bail!("ft, fc ∈ {{0, 1, 2}} (ft: 1 шаг цены, 2 полоса tau, 0 выкл.; fc: 1 на уровне, 2 за допуском, 0 выкл.)");
        }
        if s.fw_min == 0 {
            if s.ft != 1 || s.fc != 1 {
                bail!("ft, fc — части правила fw: требуют fw > 0");
            }
            if s.fx_min != 0 {
                bail!("fx (максимум минут от пивота) — часть правила fw: требует fw > 0");
            }
            return Ok(());
        }
        if s.fr_h_min != 0 {
            bail!("fw > 0 требует fh = 0 (правило (а) «касание за 4 ч» выкл.); fm = 0 — доли проторговки нет");
        }
        if s.fw_min > s.fr_k {
            bail!("fw ≤ fk (окно проторговки не короче ожидания после постановки)");
        }
        if s.fx_min != 0 && s.fx_min < s.fw_min {
            bail!("fx ≥ fw (максимум от пивота не меньше минимума): иначе вход невозможен");
        }
        Ok(())
    }

    /// TK-697 D № 1: `lk` ∈ 2…8, `ld` ∈ 1…30 are set explicitly (there are no defaults — the grid cannot be filled in silently), `lsl` ∈ 0…100 (NATR60 per hour, 0 — no limit) —
    /// exactly with `lx = 4`; a key without `lx = 4` is a typo, not «off». `ap ≠ 0` is incompatible: `came_from_above` compares the history of the day with one level price,
    /// which is undefined for a moving line.
    fn validate_line(&self) -> Result<()> {
        let lv = &self.sig.lv;
        if lv.lx != 4 {
            if lv.lk != 0 || lv.ld != 0 || lv.lsl_m != 0 {
                bail!("lk, ld, lsl требуют lx = 4 (наклонная линия)");
            }
            return Ok(());
        }
        if !(2..=8).contains(&lv.lk) {
            bail!("lx = 4 требует lk ∈ 2…8 (число точек линии)");
        }
        if !(1..=30).contains(&lv.ld) {
            bail!("lx = 4 требует ld ∈ 1…30 (давность старшей точки, сутки)");
        }
        if !(0..=100_000).contains(&lv.lsl_m) {
            bail!("lsl ∈ [0, 100] (предел наклона, NATR60 в час; 0 — без предела)");
        }
        if self.sig.ap != 0 {
            bail!("ap ≠ 0 несовместим с lx = 4 (подход «сверху» сравнивает историю с одной ценой уровня)");
        }
        Ok(())
    }

    /// TK-1038: `rw` (the return exit paused / loosened from the break print) and `rre` (the re-sell on the retest) — a parameter of an off rule at a non-default value is a typo, not «off».
    fn validate_rw_rre(&self) -> Result<()> {
        let (e, o) = (&self.exit, &self.port);
        if e.rw_min > 0 {
            if e.rt_f_pm == 0 {
                bail!("rw (пауза возврата от пробоя) требует rf > 0");
            }
            if e.rw_d_pm <= 0 {
                bail!("rwd > 0 (глубина пробоя, % уровня)");
            }
            if e.rw_t_pm < -1000 {
                bail!("rwt ≥ -1 (-1 — возврат выключен в окне)");
            }
        } else if e.rw_d_pm != 1000 || e.rw_t_pm != 500 {
            bail!("rwd, rwt требуют rw > 0");
        }
        if e.rre > 2 {
            bail!("rre ∈ {{0, 1, 2}}");
        }
        if e.rre > 0 {
            if e.rre_w_min < 1 {
                bail!("rrw ≥ 1 (жизнь лимитки, мин от пробоя)");
            }
            if e.rre_d_pm < 0 || e.rre_b_pm <= 0 || e.rre_z_pm < 0 || e.rre_n_m < 0 {
                bail!("rrd ≥ 0, rrb > 0, rrz ≥ 0, rrn ≥ 0");
            }
            if e.rre_d_pm >= e.rre_b_pm {
                bail!("rrd должен быть меньше глубины пробоя rrb");
            }
            if o.pw_ms != 0 || o.zn != 0 || o.sre != 0 {
                bail!("rre несовместим с pw, zn, sre");
            }
            if e.lq > 0 || e.xe > 0 {
                bail!("rre несовместим с lq, xe");
            }
        } else if e.rre_d_pm != 300
            || e.rre_w_min != 15
            || e.rre_b_pm != 1000
            || e.rre_z_pm != 0
            || e.rre_n_m != 0
        {
            bail!("rrd, rrw, rrb, rrz, rrn требуют rre > 0");
        }
        Ok(())
    }

    /// TK-697: `tn` ∈ [0, 100] (0 — off), `tno` ≥ 0 and only together with `tn > 0` (an offset without a share is a typo, not «off»).
    fn validate_tn(&self) -> Result<()> {
        let e = &self.exit;
        if !(0..=100).contains(&e.tn_pct) {
            bail!("tn ∈ [0, 100] (% позиции у первого тейка у следующего уровня; 0 — выкл.)");
        }
        if e.tno_m < 0 {
            bail!("tno ≥ 0 (отступ тейка от следующего уровня внутрь, NATR)");
        }
        if e.tn_pct == 0 && e.tno_m != 0 {
            bail!("tno требует tn > 0 (тейк у следующего уровня)");
        }
        Ok(())
    }

    /// TK-676: the stop from volatility (`vf/vs/va/vb/vp/v0/vm/vz/vr`) — a parameter is set exactly for its own form; a key without `vf` is a typo, not «off».
    fn validate_vol(&self) -> Result<()> {
        let e = &self.exit;
        if e.vf == 0 {
            if e.vs != 0
                || e.va_m != 0
                || e.vb_pm != 0
                || e.vp_m != 0
                || e.v0_pm != 0
                || e.vm_pm != 500
                || e.vz != 0
                || e.vr_m != 0
            {
                bail!("vs/va/vb/vp/v0/vm/vz/vr требуют vf > 0 (стоп от волатильности)");
            }
            return Ok(());
        }
        if e.vf > 4 {
            bail!("vf ∈ {{0, 1, 2, 3, 4}}");
        }
        if !((1..=8).contains(&e.vs) || (e.vs == VOL_COL && e.vsc.is_some())) {
            bail!("vs ∈ 1…8 (NATR 5/15/30/60, реализованная 5/15/30/60)");
        }
        if e.va_m <= 0 || e.vm_pm < 0 || e.vr_m < 0 {
            bail!("va > 0, vm ≥ 0, vr ≥ 0");
        }
        for (f, v, name) in [(2u8, e.vb_pm, "vb"), (3, e.vp_m, "vp"), (4, e.v0_pm, "v0")] {
            if e.vf == f && v <= 0 {
                bail!("vf={f} требует {name} > 0");
            }
            if e.vf != f && v != 0 {
                bail!("{name} задан при vf={}", e.vf);
            }
        }
        if (e.vz != 0) != (e.vr_m != 0) {
            bail!("vz и vr задаются вместе");
        }
        let vz_ok = (1..=8).contains(&e.vz) || (e.vz == VOL_COL && e.vzc.is_some());
        if e.vz != 0 && (!vz_ok || (e.vz, e.vzc) == (e.vs, e.vsc)) {
            bail!("vz ∈ 1…8 и ≠ vs");
        }
        if e.sn_m != 0 {
            bail!("vf несовместим с sn (одно расстояние стопа от волатильности)");
        }
        Ok(())
    }

    /// TK-681: the source of the liveness filter (`nf`) and the entry zone from volatility (`ev/ea/el/eh`); a key without `ev` is a typo, not «off».
    fn validate_zone(&self) -> Result<()> {
        let s = &self.sig;
        if s.nf > 8 || (s.ev > 8 && !(s.ev == VOL_COL && s.evc.is_some())) {
            bail!("nf, ev ∈ 0…8 (0 — выкл.; NATR 5/15/30/60, реализованная 5/15/30/60)");
        }
        // TK-738: the RV60 cap and the UTC hour window; `hr` without `hw` is a typo, not «off»
        if s.vx_pm < 0 {
            bail!("vx ≥ 0 (потолок RV60, проценты цены; 0 — выкл.)");
        }
        // TK-756: NATR squeeze; `nr`, `nb` without `nq` is a typo, not «off»
        if s.nq > 2 {
            bail!("nq ∈ {{0, 1, 2}} (0 — выкл., 1 — r к базе nb минут, 2 — rlife)");
        }
        if s.nq == 0 && (s.nr_m != 0 || s.nb != 1440) {
            bail!("nr, nb требуют nq > 0 (сжатие NATR)");
        }
        if s.nq > 0 && !(1..=10_000).contains(&s.nr_m) {
            bail!("nr ∈ 0,001…10 (доля: r ≤ nr; прежняя запись ×1000 — 10…10000)");
        }
        if !matches!(s.nb, 1440 | 4320) || (s.nq == 2 && s.nb != 1440) {
            bail!("nb ∈ {{1440, 4320}} и только при nq = 1");
        }
        if !(0..=1440).contains(&s.hw_min) || !(0..1440).contains(&s.hr_min) {
            bail!("hr ∈ [0; 24) ч, hw ∈ [0; 24] ч (0 — выкл.)");
        }
        if s.hw_min == 0 && s.hr_min != 0 {
            bail!("hr требует hw > 0 (окно часа UTC)");
        }
        if s.ev == 0 {
            if s.ea_m != 0 || s.el_pm != 50 || s.eh_pm != 1000 {
                bail!("ea/el/eh требуют ev > 0 (зона входа от волатильности)");
            }
            return Ok(());
        }
        if s.ea_m <= 0 || s.el_pm <= 0 || s.el_pm > s.eh_pm {
            bail!("ev требует ea > 0 и 0 < el ≤ eh");
        }
        Ok(())
    }

    /// §13.21: the NATR stop (`sn/sg/sb/sr/sd`), the take step (`tj`), the features filter (`fa/fo/fv`).
    fn validate_v21(&self) -> Result<()> {
        let e = &self.exit;
        if e.sn_m < 0 || e.sb_m < 0 || e.sr_m < 0 || e.sd_m < 0 || e.tj_m < 0 {
            bail!("sn, sb, sr, sd, tj ≥ 0");
        }
        if e.sg > 3 {
            bail!("sg ∈ {{0, 1, 2, 3}}");
        }
        if e.tl > 2 {
            bail!("tl ∈ {{0, 1, 2}}");
        }
        if e.sn_m == 0 && (e.sg != 0 || e.sb_m != 0 || e.sr_m != 0 || e.sd_m != 0) {
            bail!("sg/sb/sr/sd требуют sn > 0 (NATR-стоп)");
        }
        if e.sn_m > 0 && e.natr_src != 0 {
            bail!("sn требует ns = 0: NATR стопа — закрытая минутка t−1");
        }
        // a parameter of a family is set exactly for its own family: a key without a family (or a family without a key) is a typo, not «off»
        let fam = [(1u8, e.sb_m, "sb"), (2, e.sr_m, "sr"), (3, e.sd_m, "sd")];
        for (g, v, name) in fam {
            if e.sg == g && v == 0 {
                bail!("sg={g} требует {name} > 0");
            }
            if e.sg != g && v != 0 {
                bail!("{name} задан при sg={}", e.sg);
            }
        }
        let fl = &self.filt;
        if fl.on() {
            if !fl
                .name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_')
            {
                bail!("fa: имя признака — буквы, цифры, «_»: {}", fl.name);
            }
            let (Some(_), Some(v)) = (fl.hi, fl.v) else {
                bail!("fa требует fo (lo|hi) и fv (число)");
            };
            if !v.is_finite() {
                bail!("fv должен быть конечным числом");
            }
        } else if fl.hi.is_some() || fl.v.is_some() {
            bail!("fo/fv без fa");
        }
        // TK-870 (`fu`): the dropped candidate uses up the level of the portfolio; it needs the plain tape entry and the level consumed by a trade
        if fl.fu {
            if !fl.on() {
                bail!("fu требует fa");
            }
            if self.mk != 0
                || self.ek != 0
                || self.xb != 0
                || e.e1t != 0
                || self.port.pw_ms != 0
                || !e.tape_entry()
            {
                bail!("fu несовместим с mk, ek, xb, e1t, pw и требует ew > 0");
            }
            if self.port.reentry != 0 || self.port.zn != 0 {
                bail!("fu требует reentry = 0 и zn = 0 (уровень гасит сделка)");
            }
        }
        Ok(())
    }
}

/// The line `<id> k=v k=v…` → (id, parameters).
pub fn parse_variant(line: &str) -> Result<(String, Params)> {
    parse_variant_on(line, &Params::base())
}

/// TK-776 (`--graph`): a variant line on top of the given base (the block graph); without a graph the base is `Params::base()`.
pub fn parse_variant_on(line: &str, base: &Params) -> Result<(String, Params)> {
    let mut it = line.split_whitespace();
    let Some(id) = it.next() else {
        bail!("пустая строка варианта");
    };
    let mut p = base.clone();
    for kv in it {
        let Some((k, v)) = kv.split_once('=') else {
            bail!("ожидалось ключ=значение: {kv}");
        };
        p.set(k, v)?;
    }
    p.validate()?;
    Ok((id.to_string(), p))
}
