//! TK-778: `alpha breakout serve` — резидентный движок одного окна. Минутки, склад сделок и шаги биржи грузятся один раз; разобранные сутки
//! сделок и сигналы фазы 1 (`SigMem`, по `(SigCfg, сторона)`) остаются в памяти между запросами. Запрос — та же командная строка
//! `breakout tick …` (сокет Unix, одна строка JSON); данные окна (`--cache`, `--trades`, `--symbols`, `--threads`, склад) и окружение `P42_*`
//! обязаны совпасть с процессом, иначе отказ (`refused`) — клиент (`tk700_holdout.engine`) считает прежним вызовом. Файлы запроса — те же
//! байты, что у `breakout tick` (тот же `tick_cli::compute`). Запросы — по одному. Без запроса процесс выходит: простой дольше `--idle-s`, бинарь по пути
//! запуска сменился (ссылка `/data/p42-live/bin/alpha` перенаправлена — следующий запрос поднимет процесс нового бинаря: ключ клиента — md5 бинаря),
//! свободной памяти машины меньше `--min-avail-gb`.

use super::cli::BreakoutCommand;
use super::data::{self, Sym};
use super::memo::MoveMemo;
use super::run_env::RunEnv;
use super::store::{StoreOpts, TickStore};
use super::tick::ZipSrc;
use super::tick_cli::{base_of, compute, Ctx, SigMem};
use anyhow::{bail, Context, Result};
use clap::Parser;
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::os::fd::AsRawFd;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Данные окна процесса (ключи `breakout serve`).
pub struct ServeOpts {
    pub cache: PathBuf,
    pub trades: PathBuf,
    pub threads: usize,
    pub symbols: Option<String>,
    pub cap_gb: usize,
    pub store: Option<StoreOpts>,
    pub sock: PathBuf,
    pub idle_s: u64,
    /// Свободная память машины (MemAvailable), ГБ, ниже которой процесс без запроса выходит (память — следующему движку).
    pub min_avail_gb: u64,
}

#[derive(Parser)]
#[command(no_binary_name = true)]
struct Req {
    #[command(subcommand)]
    cmd: BreakoutCommand,
}

/// Окружение, которое читает движок (`P42_*`), без ключей только для записи `engine.json` (граф — ключом `--graph`).
fn engine_env(it: impl Iterator<Item = (String, String)>) -> BTreeMap<String, String> {
    it.filter(|(k, _)| {
        k.starts_with("P42_") && !matches!(k.as_str(), "P42_GRAPH" | "P42_BIN" | "P42_CODE")
    })
    .collect()
}

/// Режимы с глобальным состоянием на запуск — только прежним вызовом.
const SINGLE_RUN_ENV: [&str; 3] = ["P42_FUNNEL", "P42_SW", "P42_UNIVERSE"];

/// stderr запроса — в его журнал (`dup2`); по выходу — прежний stderr процесса.
struct Redirect(i32);

impl Redirect {
    fn to(path: &Path) -> Result<Redirect> {
        let f = std::fs::File::create(path).with_context(|| path.display().to_string())?;
        // SAFETY: dup / dup2 над открытыми дескрипторами процесса; `f` живёт до dup2, копия дескриптора 2 — до Drop
        let saved = unsafe { libc::dup(2) };
        if saved < 0 || unsafe { libc::dup2(f.as_raw_fd(), 2) } < 0 {
            bail!("dup2 журнала {}", path.display());
        }
        Ok(Redirect(saved))
    }
}

impl Drop for Redirect {
    fn drop(&mut self) {
        // SAFETY: возврат сохранённого дескриптора stderr
        unsafe {
            libc::dup2(self.0, 2);
            libc::close(self.0);
        }
    }
}

pub fn serve(o: ServeOpts) -> Result<()> {
    for k in SINGLE_RUN_ENV {
        if std::env::var_os(k).is_some() {
            bail!("breakout serve: без {k} (состояние на запуск — только `breakout tick`)");
        }
    }
    let t0 = Instant::now();
    let only: Option<Vec<String>> = o
        .symbols
        .as_ref()
        .map(|s| s.split(',').map(str::to_string).collect());
    let files = data::cache_files(&o.cache, only.as_deref())?;
    let (syms, store) = std::thread::scope(|sc| {
        let h = sc.spawn(|| {
            o.store
                .as_ref()
                .map(|s| TickStore::open(s).map(Arc::new))
                .transpose()
        });
        (data::load_files(&files, o.threads), h.join())
    });
    let mut syms: Vec<Sym> = syms?;
    let n_ex = data::attach_ex_ticks(&mut syms, &o.cache)?;
    let store = store
        .map_err(|_| anyhow::anyhow!("поток открытия склада сделок упал"))?
        .context("склад сделок")?;
    let mut src = ZipSrc::new(o.trades.clone(), o.cap_gb << 30);
    if let Some(st) = &store {
        src = src.with_store(Arc::clone(st));
    }
    let sigmem: SigMem = Mutex::new(Default::default());
    let env0 = engine_env(std::env::vars());
    // TK-806 (D8): окружение `P42_*` процесса — один раз; запрос с другим окружением отвергается (`env0`)
    let run_env = RunEnv::from_env()?;
    let _ = std::fs::remove_file(&o.sock);
    let lis = UnixListener::bind(&o.sock).with_context(|| o.sock.display().to_string())?;
    eprintln!(
        "breakout serve {}: монет {}, загрузка {:.1} с; ждёт запросов (простой до выхода {} с)",
        o.sock.display(),
        syms.len(),
        t0.elapsed().as_secs_f64(),
        o.idle_s
    );
    let last = Arc::new(Mutex::new(Instant::now()));
    let busy = Arc::new(AtomicBool::new(false));
    let stop = Arc::new(AtomicBool::new(false));
    {
        let (last, busy, stop, sock, idle) = (
            Arc::clone(&last),
            Arc::clone(&busy),
            Arc::clone(&stop),
            o.sock.clone(),
            Duration::from_secs(o.idle_s),
        );
        let exe = std::env::args_os().next().map(PathBuf::from);
        let id0 = exe.as_deref().and_then(bin_id);
        let min_avail = o.min_avail_gb << 30;
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_secs(2));
            if busy.load(Ordering::SeqCst) {
                continue;
            }
            let quiet = last.lock().map(|t| t.elapsed() > idle).unwrap_or(true);
            let moved = id0.is_some() && exe.as_deref().and_then(bin_id) != id0;
            let tight = mem_available().is_some_and(|a| a < min_avail);
            if quiet || moved || tight {
                eprintln!(
                    "breakout serve: выход — {}",
                    if moved {
                        "бинарь по пути запуска сменился (новый запрос поднимет процесс нового бинаря)"
                    } else if tight {
                        "мало свободной памяти машины"
                    } else {
                        "простой"
                    }
                );
                stop.store(true, Ordering::SeqCst);
                let _ = UnixStream::connect(&sock); // будит accept: цикл запросов видит `stop` и выходит
                return;
            }
        });
    }
    for conn in lis.incoming() {
        if stop.load(Ordering::SeqCst) {
            let _ = std::fs::remove_file(&o.sock);
            return Ok(());
        }
        let Ok(mut conn) = conn else { continue };
        busy.store(true, Ordering::SeqCst);
        let reply = handle(
            &o,
            &mut syms,
            n_ex,
            store.as_ref(),
            &mut src,
            &sigmem,
            &env0,
            &run_env,
            &conn,
        );
        let (msg, fatal) = match reply {
            Ok(Answer::Done) => (serde_json::json!({"ok": true}), false),
            Ok(Answer::Refused(r)) => (serde_json::json!({"ok": false, "refused": r}), false),
            Ok(Answer::Failed(e)) => (serde_json::json!({"ok": false, "err": e}), false),
            Ok(Answer::Panicked(e)) => (serde_json::json!({"ok": false, "err": e}), true),
            Err(e) => (
                serde_json::json!({"ok": false, "refused": format!("{e:#}")}),
                false,
            ),
        };
        let _ = writeln!(conn, "{msg}");
        if let Ok(mut t) = last.lock() {
            *t = Instant::now();
        }
        busy.store(false, Ordering::SeqCst);
        if fatal {
            let _ = std::fs::remove_file(&o.sock);
            bail!("breakout serve: паника в запросе — выход ({msg})");
        }
    }
    Ok(())
}

/// Файл по пути запуска (ссылка раскрыта): путь, inode, размер, mtime — смена = другой бинарь (`/data/p42-live/bin/alpha` перенаправлен).
fn bin_id(p: &Path) -> Option<(PathBuf, u64, u64, i64, i64)> {
    use std::os::unix::fs::MetadataExt;
    let c = std::fs::canonicalize(p).ok()?;
    let m = std::fs::metadata(&c).ok()?;
    Some((c, m.ino(), m.len(), m.mtime(), m.mtime_nsec()))
}

/// MemAvailable машины, байт (`/proc/meminfo`).
fn mem_available() -> Option<u64> {
    let s = std::fs::read_to_string("/proc/meminfo").ok()?;
    let l = s.lines().find(|l| l.starts_with("MemAvailable:"))?;
    let kb: u64 = l.split_whitespace().nth(1)?.parse().ok()?;
    Some(kb << 10)
}

enum Answer {
    Done,
    Refused(String),
    Failed(String),
    Panicked(String),
}

#[allow(clippy::too_many_arguments)]
fn handle(
    o: &ServeOpts,
    syms: &mut [Sym],
    n_ex: usize,
    store: Option<&Arc<TickStore>>,
    src: &mut ZipSrc,
    sigmem: &SigMem,
    env0: &BTreeMap<String, String>,
    run_env: &RunEnv,
    conn: &UnixStream,
) -> Result<Answer> {
    let mut line = String::new();
    BufReader::new(conn).read_line(&mut line)?;
    let j: serde_json::Value = serde_json::from_str(&line).context("запрос — одна строка JSON")?;
    let args: Vec<String> = j["args"]
        .as_array()
        .context("args")?
        .iter()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect();
    let env = engine_env(
        j["env"]
            .as_object()
            .context("env")?
            .iter()
            .filter_map(|(k, v)| v.as_str().map(|v| (k.clone(), v.to_string()))),
    );
    if env != *env0 {
        return Ok(Answer::Refused(format!(
            "окружение P42_* запроса {env:?} ≠ процесса {env0:?}"
        )));
    }
    let log = PathBuf::from(j["log"].as_str().context("log")?);
    let skip = usize::from(args.first().is_some_and(|a| a == "breakout"));
    let req = match Req::try_parse_from(&args[skip..]) {
        Ok(r) => r,
        Err(e) => return Ok(Answer::Refused(format!("ключи запроса: {e}"))),
    };
    let BreakoutCommand::Tick {
        cache,
        trades,
        variants,
        out,
        jobs,
        threads,
        symbols,
        cap_gb: _,
        ftab,
        tick_store,
        tick_store_cap_gb,
        tick_store_min_free_gb,
        sig_cache,
        keep_orders,
        graph,
        ext_entries,
    } = req.cmd
    else {
        return Ok(Answer::Refused("не `breakout tick`".into()));
    };
    if ext_entries.is_some() {
        return Ok(Answer::Refused(
            "--ext-entries (TK-825) резидентный движок не принимает".into(),
        ));
    }
    let (Some(variants), Some(out), None) = (variants, out, jobs) else {
        return Ok(Answer::Refused(
            "--jobs (TK-1054) — только прежним вызовом; запрос резидентного движка — один вариантный файл".into(),
        ));
    };
    let same_store = match (&o.store, &tick_store) {
        (None, None) => true,
        (Some(s), Some(d)) => {
            s.dir == *d && s.cap_gb == tick_store_cap_gb && s.min_free_gb == tick_store_min_free_gb
        }
        _ => false,
    };
    if cache != o.cache
        || trades != o.trades
        || threads != o.threads
        || symbols != o.symbols
        || !same_store
        || sig_cache.is_some()
    {
        return Ok(Answer::Refused(
            "данные окна запроса (--cache/--trades/--symbols/--threads/склад) ≠ процесса или задан --sig-cache".into(),
        ));
    }
    // начало запроса: своя память исходов хода, счётчики загрузки и журнала — с нуля, слоты столбцов `ug`/`ue` свободны
    src.reset_run(MoveMemo::of(run_env));
    super::tick_cli::reset_counters();
    for s in syms.iter_mut() {
        s.clear_cols();
    }
    let _r = Redirect::to(&log)?;
    let t0 = Instant::now();
    eprintln!(
        "breakout serve {}: запрос {}",
        o.sock.display(),
        out.display()
    );
    let (syms, src): (&[Sym], &ZipSrc) = (syms, src);
    let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let base = base_of(graph.as_deref())?;
        let ctx = Ctx {
            syms,
            n_ex,
            store,
            src,
            sigcache: None,
            has_sig_cache: false,
            sigmem: Some(sigmem),
            ext: None,
            env: run_env,
        };
        compute(
            &ctx,
            t0,
            &base,
            &variants,
            &out,
            threads,
            ftab.as_deref(),
            keep_orders,
        )
    }));
    Ok(match run {
        Ok(Ok(())) => Answer::Done,
        Ok(Err(e)) => {
            eprintln!("Error: {e:?}");
            Answer::Failed(format!("{e:#}"))
        }
        Err(p) => {
            let m = p
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default();
            eprintln!("паника: {m}");
            Answer::Panicked(m)
        }
    })
}
