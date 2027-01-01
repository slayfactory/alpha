//! `kb/task/TK-1129/first-day.md`, steps 3 - 8, as a man types them: the built programs (the bot and the safety program)
//! against a made exchange on loopback. The only words not on the page name the made exchange: the settings' addresses and
//! certificate, `--made-exchange` of the safety program, `--settings` of step 4. The safety program is built by
//! `cargo build -p alpha-bot-guard` (the CI's `cargo test` over the four crates builds it).

#![cfg(target_os = "linux")]

#[path = "../../guard/tests/fake/mod.rs"]
mod fake;
#[path = "../../wire/tests/made_key/mod.rs"]
mod made_key;
#[path = "made/mex.rs"]
mod mex;

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const PAGE: &str = include_str!("../../../kb/task/TK-1129/first-day.md");
const BOT: &str = env!("CARGO_BIN_EXE_alpha-bot-live");
const REAL: &str = "--send-orders-to-the-real-exchange";
const CLEAR: &str = "--clear-the-fired-mark";

struct Machine {
    dir: PathBuf,
    port: u16,
}

/// A program left running; ended with the test whatever comes of it.
struct Running(Child);

impl Running {
    /// Ctrl-C.
    fn interrupt(&mut self) -> bool {
        let pid = i32::try_from(self.0.id()).unwrap();
        // SAFETY: a signal to our own child, which has not been waited for.
        unsafe { libc::kill(pid, libc::SIGINT) };
        until(Duration::from_secs(20), || self.0.try_wait().unwrap())
            .is_some_and(|status| status.success())
    }

    fn kill(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.kill();
    }
}

fn until<T>(within: Duration, mut done: impl FnMut() -> Option<T>) -> Option<T> {
    let from = Instant::now();
    loop {
        let got = done();
        if got.is_some() || from.elapsed() > within {
            return got;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

impl Machine {
    fn command(&self, program: &Path, args: &[&str]) -> Command {
        let mut c = Command::new(program);
        c.args(args)
            .current_dir(&self.dir)
            .env("ALPHA_BINANCE_KEY_FILE", "bot.key");
        c
    }

    /// Step 3, and «start it with `--clear-the-fired-mark`».
    fn guard(&self, clear: bool) -> Running {
        let program = Path::new(BOT).with_file_name("alpha-bot-guard");
        assert!(program.exists(), "build alpha-bot-guard first: {program:?}");
        let socket = self.dir.join("guard.sock");
        let mark = self.dir.join("guard.mark");
        let rest = format!("127.0.0.1:{}", self.port);
        let mut args = vec![socket.to_str().unwrap(), mark.to_str().unwrap(), "500"];
        if clear {
            args.push(CLEAR);
        }
        args.extend([
            "--made-exchange",
            "--rest",
            &rest,
            "--root-cert",
            "cert.der",
        ]);
        let _ = std::fs::remove_file(&socket);
        let log = std::fs::File::create(self.dir.join("guard.log")).unwrap();
        let child = self.command(&program, &args).stderr(log).spawn().unwrap();
        let running = Running(child);
        until(Duration::from_secs(10), || socket.exists().then_some(())).expect("the guard");
        running
    }

    /// A command that ends by itself: its words, and that it ended well.
    fn run(&self, args: &[&str]) -> String {
        let out = self.command(Path::new(BOT), args).output().unwrap();
        let said = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(out.status.success(), "{args:?}: {said}");
        said
    }

    /// A command that runs until Ctrl-C; its words go to `dir/name`.
    fn start(&self, args: &[&str], name: &str) -> Running {
        let log = std::fs::File::create(self.dir.join(name)).unwrap();
        let child = self
            .command(Path::new(BOT), args)
            .stdout(Stdio::from(log.try_clone().unwrap()))
            .stderr(log)
            .spawn()
            .unwrap();
        Running(child)
    }

    /// Every file of a run's directory that starts with `prefix`, joined.
    fn record(&self, dir: &str, prefix: &str) -> String {
        std::fs::read_dir(self.dir.join(dir))
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with(prefix))
            .map(|e| std::fs::read_to_string(e.path()).unwrap_or_default())
            .collect()
    }
}

/// The page's own words for each step, so that a change of the page is seen here.
#[test]
fn the_page_says_what_is_walked_here() {
    for words in [
        "(umask 077; cat > /home/bot/bot.key)",
        "openssl genpkey -algorithm ed25519 -out ed.pem",
        "( echo APIKEY; cat ed.pem ) > bot.key; chmod 600 bot.key; rm ed.pem",
        "order_usd 20",
        "max_out_usd 420",
        "./alpha-bot-guard /home/bot/guard.sock /home/bot/guard.mark 500",
        "./alpha-bot-live run --dir dry --spin",
        "./alpha-bot-live prepare --settings settings --key bot.key",
        "./alpha-bot-live drill --settings settings --key bot.key --coin SYMBOL --dir drill",
        "--leave-a-lot --dir leave",
        "pkill -KILL -x alpha-bot-guard",
        "./alpha-bot-live run --live --spin --dir leave --settings settings --key bot.key",
        "--dir live",
        CLEAR,
        REAL,
    ] {
        assert!(PAGE.contains(words), "the page has no «{words}»");
    }
}

#[test]
fn the_first_day_from_step_3_to_8() {
    made_key::in_use(the_first_day_from_step_3_to_8_with);
}

fn the_first_day_from_step_3_to_8_with() {
    let dir = std::env::temp_dir().join(format!(
        "alpha-day-{}-{}",
        std::process::id(),
        made_key::hmac()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (port, made) = mex::start(&dir, 3);
    let m = Machine { dir, port };
    // the key file of this kind, made as the page does: 600, the API key's line first
    let lines = if made_key::hmac() {
        format!("{}\n{}", made_key::HMAC_API_KEY, made_key::SECRET)
    } else {
        format!("{}\n{}", made_key::ED_API_KEY, made_key::ED_PEM.join("\n"))
    };
    let key = "umask 077; printf '%s\\n' \"$1\" > bot.key";
    let written = Command::new("sh")
        .args(["-c", key, "sh", &lines])
        .current_dir(&m.dir)
        .status();
    assert!(written.unwrap().success());
    // step 2
    let at = format!("127.0.0.1:{port}");
    let settings = format!(
        "order_usd 20\nmax_out_usd 420\napi {at}\nstream {at}\nrest {at}\narchive {at}\nguard {}\nroot_cert cert.der\n",
        m.dir.join("guard.sock").display()
    );
    std::fs::write(m.dir.join("settings"), settings).unwrap();
    let live = ["--settings", "settings", "--key", "bot.key", REAL];
    let with = |first: &[&'static str]| [first, &live].concat();

    // step 3
    let mut guard = m.guard(false);
    // step 4: no key, no order
    let mut dry = m.start(
        &["run", "--dir", "dry", "--spin", "--settings", "settings"],
        "dry.out",
    );
    std::thread::sleep(Duration::from_secs(3));
    assert!(dry.interrupt(), "{}", m.record(".", "dry.out"));
    // step 5
    let said = m.run(&with(&["prepare"]));
    assert!(said.contains("no order was sent"), "{said}");
    // step 6
    let said = m.run(&with(&["drill", "--coin", "C000USDT", "--dir", "drill"]));
    assert_eq!(said.matches(": as written").count(), 12, "{said}");
    assert!(mex::flat(&made));
    // the drill's pulse stopped: the safety program has fired; started anew with its mark cleared
    std::thread::sleep(Duration::from_secs(2));
    guard.kill();
    let mut guard = m.guard(true);
    // step 7: the long left open, the safety program killed before its second of silence is over
    m.run(&with(&[
        "drill",
        "--coin",
        "C000USDT",
        "--leave-a-lot",
        "--dir",
        "leave",
    ]));
    guard.kill();
    assert!(!mex::flat(&made), "no long is left");
    let mut guard = m.guard(true);
    let mut bot = m.start(
        &with(&["run", "--live", "--spin", "--dir", "leave"]),
        "leave.out",
    );
    let sold = until(Duration::from_secs(30), || mex::flat(&made).then_some(()));
    // its row is written by the log's own thread
    std::thread::sleep(Duration::from_secs(2));
    assert!(bot.interrupt(), "{}", m.record(".", "leave.out"));
    assert!(sold.is_some(), "{}", m.record(".", "leave.out"));
    let rows = m.record("leave", "rows-");
    assert!(rows.contains("market restart"), "{rows}");
    // step 8: after every end of the bot the safety program is started anew
    std::thread::sleep(Duration::from_secs(2));
    guard.kill();
    let _guard = m.guard(true);
    let mut bot = m.start(
        &with(&["run", "--live", "--spin", "--dir", "live"]),
        "live.out",
    );
    std::thread::sleep(Duration::from_secs(5));
    assert!(bot.interrupt(), "{}", m.record(".", "live.out"));
    let events = m.record("live", "events-");
    let said = m.record(".", "live.out");
    assert!(events.contains("\tstart\t"), "{events}");
    assert!(!said.contains("ALARM: Fired"), "{said}");
    assert!(mex::flat(&made));
    std::fs::remove_dir_all(&m.dir).unwrap();
}
