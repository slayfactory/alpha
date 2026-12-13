//! TK-776 S0: the strategy as a block graph (`graph.json` v1, `docs/findings/p42-graph-v1-2026-11-29.md`).
//!
//! Graph v1 — the same keys of the variant line (`params::Params::set`), laid out over macro-blocks; lowering (`lower`) gives the same
//! `Params` as the key line; export (`export`) is the reverse path. All of it — before the event loop: nothing new per event.

use super::data::{ColSpec, NATR_PERIODS, VOL_PERIODS};
use super::params::{parse_col, Params, UNIT_KEYS};
use anyhow::{bail, Context, Result};
use serde_json::{Map, Value};
use std::collections::HashSet;
use std::fmt::Write as _;
use std::path::Path;

/// How a key's value is written into the graph (the units are the same as in the key line).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Ty {
    /// integer (`f.round()`): counters, minutes, ms, codes
    Int,
    /// flag 0/1
    Flag,
    /// fractional, stored ×1000 (`pm`): percents, multiples of NATR
    Milli,
    /// millions of $ of turnover (`t1h`, `t24`)
    Musd,
    /// hours → minutes (`fh`, `hr`, `hw`)
    Hour,
    /// string (`fa`)
    Str,
    /// `"lo"` / `"hi"` / null (`fo`)
    LoHi,
    /// a number or null (`fv`)
    OptNum,
    /// TK-776 V1: the `vol` source as text (`natr30`, `atrw30`, `bbw20k2`, `rng60`) or null (`ug`, `ue`)
    Spec,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layer {
    Ind,
    Sens,
    Act,
}

impl Layer {
    fn name(self) -> &'static str {
        match self {
            Layer::Ind => "ind",
            Layer::Sens => "sens",
            Layer::Act => "act",
        }
    }
}

pub struct Block {
    pub kind: &'static str,
    pub layer: Layer,
    /// export wires (for drawing only in S0)
    inp: &'static [&'static str],
    keys: &'static [(&'static str, Ty)],
}

use Ty::{Flag, Hour, Int, LoHi, Milli, Musd, OptNum, Spec, Str};

const SENS: &[&str] = &[
    "live", "squeeze", "hours", "zone", "fresh", "consol", "approach", "weak", "feature",
];

/// V1 macro-blocks: each `Params::set` key is in exactly one block (test `every_set_key_is_in_one_block`).
pub const BLOCKS: &[Block] = &[
    Block {
        kind: "levels",
        layer: Layer::Ind,
        inp: &[],
        keys: &[
            ("tf", Int),
            ("k", Int),
            ("d", Milli),
            ("n_bounce", Int),
            ("tau", Milli),
            ("l_days", Int),
            ("pk", Flag),
            ("lx", Int),
            ("lw", Int),
            ("lk", Int),
            ("ld", Int),
            ("lsl", Milli),
            ("lm", Int),
            ("lz", Flag),
            ("pp", Flag),
            ("li", Flag),
            ("lr", Flag),
            ("bt", Flag),
            ("kd", Int),
        ],
    },
    Block {
        kind: "natr",
        layer: Layer::Ind,
        inp: &[],
        keys: &[
            ("natr_p", Int),
            ("natr_exit_p", Int),
            ("ns", Int),
            ("ug", Spec),
            ("ue", Spec),
            ("utp", Spec),
            ("utr", Spec),
            ("usn", Spec),
            ("uls", Spec),
            ("usl", Spec),
            ("ucw", Spec),
            ("utno", Spec),
            ("unx", Spec),
            ("uxb", Spec),
            ("ulsl", Spec),
            ("uvx", Spec),
            ("upr", Spec),
        ],
    },
    Block {
        kind: "turnover",
        layer: Layer::Ind,
        inp: &[],
        keys: &[],
    },
    Block {
        kind: "live",
        layer: Layer::Sens,
        inp: &["natr", "turnover"],
        keys: &[
            ("natr_min", Milli),
            ("nf", Int),
            ("t1h", Musd),
            ("t24", Musd),
            ("nc24", Int),
            ("vx", Milli),
        ],
    },
    Block {
        kind: "squeeze",
        layer: Layer::Sens,
        inp: &["natr"],
        keys: &[("nq", Int), ("nr", Milli), ("nb", Int)],
    },
    Block {
        kind: "hours",
        layer: Layer::Sens,
        inp: &[],
        keys: &[("hr", Hour), ("hw", Hour)],
    },
    Block {
        kind: "zone",
        layer: Layer::Sens,
        inp: &["levels", "natr"],
        keys: &[
            ("track", Milli),
            ("e", Milli),
            ("color", Flag),
            ("f", Milli),
            ("r", Int),
            ("ev", Int),
            ("ea", Milli),
            ("el", Milli),
            ("eh", Milli),
        ],
    },
    Block {
        kind: "fresh",
        layer: Layer::Sens,
        inp: &["levels"],
        keys: &[
            ("fh", Hour),
            ("fk", Int),
            ("fm", Int),
            ("fb", Milli),
            ("fw", Int),
            ("ft", Int),
            ("fc", Int),
            ("fx", Int),
        ],
    },
    Block {
        kind: "consol",
        layer: Layer::Sens,
        inp: &["levels"],
        keys: &[("fq", Int), ("fqb", Milli)],
    },
    Block {
        kind: "approach",
        layer: Layer::Sens,
        inp: &["levels"],
        keys: &[("ap", Int), ("ra", Milli), ("raw", Int)],
    },
    // TK-811: weak breakout — the cascade zakol (a stab through the level) and the leg with volume
    Block {
        kind: "weak",
        layer: Layer::Sens,
        inp: &["levels"],
        keys: &[
            ("kc", Int),
            ("kl", Milli),
            ("kh", Milli),
            ("kk", Int),
            ("kt", Milli),
            ("kw", Int),
            ("ov", Milli),
            ("ow", Int),
            ("ob", Int),
            ("om", Milli),
            ("wm", Int),
        ],
    },
    Block {
        kind: "feature",
        layer: Layer::Sens,
        inp: &[],
        keys: &[("fa", Str), ("fo", LoHi), ("fv", OptNum), ("fu", Flag)],
    },
    Block {
        kind: "kill_level",
        layer: Layer::Act,
        inp: &["levels"],
        keys: &[
            ("pb", Flag),
            ("ban", Flag),
            ("fg", Milli),
            ("sw", Int),
            ("swr", Int),
            ("swd", Milli),
            ("swt", Int),
            ("swf", Int),
            ("swc", Int),
            ("swb", Int),
        ],
    },
    Block {
        kind: "entry",
        layer: Layer::Act,
        inp: SENS,
        keys: &[
            ("ew", Int),
            ("ex", Int),
            ("lat", Int),
            ("e2", Milli),
            ("w2", Int),
            ("e2t", Int),
            ("e2x", Int),
            ("e1t", Int),
            ("mk", Int),
            ("ek", Int),
            ("xb", Milli),
            ("ez", Int),
        ],
    },
    Block {
        kind: "slant",
        layer: Layer::Act,
        inp: &["levels", "entry"],
        keys: &[
            ("jw", Int),
            ("jk", Int),
            ("jg", Int),
            ("ja", Int),
            ("jx", Milli),
            ("jd", Milli),
            ("jt", Int),
            ("jv", Int),
            ("jn", Int),
            ("jm", Int),
        ],
    },
    // TK-808: the place of the first lot and the ladder of the first lot
    Block {
        kind: "first_lot",
        layer: Layer::Act,
        inp: &["levels", "entry"],
        keys: &[
            ("pl", Int),
            ("pn", Int),
            ("ph", Milli),
            ("pf", Int),
            ("pv", Milli),
            ("pz", Int),
            ("ps", Milli),
            ("jq", Int),
        ],
    },
    Block {
        kind: "lot_ladder",
        layer: Layer::Act,
        inp: &["entry", "stop"],
        keys: &[("gk", Int), ("gs", Int), ("gp", Int)],
    },
    // TK-852: the first lot in equal parts at `e`, `e1b`, `e1c`
    Block {
        kind: "lot_thirds",
        layer: Layer::Act,
        inp: &["levels", "entry"],
        keys: &[("e1b", Milli), ("e1c", Milli)],
    },
    // TK-936: the entry ladder — touch rungs over the zone + a stop-entry beyond the deepest pivot (+ an early part)
    Block {
        kind: "entry_ladder",
        layer: Layer::Act,
        inp: &["levels", "entry"],
        keys: &[
            ("lq", Int),
            ("lqt", Milli),
            ("lqx", Int),
            ("lqw", Int),
            ("lqe", Milli),
            ("lqf", Int),
        ],
    },
    // TK-951: the external entry / exit times (file `P42_XE`)
    Block {
        kind: "ext_times",
        layer: Layer::Act,
        inp: &["levels", "entry"],
        keys: &[
            ("xe", Int),
            ("xea", Int),
            ("xx", Int),
            ("xk", Int),
            ("x2c", Int),
            ("xbe", Int),
            ("xbm", Int),
        ],
    },
    // TK-953: lot 2 / an add-on lot at an external time (file `P42_XE`)
    Block {
        kind: "ext_lot2",
        layer: Layer::Act,
        inp: &["levels", "entry"],
        keys: &[("x2", Int), ("x2m", Int), ("x2f", Int), ("x2q", Int)],
    },
    // TK-893: the lot-2-only tighter stop of both lots
    Block {
        kind: "lot2_stop",
        layer: Layer::Act,
        inp: &["entry", "stop"],
        keys: &[("l2s", Milli)],
    },
    Block {
        kind: "stop",
        layer: Layer::Act,
        inp: &["entry", "natr", "levels"],
        keys: &[
            ("s", Milli),
            ("s2", Flag),
            ("zs", Milli),
            ("ls", Milli),
            ("sl", Milli),
            ("sm", Milli),
            ("s1", Milli),
            ("sn", Milli),
            ("sg", Int),
            ("sb", Milli),
            ("sr", Milli),
            ("sd", Milli),
            ("cw", Int),
            ("cl", Milli),
            ("ch", Milli),
            ("cm", Milli),
            ("vf", Int),
            ("vs", Int),
            ("va", Milli),
            ("vb", Milli),
            ("vp", Milli),
            ("v0", Milli),
            ("vm", Milli),
            ("vz", Int),
            ("vr", Milli),
        ],
    },
    Block {
        kind: "ladder",
        layer: Layer::Act,
        inp: &["entry", "natr", "levels"],
        keys: &[
            ("n_tp", Int),
            ("t_low", Milli),
            ("t_high", Milli),
            ("q", Int),
            ("tpg", Milli),
            ("tpk", Milli),
            ("tj", Milli),
            ("tpp", Flag),
            ("tn", Int),
            ("tno", Milli),
            ("rnt", Int),
        ],
    },
    Block {
        kind: "breakeven",
        layer: Layer::Act,
        inp: &["entry", "ladder"],
        keys: &[("be", Flag), ("bm", Int)],
    },
    Block {
        kind: "trail",
        layer: Layer::Act,
        inp: &["entry", "natr", "ladder"],
        keys: &[
            ("a", Milli),
            ("rr", Milli),
            ("tl", Int),
            ("trp", Flag),
            ("tr", Flag),
            ("tw", Int),
            ("tg", Milli),
            ("tbm", Int),
            ("tk", Int),
            ("tsx", Milli),
            ("tan", Int),
            ("tsd", Milli),
            ("rns", Int),
            ("lvs", Int),
            ("fp", Int),
            ("fz", Int),
            ("fza", Int),
            ("fzr", Int),
            ("fzf", Int),
            ("fzt", Int),
            ("fzs", Milli),
            ("fpl", Int),
            ("fzb", Int),
            ("fzbl", Int),
            ("fzy", Milli),
            ("fzm", Milli),
            ("rm", Int),
            ("rx", Milli),
        ],
    },
    Block {
        kind: "exit",
        layer: Layer::Act,
        inp: &["entry", "levels", "ladder"],
        keys: &[
            ("rf", Milli),
            ("rs", Int),
            ("rk", Flag),
            ("rp", Flag),
            ("rd", Flag),
            ("rw", Int),
            ("rwd", Milli),
            ("rwt", Milli),
            ("rre", Int),
            ("rrd", Milli),
            ("rrw", Int),
            ("rrb", Milli),
            ("rrz", Milli),
            ("rrn", Milli),
            ("tt", Int),
            ("tb", Milli),
            ("nx", Milli),
            ("tu", Int),
            ("lt", Int),
            ("av", Int),
            ("aw", Int),
            ("ax", Milli),
            ("sx", Milli),
            ("sxk", Milli),
            ("sxw", Int),
            ("sk", Int),
            ("skf", Flag),
        ],
    },
    Block {
        kind: "portfolio",
        layer: Layer::Act,
        inp: &["entry", "stop"],
        keys: &[
            ("c", Int),
            ("m", Int),
            ("mm", Int),
            ("s_glob", Int),
            ("w", Int),
            ("ww", Int),
            ("p", Int),
            ("reentry", Int),
            ("busy", Flag),
            ("pr", Int),
            ("pw", Int),
            ("zn", Int),
            ("sre", Int),
            ("srm", Int),
        ],
    },
    Block {
        kind: "exec",
        layer: Layer::Act,
        inp: &["entry", "stop", "trail"],
        keys: &[
            ("slip", Int),
            ("best", Flag),
            ("latx", Int),
            ("xs", Flag),
            ("xc", Int),
            ("xp", Int),
        ],
    },
];

fn milli(x: i64) -> Value {
    Value::from(x as f64 / 1000.0)
}

fn int(x: i64) -> Value {
    Value::from(x)
}

fn uint(x: usize) -> Value {
    Value::from(x as u64)
}

fn flag(b: bool) -> Value {
    Value::from(u8::from(b))
}

fn spec(u: Option<ColSpec>) -> Value {
    u.map_or(Value::Null, |u| Value::from(u.to_string()))
}

fn hour(min: i64) -> Value {
    Value::from(min as f64 / 60.0)
}

/// The key's value in key-line units (the inverse of `Params::set`).
fn get(p: &Params, key: &str) -> Result<Value> {
    let (s, l, x, o) = (&p.sig, &p.sig.lv, &p.exit, &p.port);
    Ok(match key {
        "natr_p" => uint(s.natr_p),
        "natr_min" => milli(s.natr_min_pm),
        "t1h" => Value::from(s.t1h_u as f64 / 1e11),
        "t24" => Value::from(s.t24_u as f64 / 1e11),
        "nc24" => Value::from(s.nc24),
        "natr_exit_p" => uint(x.natr_p),
        "tf" => uint(l.tf_min),
        "k" => uint(l.k),
        "d" => milli(l.d_pm),
        "n_bounce" => uint(l.n),
        "tau" => milli(l.tau_pm),
        "l_days" => uint(l.l_days),
        "pk" => flag(l.pk),
        "lx" => int(l.lx.into()),
        "lw" => uint(l.lw),
        "lk" => uint(l.lk),
        "ld" => uint(l.ld),
        "lsl" => milli(l.lsl_m),
        "lm" => int(l.lm.into()),
        "lz" => flag(l.lz),
        "pp" => flag(l.pp),
        "li" => flag(l.li),
        "lr" => flag(l.lr),
        "bt" => flag(l.bt),
        "kd" => int(l.kd.into()),
        "zs" => milli(x.zs_pm),
        "zn" => int(o.zn.into()),
        "sre" => int(o.sre.into()),
        "srm" => int(o.srm.into()),
        "track" => milli(s.track_pm),
        "e" => milli(s.e_pm),
        "color" => flag(s.color),
        "f" => milli(s.f_pm),
        "r" => uint(s.r_min),
        "ban" => flag(s.ban),
        "ap" => int(s.ap.into()),
        "pb" => flag(s.pb),
        "fh" => hour(s.fr_h_min as i64),
        "fk" => uint(s.fr_k),
        "fm" => uint(s.fr_share),
        "fb" => milli(s.fr_b_pm),
        "fw" => uint(s.fw_min),
        "ft" => int(s.ft.into()),
        "fc" => int(s.fc.into()),
        "fx" => uint(s.fx_min),
        "fq" => uint(s.fq_min),
        "fqb" => milli(s.fq_b_pm),
        "ra" => milli(s.ra_pm),
        "kc" => int(s.kc.into()),
        "kl" => milli(s.kl_pm),
        "kh" => milli(s.kh_pm),
        "kk" => uint(s.kk),
        "kt" => milli(s.kt_pm),
        "kw" => uint(s.kw_min),
        "ov" => milli(s.ov_m),
        "ow" => uint(s.ow_min),
        "ob" => uint(s.ob_min),
        "om" => milli(s.om_pm),
        "wm" => int(s.wm.into()),
        "raw" => uint(s.ra_w),
        "jw" => int(s.jw_pct),
        "jk" => uint(s.jk),
        "jg" => uint(s.jg_min),
        "ja" => uint(s.ja_min),
        "jx" => milli(s.jx_pm),
        "jd" => milli(s.jd_pm),
        "jt" => uint(s.jt),
        "jv" => int(s.jv_pct),
        "jn" => uint(s.jn_min),
        "ps" => milli(x.ps_pm),
        "jq" => int(x.jq_pct),
        "jm" => int(x.jm.into()),
        "pl" => int(s.pl.into()),
        "pn" => uint(s.pn_min),
        "ph" => milli(s.ph_pm),
        "pf" => int(s.pf_pct),
        "pv" => milli(s.pv_pm),
        "pz" => int(s.pz.into()),
        "gk" => int(x.gk.into()),
        "gs" => int(x.gs_pct),
        "gp" => int(x.gp.into()),
        "e1b" => milli(x.e1b_pm),
        "e1c" => milli(x.e1c_pm),
        "l2s" => milli(x.l2s_pm),
        "lq" => int(x.lq.into()),
        "lqt" => milli(x.lqt_pm),
        "lqx" => int(x.lqx_bp),
        "lqw" => int(x.lqw.into()),
        "lqe" => milli(x.lqe_pm),
        "lqf" => int(x.lqf_pct),
        "xe" => int(x.xe.into()),
        "xea" => int(x.xea.into()),
        "xx" => int(x.xx.into()),
        "xk" => int(x.xk.into()),
        "x2c" => int(x.x2c.into()),
        "xbe" => int(x.xbe.into()),
        "xbm" => int(x.xbm.into()),
        "x2" => int(x.x2.into()),
        "x2m" => int(x.x2m.into()),
        "x2f" => int(x.x2f),
        "x2q" => int(x.x2q.into()),
        "n_tp" => uint(x.n_tp),
        "t_low" => milli(x.t_low_m),
        "t_high" => milli(x.t_high_m),
        "q" => int(x.q_pct),
        "be" => flag(x.be),
        "a" => milli(x.a_m),
        "rr" => milli(x.r_m),
        "s" => milli(x.s_pm),
        "slip" => int(x.slip_bps),
        "best" => flag(x.best_order),
        "lat" => int(x.lat_ms),
        "latx" => int(x.lat_exit_ms),
        "tpg" => milli(x.tp_gamma_m),
        "tpk" => milli(x.tp_kappa_m),
        "ns" => int(x.natr_src.into()),
        "ew" => int(x.ent_w_ms),
        "ex" => int(x.ent_x_bp),
        "ls" => milli(x.ls_m),
        "tt" => int(x.tx_min),
        "tb" => milli(x.tx_x_pm),
        "rf" => milli(x.rt_f_pm),
        "rs" => int(x.rt_s),
        "rw" => int(x.rw_min),
        "rwd" => milli(x.rw_d_pm),
        "rwt" => milli(x.rw_t_pm),
        "rre" => int(x.rre.into()),
        "rrd" => milli(x.rre_d_pm),
        "rrw" => int(x.rre_w_min),
        "rrb" => milli(x.rre_b_pm),
        "rrz" => milli(x.rre_z_pm),
        "rrn" => milli(x.rre_n_m),
        "bm" => int(x.be_mode.into()),
        "e2" => milli(x.e2_pm),
        "sn" => milli(x.sn_m),
        "sg" => int(x.sg.into()),
        "sb" => milli(x.sb_m),
        "sr" => milli(x.sr_m),
        "sd" => milli(x.sd_m),
        "tj" => milli(x.tj_m),
        "tl" => int(x.tl.into()),
        "nx" => milli(x.nx_m),
        "sl" => milli(x.sl_m),
        "sm" => milli(x.sm_pm),
        "s1" => milli(x.s1_pm),
        "cw" => int(x.cs_w),
        "cl" => milli(x.cs_lo_m),
        "ch" => milli(x.cs_hi_m),
        "cm" => milli(x.cs_m_m),
        "tu" => int(x.tu_min),
        "lt" => int(x.lt_min),
        "av" => int(x.av_bps),
        "aw" => int(x.aw_s),
        "ax" => milli(x.ax_pm),
        "sx" => milli(x.sx_pm),
        "sxk" => milli(x.sxk_m),
        "sxw" => int(x.sxw_min),
        "sk" => int(x.sk),
        "skf" => flag(x.skf != 0),
        "tpp" => flag(x.tpp),
        "trp" => flag(x.trp),
        "tr" => flag(x.tr),
        "tw" => int(x.tw.into()),
        "tg" => milli(x.tg_m),
        "tbm" => int(x.tbm),
        "tk" => int(x.tk),
        "tsx" => milli(x.tsx_m),
        "tan" => int(x.tan),
        "tsd" => milli(x.tsd_m),
        "vf" => int(x.vf.into()),
        "vs" => x
            .vsc
            .map_or_else(|| int(x.vs.into()), |u| Value::from(u.to_string())),
        "va" => milli(x.va_m),
        "vb" => milli(x.vb_pm),
        "vp" => milli(x.vp_m),
        "v0" => milli(x.v0_pm),
        "vm" => milli(x.vm_pm),
        "vz" => x
            .vzc
            .map_or_else(|| int(x.vz.into()), |u| Value::from(u.to_string())),
        "vr" => milli(x.vr_m),
        "w2" => int(x.w2_pct),
        "e2t" => int(x.e2t),
        "e2x" => int(x.e2x_bp),
        "s2" => flag(x.s2),
        "e1t" => int(x.e1t),
        "tn" => int(x.tn_pct),
        "tno" => milli(x.tno_m),
        "rnt" => int(x.rnt_pm),
        "rns" => int(x.rns_pm),
        "lvs" => int(x.lvs_pm),
        "fp" => int(x.fp_pct),
        "fz" => int(x.fz_m),
        "fza" => int(x.fza_m),
        "fzr" => int(x.fzr_m),
        "fzf" => int(x.fzf_pm),
        "fzt" => int(x.fzt_min),
        "fzs" => milli(x.fzs_pm),
        "fpl" => int(x.fpl),
        "fzb" => int(x.fzb_m),
        "fzbl" => int(x.fzbl_m),
        "fzy" => milli(x.fzy_pm),
        "fzm" => milli(x.fzm_pm),
        "rm" => int(x.rm.into()),
        "rx" => milli(x.rx_pm),
        "rk" => flag(x.rt_k),
        "rp" => flag(x.rt_p),
        "rd" => flag(x.rt_d1),
        "xs" => flag(x.x_side),
        "xc" => int(x.xc),
        "xp" => int(x.xp),
        "ez" => int(x.ez.into()),
        "fg" => milli(s.fg_m),
        "sw" => int(s.sw.into()),
        "swr" => uint(s.swr),
        "swd" => milli(s.swd_m),
        "swt" => int(s.swt.into()),
        "swf" => int(s.swf.into()),
        "swc" => int(s.swc.into()),
        "swb" => int(s.swb.into()),
        "nf" => int(s.nf.into()),
        "ev" => s
            .evc
            .map_or_else(|| int(s.ev.into()), |u| Value::from(u.to_string())),
        "ea" => milli(s.ea_m),
        "el" => milli(s.el_pm),
        "eh" => milli(s.eh_pm),
        "vx" => milli(s.vx_pm),
        "nq" => int(s.nq.into()),
        "nr" => milli(s.nr_m),
        "nb" => uint(s.nb),
        "hr" => hour(s.hr_min),
        "hw" => hour(s.hw_min),
        "fa" => Value::from(p.filt.name.clone()),
        "fo" => match p.filt.hi {
            None => Value::Null,
            Some(false) => Value::from("lo"),
            Some(true) => Value::from("hi"),
        },
        "fv" => p.filt.v.map_or(Value::Null, Value::from),
        "fu" => flag(p.filt.fu),
        "c" => uint(o.cool_min),
        "m" => uint(o.m_stops),
        "mm" => uint(o.mm_min),
        "s_glob" => uint(o.s_glob),
        "w" => uint(o.w_min),
        "ww" => uint(o.ww_min),
        "p" => uint(o.p),
        "reentry" => int(o.reentry.into()),
        "busy" => flag(o.busy),
        "pr" => int(o.pr.into()),
        "pw" => int(o.pw_ms),
        "mk" => int(p.mk.into()),
        "ek" => int(p.ek),
        "xb" => milli(p.xb),
        "ug" => s.ug.map_or(Value::Null, |u| Value::from(u.to_string())),
        "ue" => x.ue.map_or(Value::Null, |u| Value::from(u.to_string())),
        // TK-776 V3: units of the exit mechanics and the sources of the sockets `slope`, `vx`, `prio`
        "ulsl" => spec(s.lv.ulsl),
        "uvx" => spec(s.uvx),
        "upr" => spec(o.upr),
        k if UNIT_KEYS.contains(&k) => spec(
            x.um[UNIT_KEYS
                .iter()
                .position(|u| *u == k)
                .expect("ключ единицы")],
        ),
        _ => bail!("граф: у ключа {key} нет чтения"),
    })
}

/// A block value → text for `Params::set`; `None` — the key is not set (null for `fo`/`fv`).
fn val_text(kind: &str, key: &str, ty: Ty, v: &Value) -> Result<Option<String>> {
    let bad = || format!("граф: {kind}.{key} — значение {v} не того типа ({ty:?})");
    Ok(match (ty, v) {
        (Str, Value::String(s)) => Some(s.clone()),
        (LoHi, Value::String(s)) if s == "lo" || s == "hi" => Some(s.clone()),
        (LoHi | OptNum | Spec, Value::Null) => None,
        (Spec, Value::String(s)) => Some(s.clone()),
        // TK-776 V3: `ev`/`vs`/`vz` — a code or the source text
        (Int, Value::String(s)) if matches!(key, "ev" | "vs" | "vz") => Some(s.clone()),
        (Flag, Value::Bool(b)) => Some(if *b { "1" } else { "0" }.to_string()),
        (Int | Flag | Milli | Musd | Hour | OptNum, Value::Number(n)) => Some(n.to_string()),
        _ => bail!(bad()),
    })
}

fn block_of(kind: &str) -> Option<&'static Block> {
    BLOCKS.iter().find(|b| b.kind == kind)
}

/// Graph → `Params`: v1 — base `Params::base()`, the blocks' keys on top, without `validate` (the variant line over the graph does it); v2 — `v2::lower`.
pub fn lower(g: &Value) -> Result<Params> {
    let Some(top) = g.as_object() else {
        bail!("граф: ожидался объект JSON");
    };
    // TK-776 V2: blocks and wires (`graph/v2.rs`)
    if top.get("v").and_then(Value::as_u64) == Some(2) {
        return v2::lower(g);
    }
    for k in top.keys() {
        if !["v", "name", "side", "src", "ind", "sens", "act", "ui"].contains(&k.as_str()) {
            bail!("граф: неизвестное поле верхнего уровня «{k}»");
        }
    }
    match top.get("v").and_then(Value::as_u64) {
        Some(1) => {}
        _ => bail!(
            "граф: версия v = 1 или 2 обязательна (есть {:?})",
            top.get("v")
        ),
    }
    let mut p = Params::base();
    let (mut kinds, mut ids) = (HashSet::new(), HashSet::new());
    let mut w = Wiring::default();
    for layer in [Layer::Ind, Layer::Sens, Layer::Act] {
        let Some(arr) = top.get(layer.name()) else {
            continue;
        };
        let Some(arr) = arr.as_array() else {
            bail!("граф: «{}» — ожидался массив блоков", layer.name());
        };
        for b in arr {
            lower_block(&mut p, b, layer, &mut kinds, &mut ids, &mut w)?;
        }
    }
    w.apply(&mut p)?;
    Ok(p)
}

/// TK-776 V1 (arch-776v3 §4.6, graph v1): `vol` sources — blocks of the `ind` layer of kind `vol.*` (several, with different ids; they write no keys):
/// `vol.natr {p}`, `vol.rv {p}`, `vol.atrw {p}`, `vol.bbw {n, k}`, `vol.rng {n}`.
pub const VOL_KINDS: &[&str] = &["vol.natr", "vol.rv", "vol.atrw", "vol.bbw", "vol.rng"];

/// Unit sockets `in: {"unit": "<id источника vol>"}` in graph v1: liveness blocks (the liveness unit `ug`) and exit blocks (the exit unit `ue`).
const GATE_UNIT: &[&str] = &["live", "kill_level"];
const EXIT_UNIT: &[&str] = &["entry", "stop", "ladder", "trail", "exit"];

/// Sources and `unit` wires collected during lowering; applied after all the blocks.
#[derive(Default)]
struct Wiring {
    src: Vec<(String, ColSpec)>,
    /// (block kind, source id)
    gate: Vec<(String, String)>,
    exit: Vec<(String, String)>,
}

impl Wiring {
    fn spec(&self, kind: &str, id: &str) -> Result<ColSpec> {
        match self.src.iter().find(|(i, _)| i == id) {
            Some(&(_, s)) => Ok(s),
            None => bail!("граф: {kind}.unit — нет источника vol с id «{id}»"),
        }
    }

    /// One unit per socket group (V1); the rule «the old key if it expresses the wire»: NATR → `natr_p` / `natr_exit_p`, otherwise `ug` / `ue`.
    fn apply(&self, p: &mut Params) -> Result<()> {
        if let Some(s) = self.one(&self.gate, "живости")? {
            match s {
                ColSpec::Natr(n) if VOL_PERIODS.contains(&usize::from(n)) => {
                    p.set("natr_p", &n.to_string())?;
                    p.sig.ug = None;
                }
                _ => p.sig.ug = Some(s),
            }
        }
        if let Some(s) = self.one(&self.exit, "выходов")? {
            match s {
                ColSpec::Natr(n) if NATR_PERIODS.contains(&usize::from(n)) => {
                    p.set("natr_exit_p", &n.to_string())?;
                    p.exit.ue = None;
                }
                _ => p.exit.ue = Some(s),
            }
        }
        Ok(())
    }

    fn one(&self, wires: &[(String, String)], what: &str) -> Result<Option<ColSpec>> {
        let mut out: Option<(ColSpec, &str)> = None;
        for (kind, id) in wires {
            let s = self.spec(kind, id)?;
            match out {
                Some((o, k0)) if o != s => bail!(
                    "граф: разные единицы у {what} ({k0}.unit = {o}, {kind}.unit = {s}) — будет в V3"
                ),
                Some(_) => {}
                None => out = Some((s, kind)),
            }
        }
        Ok(out.map(|(s, _)| s))
    }
}

/// Parameters of the `vol.*` block → `ColSpec` (windows are integers, `k` is fractional).
fn vol_spec(kind: &str, pm: &Map<String, Value>) -> Result<ColSpec> {
    let allowed: &[&str] = match kind {
        "vol.bbw" => &["n", "k"],
        "vol.rng" => &["n"],
        _ => &["p"],
    };
    for k in pm.keys() {
        if !allowed.contains(&k.as_str()) {
            bail!("граф: у блока {kind} нет ключа «{k}»");
        }
    }
    let num = |k: &str| -> Result<String> {
        match pm.get(k) {
            Some(Value::Number(n)) => Ok(n.to_string()),
            Some(v) => bail!("граф: {kind}.{k} — значение {v} не того типа"),
            None => bail!("граф: {kind}.{k} — не задано"),
        }
    };
    let text = match kind {
        "vol.natr" => format!("natr{}", num("p")?),
        "vol.rv" => format!("rv{}", num("p")?),
        "vol.atrw" => format!("atrw{}", num("p")?),
        "vol.bbw" => format!("bbw{}k{}", num("n")?, num("k")?),
        "vol.rng" => format!("rng{}", num("n")?),
        _ => bail!("граф: неизвестный вид блока «{kind}»"),
    };
    parse_col(&text).with_context(|| format!("граф: {kind}"))
}

fn lower_block(
    p: &mut Params,
    b: &Value,
    layer: Layer,
    kinds: &mut HashSet<String>,
    ids: &mut HashSet<String>,
    w: &mut Wiring,
) -> Result<()> {
    let Some(b) = b.as_object() else {
        bail!("граф: блок слоя {} — ожидался объект", layer.name());
    };
    for k in b.keys() {
        if !["id", "kind", "p", "in", "title", "ui"].contains(&k.as_str()) {
            bail!("граф: неизвестное поле блока «{k}»");
        }
    }
    let kind = b.get("kind").and_then(Value::as_str).unwrap_or("");
    let id = b.get("id").and_then(Value::as_str).unwrap_or("");
    let empty = Map::new();
    let pm = match b.get("p") {
        None => &empty,
        Some(Value::Object(m)) => m,
        Some(_) => bail!("граф: {kind}.p — ожидался объект"),
    };
    // TK-776 V1: a `vol` source is its own block kind, repeats of the kind are allowed (different ids)
    if VOL_KINDS.contains(&kind) {
        if layer != Layer::Ind {
            bail!("граф: блок {kind} — слой ind, а не {}", layer.name());
        }
        if id.is_empty() {
            bail!("граф: у блока {kind} нет id");
        }
        if !ids.insert(id.to_string()) {
            bail!("граф: повтор id «{id}»");
        }
        if b.get("in").is_some_and(|v| !v.is_array()) {
            bail!("граф: у блока {kind} нет гнёзд");
        }
        w.src.push((id.to_string(), vol_spec(kind, pm)?));
        return Ok(());
    }
    // TK-776 V1: the unit socket `in: {"unit": "<id>"}` (the `in` array — as before, for drawing only)
    if let Some(Value::Object(inp)) = b.get("in") {
        for (sock, v) in inp {
            let Some(src) = v.as_str() else {
                bail!("граф: {kind}.{sock} — ожидался id источника строкой");
            };
            let to = match sock.as_str() {
                "unit" if GATE_UNIT.contains(&kind) => &mut w.gate,
                "unit" if EXIT_UNIT.contains(&kind) => &mut w.exit,
                _ => bail!("граф: у блока {kind} нет гнезда «{sock}»"),
            };
            to.push((kind.to_string(), src.to_string()));
        }
    }
    let Some(spec) = block_of(kind) else {
        bail!("граф: неизвестный вид блока «{kind}»");
    };
    if spec.layer != layer {
        bail!(
            "граф: блок {kind} — слой {}, а не {}",
            spec.layer.name(),
            layer.name()
        );
    }
    if id.is_empty() {
        bail!("граф: у блока {kind} нет id");
    }
    if !ids.insert(id.to_string()) {
        bail!("граф: повтор id «{id}»");
    }
    if !kinds.insert(kind.to_string()) {
        bail!("граф: блок вида {kind} повторён (v1 — не больше одного)");
    }
    for (key, v) in pm {
        let Some(&(_, ty)) = spec.keys.iter().find(|(k, _)| k == key) else {
            bail!("граф: у блока {kind} нет ключа «{key}»");
        };
        if let Some(t) = val_text(kind, key, ty, v)? {
            p.set(key, &t)
                .with_context(|| format!("граф: {kind}.{key}"))?;
        }
    }
    Ok(())
}

/// A graph file → the base of the variants (the keys of the variant line go on top).
pub fn load(path: &Path) -> Result<Params> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let g: Value =
        serde_json::from_str(&text).with_context(|| format!("граф {}: JSON", path.display()))?;
    lower(&g).with_context(|| path.display().to_string())
}

/// `Params` → the text of `graph.json` v1: all keys of all blocks, the order — as in `BLOCKS`.
pub fn export(p: &Params, name: &str, side: &str, src_keys: &str) -> Result<String> {
    let js = |v: &Value| serde_json::to_string(v).expect("json");
    let mut o = String::new();
    let _ = write!(
        o,
        "{{\n  \"v\": 1,\n  \"name\": {},\n  \"side\": {},\n  \"src\": {{\"keys\": {}}},\n",
        js(&Value::from(name)),
        js(&Value::from(side)),
        js(&Value::from(src_keys))
    );
    for layer in [Layer::Ind, Layer::Sens, Layer::Act] {
        let _ = writeln!(o, "  \"{}\": [", layer.name());
        let bl: Vec<&Block> = BLOCKS.iter().filter(|b| b.layer == layer).collect();
        for (i, b) in bl.iter().enumerate() {
            let inp: Vec<Value> = b.inp.iter().map(|s| Value::from(*s)).collect();
            let mut kv = Vec::new();
            for (k, _) in b.keys {
                kv.push(format!("{}: {}", js(&Value::from(*k)), js(&get(p, k)?)));
            }
            let _ = writeln!(
                o,
                "    {{\"id\": \"{k}\", \"kind\": \"{k}\", \"in\": {}, \"p\": {{{}}}}}{}",
                js(&Value::from(inp)),
                kv.join(", "),
                if i + 1 < bl.len() { "," } else { "" },
                k = b.kind
            );
        }
        let _ = writeln!(o, "  ],");
    }
    o.push_str("  \"ui\": {\"layout\": \"vertical\"}\n}\n");
    Ok(o)
}

/// The key line `k=v …` that the graph gives (for printing and checking: the line over `Params::base()` = the graph).
pub fn keys_line(p: &Params) -> Result<String> {
    let base = Params::base();
    let mut out = Vec::new();
    for b in BLOCKS {
        for (k, ty) in b.keys {
            let v = get(p, k)?;
            if v == get(&base, k)? {
                continue;
            }
            if let Some(t) = val_text(b.kind, k, *ty, &v)? {
                out.push(format!("{k}={t}"));
            }
        }
    }
    Ok(out.join(" "))
}

pub mod keys;
pub mod v2;

#[cfg(test)]
mod tests;
