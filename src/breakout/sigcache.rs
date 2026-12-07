//! TK-607 (L2): signal cache of phase 1. Phase 1 depends only on `(SigCfg, сторона)`, the grid, the set of coins, the `.b42` minute bars and the trades;
//! its output is `Vec<TSig>` (after `sort_tsigs`) and `TickCtr`. One file per job — `<cache>/<key>.sg`; on a hit phase 1 does not run for the job.
//!
//! The job key = sha256 of: the run base (format versions, sha256 of the executable, `unzip -v`, `t0_ms`, grid constants, coin list,
//! fingerprints of the `.b42` files and of ALL daily zips of the window's coins — size, mtime or «no file»; recomputed on every run, so replacing
//! any zip or `.b42` changes the keys) + side + the exhaustive text of `SigCfg`/`LevelCfg` (without `..`: a new field breaks the build). Audit of inputs —
//! `docs/findings/p42-speed-2026-11-18/phase1-inputs.txt`. Jobs with `ap != 0` are not cached (`came_from_above` reads the previous day).
//! A write happens only if phase 1 passed without day-loading errors (an error is indistinguishable from «no file» and would pin a truncated result).

use super::params::{LevelCfg, SigCfg};
use super::store::{compress, free_bytes, STORE_VERSION};
use super::tick::{TSig, TickCtr, AP_LOOKBACK_DAYS, DAY_MS};
use super::Side;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// Version of the record format and of the key composition. 2 — TK-697: the signal record gained `nxt` (price of the next level); the key text `cfg_key_text` did not change
/// (the field depends only on `SigCfg` and the signal minute, the exit keys `tn`/`tno` are not part of the signal cache).
pub const SIGCACHE_VERSION: u32 = 2;
const MAGIC: [u8; 4] = *b"SG42";
const HEAD_LEN: usize = 4 + 4 + 4 + 5 * 8 + 4 + 4;
const TSIG_LEN: usize = 8 + 2 + 4 + 4 + 4 + 2 + 4 + 8 + 8 + 1 + 8;

#[derive(Debug, Clone)]
pub struct SigCacheOpts {
    pub dir: PathBuf,
    pub min_free_gb: u64,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct SigCacheCounters {
    pub hit: u64,
    pub miss: u64,
    pub written: u64,
    pub skipped: u64,
    pub bad: u64,
}

pub struct SigCache {
    dir: PathBuf,
    base: [u8; 32],
    /// TK-751 (`bt`): fingerprint of the exchange step file (Binance USD-M) (`tick-sizes.csv` next to `.b42`) — part of the key only for jobs with `bt`.
    ex_fp: String,
    min_free_bytes: u64,
    read_only: AtomicBool,
    hit: AtomicU64,
    miss: AtomicU64,
    written: AtomicU64,
    skipped: AtomicU64,
    bad: AtomicU64,
}

fn fingerprint(h: &mut Sha256, path: &Path) {
    match fs::metadata(path)
        .ok()
        .and_then(|m| super::store::SrcMeta::of(&m))
    {
        Some(m) => h.update(format!("{}:{}:{};", m.size, m.mtime_s, m.mtime_ns)),
        None => h.update(b"absent;"),
    }
}

/// Exhaustive text of the signal configuration: every field is named explicitly, without `..` — a field added to `SigCfg`/`LevelCfg` does not build until it is entered into the key.
pub fn cfg_key_text(cfg: &SigCfg) -> String {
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
        // TK-773b: line signals do not go into the cache (`key` is `None` when `jw > 0`)
        jw_pct: _,
        jk: _,
        jg_min: _,
        ja_min: _,
        jx_pm: _,
        jd_pm: _,
        jt: _,
        jv_pct: _,
        jn_min: _,
        // TK-808: place of the first lot — signals with a threshold (`TSig::lx`) do not go into the cache (`key` is `None` when `pl > 0`)
        pl: _,
        pn_min: _,
        ph_pm: _,
        pf_pct: _,
        pv_pm: _,
        pz: _,
        pe2_pm: _,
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
    } = cfg;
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
    } = lv;
    // TK-669: `fg` — in the text only when ≠ 0 (the text of earlier configurations does not change)
    let fg = if *fg_m != 0 {
        format!(",fg_m={fg_m}")
    } else {
        String::new()
    };
    // TK-832: re-breakout after a zakol (a stab through the level) — only when `sw ≠ 0` (such jobs do not go into the cache, the text is for completeness of the key)
    let sws = if *sw != 0 {
        format!(",sw={sw},swr={swr},swd_m={swd_m},swt={swt},swf={swf},swc={swc},swb={swb}")
    } else {
        String::new()
    };
    // TK-681: `nf`, `ev/ea/el/eh` — only when ≠ 0
    let nfs = if *nf != 0 {
        format!(",nf={nf}")
    } else {
        String::new()
    };
    let evs = if *ev != 0 {
        // TK-776 V3: a source outside the codes — as text (`ev=atrw30`)
        let ev = evc.map_or_else(|| ev.to_string(), |u| u.to_string());
        format!(",ev={ev},ea_m={ea_m},el_pm={el_pm},eh_pm={eh_pm}")
    } else {
        String::new()
    };
    // TK-738: `vx` (RV60 cap) and `hr/hw` (UTC hour window) — only when ≠ 0 (`hw = 0` — window off, `hr` has no effect)
    let vxs = if *vx_pm != 0 {
        format!(",vx_pm={vx_pm}")
    } else {
        String::new()
    };
    let hrs = if *hw_min != 0 {
        format!(",hr_min={hr_min},hw_min={hw_min}")
    } else {
        String::new()
    };
    // TK-668: `lx`/`lw` — also only when ≠ 0 (keys of base configurations match `master`, the cache does not miss)
    let lxw = if *lx != 0 || *lw != 0 {
        format!(",lx={lx},lw={lw}")
    } else {
        String::new()
    };
    // TK-697 D № 1: parameters of the sloped line — only when `lx = 4` (for the others they have no effect, keys of earlier configurations do not change)
    let line = if *lx == 4 {
        format!(",lk={lk},ld={ld},lsl_m={lsl_m}")
    } else {
        String::new()
    };
    // TK-747: `lm`, `lz`, `pp` (levels without averaging, zakol, any pierce) and `fw` (freshness per the owner) — only when enabled (the text of earlier configurations does not change)
    let lmz = match (*lm != 0, *lz, *pp, *li) {
        (false, false, false, false) => String::new(),
        _ => format!(",lm={lm},lz={lz},pp={pp},li={li}"),
    };
    // `kd = 1` — the earlier text `kd=true`; `kd = 0` (base, TK-787; the key parser reduces value 2 to 0) gives no text
    let kds = match *kd {
        0 => String::new(),
        1 => ",kd=true".to_string(),
        k => format!(",kd={k}"),
    };
    let lrs = format!(
        "{}{}{kds}",
        if *lr { ",lr=true" } else { "" },
        if *bt { ",bt=true" } else { "" },
    );
    let fws = if *fw_min != 0 {
        format!(",fw_min={fw_min}")
    } else {
        String::new()
    };
    // TK-747: `ft`, `fc` (parts of `fw`) — only when different from the default (1)
    let ftc = if *ft != 1 || *fc != 1 {
        format!(",ft={ft},fc={fc}")
    } else {
        String::new()
    };
    // TK-847: `nc24` (aggTrades in 24 h) — only when ≠ 0 (the text of earlier configurations does not change)
    let ncs = if *nc24 != 0 {
        format!(",nc24={nc24}")
    } else {
        String::new()
    };
    // TK-768: `fx` (maximum minutes from the pivot) — only when ≠ 0
    let fxs = if *fx_min != 0 {
        format!(",fx_min={fx_min}")
    } else {
        String::new()
    };
    // TK-756: NATR squeeze — only when `nq ≠ 0` (the text of earlier configurations does not change)
    let nqs = if *nq != 0 {
        format!(",nq={nq},nr_m={nr_m},nb={nb}")
    } else {
        String::new()
    };
    // TK-761: consolidation at the level `fq/fqb` and sharp approach `ra/raw` — only when ≠ 0 (the text of earlier configurations does not change)
    let fqs = if *fq_min != 0 || *fq_b_pm != 0 {
        format!(",fq_min={fq_min},fq_b_pm={fq_b_pm}")
    } else {
        String::new()
    };
    let ras = if *ra_pm != 0 || *ra_w != 0 {
        format!(",ra_pm={ra_pm},ra_w={ra_w}")
    } else {
        String::new()
    };
    // TK-811: weak breakout — cascade zakol `kc…` and volume leg `ov…` — only when enabled (the text of earlier configurations does not change)
    let mut wks = String::new();
    if *kc != 0 {
        wks +=
            &format!(",kc={kc},kl_pm={kl_pm},kh_pm={kh_pm},kk={kk},kt_pm={kt_pm},kw_min={kw_min}");
    }
    if *ov_m != 0 {
        wks += &format!(",ov_m={ov_m},ow_min={ow_min},ob_min={ob_min},om_pm={om_pm}");
    }
    if !wks.is_empty() {
        wks += &format!(",wm={wm}");
    }
    // TK-776 V1: liveness unit `ug` — only when set (the text of earlier configurations does not change)
    let ugs = ug.map_or_else(String::new, |u| format!(",ug={u}"));
    // TK-776 V3: sources of the cap `uvx` and of the slope `ulsl` — only when set
    let uvxs = uvx.map_or_else(String::new, |u| format!(",uvx={u}"));
    let ulsls = ulsl.map_or_else(String::new, |u| format!(",ulsl={u}"));
    format!(
        "lv[tf_min={tf_min},k={k},d_pm={d_pm},n={n},tau_pm={tau_pm},l_days={l_days},pk={pk}{lxw}{line}{lmz}{lrs}{ulsls}],natr_p={natr_p},natr_min_pm={natr_min_pm},t1h_u={t1h_u},t24_u={t24_u},\
         track_pm={track_pm},e_pm={e_pm},color={color},f_pm={f_pm},r_min={r_min},ban={ban},ap={ap},pb={pb},fr_h_min={fr_h_min},fr_k={fr_k},fr_share={fr_share},fr_b_pm={fr_b_pm}{fg}{sws}{nfs}{evs}{vxs}{hrs}{fws}{ftc}{fxs}{nqs}{fqs}{ras}{wks}{ugs}{uvxs}{ncs}"
    )
}

fn put_ctr(h: &mut Vec<u8>, c: &TickCtr) {
    for v in [
        c.cands,
        c.signals[0],
        c.signals[1],
        c.missing_days,
        c.ap_wrong,
    ] {
        h.extend_from_slice(&v.to_le_bytes());
    }
}

fn encode(sigs: &[TSig], ctr: &TickCtr) -> Option<Vec<u8>> {
    let mut raw = Vec::with_capacity(sigs.len() * TSIG_LEN);
    for s in sigs {
        raw.extend_from_slice(&s.ms.to_le_bytes());
        raw.extend_from_slice(&s.sym.to_le_bytes());
        raw.extend_from_slice(&s.level.to_le_bytes());
        raw.extend_from_slice(&s.dist.to_le_bytes());
        raw.extend_from_slice(&s.t.to_le_bytes());
        raw.extend_from_slice(&s.day.to_le_bytes());
        raw.extend_from_slice(&s.idx.to_le_bytes());
        raw.extend_from_slice(&s.lp.to_le_bytes());
        raw.extend_from_slice(&s.far.to_le_bytes());
        raw.push(u8::from(s.ws));
        raw.extend_from_slice(&s.nxt.to_le_bytes());
    }
    let comp = compress(&raw)?;
    let mut f = Vec::with_capacity(HEAD_LEN + comp.len());
    f.extend_from_slice(&MAGIC);
    f.extend_from_slice(&SIGCACHE_VERSION.to_le_bytes());
    f.extend_from_slice(&u32::try_from(sigs.len()).ok()?.to_le_bytes());
    put_ctr(&mut f, ctr);
    f.extend_from_slice(&u32::try_from(raw.len()).ok()?.to_le_bytes());
    f.extend_from_slice(&u32::try_from(comp.len()).ok()?.to_le_bytes());
    f.extend_from_slice(&comp);
    Some(f)
}

fn decode(buf: &[u8]) -> Option<(Vec<TSig>, TickCtr)> {
    if buf.len() < HEAD_LEN || buf[..4] != MAGIC {
        return None;
    }
    let u32_at = |o: usize| u32::from_le_bytes([buf[o], buf[o + 1], buf[o + 2], buf[o + 3]]);
    let u64_at = |o: usize| {
        let mut a = [0u8; 8];
        a.copy_from_slice(&buf[o..o + 8]);
        u64::from_le_bytes(a)
    };
    if u32_at(4) != SIGCACHE_VERSION {
        return None;
    }
    let n = u32_at(8) as usize;
    let ctr = TickCtr {
        cands: u64_at(12),
        signals: [u64_at(20), u64_at(28)],
        missing_days: u64_at(36),
        ap_wrong: u64_at(44),
        fg: [0; 4],
        diag: Default::default(),
        watch: None,
    };
    let (raw_len, comp_len) = (u32_at(52) as usize, u32_at(56) as usize);
    if buf.len() != HEAD_LEN + comp_len || raw_len != n * TSIG_LEN {
        return None;
    }
    let raw = zstd::bulk::decompress(&buf[HEAD_LEN..], raw_len).ok()?;
    if raw.len() != raw_len {
        return None;
    }
    let v = raw
        .chunks_exact(TSIG_LEN)
        .map(|b| {
            let i64_at = |o: usize| {
                let mut a = [0u8; 8];
                a.copy_from_slice(&b[o..o + 8]);
                i64::from_le_bytes(a)
            };
            let u32_b = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
            TSig {
                ms: i64_at(0),
                sym: u16::from_le_bytes([b[8], b[9]]),
                level: u32_b(10),
                dist: u32_b(14),
                t: u32_b(18),
                day: u16::from_le_bytes([b[22], b[23]]),
                idx: u32_b(24),
                lp: i64_at(28),
                far: i64_at(36),
                ws: b[44] != 0,
                nxt: i64_at(45),
                lx: 0,
                zone: 0,
                pa: 0,
                lv: [0; 8],
                lv_n: 0,
                sw: Default::default(),
                deep: 0,
            }
        })
        .collect();
    Some((v, ctr))
}

impl SigCache {
    /// `cache` — the `.b42` directory, `trades` — the daily directory `<МОНЕТА>/<МОНЕТА>-aggTrades-<дата>.zip`, `names` — the run's coins in order.
    pub fn open(
        o: &SigCacheOpts,
        cache: &Path,
        trades: &Path,
        names: &[&str],
    ) -> std::io::Result<SigCache> {
        fs::create_dir_all(&o.dir)?;
        let mut h = Sha256::new();
        h.update(format!(
            "tk607-sigcache v{SIGCACHE_VERSION} store v{STORE_VERSION}\n"
        ));
        let exe = std::env::current_exe().and_then(fs::read)?;
        h.update(Sha256::digest(&exe));
        let unzip = Command::new("unzip")
            .arg("-v")
            .output()
            .map(|x| x.stdout)
            .unwrap_or_default();
        h.update(unzip.split(|&c| c == b'\n').next().unwrap_or_default());
        h.update(format!(
            "\nt0={} start_day={} start_min={} count={} half={} n_min={} days={} scale={} natr={:?} tf={:?} day_ms={DAY_MS} ap_back={AP_LOOKBACK_DAYS}\n",
            super::data::t0_ms(),
            super::data::START_DAY,
            super::data::START_MIN,
            super::data::COUNT_DAYS,
            super::data::HALF_DAYS,
            super::data::N_MIN,
            super::data::DAYS_TOTAL,
            super::data::SCALE,
            super::data::NATR_PERIODS,
            super::data::TF_MINUTES
        ));
        for name in names {
            h.update(format!("{name}:"));
            fingerprint(&mut h, &cache.join(format!("{name}.b42")));
            for day in 0..super::data::DAYS_TOTAL {
                let z = trades.join(name).join(format!(
                    "{name}-aggTrades-{}.zip",
                    super::data::day_string(day)
                ));
                fingerprint(&mut h, &z);
            }
            h.update(b"\n");
        }
        let mut hx = Sha256::new();
        fingerprint(&mut hx, &cache.join(super::data::EX_TICKS_FILE));
        Ok(SigCache {
            dir: o.dir.clone(),
            base: h.finalize().into(),
            ex_fp: hx.finalize().iter().map(|b| format!("{b:02x}")).collect(),
            min_free_bytes: o.min_free_gb << 30,
            read_only: AtomicBool::new(false),
            hit: AtomicU64::new(0),
            miss: AtomicU64::new(0),
            written: AtomicU64::new(0),
            skipped: AtomicU64::new(0),
            bad: AtomicU64::new(0),
        })
    }

    /// Job key; `None` — the job is not cached (`ap != 0`).
    pub fn key(&self, cfg: &SigCfg, side: Side) -> Option<String> {
        // `ap` and `fg` (TK-669: pause counters are not stored in the record) do not go into the signal cache
        // TK-773b (`jw`): line signals (`TSig::lx`) are not serialized into the record
        if cfg.ap != 0 || cfg.fg_m != 0 || cfg.sw != 0 || cfg.jw_pct != 0 || cfg.pl != 0 {
            return None;
        }
        let mut h = Sha256::new();
        h.update(self.base);
        h.update(format!("{}|{}", side.name(), cfg_key_text(cfg)));
        if cfg.lv.bt {
            h.update(format!("|ex_ticks={}", self.ex_fp));
        }
        Some(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
    }

    fn path(&self, key: &str) -> PathBuf {
        self.dir.join(format!("{key}.sg"))
    }

    pub fn get(&self, key: &str) -> Option<(Vec<TSig>, TickCtr)> {
        let Ok(buf) = fs::read(self.path(key)) else {
            self.miss.fetch_add(1, Ordering::Relaxed);
            return None;
        };
        match decode(&buf) {
            Some(x) => {
                self.hit.fetch_add(1, Ordering::Relaxed);
                Some(x)
            }
            None => {
                self.bad.fetch_add(1, Ordering::Relaxed);
                self.miss.fetch_add(1, Ordering::Relaxed);
                eprintln!("кэш сигналов: повреждён {key}.sg");
                None
            }
        }
    }

    pub fn put(&self, key: &str, sigs: &[TSig], ctr: &TickCtr) {
        if !self.read_only.load(Ordering::Relaxed)
            && free_bytes(&self.dir).is_some_and(|f| f < self.min_free_bytes)
        {
            self.read_only.store(true, Ordering::Relaxed);
        }
        let Some(file) = (!self.read_only.load(Ordering::Relaxed))
            .then(|| encode(sigs, ctr))
            .flatten()
        else {
            self.skipped.fetch_add(1, Ordering::Relaxed);
            return;
        };
        let p = self.path(key);
        let tmp = p.with_extension(format!("tmp.{}", std::process::id()));
        if fs::write(&tmp, &file)
            .and_then(|()| fs::rename(&tmp, &p))
            .is_ok()
        {
            self.written.fetch_add(1, Ordering::Relaxed);
        } else {
            let _ = fs::remove_file(&tmp);
            self.skipped.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub fn counters(&self) -> SigCacheCounters {
        SigCacheCounters {
            hit: self.hit.load(Ordering::Relaxed),
            miss: self.miss.load(Ordering::Relaxed),
            written: self.written.load(Ordering::Relaxed),
            skipped: self.skipped.load(Ordering::Relaxed),
            bad: self.bad.load(Ordering::Relaxed),
        }
    }

    pub fn summary(&self) -> String {
        let c = self.counters();
        format!(
            "sig-cache: hit {} miss {} written {} skipped {} bad {}",
            c.hit, c.miss, c.written, c.skipped, c.bad
        )
    }
}

/// Test: the record codec without a file system.
#[cfg(test)]
pub(super) fn roundtrip(sigs: &[TSig], ctr: &TickCtr) -> Option<(Vec<TSig>, TickCtr)> {
    decode(&encode(sigs, ctr)?)
}
