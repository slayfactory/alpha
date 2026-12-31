//! Where the public side of the exchange is. The tests give their own.

use crate::http::{tls_config, Client, ARCHIVE, REST, STREAM};
use rustls::ClientConfig;
use std::io;
use std::sync::Arc;

pub type Host = (String, u16);

#[derive(Clone)]
pub struct Address {
    pub rest: Host,
    pub stream: Host,
    pub archive: Host,
    pub tls: Arc<ClientConfig>,
}

impl Address {
    pub fn binance() -> Result<Address, rustls::Error> {
        Ok(Address {
            rest: (REST.into(), 443),
            stream: (STREAM.into(), 443),
            archive: (ARCHIVE.into(), 443),
            tls: tls_config()?,
        })
    }

    /// A kept connection to the REST side.
    pub fn rest(&self) -> io::Result<Client> {
        Client::connect_to(&self.rest.0, self.rest.1, self.tls.clone())
    }

    pub fn archive(&self) -> io::Result<Client> {
        Client::connect_to(&self.archive.0, self.archive.1, self.tls.clone())
    }
}
