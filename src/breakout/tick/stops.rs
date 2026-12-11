//! Фаза 2, стопы позиции: стоп по NATR, лесенка шагов, трейл `ad`, защиты `Guard` (TK-789).

use super::plan::LevelCtx;
use super::stuck::SkCtx;
use crate::breakout::data::SCALE;
use crate::breakout::params::ExitCfg;
use crate::breakout::trade::ExitKind;
use std::collections::VecDeque;

pub(super) const NONE_MS: i64 = i64::MIN;

/// §13.21 (`sn`): NATR-стоп лота. Расстояние `d = clamp(k0·NATR·g, 0,5 %, S_жёсткий)` от цены входа; NATR — закрытая минутка `t−1`
/// (`exit_natr` при `ns = 0`), заморожен на входе. Уровень стопа пересчитывается на каждой сделке (`g` зависит от времени и числа тейков `j`).
pub(super) struct NatrStop {
    pub(super) k0_m: i64,
    pub(super) sg: u8,
    pub(super) sb_m: i64,
    pub(super) sr_m: i64,
    pub(super) sd_m: i64,
    /// `|e|·NATR` (e8): расстояние в NATR → цена = `unit·x/(SCALE·1000)` при `x` в тысячных NATR.
    pub(super) unit: i128,
    /// Зажим дистанции: 0,5 % и жёсткий стоп S от цены входа (цена ×1e8).
    pub(super) lo: i64,
    pub(super) hi: i64,
    pub(super) entry_ms: i64,
}

/// Доля NATR-стопа в 0,5 % цены входа (нижний зажим), тысячные процента.
pub(super) const NATR_STOP_MIN_PM: i64 = 500;
const HOUR_MS: i128 = 3_600_000;

impl NatrStop {
    /// Расстояние стопа от цены входа (цена ×1e8) на сделке в `ms`, когда исполнено `j` тейков.
    pub(super) fn dist(&self, ms: i64, j: usize) -> i64 {
        let nat = self.unit * i128::from(self.k0_m) / (i128::from(SCALE) * 1000);
        let d = match self.sg {
            1 => {
                let dt = i128::from((ms - self.entry_ms).max(0));
                nat * (1000 * HOUR_MS + i128::from(self.sb_m) * dt) / (1000 * HOUR_MS)
            }
            2 => {
                let g = (self.sr_m as f64 / 1000.0).powi(j.min(i32::MAX as usize) as i32);
                (nat as f64 * g) as i128
            }
            3 => nat * (1000 + i128::from(self.sd_m) * j as i128) / 1000,
            _ => nat,
        };
        // верхняя граница главнее нижней: при S < 0,5 % жёсткий стоп и так ближе
        d.max(i128::from(self.lo)).min(i128::from(self.hi)) as i64
    }
}

/// §13.21 (`tj`): пересчёт оставшихся ступеней лестницы тейков после исполнения тейков.
pub(super) struct StepLadder {
    pub(super) delta_m: i64,
    /// Исходные множители ступеней, тысячные NATR (`tp_mult_m`).
    pub(super) mults: Vec<i64>,
    pub(super) unit: i128,
}

/// TK-799: наибольшая сила пивота `tk` — окно `2·tk + 1` закрытых баров в кольце фиксированного размера.
const AD_MAX_K: usize = 10;
const AD_RING: usize = 2 * AD_MAX_K + 1;

/// TK-799 (`tw`): адаптивный трейл — бары из сделок после входа (длинная рама: «низ» бара — худшая для позиции цена) и показатель режима.
/// Память фиксирована: кольцо низов последних `2·tk + 1` закрытых баров.
pub(super) struct AdTrail {
    pub(super) mode: u8,
    /// Режим 1: доля отдачи хода ×1000.
    pub(super) g_m: i64,
    pub(super) bar_ms: i64,
    /// Текущий бар: номер (мс / `bar_ms`; `i64::MIN` — ещё нет), верх, низ, закрытие.
    pub(super) bar: i64,
    pub(super) hi: i64,
    pub(super) lo: i64,
    pub(super) close: i64,
    /// Закрытие предыдущего закрытого бара (истинный диапазон); `i64::MIN` — нет.
    pub(super) prev_close: i64,
    /// Режим 2: сила пивота, кольцо низов закрытых баров, их число, отступ за пивот (цена).
    pub(super) k: usize,
    pub(super) ring: [i64; AD_RING],
    pub(super) n: usize,
    pub(super) buf: i64,
    /// Режим 3: ATR (цена ×1, ×1000 для точности деления), период.
    pub(super) atr_k: i128,
    pub(super) atr_n: i128,
    /// Режим 4: шаг расстояния на тейк ×1000.
    pub(super) step_m: i64,
    /// Режим 3: множитель ATR (`rr`) ×1000.
    pub(super) rr_m: i64,
}

impl AdTrail {
    pub(super) fn new(ex: &ExitCfg, unit: i64) -> Option<AdTrail> {
        if ex.tw == 0 {
            return None;
        }
        let bar_min = if ex.tbm > 0 { ex.tbm } else { 1 };
        let atr_n = if ex.tan > 0 { ex.tan } else { 30 };
        Some(AdTrail {
            mode: ex.tw,
            g_m: ex.tg_m,
            bar_ms: bar_min * 60_000,
            bar: i64::MIN,
            hi: 0,
            lo: 0,
            close: 0,
            prev_close: i64::MIN,
            k: (ex.tk.clamp(1, AD_MAX_K as i64)) as usize,
            ring: [0; AD_RING],
            n: 0,
            buf: (i128::from(unit) * i128::from(ex.tsx_m) / 1000) as i64,
            atr_k: i128::from(unit) * 1000,
            atr_n: i128::from(atr_n),
            step_m: ex.tsd_m,
            rr_m: ex.r_m,
        })
    }

    /// Сделка `p` (рама) в `ms`: закрывает прежний бар, если начался новый. Возвращает низ подтверждённого на этой сделке пивота (режим 2).
    pub(super) fn on_tick(&mut self, ms: i64, p: i64) -> Option<i64> {
        let b = ms.div_euclid(self.bar_ms);
        if b == self.bar {
            self.hi = self.hi.max(p);
            self.lo = self.lo.min(p);
            self.close = p;
            return None;
        }
        let piv = if self.bar != i64::MIN {
            self.close_bar()
        } else {
            None
        };
        self.bar = b;
        (self.hi, self.lo, self.close) = (p, p, p);
        piv
    }

    pub(super) fn close_bar(&mut self) -> Option<i64> {
        // режим 3: истинный диапазон и среднее Уайлдера
        let tr = match self.prev_close {
            i64::MIN => self.hi - self.lo,
            c => self.hi.max(c) - self.lo.min(c),
        };
        self.atr_k += (i128::from(tr) * 1000 - self.atr_k) / self.atr_n;
        self.prev_close = self.close;
        // режим 2: низ бара в кольцо; центр окна `2k + 1` — пивот, если он строго ниже k баров до и не выше k баров после
        self.ring[self.n % AD_RING] = self.lo;
        self.n += 1;
        let w = 2 * self.k + 1;
        if self.mode != 2 || self.n < w {
            return None;
        }
        let at = |j: usize| self.ring[(self.n - w + j) % AD_RING];
        let c = at(self.k);
        let left = (0..self.k).all(|j| at(j) > c);
        let right = (self.k + 1..w).all(|j| at(j) >= c);
        (left && right).then_some(c)
    }

    pub(super) fn atr(&self) -> i64 {
        (self.atr_k / 1000) as i64
    }
}

/// Состояние позиции в длинной раме; сделки подаются по одной.
/// TK-789 (P-42 §13.88): защиты от стопа 4 % — выходы раньше стопа (рама: против позиции — вниз, `p < e` — убыток).
/// `lt` — непрерывное время в убытке до касания; `av` — уход против от лучшей цены окна `aw` с до касания; `sx` — ситуационный стоп TK-786.
pub(super) struct Guard {
    pub(super) e: i64,
    /// `lt`: мс непрерывного убытка (0 — выкл.) и начало текущего отрезка убытка.
    pub(super) lt_ms: i64,
    pub(super) loss_since: i64,
    /// `av`: расстояние (цена, рама; 0 — выкл.), окно (мс) и монотонная очередь максимумов окна `(мс, цена)`.
    pub(super) av_d: i64,
    pub(super) aw_ms: i64,
    pub(super) av_q: VecDeque<(i64, i64)>,
    /// `ax`: расстояние от входа (цена; 0 — выкл.).
    pub(super) ax_d: i64,
    /// `sx`: расстояние `sxk`·NATR (цена; 0 — выкл. или контекст не тот), конец окна (мс), текущая секунда и цена её последней сделки.
    pub(super) sx_d: i64,
    pub(super) sx_end: i64,
    pub(super) sec: i64,
    pub(super) sec_px: i64,
    /// TK-999 (`sk`): the stuck-position rule's state (armed by `stuck::arm`; `tau = 0` — not armed): a few `i64`, advanced per trade until the decision moment.
    pub(super) sk: SkCtx,
}

impl Guard {
    pub(super) fn new(
        s: i64,
        e: i64,
        entry_ms: i64,
        ex: &ExitCfg,
        lc: Option<&LevelCtx>,
        natr: i64,
    ) -> Option<Box<Guard>> {
        if !ex.guard_opts() {
            return None;
        }
        let ea = i128::from(e.abs());
        // `sx`: контекст на входе — цена дальше `sx` % от экстремума 24 ч против направления сделки (шорт: над минимумом; лонг: под максимумом)
        let far24 = lc.is_some_and(|l| {
            let x = i128::from(l.ext24.abs());
            let k = 100_000 + i128::from(ex.sx_pm);
            l.ext24 != 0
                && if s < 0 {
                    ea * 100_000 >= x * k
                } else {
                    x * 100_000 >= ea * k
                }
        });
        let sx_d = if ex.sx_pm > 0 && far24 && natr > 0 {
            (ea * i128::from(natr) * i128::from(ex.sxk_m) / (i128::from(SCALE) * 1000)) as i64
        } else {
            0
        };
        Some(Box::new(Guard {
            e,
            lt_ms: ex.lt_min * 60_000,
            loss_since: NONE_MS,
            av_d: (ea * i128::from(ex.av_bps) / 10_000) as i64,
            aw_ms: ex.aw_s * 1000,
            av_q: VecDeque::new(),
            ax_d: (ea * i128::from(ex.ax_pm) / 100_000) as i64,
            sx_d,
            sx_end: entry_ms + ex.sxw_min * 60_000,
            sec: NONE_MS,
            sec_px: 0,
            sk: lc.map_or_else(SkCtx::default, |l| l.sk),
        }))
    }

    /// Сделка `(ms, p)` после стопов и тейков; `before` — касания уровня ещё не было. `Some` — выход на этой сделке.
    pub(super) fn on_trade(&mut self, ms: i64, p: i64, before: bool) -> Option<ExitKind> {
        if self.sx_d > 0 {
            let sec = ms.div_euclid(1000);
            if self.sec != NONE_MS && sec > self.sec {
                // закрылся 1-с бар `self.sec` (цена закрытия — его последняя сделка); решение — на первой сделке следующей секунды
                let closed_in = (self.sec + 1) * 1000 <= self.sx_end;
                if closed_in && self.e - self.sec_px > self.sx_d {
                    return Some(ExitKind::Situational);
                }
                if !closed_in {
                    self.sx_d = 0;
                }
            }
            self.sec = sec;
            self.sec_px = p;
        }
        if !before {
            // the level was touched: the rule never fires
            self.sk.tau = 0;
            return None;
        }
        // TK-999 (`sk`): the state advances on every trade; the exit goes after the other protections (they come first on the decision trade)
        let sk_fire = self.sk.tau != 0 && self.sk.step(ms, p);
        if self.lt_ms > 0 {
            if p < self.e {
                if self.loss_since == NONE_MS {
                    self.loss_since = ms;
                }
                if ms - self.loss_since >= self.lt_ms {
                    return Some(ExitKind::LossTime);
                }
            } else {
                self.loss_since = NONE_MS;
            }
        }
        if self.ax_d > 0 && self.e - p >= self.ax_d {
            return Some(ExitKind::AgainstEntry);
        }
        if self.av_d > 0 {
            while self.av_q.back().is_some_and(|&(_, q)| q <= p) {
                self.av_q.pop_back();
            }
            self.av_q.push_back((ms, p));
            while self.av_q.front().is_some_and(|&(m, _)| m < ms - self.aw_ms) {
                self.av_q.pop_front();
            }
            if self.av_q.front().is_some_and(|&(_, q)| q - p >= self.av_d) {
                return Some(ExitKind::Adverse);
            }
        }
        sk_fire.then_some(ExitKind::StuckBusy)
    }
}
