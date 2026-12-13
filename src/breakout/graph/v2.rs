//! TK-776 V2 (arch-776v3 §1, §2, §4.5, §4.6): graph v2 — blocks with typed sockets and wires. The catalog of kinds `KINDS` is the single source
//! of truth for the engine and the page (`alpha breakout keys --json` → `catalog.json`). Lowering: `Params::off()` → block keys (a key's default is
//! `Params::base()`) → `vol` wires into the old keys (`natr_p`, `natr_exit_p`, `ev`, `vs`, `vz`), otherwise `ug`/`ue`; V3 — each exit socket has
//! its own unit (`utp`…`uxb`), sources `slope`/`vx`/`prio` (`ulsl`, `uvx`, `upr`), `ev`/`vs`/`vz` as text → `validate`.
//! All of it happens before the data is loaded: nothing new per event.

use super::{get, val_text, vol_spec, Ty};
use crate::breakout::data::{ColSpec, NATR_PERIODS, VOL_PERIODS};
use crate::breakout::params::Params;
use anyhow::{bail, Context, Result};
use serde_json::{json, Map, Value};
use Ty::{Flag, Hour, Int, LoHi, Milli, Musd, OptNum, Str};

/// Port type (§1): an output fits only a socket of the same type.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PortTy {
    Bars,
    Tape,
    Vol,
    Money,
    Price,
    Levels,
    Bool,
    Signal,
    Lot,
    Pos,
    Event,
    Trades,
}

impl PortTy {
    pub const ALL: [PortTy; 12] = [
        PortTy::Bars,
        PortTy::Tape,
        PortTy::Vol,
        PortTy::Money,
        PortTy::Price,
        PortTy::Levels,
        PortTy::Bool,
        PortTy::Signal,
        PortTy::Lot,
        PortTy::Pos,
        PortTy::Event,
        PortTy::Trades,
    ];

    pub fn name(self) -> &'static str {
        match self {
            PortTy::Bars => "bars",
            PortTy::Tape => "tape",
            PortTy::Vol => "vol",
            PortTy::Money => "money",
            PortTy::Price => "price",
            PortTy::Levels => "levels",
            PortTy::Bool => "bool",
            PortTy::Signal => "signal",
            PortTy::Lot => "lot",
            PortTy::Pos => "pos",
            PortTy::Event => "event",
            PortTy::Trades => "trades",
        }
    }

    fn colour(self) -> &'static str {
        match self {
            PortTy::Bars | PortTy::Tape => "grey",
            PortTy::Vol => "orange",
            PortTy::Money => "green",
            PortTy::Price => "blue",
            PortTy::Levels => "violet",
            PortTy::Bool => "yellow",
            PortTy::Signal => "white",
            PortTy::Lot | PortTy::Pos => "teal",
            PortTy::Event => "pink",
            PortTy::Trades => "slate",
        }
    }
}

/// Socket: `req` — required; `unless` — not required if the block's flag key = 1; `when` — required if the block key ≠ 0; `many` — many wires.
pub struct Sock {
    pub name: &'static str,
    pub ty: PortTy,
    pub req: bool,
    pub many: bool,
    pub unless: Option<&'static str>,
    pub when: Option<&'static str>,
}

/// Kind key: (key, value type, the «off» value as the text of the key string; `None` — as in `Params::base()`).
type Key = (&'static str, Ty, Option<&'static str>);

pub struct Kind {
    pub kind: &'static str,
    pub title: &'static str,
    pub group: &'static str,
    /// several blocks of this kind in the graph (only `vol` sources)
    pub multi: bool,
    /// the kind is required in the graph
    pub need: bool,
    pub ins: &'static [Sock],
    pub outs: &'static [(&'static str, PortTy)],
    keys: &'static [Key],
    /// keys the block writes itself (not parameters)
    fixed: &'static [(&'static str, &'static str)],
}

pub const GROUPS: &[&str] = &[
    "Источники",
    "Волатильность",
    "Уровни",
    "Сенсоры",
    "Входы",
    "Позиция",
    "Стопы",
    "Тейки",
    "Сопровождение",
    "Выходы",
    "Портфель",
];

/// Keys written by the `vol` wires (the rule «the old key, if it expresses the wire») and the V1 units; they are not among the block parameters.
pub const WIRED_KEYS: &[&str] = &[
    "natr_p",
    "natr_exit_p",
    "ug",
    "ue",
    "ev",
    "vs",
    "vz",
    "utp",
    "utr",
    "usn",
    "uls",
    "usl",
    "ucw",
    "utno",
    "unx",
    "uxb",
    "ulsl",
    "uvx",
    "upr",
];

use PortTy as P;

const fn s(name: &'static str, ty: PortTy) -> Sock {
    Sock {
        name,
        ty,
        req: true,
        many: false,
        unless: None,
        when: None,
    }
}

const fn o(name: &'static str, ty: PortTy) -> Sock {
    Sock {
        name,
        ty,
        req: false,
        many: false,
        unless: None,
        when: None,
    }
}

const fn unless(mut x: Sock, flag: &'static str) -> Sock {
    x.unless = Some(flag);
    x
}

const fn when(mut x: Sock, key: &'static str) -> Sock {
    x.when = Some(key);
    x
}

const fn many(mut x: Sock) -> Sock {
    x.many = true;
    x
}

const OK: &[(&str, PortTy)] = &[("ok", P::Bool)];
const VOL_OUT: &[(&str, PortTy)] = &[("vol", P::Vol)];
const LVL_OUT: &[(&str, PortTy)] = &[("levels", P::Levels)];
const BARS: &[Sock] = &[s("bars", P::Bars)];
const LVL: &[Sock] = &[s("levels", P::Levels)];
const LVL_BARS: &[Sock] = &[s("levels", P::Levels), s("bars", P::Bars)];
const POS: &[Sock] = &[s("pos", P::Pos)];
const TRADES: &[Sock] = &[s("trades", P::Trades)];
const POS_UNIT: &[Sock] = &[s("pos", P::Pos), s("unit", P::Vol)];
const POS_LVL_UNIT: &[Sock] = &[s("pos", P::Pos), s("levels", P::Levels), s("unit", P::Vol)];
const NONE: &[(&str, &str)] = &[];

const fn k(
    kind: &'static str,
    title: &'static str,
    group: &'static str,
    ins: &'static [Sock],
    outs: &'static [(&'static str, PortTy)],
    keys: &'static [Key],
) -> Kind {
    Kind {
        kind,
        title,
        group,
        multi: false,
        need: false,
        ins,
        outs,
        keys,
        fixed: NONE,
    }
}

const fn need(mut x: Kind) -> Kind {
    x.need = true;
    x
}

const fn vol(kind: &'static str, title: &'static str, keys: &'static [Key]) -> Kind {
    let mut x = k(kind, title, "Волатильность", BARS, VOL_OUT, keys);
    x.multi = true;
    x
}

/// Catalog of v2 kinds (arch-776v3 §2; the contract with the page — `graph-v2/kinds.md`, names do not change).
/// Keys of the `vol.*` sources are series parameters (`p`, `n`, `k`), not `Params` keys.
pub const KINDS: &[Kind] = &[
    k(
        "src.bars",
        "Минутки",
        "Источники",
        &[],
        &[("bars", P::Bars)],
        &[],
    ),
    k(
        "src.tape",
        "Лента сделок",
        "Источники",
        &[],
        &[("tape", P::Tape)],
        &[],
    ),
    k(
        "src.turnover",
        "Оборот",
        "Источники",
        BARS,
        &[("money", P::Money)],
        &[],
    ),
    vol("vol.natr", "NATR", &[("p", Int, None)]),
    vol("vol.rv", "Реализованная волатильность", &[("p", Int, None)]),
    vol("vol.atrw", "ATR Wilder", &[("p", Int, None)]),
    vol(
        "vol.bbw",
        "Ширина Боллинджера",
        &[("n", Int, None), ("k", Milli, None)],
    ),
    vol("vol.rng", "Диапазон N минут", &[("n", Int, None)]),
    k(
        "lvl.pivots",
        "Уровни: пивоты",
        "Уровни",
        BARS,
        LVL_OUT,
        &[
            ("tf", Int, None),
            ("k", Int, None),
            ("d", Milli, None),
            ("n_bounce", Int, None),
            ("tau", Milli, None),
            ("l_days", Int, None),
            ("pk", Flag, None),
            ("lm", Int, None),
            ("lz", Flag, None),
            ("pp", Flag, None),
            ("li", Flag, None),
            ("lr", Flag, None),
            ("bt", Flag, None),
        ],
    ),
    k(
        "lvl.source",
        "Уровни: вчера / неделя / профиль",
        "Уровни",
        BARS,
        LVL_OUT,
        &[("lx", Int, Some("0")), ("lw", Int, Some("0"))],
    ),
    Kind {
        fixed: &[("lx", "4")],
        ..k(
            "lvl.slant",
            "Уровни: наклонная по разворотам",
            "Уровни",
            &[s("bars", P::Bars), o("slope", P::Vol)],
            LVL_OUT,
            &[
                ("lk", Int, Some("0")),
                ("ld", Int, Some("0")),
                ("lsl", Milli, Some("0")),
            ],
        )
    },
    k(
        "line.minute",
        "Минутная наклонная",
        "Уровни",
        BARS,
        &[("price", P::Price)],
        &[
            ("jk", Int, None),
            ("jg", Int, None),
            ("ja", Int, None),
            ("jx", Milli, None),
            ("jd", Milli, None),
            ("jt", Int, Some("1")),
            ("jv", Int, Some("0")),
            ("jn", Int, Some("0")),
        ],
    ),
    k(
        "sens.live",
        "Живость",
        "Сенсоры",
        &[s("mera", P::Vol)],
        OK,
        &[("natr_min", Milli, Some("0")), ("nf", Int, Some("0"))],
    ),
    k(
        "sens.volcap",
        "Потолок волатильности",
        "Сенсоры",
        &[s("mera", P::Vol)],
        OK,
        &[("vx", Milli, Some("0"))],
    ),
    k(
        "sens.turn",
        "Оборот за час / сутки",
        "Сенсоры",
        &[s("turn", P::Money)],
        OK,
        &[
            ("t1h", Musd, Some("0")),
            ("t24", Musd, Some("0")),
            ("nc24", Int, Some("0")),
        ],
    ),
    k(
        "sens.squeeze",
        "Сжатие волатильности",
        "Сенсоры",
        BARS,
        OK,
        &[
            ("nq", Int, Some("0")),
            ("nr", Milli, Some("0")),
            ("nb", Int, Some("1440")),
        ],
    ),
    k(
        "sens.hours",
        "Часы торговли",
        "Сенсоры",
        &[],
        OK,
        &[("hr", Hour, Some("0")), ("hw", Hour, Some("0"))],
    ),
    k(
        "sens.window",
        "Окно от пивота",
        "Сенсоры",
        LVL,
        OK,
        &[
            ("fw", Int, Some("0")),
            ("fx", Int, Some("0")),
            ("ft", Int, Some("1")),
            ("fc", Int, Some("1")),
        ],
    ),
    k(
        "sens.touch",
        "Касание не старше",
        "Сенсоры",
        LVL_BARS,
        OK,
        &[("fh", Hour, Some("0"))],
    ),
    k(
        "sens.stand",
        "Стояние у уровня",
        "Сенсоры",
        LVL_BARS,
        OK,
        &[
            ("fk", Int, None),
            ("fm", Int, Some("0")),
            ("fb", Milli, None),
        ],
    ),
    k(
        "sens.consol",
        "Проторговка у уровня",
        "Сенсоры",
        LVL_BARS,
        OK,
        &[("fq", Int, Some("0")), ("fqb", Milli, Some("0"))],
    ),
    k(
        "sens.dead",
        "Проколотый пивот",
        "Сенсоры",
        LVL,
        OK,
        &[("kd", Int, Some("0"))],
    ),
    // removed — base values (`track`, `e`, `color` without «off»): required
    need(k(
        "sens.zone",
        "Зона входа",
        "Сенсоры",
        &[
            s("levels", P::Levels),
            s("bars", P::Bars),
            when(o("width", P::Vol), "ea"),
        ],
        OK,
        &[
            ("track", Milli, None),
            ("e", Milli, None),
            ("color", Flag, None),
            ("ea", Milli, None),
            ("el", Milli, None),
            ("eh", Milli, None),
        ],
    )),
    k(
        "sens.side",
        "Сторона подхода",
        "Сенсоры",
        LVL_BARS,
        OK,
        &[("ap", Int, Some("0"))],
    ),
    k(
        "sens.sharp",
        "Резкий подход",
        "Сенсоры",
        LVL_BARS,
        OK,
        &[("ra", Milli, Some("0")), ("raw", Int, Some("0"))],
    ),
    // TK-811: weak breakout (cascade zakol (a stab through the level), volume leg) — a candidate filter; off — `kc = 0`, `ov = 0`, parts at defaults
    k(
        "sens.weak",
        "Сигнал · слабый пробой",
        "Сенсоры",
        LVL_BARS,
        OK,
        &[
            ("kc", Int, Some("0")),
            ("kl", Milli, Some("0.2")),
            ("kh", Milli, Some("0.6")),
            ("kk", Int, Some("5")),
            ("kt", Milli, Some("0.1")),
            ("kw", Int, Some("120")),
            ("ov", Milli, Some("0")),
            ("ow", Int, Some("60")),
            ("ob", Int, Some("30")),
            ("om", Milli, Some("1")),
            ("wm", Int, Some("1")),
        ],
    ),
    k(
        "sens.false",
        "Ложный пробой",
        "Сенсоры",
        LVL_BARS,
        OK,
        &[
            ("f", Milli, None),
            ("r", Int, None),
            ("ban", Flag, Some("0")),
        ],
    ),
    k(
        "sens.kill",
        "Убийцы уровня",
        "Сенсоры",
        &[s("levels", P::Levels), when(o("mera", P::Vol), "fg")],
        OK,
        &[
            ("pb", Flag, Some("0")),
            ("fg", Milli, Some("0")),
            ("sw", Int, Some("0")),
            ("swr", Int, Some("60")),
            ("swd", Milli, Some("2")),
            ("swt", Int, Some("0")),
            ("swf", Int, Some("0")),
            ("swc", Int, Some("0")),
            ("swb", Int, Some("0")),
        ],
    ),
    k(
        "sens.feature",
        "Фильтр по признаку",
        "Сенсоры",
        &[],
        OK,
        &[
            ("fa", Str, None),
            ("fo", LoHi, None),
            ("fv", OptNum, None),
            ("fu", Flag, Some("0")),
        ],
    ),
    need(k(
        "sens.and",
        "И (допуск)",
        "Сенсоры",
        &[many(o("in", P::Bool)), s("levels", P::Levels)],
        &[("signal", P::Signal)],
        &[],
    )),
    k(
        "ent.tape",
        "Вход по ленте",
        "Входы",
        &[
            s("signal", P::Signal),
            s("tape", P::Tape),
            when(o("xb", P::Vol), "xb"),
        ],
        &[("lot", P::Lot)],
        &[
            ("ew", Int, Some("0")),
            ("ex", Int, Some("0")),
            ("lat", Int, Some("0")),
            ("mk", Int, Some("0")),
            ("ek", Int, Some("0")),
            ("xb", Milli, Some("0")),
            ("e1t", Int, Some("0")),
            ("ez", Int, None),
        ],
    ),
    k(
        "ent.second",
        "Второй вход",
        "Входы",
        &[s("signal", P::Signal), s("tape", P::Tape)],
        &[("lot", P::Lot)],
        &[
            ("e2", Milli, Some("0")),
            ("w2", Int, Some("50")),
            ("e2t", Int, Some("0")),
            ("e2x", Int, Some("0")),
        ],
    ),
    k(
        "ent.line",
        "Вход в наклонную",
        "Входы",
        &[s("signal", P::Signal), s("line", P::Price)],
        &[("lot", P::Lot)],
        &[("jw", Int, Some("0")), ("jm", Int, Some("1"))],
    ),
    k(
        "ent.first",
        "Вход · первая пачка",
        "Входы",
        &[s("signal", P::Signal), s("levels", P::Levels)],
        &[("lot", P::Lot)],
        &[
            ("pl", Int, Some("0")),
            ("pn", Int, Some("15")),
            ("ph", Milli, Some("1")),
            ("pf", Int, Some("50")),
            ("pv", Milli, Some("0.05")),
            ("pz", Int, Some("1")),
            ("ps", Milli, Some("0")),
            ("jq", Int, Some("0")),
        ],
    ),
    k(
        "ent.ladder",
        "Вход · лесенка первой пачки",
        "Входы",
        &[s("signal", P::Signal), s("tape", P::Tape)],
        &[("lot", P::Lot)],
        &[
            ("gk", Int, Some("0")),
            ("gs", Int, Some("25")),
            ("gp", Int, Some("0")),
        ],
    ),
    k(
        "ent.thirds",
        "Вход · первая пачка частями",
        "Входы",
        &[s("signal", P::Signal), s("tape", P::Tape)],
        &[("lot", P::Lot)],
        &[("e1b", Milli, Some("0")), ("e1c", Milli, Some("0"))],
    ),
    k(
        "ent.qladder",
        "Вход · лесенка по уровням",
        "Входы",
        &[s("signal", P::Signal), s("tape", P::Tape)],
        &[("lot", P::Lot)],
        &[
            ("lq", Int, Some("0")),
            ("lqt", Milli, Some("0")),
            ("lqx", Int, Some("0")),
            ("lqw", Int, Some("0")),
            ("lqe", Milli, Some("0")),
            ("lqf", Int, Some("0")),
        ],
    ),
    k(
        "ent.ext",
        "Вход / выход · внешнее время",
        "Входы",
        &[s("signal", P::Signal), s("tape", P::Tape)],
        &[("lot", P::Lot)],
        &[
            ("xe", Int, Some("0")),
            ("xea", Int, Some("0")),
            ("xx", Int, Some("0")),
            ("xk", Int, Some("0")),
            ("x2c", Int, Some("0")),
            ("xbe", Int, Some("0")),
            ("xbm", Int, Some("0")),
        ],
    ),
    k(
        "ent.ext2",
        "Лот 2 / добавочный лот · внешнее время",
        "Входы",
        &[s("signal", P::Signal), s("tape", P::Tape)],
        &[("lot", P::Lot)],
        &[
            ("x2", Int, Some("0")),
            ("x2m", Int, Some("0")),
            ("x2f", Int, Some("0")),
            ("x2q", Int, Some("0")),
        ],
    ),
    need(k(
        "pos.hub",
        "Позиция",
        "Позиция",
        &[many(o("lots", P::Lot))],
        &[("pos", P::Pos), ("event", P::Event), ("trades", P::Trades)],
        &[("ns", Int, Some("0"))],
    )),
    need(k(
        "stop.entry",
        "Стоп от входа",
        "Стопы",
        POS,
        &[],
        &[
            ("s", Milli, None),
            ("sm", Milli, Some("0")),
            ("s1", Milli, Some("0")),
            ("s2", Flag, Some("0")),
        ],
    )),
    k(
        "stop.short",
        "Короткий стоп за уровнем",
        "Стопы",
        &[s("pos", P::Pos), s("levels", P::Levels)],
        &[],
        &[("zs", Milli, Some("0"))],
    ),
    k(
        "stop.zone",
        "Стоп за зоной входа",
        "Стопы",
        POS_UNIT,
        &[],
        &[("ls", Milli, Some("0"))],
    ),
    k(
        "stop.lot2",
        "Стоп обеих пачек после второго лота",
        "Стопы",
        POS,
        &[],
        &[("l2s", Milli, Some("0"))],
    ),
    k(
        "stop.level",
        "Стоп от уровня",
        "Стопы",
        POS_LVL_UNIT,
        &[],
        &[("sl", Milli, Some("0"))],
    ),
    k(
        "stop.units",
        "Стоп в единицах",
        "Стопы",
        &[s("pos", P::Pos), s("unit", P::Vol), o("take", P::Event)],
        &[],
        &[
            ("sn", Milli, Some("0")),
            ("sg", Int, Some("0")),
            ("sb", Milli, Some("0")),
            ("sr", Milli, Some("0")),
            ("sd", Milli, Some("0")),
        ],
    ),
    k(
        "stop.consol",
        "Стоп за боковиком",
        "Стопы",
        &[s("pos", P::Pos), s("bars", P::Bars), s("unit", P::Vol)],
        &[],
        &[
            ("cw", Int, Some("0")),
            ("cl", Milli, Some("0")),
            ("ch", Milli, Some("0")),
            ("cm", Milli, Some("0")),
        ],
    ),
    k(
        "stop.vol",
        "Стоп по волатильности",
        "Стопы",
        &[
            s("pos", P::Pos),
            s("src", P::Vol),
            when(o("regime", P::Vol), "vr"),
        ],
        &[],
        &[
            ("vf", Int, Some("0")),
            ("va", Milli, Some("0")),
            ("vb", Milli, Some("0")),
            ("vp", Milli, Some("0")),
            ("v0", Milli, Some("0")),
            ("vm", Milli, Some("0.5")),
            ("vr", Milli, Some("0")),
        ],
    ),
    k(
        "take.ladder",
        "Лестница тейков",
        "Тейки",
        &[s("pos", P::Pos), unless(s("unit", P::Vol), "tpp")],
        &[],
        &[
            ("n_tp", Int, Some("2")),
            ("t_low", Milli, None),
            ("t_high", Milli, None),
            ("q", Int, Some("0")),
            ("tpg", Milli, None),
            ("tpk", Milli, None),
            ("tj", Milli, Some("0")),
            ("tpp", Flag, Some("0")),
            ("rnt", Int, Some("0")),
        ],
    ),
    k(
        "take.next",
        "Тейк у следующего уровня",
        "Тейки",
        POS_LVL_UNIT,
        &[],
        &[("tn", Int, Some("0")), ("tno", Milli, Some("0"))],
    ),
    k(
        "mng.breakeven",
        "Безубыток",
        "Сопровождение",
        &[s("pos", P::Pos), s("take", P::Event)],
        &[],
        &[("be", Flag, Some("0")), ("bm", Int, Some("0"))],
    ),
    k(
        "mng.trail",
        "Трейл",
        "Сопровождение",
        &[s("pos", P::Pos), unless(s("unit", P::Vol), "trp")],
        &[],
        &[
            ("tr", Flag, Some("0")),
            ("a", Milli, None),
            ("rr", Milli, None),
            ("tl", Int, Some("0")),
            ("trp", Flag, Some("0")),
            ("tw", Int, Some("0")),
            ("tg", Milli, Some("0")),
            ("tbm", Int, Some("0")),
            ("tk", Int, Some("0")),
            ("tsx", Milli, Some("0")),
            ("tan", Int, Some("0")),
            ("tsd", Milli, Some("0")),
            ("rns", Int, Some("0")),
            ("lvs", Int, Some("0")),
            ("fp", Int, Some("0")),
            ("fz", Int, Some("0")),
            ("fza", Int, Some("0")),
            ("fzr", Int, Some("0")),
            ("fzf", Int, Some("0")),
            ("fzt", Int, Some("0")),
            ("fzs", Milli, Some("0")),
            ("fpl", Int, Some("0")),
            ("fzb", Int, Some("0")),
            ("fzbl", Int, Some("0")),
            ("fzy", Milli, Some("0")),
            ("fzm", Milli, Some("0")),
            ("rm", Int, Some("0")),
            ("rx", Milli, Some("0")),
        ],
    ),
    k(
        "exit.return",
        "Возврат за уровень",
        "Выходы",
        &[
            s("pos", P::Pos),
            s("levels", P::Levels),
            o("take", P::Event),
        ],
        &[],
        &[
            ("rf", Milli, Some("0")),
            ("rs", Int, Some("0")),
            ("rk", Flag, Some("0")),
            ("rp", Flag, Some("0")),
            ("rd", Flag, Some("0")),
            ("rw", Int, Some("0")),
            ("rwd", Milli, Some("1")),
            ("rwt", Milli, Some("0.5")),
            ("rre", Int, Some("0")),
            ("rrd", Milli, Some("0.3")),
            ("rrw", Int, Some("15")),
            ("rrb", Milli, Some("1")),
            ("rrz", Milli, Some("0")),
            ("rrn", Milli, Some("0")),
        ],
    ),
    k(
        "exit.time",
        "Выход по времени",
        "Выходы",
        POS,
        &[],
        &[("tt", Int, Some("0")), ("tb", Milli, Some("0"))],
    ),
    k(
        "exit.untouched",
        "Уровень не тронут",
        "Выходы",
        &[s("pos", P::Pos), s("levels", P::Levels)],
        &[],
        &[("tu", Int, Some("0"))],
    ),
    // TK-789 (P-42 §13.88): protections from the 4 % stop — exits earlier than the stop; off by default.
    k(
        "exit.loss",
        "В убытке до касания",
        "Выходы",
        &[s("pos", P::Pos), s("levels", P::Levels)],
        &[],
        &[("lt", Int, Some("0"))],
    ),
    k(
        "exit.thesis",
        "Ушла против от входа до касания",
        "Выходы",
        &[s("pos", P::Pos), s("levels", P::Levels)],
        &[],
        &[("ax", Milli, Some("0"))],
    ),
    k(
        "exit.speed",
        "Рывок против до касания",
        "Выходы",
        &[s("pos", P::Pos), s("levels", P::Levels)],
        &[],
        &[("av", Int, Some("0")), ("aw", Int, None)],
    ),
    k(
        "exit.situ",
        "Ситуационный стоп",
        "Выходы",
        &[s("pos", P::Pos), s("levels", P::Levels)],
        &[],
        &[
            ("sx", Milli, Some("0")),
            ("sxk", Milli, None),
            ("sxw", Int, None),
        ],
    ),
    k(
        "exit.stuck",
        "Застряла на оживлённой монете",
        "Выходы",
        &[s("pos", P::Pos), s("levels", P::Levels)],
        &[],
        &[("sk", Int, Some("0")), ("skf", Flag, None)],
    ),
    k(
        "exit.against",
        "Ушла против до касания",
        "Выходы",
        POS_LVL_UNIT,
        &[],
        &[("nx", Milli, Some("0"))],
    ),
    k(
        "port.reentry",
        "Перезаход после стопа",
        "Портфель",
        &[s("stop", P::Event), s("signal", P::Signal)],
        &[],
        &[
            ("reentry", Int, Some("0")),
            ("zn", Int, Some("0")),
            ("sre", Int, Some("0")),
            ("srm", Int, Some("0")),
        ],
    ),
    k(
        "port.coin",
        "Пауза по монете",
        "Портфель",
        TRADES,
        &[],
        &[
            ("c", Int, Some("0")),
            ("m", Int, Some("0")),
            ("mm", Int, Some("0")),
        ],
    ),
    k(
        "port.global",
        "Общая пауза",
        "Портфель",
        TRADES,
        &[],
        &[
            ("s_glob", Int, Some("0")),
            ("w", Int, Some("0")),
            ("ww", Int, Some("0")),
        ],
    ),
    k(
        "port.slots",
        "Места и очередь",
        "Портфель",
        &[s("trades", P::Trades), o("prio", P::Vol)],
        &[],
        &[
            ("p", Int, Some("100000")),
            ("busy", Flag, Some("1")),
            ("pr", Int, Some("0")),
            ("pw", Int, Some("0")),
        ],
    ),
    // removed — base values (`latx = 0`): required
    need(k(
        "exec",
        "Исполнение",
        "Портфель",
        &[],
        &[],
        &[
            ("slip", Int, None),
            ("latx", Int, None),
            ("best", Flag, None),
            ("xs", Flag, None),
            ("xc", Int, Some("0")),
            ("xp", Int, Some("0")),
        ],
    )),
];

/// Sockets of the liveness unit (one per graph: `ug`/`natr_p`) and of the exit units (V3: each socket has its own — the mechanic key `u*`).
const GATE_SOCKS: &[(&str, &str)] = &[("sens.live", "mera"), ("sens.kill", "mera")];
const EXIT_SOCKS: &[(&str, &str, &str)] = &[
    ("ent.tape", "xb", "uxb"),
    ("stop.zone", "unit", "uls"),
    ("stop.level", "unit", "usl"),
    ("stop.units", "unit", "usn"),
    ("stop.consol", "unit", "ucw"),
    ("take.ladder", "unit", "utp"),
    ("take.next", "unit", "utno"),
    ("mng.trail", "unit", "utr"),
    ("exit.against", "unit", "unx"),
];

pub fn kind_of(kind: &str) -> Option<&'static Kind> {
    KINDS.iter().find(|x| x.kind == kind)
}

fn is_vol(kd: &Kind) -> bool {
    kd.kind.starts_with("vol.")
}

impl Params {
    /// TK-776 V2 (§4.5): all mechanics off — every key of the `KINDS` catalog at its «off» value (`None` — as in `Params::base()`);
    /// this is how a graph with blocks removed is lowered. «Stop from entry» (`s`) and the levels — as in the base (required).
    pub fn off() -> Params {
        let mut p = Params::base();
        for kd in KINDS.iter().filter(|x| !is_vol(x)) {
            for &(key, _, off) in kd.keys {
                if let Some(t) = off {
                    p.set(key, t).expect("значение «выкл.» каталога");
                }
            }
        }
        p
    }
}

struct Blk<'a> {
    id: &'a str,
    kd: &'static Kind,
    p: &'a Map<String, Value>,
}

/// A wire after parsing: (source block, output index) → (sink block, socket index).
struct Wire {
    from: usize,
    out: usize,
    to: usize,
    sock: usize,
}

fn port_ref(s: &str) -> Result<(&str, &str)> {
    match s.rsplit_once('.') {
        Some((b, p)) if !b.is_empty() && !p.is_empty() => Ok((b, p)),
        _ => bail!("граф: провод «{s}» — ожидалось «<id блока>.<порт>»"),
    }
}

/// Value of a block key: from `p` or the default (`Params::base()`).
fn key_flag(b: &Blk, key: &str) -> Result<bool> {
    let v = match b.p.get(key) {
        Some(v) => v.clone(),
        None => get(&Params::base(), key)?,
    };
    Ok(match v {
        Value::Bool(x) => x,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Value::String(s) => !s.is_empty(),
        _ => false,
    })
}

/// Graph v2 → `Params` (with `validate`).
pub fn lower(g: &Value) -> Result<Params> {
    let Some(top) = g.as_object() else {
        bail!("граф: ожидался объект JSON");
    };
    for k in top.keys() {
        if !["v", "name", "side", "preset", "blocks", "wires", "ui"].contains(&k.as_str()) {
            bail!("граф: неизвестное поле верхнего уровня «{k}»");
        }
    }
    let empty_arr = Vec::new();
    let arr = |k: &str| -> Result<&Vec<Value>> {
        match top.get(k) {
            None => Ok(&empty_arr),
            Some(Value::Array(a)) => Ok(a),
            Some(_) => bail!("граф: «{k}» — ожидался массив"),
        }
    };
    let empty = Map::new();
    let mut bl: Vec<Blk> = Vec::new();
    for b in arr("blocks")? {
        let Some(b) = b.as_object() else {
            bail!("граф: блок — ожидался объект");
        };
        for k in b.keys() {
            if !["id", "kind", "p", "title", "ui"].contains(&k.as_str()) {
                bail!("граф: неизвестное поле блока «{k}»");
            }
        }
        let id = b.get("id").and_then(Value::as_str).unwrap_or("");
        let kind = b.get("kind").and_then(Value::as_str).unwrap_or("");
        let Some(kd) = kind_of(kind) else {
            bail!("граф: неизвестный вид блока «{kind}»");
        };
        if id.is_empty() {
            bail!("граф: у блока {kind} нет id");
        }
        if bl.iter().any(|x| x.id == id) {
            bail!("граф: повтор id «{id}»");
        }
        if !kd.multi && bl.iter().any(|x| x.kd.kind == kind) {
            bail!("граф: блок «{}» повторён (один на граф)", kd.title);
        }
        let p = match b.get("p") {
            None => &empty,
            Some(Value::Object(m)) => m,
            Some(_) => bail!("граф: {id}.p — ожидался объект"),
        };
        for key in p.keys() {
            if !kd.keys.iter().any(|(k, _, _)| k == key) {
                bail!("граф: у блока «{}» ({id}) нет ключа «{key}»", kd.title);
            }
        }
        bl.push(Blk { id, kd, p });
    }
    let find = |id: &str| bl.iter().position(|b| b.id == id);
    let mut wires: Vec<Wire> = Vec::new();
    for w in arr("wires")? {
        let pair = w.as_array().filter(|a| a.len() == 2);
        let (Some(a), Some(b)) = (
            pair.and_then(|a| a[0].as_str()),
            pair.and_then(|a| a[1].as_str()),
        ) else {
            bail!("граф: провод {w} — ожидалось [\"<id>.<выход>\", \"<id>.<гнездо>\"]");
        };
        let ((fa, fp), (ta, tp)) = (port_ref(a)?, port_ref(b)?);
        let (Some(from), Some(to)) = (find(fa), find(ta)) else {
            bail!(
                "граф: провод {a} → {b} — нет блока «{}»",
                if find(fa).is_none() { fa } else { ta }
            );
        };
        let (fk, tk) = (bl[from].kd, bl[to].kd);
        let Some(out) = fk.outs.iter().position(|(n, _)| *n == fp) else {
            bail!("граф: у блока «{}» ({fa}) нет выхода «{fp}»", fk.title);
        };
        let Some(sock) = tk.ins.iter().position(|x| x.name == tp) else {
            bail!("граф: у блока «{}» ({ta}) нет гнезда «{tp}»", tk.title);
        };
        let (ot, it) = (fk.outs[out].1, tk.ins[sock].ty);
        if ot != it {
            bail!(
                "граф: {a} → {b} — типы не совпадают ({} → {})",
                ot.name(),
                it.name()
            );
        }
        if !tk.ins[sock].many && wires.iter().any(|w| w.to == to && w.sock == sock) {
            bail!("граф: второй провод в гнездо {}: {b}", tk.title);
        }
        wires.push(Wire {
            from,
            out,
            to,
            sock,
        });
    }
    // required sockets
    for (i, b) in bl.iter().enumerate() {
        for (j, sk) in b.kd.ins.iter().enumerate() {
            let req = match (sk.req, sk.unless, sk.when) {
                (true, Some(f), _) => !key_flag(b, f)?,
                (true, None, _) => true,
                (false, _, Some(kk)) => key_flag(b, kk)?,
                (false, _, None) => false,
            };
            if req && !wires.iter().any(|w| w.to == i && w.sock == j) {
                bail!("граф: не подключено: {} · {}", b.kd.title, sk.name);
            }
        }
    }
    // strategy design
    let has = |pre: &str| bl.iter().filter(|b| b.kd.kind.starts_with(pre)).count();
    match has("lvl.") {
        1 => {}
        0 => bail!("граф: нет источника уровней — сигналов не будет"),
        _ => bail!("граф: источник уровней — один на граф"),
    }
    if has("ent.") == 0 {
        bail!("граф: нет входа — сделок не будет");
    }
    for kd in KINDS.iter().filter(|x| x.need) {
        if !bl.iter().any(|b| std::ptr::eq(b.kd, kd)) {
            bail!("граф: нет блока «{}» — он обязателен", kd.title);
        }
    }
    for (i, b) in bl.iter().enumerate() {
        let lone = |port: &str| {
            let o = b.kd.outs.iter().position(|(n, _)| *n == port);
            o.is_some_and(|o| !wires.iter().any(|w| w.from == i && w.out == o))
        };
        if b.kd.kind.starts_with("sens.") && b.kd.kind != "sens.and" && lone("ok") {
            bail!("граф: не подключено: {} · ok → И (допуск)", b.kd.title);
        }
        if b.kd.kind.starts_with("ent.") && lone("lot") {
            bail!("граф: не подключено: {} · lot → Позиция", b.kd.title);
        }
    }
    let order = topo(&bl, &wires)?;
    // block keys: «off» for the removed ones, the base default and `p` for the present ones
    let base = Params::base();
    let mut p = Params::off();
    for &i in &order {
        let b = &bl[i];
        if is_vol(b.kd) {
            continue;
        }
        for &(key, ty, _) in b.kd.keys {
            let v = match b.p.get(key) {
                Some(v) => v.clone(),
                None => get(&base, key)?,
            };
            if let Some(t) = val_text(b.kd.kind, key, ty, &v)? {
                p.set(key, &t)
                    .with_context(|| format!("граф: {}.{key}", b.id))?;
            }
        }
        for &(key, t) in b.kd.fixed {
            p.set(key, t)?;
        }
    }
    // `vol` wires
    let spec_of = |i: usize| -> Result<ColSpec> {
        let b = &bl[i];
        vol_spec(b.kd.kind, b.p).with_context(|| format!("граф: блок {}", b.id))
    };
    let src_into = |kind: &str, sock: &str| -> Result<Option<(ColSpec, String)>> {
        let Some(to) = bl.iter().position(|b| b.kd.kind == kind) else {
            return Ok(None);
        };
        let j = bl[to]
            .kd
            .ins
            .iter()
            .position(|x| x.name == sock)
            .expect("гнездо каталога");
        match wires.iter().find(|w| w.to == to && w.sock == j) {
            Some(w) => Ok(Some((
                spec_of(w.from)?,
                format!("{} · {sock}", bl[to].kd.title),
            ))),
            None => Ok(None),
        }
    };
    let one = |socks: &[(&str, &str)], what: &str| -> Result<Option<ColSpec>> {
        let mut out: Option<(ColSpec, String)> = None;
        for &(kind, sock) in socks {
            if let Some((sp, at)) = src_into(kind, sock)? {
                match &out {
                    Some((o, a0)) if *o != sp => bail!(
                        "граф: разные единицы у {what} ({a0} = {o}, {at} = {sp}) — единица допуска у графа одна"
                    ),
                    Some(_) => {}
                    None => out = Some((sp, at)),
                }
            }
        }
        Ok(out.map(|x| x.0))
    };
    if let Some(sp) = one(GATE_SOCKS, "живости")? {
        match sp {
            ColSpec::Natr(n) if VOL_PERIODS.contains(&usize::from(n)) => {
                p.set("natr_p", &n.to_string())?;
            }
            _ => p.sig.ug = Some(sp),
        }
    }
    // V3 (§4.4): the exit unit — the source of most exit sockets (on a tie — the first by `EXIT_SOCKS`), with the old key (`natr_exit_p`, otherwise `ue`);
    // a socket with another source — its own mechanic key `u*`. All sockets with one source — exactly the old keys (V1/V2).
    let mut ex_w: Vec<(ColSpec, &str)> = Vec::new();
    for &(kind, sock, key) in EXIT_SOCKS {
        if let Some((sp, _)) = src_into(kind, sock)? {
            ex_w.push((sp, key));
        }
    }
    let n_of = |sp: ColSpec| ex_w.iter().filter(|x| x.0 == sp).count();
    let base = ex_w
        .iter()
        .fold(None, |acc: Option<ColSpec>, &(sp, _)| match acc {
            Some(b) if n_of(b) >= n_of(sp) => Some(b),
            _ => Some(sp),
        });
    if let Some(b) = base {
        match b {
            ColSpec::Natr(n) if NATR_PERIODS.contains(&usize::from(n)) => {
                p.set("natr_exit_p", &n.to_string())?;
            }
            _ => p.exit.ue = Some(b),
        }
        for &(sp, key) in ex_w.iter().filter(|x| x.0 != b) {
            p.set(key, &sp.to_string())?;
        }
    }
    // V3: `ev`/`vs`/`vz` — a code if the source has one (the old text), otherwise the source's text
    for (kind, sock, key) in [
        ("sens.zone", "width", "ev"),
        ("stop.vol", "src", "vs"),
        ("stop.vol", "regime", "vz"),
    ] {
        if let Some((sp, at)) = src_into(kind, sock)? {
            let t = sp
                .vol_code()
                .map_or_else(|| sp.to_string(), |c| c.to_string());
            p.set(key, &t).with_context(|| format!("граф: {at}"))?;
        }
    }
    // V3: cap, priority, slope — the old source is not written to the key, another one — `uvx` / `upr` / `ulsl`
    for (kind, sock, def, key) in [
        ("sens.volcap", "mera", ColSpec::Rv(60), "uvx"),
        ("port.slots", "prio", ColSpec::Natr(30), "upr"),
        ("lvl.slant", "slope", ColSpec::Natr(60), "ulsl"),
    ] {
        if let Some((sp, at)) = src_into(kind, sock)? {
            if sp != def {
                p.set(key, &sp.to_string())
                    .with_context(|| format!("граф: {at}"))?;
            }
        }
    }
    p.validate().context("граф: параметры после опускания")?;
    Ok(p)
}

/// Order of blocks by wires (Kahn); a cycle — rejection.
fn topo(bl: &[Blk], wires: &[Wire]) -> Result<Vec<usize>> {
    let n = bl.len();
    let mut deg = vec![0usize; n];
    for w in wires {
        deg[w.to] += 1;
    }
    let mut q: Vec<usize> = (0..n).filter(|&i| deg[i] == 0).collect();
    let mut out = Vec::with_capacity(n);
    while let Some(i) = q.pop() {
        out.push(i);
        for w in wires.iter().filter(|w| w.from == i) {
            deg[w.to] -= 1;
            if deg[w.to] == 0 {
                q.push(w.to);
            }
        }
    }
    if out.len() != n {
        let at: Vec<&str> = (0..n).filter(|&i| deg[i] > 0).map(|i| bl[i].id).collect();
        bail!("граф: цикл проводов через блоки {at:?}");
    }
    Ok(out)
}

fn ty_name(t: Ty) -> &'static str {
    match t {
        Int => "int",
        Flag => "flag",
        Milli => "milli",
        Musd => "musd",
        Hour => "hour",
        Str => "str",
        LoHi => "lohi",
        OptNum => "optnum",
        Ty::Spec => "spec",
    }
}

/// Parameters of the `vol` source: default and permitted.
fn vol_param(kind: &str, key: &str) -> (Value, &'static str) {
    match (kind, key) {
        ("vol.natr" | "vol.rv", _) => (json!(30), "5|15|30|60"),
        ("vol.atrw", _) => (json!(30), "2…1440"),
        ("vol.bbw", "n") => (json!(20), "2…1440"),
        ("vol.bbw", _) => (json!(2.0), "> 0"),
        _ => (json!(60), "1…1440"),
    }
}

/// `catalog.json` (V2-E → page): port types, groups, kinds with sockets, outputs and keys (`def` — default, `off` — the value of a removed block).
pub fn catalog() -> Result<Value> {
    let (base, off) = (Params::base(), Params::off());
    let mut kinds = Map::new();
    for kd in KINDS {
        let ins: Vec<Value> = kd
            .ins
            .iter()
            .map(|x| {
                let mut m =
                    json!({"name": x.name, "ty": x.ty.name(), "req": x.req, "many": x.many});
                if let Some(f) = x.unless {
                    m["unless"] = json!(f);
                }
                if let Some(f) = x.when {
                    m["when"] = json!(f);
                }
                m
            })
            .collect();
        let outs: Vec<Value> = kd
            .outs
            .iter()
            .map(|(n, t)| json!({"name": n, "ty": t.name()}))
            .collect();
        let mut keys = Vec::new();
        for &(key, ty, _) in kd.keys {
            let mut m = json!({"key": key, "ty": ty_name(ty)});
            if is_vol(kd) {
                let (d, allowed) = vol_param(kd.kind, key);
                m["def"] = d;
                m["off"] = Value::Null;
                m["allowed"] = json!(allowed);
            } else {
                m["def"] = get(&base, key)?;
                m["off"] = get(&off, key)?;
            }
            keys.push(m);
        }
        let mut m = json!({"title": kd.title, "group": kd.group, "multi": kd.multi, "need": kd.need,
                           "ins": ins, "outs": outs, "keys": keys});
        if !kd.fixed.is_empty() {
            let f: Map<String, Value> = kd
                .fixed
                .iter()
                .map(|(k, v)| (k.to_string(), json!(v)))
                .collect();
            m["fixed"] = Value::Object(f);
        }
        kinds.insert(kd.kind.to_string(), m);
    }
    let ports: Map<String, Value> = PortTy::ALL
        .iter()
        .map(|t| (t.name().to_string(), json!(t.colour())))
        .collect();
    // TK-804: the key table and sets (`graph/keys.rs`) — a single source for Python and the page
    Ok(
        json!({"v": 2, "ports": ports, "groups": GROUPS, "wired_keys": WIRED_KEYS, "kinds": kinds,
               "keys": super::keys::table()?, "presets": super::keys::presets()?}),
    )
}

/// The «default» preset (fx300rk) — read-only; the page restores it with one button.
pub const DEFAULT_GRAPH: &str = include_str!("default.graph.json");

#[cfg(test)]
#[path = "v2_tests.rs"]
mod tests;
