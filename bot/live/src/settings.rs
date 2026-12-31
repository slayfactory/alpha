//! The settings of `live`: one `key value` a line. Anything missing, doubled, unknown or out of bounds is a refusal before the first
//! connection.

use crate::address::{Address, Host};
use alpha_bot::size;
use alpha_bot::types::{Usd, E8};
use rustls::pki_types::CertificateDer;
use rustls::{ClientConfig, RootCertStore};
use std::path::PathBuf;
use std::sync::Arc;

/// No setting may ask for more, per order or out at once.
pub const CEILING_USD: i64 = 500;
/// An order's dollars when the file does not say.
pub const ORDER_USD: i64 = 20;
/// The exchange's smallest order.
const LEAST_USD: i64 = 5;

/// The flag without which an address that is not this machine's is refused.
pub const REAL_FLAG: &str = "--send-orders-to-the-real-exchange";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub order_usd: i64,
    pub max_out_usd: i64,
    pub api: Host,
    pub stream: Host,
    pub rest: Host,
    pub archive: Host,
    /// The safety program's socket.
    pub guard: PathBuf,
    /// The one certificate to trust instead of the public ones: a made exchange.
    pub root_cert: Option<PathBuf>,
}

fn host(value: &str) -> Option<Host> {
    let (name, port) = value.rsplit_once(':')?;
    let port: u16 = port.parse().ok()?;
    (!name.is_empty() && port > 0).then(|| (name.to_string(), port))
}

impl Settings {
    pub fn parse(text: &str) -> Result<Settings, String> {
        const KEYS: [&str; 8] = [
            "order_usd",
            "max_out_usd",
            "api",
            "stream",
            "rest",
            "archive",
            "guard",
            "root_cert",
        ];
        let mut values: [Option<&str>; 8] = [None; 8];
        for line in text.lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (key, value) = line
                .split_once(char::is_whitespace)
                .ok_or_else(|| format!("settings: no value in «{line}»"))?;
            let at = KEYS
                .iter()
                .position(|k| *k == key)
                .ok_or_else(|| format!("settings: unknown key {key}"))?;
            let slot = values.get_mut(at).ok_or("settings")?;
            if slot.replace(value.trim()).is_some() {
                return Err(format!("settings: {key} twice"));
            }
        }
        let [order, max_out, api, stream, rest, archive, guard, root_cert] = values;
        let dollars = |key: &str, value: &str| {
            value
                .parse::<i64>()
                .map_err(|_| format!("settings: {key} is not a whole number of dollars"))
        };
        let order_usd = order.map_or(Ok(ORDER_USD), |v| dollars("order_usd", v))?;
        let max_out_usd = dollars(
            "max_out_usd",
            max_out.ok_or("settings: max_out_usd is missing")?,
        )?;
        if !(LEAST_USD..=CEILING_USD).contains(&order_usd) {
            return Err(format!(
                "settings: order_usd {order_usd} is outside {LEAST_USD} - {CEILING_USD}"
            ));
        }
        if !(order_usd..=CEILING_USD).contains(&max_out_usd) {
            return Err(format!(
                "settings: max_out_usd {max_out_usd} is outside {order_usd} - {CEILING_USD}"
            ));
        }
        let address = |key: &str, value: Option<&str>| {
            value
                .and_then(host)
                .ok_or_else(|| format!("settings: {key} is missing or not name:port"))
        };
        Ok(Settings {
            order_usd,
            max_out_usd,
            api: address("api", api)?,
            stream: address("stream", stream)?,
            rest: address("rest", rest)?,
            archive: address("archive", archive)?,
            guard: guard.ok_or("settings: guard is missing")?.into(),
            root_cert: root_cert.map(Into::into),
        })
    }

    /// Is any address one that is not this machine's? Orders there need [`REAL_FLAG`].
    pub fn real(&self) -> bool {
        [&self.api, &self.stream, &self.rest, &self.archive]
            .iter()
            .any(|h| h.0 != "127.0.0.1" && h.0 != "localhost")
    }

    pub fn tls(&self) -> Result<Arc<ClientConfig>, String> {
        let Some(path) = &self.root_cert else {
            return crate::http::tls_config().map_err(|e| e.to_string());
        };
        let der = std::fs::read(path).map_err(|e| format!("root_cert: {e}"))?;
        let mut roots = RootCertStore::empty();
        roots
            .add(CertificateDer::from(der))
            .map_err(|e| format!("root_cert: {e}"))?;
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let config = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|e| e.to_string())?
            .with_root_certificates(roots)
            .with_no_client_auth();
        Ok(Arc::new(config))
    }

    pub fn address(&self, tls: Arc<ClientConfig>) -> Address {
        Address {
            rest: self.rest.clone(),
            stream: self.stream.clone(),
            archive: self.archive.clone(),
            tls,
        }
    }

    /// The core's sizes: every order the flat dollars of the file, and no more out than it allows.
    pub fn size(&self) -> size::Settings {
        sizes(self.order_usd, self.max_out_usd)
    }
}

pub fn sizes(order_usd: i64, max_out_usd: i64) -> size::Settings {
    let usd = |d: i64| -> Usd { d * E8 };
    let whole = size::Settings::default();
    size::Settings {
        flat: Some(usd(order_usd)),
        max: usd(order_usd),
        small: whole.small.min(usd(order_usd)),
        room: usd(max_out_usd),
        ..whole
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHOLE: &str = "max_out_usd 100\napi 127.0.0.1:1\nstream 127.0.0.1:1\nrest 127.0.0.1:1\narchive 127.0.0.1:1\nguard /tmp/g\n";

    #[test]
    fn whole_or_refused() {
        let s = Settings::parse(WHOLE).unwrap();
        assert_eq!((s.order_usd, s.max_out_usd, s.real()), (20, 100, false));
        assert_eq!(s.size().flat, Some(20 * E8));
        assert_eq!(s.size().room, 100 * E8);
        let with = |line: &str| Settings::parse(&format!("{WHOLE}{line}\n"));
        assert!(with("order_usd 501").is_err());
        assert!(with("order_usd 4").is_err());
        assert!(with("order_usd 200").is_err(), "more than may be out");
        assert!(with("order_usd many").is_err());
        assert!(with("max_out_usd 100").is_err(), "twice");
        assert!(with("leverage 20").is_err());
        assert!(Settings::parse(&WHOLE.replace("max_out_usd 100", "max_out_usd 501")).is_err());
        for line in WHOLE.lines() {
            assert!(Settings::parse(&WHOLE.replace(line, "")).is_err(), "{line}");
        }
        let real = WHOLE.replace("api 127.0.0.1:1", "api ws-fapi.binance.com:443");
        assert!(Settings::parse(&real).unwrap().real());
    }
}
