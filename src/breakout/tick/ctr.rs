//! Счётчики фазы 1: `TickCtr` (по заданию) и диагностика прохода кандидатов `Diag` (строки журнала `breakout tick`).
//!
//! TK-809 (аудит E1): `Diag` — бывшие глобальные статики `PK_MINUTE_KILLED`, `FW_REJECT`, `FQ_REJECT`, `FQ_DIAG`, `FR_REJECTED`, `PB_KILLED`;
//! теперь передаётся явно (`CandOpts::diag`), параллельные прогоны в одном процессе не смешивают счётчики.

/// Диагностика прохода кандидатов (`candidates_group`); на кандидатов и сигналы не влияет. В кэш сигналов не пишется: при попадании в кэш
/// (диск или память `breakout serve`) фаза 1 не идёт и счётчики задания — нули, как у прежних статиков.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Diag {
    /// Опция `pk` (§13.11): уровни, убитые минутным проколом > τ, которых запрет ложного пробоя к этой минуте не убил (на число заданий группы).
    pub pk_minute_killed: u64,
    /// TK-747 (`fw`): отсев кандидат-минут по шагам свежести — [ожидание `fw` после постановки, нет касания, проторговка, окно `fx` истекло].
    pub fw_reject: [u64; 4],
    /// TK-761: отсев кандидат-минут, прошедших прочие правила: [нет проторговки `fq`, резкий подход `ra`].
    pub fq_reject: [u64; 2],
    /// TK-811 (`wm = 1`): отсев кандидат-минут слабого пробоя, прошедших прочие правила: [закол каскада `kc`, нет ноги с объёмом `ov`].
    pub weak_reject: [u64; 2],
    /// TK-761 (`fq > 0`): исход пивотных уровней, живых в периоде (минута ≥ `START_MIN`), — [дал кандидата; первым убит проколом (В-197: минутный `pp`, `why` 2/3) после цепи ≥ `fq`;
    /// проколот без цепи; первым убит отрывом дальше `fqb` после цепи; отрыв без цепи; не убит, отсев `fq` на подходе (цепь < `fq`); не убит, отсева `fq` нет].
    pub fq_diag: [u64; 7],
    /// Правило §13.14: кандидаты (уровень, минута), прошедшие прежние условия и отвергнутые правилом «свежий уровень».
    pub fr_rejected: u64,
    /// Опция `pb` (§13.13): уровни, убитые сделкой на уровне или за ним, которых запрет ложного пробоя к этой минуте не убил (на число заданий группы).
    pub pb_killed: u64,
    /// TK-832 (`sw`): перепробой после закола — [проколов (окон открыто), без возврата за `swr`, с возвратом, (б), (в), (а) рождено уровней, случай не в маске, глубже `swd`, (а) слишком поздно,
    /// кандидат-минут рождённых уровней, сигналов рождённых уровней (фаза 1, по заданию)].
    pub sw: [u64; 11],
}

impl Diag {
    /// Исход `fw_reject`: отсев — в счётчик своего шага; `true` — допущен.
    pub fn fw(&mut self, rej: Option<usize>) -> bool {
        if let Some(k) = rej {
            self.fw_reject[k] += 1;
        }
        rej.is_none()
    }

    pub fn add(&mut self, o: &Diag) {
        self.pk_minute_killed += o.pk_minute_killed;
        self.fr_rejected += o.fr_rejected;
        self.pb_killed += o.pb_killed;
        for (a, b) in self.sw.iter_mut().zip(o.sw) {
            *a += b;
        }
        for (a, b) in self.fw_reject.iter_mut().zip(o.fw_reject) {
            *a += b;
        }
        for (a, b) in self.fq_reject.iter_mut().zip(o.fq_reject) {
            *a += b;
        }
        for (a, b) in self.weak_reject.iter_mut().zip(o.weak_reject) {
            *a += b;
        }
        for (a, b) in self.fq_diag.iter_mut().zip(o.fq_diag) {
            *a += b;
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct TickCtr {
    pub cands: u64,
    pub signals: [u64; 2],
    pub missing_days: u64,
    /// §13.13: сигналов, пришедших в зону сверху (при `ap = 1` отвергнуты, при `ap = 2` помечены).
    pub ap_wrong: u64,
    /// TK-669 (`fg > 0`): приостановки уровней по источнику — `pk`, `pb`, `ban` (первый сработавший по порядку в коде) и снятые приостановки.
    pub fg: [u64; 4],
    /// Диагностика прохода кандидатов; у группы заданий с одним состоянием уровня — на первом задании группы (печатается только сумма).
    pub diag: Diag,
    /// TK-855 (`P42_WATCH`): `Some` — collect levels alive at the coin's last data minute (`(номер монеты, уровень)`, coins in order); `None` — off.
    /// Not in the signal cache (`P42_WATCH` refuses `--sig-cache` and the resident engine).
    pub watch: Option<Vec<(u16, super::cands::Watch)>>,
}

impl TickCtr {
    pub fn add(&mut self, o: &TickCtr) {
        self.cands += o.cands;
        self.missing_days += o.missing_days;
        self.ap_wrong += o.ap_wrong;
        for h in 0..2 {
            self.signals[h] += o.signals[h];
        }
        for k in 0..4 {
            self.fg[k] += o.fg[k];
        }
        self.diag.add(&o.diag);
        if let Some(w) = &o.watch {
            self.watch.get_or_insert_with(Vec::new).extend_from_slice(w);
        }
    }
}
