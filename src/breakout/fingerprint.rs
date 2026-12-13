//! Variant parameter fingerprint (TK-806, audit TK-762 D3): the `params` line in `meta.json` and the «graph → keys» check (`breakout graph`).
//!
//! The text — the earlier hand-written `Debug` (`Имя { поле: значение, … }`; a field added after the first runs is printed only when it differs from the
//! default — so that the fingerprint of earlier runs does not change). The fingerprint does not depend on the structs' `Debug`: every struct is destructured without `..`
//! (a new field does not build until it is entered here — print it or not), the `Debug` of `params` is derived and is not part of the fingerprint.
//! The signal cache key is a separate exhaustive text `sigcache::cfg_key_text`. Not the hot path: once per variant.

use super::params::{ExitCfg, FilterCfg, LevelCfg, Params, PortCfg, SigCfg, UNIT_KEYS};
use std::fmt::{self, Display, Formatter};

/// Variant fingerprint (`meta.json` `params`).
pub fn fingerprint(p: &Params) -> String {
    Fp(p).to_string()
}

/// Writer of `Имя { поле: значение, … }` — the form of `Formatter::debug_struct` without `{:#?}`.
struct W<'a, 'b> {
    f: &'a mut Formatter<'b>,
    any: bool,
    r: fmt::Result,
}

impl<'a, 'b> W<'a, 'b> {
    fn new(f: &'a mut Formatter<'b>, name: &str) -> Self {
        let r = f.write_str(name);
        W { f, any: false, r }
    }

    fn field(&mut self, k: &str, v: &dyn Display) -> &mut Self {
        if self.r.is_ok() {
            let sep = if self.any { ", " } else { " { " };
            self.r = write!(self.f, "{sep}{k}: {v}");
            self.any = true;
        }
        self
    }

    fn finish(&mut self) -> fmt::Result {
        self.r?;
        if self.any {
            self.f.write_str(" }")
        } else {
            Ok(())
        }
    }
}

/// Value of a leaf in the standard library's `Debug` form (strings in quotes, `Option`, `f64` with a point).
struct Dbg<T>(T);

impl<T: fmt::Debug> Display for Dbg<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

struct Fp<'a>(&'a Params);

impl Display for Fp<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let Params {
            sig,
            exit,
            port,
            filt,
            mk,
            ek,
            xb,
        } = self.0;
        let mut d = W::new(f, "Params");
        d.field("sig", &FpSig(sig))
            .field("exit", &FpExit(exit))
            .field("port", &FpPort(port))
            .field("filt", &FpFilt(filt));
        // §13.28, TK-660, TK-669: at 0 — the fingerprint of the versions before the key
        if *mk != 0 {
            d.field("mk", mk);
        }
        if *ek != 0 {
            d.field("ek", ek);
        }
        if *xb != 0 {
            d.field("xb", xb);
        }
        d.finish()
    }
}

struct FpLv<'a>(&'a LevelCfg);

impl Display for FpLv<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let LevelCfg {
            tf_min,
            k,
            d_pm,
            n,
            tau_pm,
            l_days,
            pk,
            lx,
            lw,
            lk,
            ld,
            lsl_m,
            lm,
            lz,
            pp,
            li,
            lr,
            bt,
            kd,
            ulsl,
        } = self.0;
        let mut d = W::new(f, "LevelCfg");
        d.field("tf_min", tf_min)
            .field("k", k)
            .field("d_pm", d_pm)
            .field("n", n)
            .field("tau_pm", tau_pm)
            .field("l_days", l_days)
            .field("pk", pk);
        // at `lx = 0` — the fingerprint of the versions before TK-668
        if *lx != 0 {
            d.field("lx", lx).field("lw", lw);
        }
        if *lx == 4 {
            d.field("lk", lk).field("ld", ld).field("lsl_m", lsl_m);
        }
        if *lm != 0 {
            d.field("lm", lm);
        }
        if *lz {
            d.field("lz", lz);
        }
        if *pp {
            d.field("pp", pp);
        }
        if *li {
            d.field("li", li);
        }
        if *lr {
            d.field("lr", lr);
        }
        if *bt {
            d.field("bt", bt);
        }
        // `kd = 1` is printed as the old flag (`true`) — the fingerprint of earlier runs is the same
        if *kd == 1 {
            d.field("kd", &true);
        }
        if let Some(u) = ulsl {
            d.field("ulsl", u);
        }
        d.finish()
    }
}

struct FpSig<'a>(&'a SigCfg);

impl Display for FpSig<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let SigCfg {
            lv,
            natr_p,
            natr_min_pm,
            t1h_u,
            t24_u,
            nc24,
            track_pm,
            e_pm,
            color,
            f_pm,
            r_min,
            ban,
            ap,
            pb,
            fr_h_min,
            fr_k,
            fr_share,
            fr_b_pm,
            fg_m,
            sw,
            swr,
            swd_m,
            swt,
            swf,
            swc,
            swb,
            nf,
            ev,
            ea_m,
            el_pm,
            eh_pm,
            vx_pm,
            hr_min,
            hw_min,
            fw_min,
            ft,
            fc,
            fx_min,
            nq,
            nr_m,
            nb,
            fq_min,
            fq_b_pm,
            ra_pm,
            ra_w,
            jw_pct,
            jk,
            jg_min,
            ja_min,
            jx_pm,
            jd_pm,
            jt,
            jv_pct,
            jn_min,
            pl,
            pn_min,
            ph_pm,
            pf_pct,
            pv_pm,
            pz,
            pe2_pm,
            kc,
            kl_pm,
            kh_pm,
            kk,
            kt_pm,
            kw_min,
            ov_m,
            ow_min,
            ob_min,
            om_pm,
            wm,
            ug,
            evc,
            uvx,
        } = self.0;
        let mut d = W::new(f, "SigCfg");
        d.field("lv", &FpLv(lv))
            .field("natr_p", natr_p)
            .field("natr_min_pm", natr_min_pm)
            .field("t1h_u", t1h_u)
            .field("t24_u", t24_u)
            .field("track_pm", track_pm)
            .field("e_pm", e_pm)
            .field("color", color)
            .field("f_pm", f_pm)
            .field("r_min", r_min)
            .field("ban", ban)
            .field("ap", ap)
            .field("pb", pb)
            .field("fr_h_min", fr_h_min)
            .field("fr_k", fr_k)
            .field("fr_share", fr_share)
            .field("fr_b_pm", fr_b_pm);
        // at `fg = 0` — the fingerprint of the versions before TK-669; then — each key only when enabled
        if *fg_m != 0 {
            d.field("fg_m", fg_m);
        }
        // TK-847: coin activity (aggTrades in 24 h) — only when enabled
        if *nc24 != 0 {
            d.field("nc24", nc24);
        }
        // TK-832: re-breakout after a zakol (a stab through the level) — only when enabled
        if *sw != 0 {
            d.field("sw", sw)
                .field("swr", swr)
                .field("swd_m", swd_m)
                .field("swt", swt);
            if *swf != 0 {
                d.field("swf", swf);
            }
            if *swc != 0 {
                d.field("swc", swc);
            }
            if *swb != 0 {
                d.field("swb", swb);
            }
        }
        if *nf != 0 {
            d.field("nf", nf);
        }
        if *ev != 0 {
            match evc {
                Some(u) => d.field("ev", u),
                None => d.field("ev", ev),
            }
            .field("ea_m", ea_m)
            .field("el_pm", el_pm)
            .field("eh_pm", eh_pm);
        }
        if *vx_pm != 0 {
            d.field("vx_pm", vx_pm);
        }
        if let Some(u) = uvx {
            d.field("uvx", u);
        }
        if *hw_min != 0 {
            d.field("hr_min", hr_min).field("hw_min", hw_min);
        }
        if *fw_min != 0 {
            d.field("fw_min", fw_min);
        }
        if *ft != 1 {
            d.field("ft", ft);
        }
        if *fc != 1 {
            d.field("fc", fc);
        }
        if *fx_min != 0 {
            d.field("fx_min", fx_min);
        }
        if *nq != 0 {
            d.field("nq", nq).field("nr_m", nr_m).field("nb", nb);
        }
        if *fq_min != 0 || *fq_b_pm != 0 {
            d.field("fq_min", fq_min).field("fq_b_pm", fq_b_pm);
        }
        if *ra_pm != 0 || *ra_w != 0 {
            d.field("ra_pm", ra_pm).field("ra_w", ra_w);
        }
        if *jw_pct != 0 {
            d.field("jw_pct", jw_pct)
                .field("jk", jk)
                .field("jg_min", jg_min)
                .field("ja_min", ja_min)
                .field("jx_pm", jx_pm)
                .field("jd_pm", jd_pm);
        }
        // TK-808: place of the first lot — only when `pl > 0` (at `pl = 1` and a line: `jk` … `jd`)
        if *pl != 0 {
            d.field("pl", pl)
                .field("pn_min", pn_min)
                .field("ph_pm", ph_pm)
                .field("pf_pct", pf_pct)
                .field("pv_pm", pv_pm)
                .field("pz", pz)
                .field("pe2_pm", pe2_pm);
            if *pl == 1 && *jw_pct == 0 {
                d.field("jk", jk)
                    .field("jg_min", jg_min)
                    .field("ja_min", ja_min)
                    .field("jx_pm", jx_pm)
                    .field("jd_pm", jd_pm);
            }
        }
        // TK-813: line bars — only those that are not minute bars
        if *jt != 1 {
            d.field("jt", jt);
        }
        // TK-814: the line breakout form — only when enabled
        if *jv_pct != 0 {
            d.field("jv_pct", jv_pct);
        }
        if *jn_min != 0 {
            d.field("jn_min", jn_min);
        }
        // TK-811: weak breakout — each feature only when enabled, `wm` — when any of them is
        if *kc != 0 {
            d.field("kc", kc)
                .field("kl_pm", kl_pm)
                .field("kh_pm", kh_pm)
                .field("kk", kk)
                .field("kt_pm", kt_pm)
                .field("kw_min", kw_min);
        }
        if *ov_m != 0 {
            d.field("ov_m", ov_m)
                .field("ow_min", ow_min)
                .field("ob_min", ob_min)
                .field("om_pm", om_pm);
        }
        if *kc != 0 || *ov_m != 0 {
            d.field("wm", wm);
        }
        if let Some(u) = ug {
            d.field("ug", u);
        }
        d.finish()
    }
}

struct FpExit<'a>(&'a ExitCfg);

impl Display for FpExit<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let x = self.0;
        let ExitCfg {
            natr_p,
            n_tp,
            t_low_m,
            t_high_m,
            q_pct,
            be,
            a_m,
            r_m,
            s_pm,
            slip_bps,
            best_order,
            lat_ms,
            lat_exit_ms,
            tp_gamma_m,
            tp_kappa_m,
            natr_src,
            ent_w_ms,
            ent_x_bp,
            ls_m,
            tx_min,
            tx_x_pm,
            rt_f_pm,
            rt_s,
            be_mode,
            e2_pm,
            sn_m,
            sg,
            sb_m,
            sr_m,
            sd_m,
            tj_m,
            tl,
            nx_m,
            sl_m,
            zs_pm,
            cs_w,
            cs_lo_m,
            cs_hi_m,
            cs_m_m,
            tu_min,
            tpp,
            trp,
            vf,
            vs,
            va_m,
            vb_pm,
            vp_m,
            v0_pm,
            vm_pm,
            vz,
            vr_m,
            sm_pm,
            w2_pct,
            jw_pct,
            je_pm,
            jm,
            e2t,
            e2x_bp,
            rnt_pm,
            rns_pm,
            fp_pct,
            fz_m,
            fza_m,
            fzr_m,
            fzf_pm,
            fzt_min,
            fzs_pm,
            fpl,
            fzb_m,
            fzbl_m,
            fzy_pm,
            fzm_pm,
            q_den,
            rm,
            rx_pm,
            lvs_pm,
            s2,
            e1t,
            tn_pct,
            tno_m,
            rt_k,
            rt_p,
            rt_d1,
            x_side,
            xc,
            xp,
            ez,
            // the order log (`--keep-orders`) does not affect the computation — it is not part of the fingerprint
            keep_orders: _,
            ue,
            tr,
            vsc,
            vzc,
            um,
            tw,
            tg_m,
            tbm,
            tk,
            tsx_m,
            tan,
            tsd_m,
            lt_min,
            av_bps,
            aw_s,
            ax_pm,
            sx_pm,
            sxk_m,
            sxw_min,
            sk,
            skf,
            pl,
            gk,
            gs_pct,
            gp,
            e1b_pm,
            e1c_pm,
            lq,
            lqt_pm,
            lqx_bp,
            lqw,
            lqe_pm,
            lqf_pct,
            xe,
            xea,
            xx,
            xk,
            x2c,
            xbe,
            xbm,
            rw_min,
            rw_d_pm,
            rw_t_pm,
            rre,
            rre_d_pm,
            rre_w_min,
            rre_b_pm,
            rre_z_pm,
            rre_n_m,
            x2,
            x2m,
            x2f,
            x2q,
            l2s_pm,
            s1_pm,
            ps_pm,
            jq_pct,
        } = x;
        let mut d = W::new(f, "ExitCfg");
        d.field("natr_p", natr_p)
            .field("n_tp", n_tp)
            .field("t_low_m", t_low_m)
            .field("t_high_m", t_high_m)
            .field("q_pct", q_pct)
            .field("be", be)
            .field("a_m", a_m)
            .field("r_m", r_m)
            .field("s_pm", s_pm)
            .field("slip_bps", slip_bps)
            .field("best_order", best_order)
            .field("lat_ms", lat_ms)
            .field("lat_exit_ms", lat_exit_ms)
            .field("tp_gamma_m", tp_gamma_m)
            .field("tp_kappa_m", tp_kappa_m)
            .field("natr_src", natr_src)
            .field("ent_w_ms", ent_w_ms)
            .field("ent_x_bp", ent_x_bp)
            .field("ls_m", ls_m)
            .field("tx_min", tx_min)
            .field("tx_x_pm", tx_x_pm)
            .field("rt_f_pm", rt_f_pm)
            .field("rt_s", rt_s)
            .field("be_mode", be_mode)
            .field("e2_pm", e2_pm)
            .field("sn_m", sn_m)
            .field("sg", sg)
            .field("sb_m", sb_m)
            .field("sr_m", sr_m)
            .field("sd_m", sd_m)
            .field("tj_m", tj_m)
            .field("tl", tl);
        // with the §13.31 keys off — the fingerprint of the versions before §13.31; then — each key only when enabled
        if x.stop_redesign_opts() {
            d.field("nx_m", nx_m)
                .field("sl_m", sl_m)
                .field("zs_pm", zs_pm)
                .field("cs_w", cs_w)
                .field("cs_lo_m", cs_lo_m)
                .field("cs_hi_m", cs_hi_m)
                .field("cs_m_m", cs_m_m);
        }
        if *tu_min != 0 {
            d.field("tu_min", tu_min);
        }
        if *tpp || *trp {
            d.field("tpp", tpp).field("trp", trp);
        }
        if *vf != 0 {
            d.field("vf", vf);
            match vsc {
                Some(u) => d.field("vs", u),
                None => d.field("vs", vs),
            }
            .field("va_m", va_m)
            .field("vb_pm", vb_pm)
            .field("vp_m", vp_m)
            .field("v0_pm", v0_pm)
            .field("vm_pm", vm_pm);
            match vzc {
                Some(u) => d.field("vz", u),
                None => d.field("vz", vz),
            }
            .field("vr_m", vr_m);
        }
        if *w2_pct != 50 || *e2t != 0 || *s2 {
            d.field("w2_pct", w2_pct).field("e2t", e2t).field("s2", s2);
        }
        // TK-815: the second lot — a stop order beyond the level, only when enabled
        if *e2x_bp != 0 {
            d.field("e2x_bp", e2x_bp);
        }
        // TK-827: targets and anchors at round numbers and levels — only when enabled
        if *rnt_pm != 0 {
            d.field("rnt_pm", rnt_pm);
        }
        if *rns_pm != 0 {
            d.field("rns_pm", rns_pm);
        }
        // TK-865: the far part of the lot — only when on (the fingerprints of the earlier runs do not change)
        if *fp_pct != 0 {
            d.field("fp_pct", fp_pct);
            d.field("fz_m", fz_m);
            d.field("fza_m", fza_m);
            d.field("fzr_m", fzr_m);
            d.field("fzf_pm", fzf_pm);
            d.field("fzt_min", fzt_min);
            // TK-918: only when on (the fingerprints of the TK-865 / TK-914 far runs do not change)
            if *fzs_pm != 0 {
                d.field("fzs_pm", fzs_pm);
            }
            // TK-929: only when on
            if *fpl != 0 {
                d.field("fpl", fpl);
            }
            if *fzb_m != 0 {
                d.field("fzb_m", fzb_m);
                d.field("fzbl_m", fzbl_m);
            }
            if *fzy_pm != 0 {
                d.field("fzy_pm", fzy_pm);
            }
            if *fzm_pm != 0 {
                d.field("fzm_pm", fzm_pm);
            }
        }
        // TK-918: internal, set only by the far split (never on a parsed config)
        if *q_den != 100 {
            d.field("q_den", q_den);
        }
        // TK-870: the maker return exit — only when on
        if *rm != 0 {
            d.field("rm", rm);
            d.field("rx_pm", rx_pm);
        }
        if *lvs_pm != 0 {
            d.field("lvs_pm", lvs_pm);
        }
        if *sm_pm != 0 {
            d.field("sm_pm", sm_pm);
        }
        if *e1t != 0 {
            d.field("e1t", e1t);
        }
        if *tn_pct != 0 {
            d.field("tn_pct", tn_pct).field("tno_m", tno_m);
        }
        if *rt_k {
            d.field("rt_k", rt_k);
        }
        // TK-800: `rp`, `xs` default to 1 — only `false` is printed; `ez` — only when `≠ 2`
        if !*rt_p {
            d.field("rt_p", rt_p);
        }
        if *rt_d1 {
            d.field("rt_d1", rt_d1);
        }
        if !*x_side {
            d.field("x_side", x_side);
        }
        // TK-834: trigger by the opposite side and the exit price at the order's arrival — only when enabled
        if *xc != 0 {
            d.field("xc", xc);
        }
        if *xp != 0 {
            d.field("xp", xp);
        }
        if *ez != 2 {
            d.field("ez", ez);
        }
        if *jw_pct != 0 {
            d.field("jw_pct", jw_pct).field("je_pm", je_pm);
        }
        if *jm != 1 {
            d.field("jm", jm);
        }
        // TK-808: place of the first lot and the ladder — only when the key is on
        if *pl != 0 {
            d.field("pl", pl);
        }
        if *gk != 0 {
            d.field("gk", gk).field("gs_pct", gs_pct).field("gp", gp);
        }
        // TK-852: the first lot in equal parts (`e1b`, `e1c`) — only when enabled
        if *e1b_pm != 0 {
            d.field("e1b_pm", e1b_pm).field("e1c_pm", e1c_pm);
        }
        // TK-936: the entry ladder (`lq`) — only when enabled
        if *lq != 0 {
            d.field("lq", lq)
                .field("lqt_pm", lqt_pm)
                .field("lqx_bp", lqx_bp)
                .field("lqw", lqw)
                .field("lqe_pm", lqe_pm)
                .field("lqf_pct", lqf_pct);
        }
        // TK-951: the external entry / exit times (`xe`, `xx`) — only when enabled
        if *xe != 0 {
            d.field("xe", xe);
        }
        // TK-1044: the external entry without the anchor gate — only when enabled
        if *xea != 0 {
            d.field("xea", xea);
        }
        if *xx != 0 {
            d.field("xx", xx);
        }
        // TK-954: skip a setup / cancel lot 2 at an external moment — only when enabled
        if *xk != 0 {
            d.field("xk", xk);
        }
        if *x2c != 0 {
            d.field("x2c", x2c);
        }
        // TK-968: the stop to the entry price at an external moment (`xbe`) — only when enabled
        if *xbe != 0 {
            d.field("xbe", xbe);
        }
        if *xbm != 0 {
            d.field("xbm", xbm);
        }
        // TK-1038: the return pause from the break (`rw`, `rwd`, `rwt`) and the retest re-sell (`rre` and its keys) — only when enabled
        if *rw_min != 0 {
            d.field("rw", rw_min)
                .field("rwd", rw_d_pm)
                .field("rwt", rw_t_pm);
        }
        if *rre != 0 {
            d.field("rre", rre)
                .field("rrd", rre_d_pm)
                .field("rrw", rre_w_min)
                .field("rrb", rre_b_pm)
                .field("rrz", rre_z_pm)
                .field("rrn", rre_n_m);
        }
        // TK-953: lot 2 / an add-on lot at an external time (`x2`, `x2m`, `x2f`, `x2q`) — only when enabled
        if *x2 != 0 {
            d.field("x2", x2)
                .field("x2m", x2m)
                .field("x2f", x2f)
                .field("x2q", x2q);
        }
        // TK-893: the lot-2-only tighter stop (`l2s`) — only when enabled
        if *l2s_pm != 0 {
            d.field("l2s_pm", l2s_pm);
        }
        // TK-985: lot 1's stop while lot 2 is pending (`s1`) — only when enabled
        if *s1_pm != 0 {
            d.field("s1_pm", s1_pm);
        }
        // TK-813: the first lot's stop on idea cancellation, the second lot's share on line signals — only when enabled
        if *ps_pm != 0 {
            d.field("ps_pm", ps_pm);
        }
        if *jq_pct != 0 {
            d.field("jq_pct", jq_pct);
        }
        if let Some(u) = ue {
            d.field("ue", u);
        }
        if !*tr {
            d.field("tr", tr);
        }
        for (k, u) in UNIT_KEYS.iter().zip(um) {
            if let Some(u) = u {
                d.field(k, u);
            }
        }
        // TK-789: protection fields — only when the key is on (meta.json of earlier runs stays as before)
        if *lt_min != 0 {
            d.field("lt_min", lt_min);
        }
        if *av_bps != 0 {
            d.field("av_bps", av_bps).field("aw_s", aw_s);
        }
        if *ax_pm != 0 {
            d.field("ax_pm", ax_pm);
        }
        if *sx_pm != 0 {
            d.field("sx_pm", sx_pm)
                .field("sxk_m", sxk_m)
                .field("sxw_min", sxw_min);
        }
        // TK-999: the stuck-position exit — only when on (`skf` only when not its default 1)
        if *sk != 0 {
            d.field("sk", sk);
            if *skf != 1 {
                d.field("skf", skf);
            }
        }
        if *tw != 0 {
            d.field("tw", tw)
                .field("tg_m", tg_m)
                .field("tbm", tbm)
                .field("tk", tk)
                .field("tsx_m", tsx_m)
                .field("tan", tan)
                .field("tsd_m", tsd_m);
        }
        d.finish()
    }
}

struct FpPort<'a>(&'a PortCfg);

impl Display for FpPort<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let PortCfg {
            cool_min,
            m_stops,
            mm_min,
            s_glob,
            w_min,
            ww_min,
            p,
            reentry,
            zn,
            sre,
            srm,
            busy,
            pr,
            pw_ms,
            upr,
        } = self.0;
        let mut d = W::new(f, "PortCfg");
        d.field("cool_min", cool_min)
            .field("m_stops", m_stops)
            .field("mm_min", mm_min)
            .field("s_glob", s_glob)
            .field("w_min", w_min)
            .field("ww_min", ww_min)
            .field("p", p)
            .field("reentry", reentry)
            .field("busy", busy);
        // at `pr = 0`, `pw = 0`, `zn = 0` — the fingerprint of the versions before the keys
        if *zn != 0 {
            d.field("zn", zn);
        }
        // TK-999: the re-entry after a stuck-position exit — only when on
        if *sre != 0 {
            d.field("sre", sre);
            if *srm != 0 {
                d.field("srm", srm);
            }
        }
        if *pr != 0 || *pw_ms != 0 {
            d.field("pr", pr).field("pw_ms", pw_ms);
        }
        if let Some(u) = upr {
            d.field("upr", u);
        }
        d.finish()
    }
}

struct FpFilt<'a>(&'a FilterCfg);

impl Display for FpFilt<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        // the earlier derived `Debug`: a string in quotes, `Option` as `Some(…)` / `None`
        let FilterCfg { name, hi, v, fu } = self.0;
        let mut d = W::new(f, "FilterCfg");
        d.field("name", &Dbg(name))
            .field("hi", &Dbg(hi))
            .field("v", &Dbg(v));
        // TK-870: only when on (the fingerprints of the earlier runs do not change)
        if *fu {
            d.field("fu", fu);
        }
        d.finish()
    }
}

/// Fingerprint of the level (`LevelCfg`) — part of `fingerprint`.
pub fn level_text(c: &LevelCfg) -> String {
    FpLv(c).to_string()
}

/// Fingerprint of the signal (`SigCfg`) — part of `fingerprint`.
pub fn sig_text(c: &SigCfg) -> String {
    FpSig(c).to_string()
}

/// Fingerprint of the exit (`ExitCfg`) — part of `fingerprint`.
pub fn exit_text(c: &ExitCfg) -> String {
    FpExit(c).to_string()
}
