//! TLS 1.3, AES-128-GCM, a self-signed test certificate made by `openssl` for the run.

use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName};
use rustls::{ClientConfig, ClientConnection, RootCertStore, ServerConfig, ServerConnection};
use std::io::{Read, Write};
use std::sync::Arc;

pub struct Tls {
    client: Arc<ClientConfig>,
    server: Arc<ServerConfig>,
}

impl Tls {
    pub fn new(dir: &str) -> Tls {
        let cert = CertificateDer::from_pem_file(format!("{dir}/cert.pem")).expect("cert.pem");
        let key = PrivateKeyDer::from_pem_file(format!("{dir}/key.pem")).expect("key.pem");
        #[allow(deprecated)]
        let mut provider = rustls::crypto::ring::default_provider();
        provider.cipher_suites = vec![rustls::crypto::ring::cipher_suite::TLS13_AES_128_GCM_SHA256];
        let provider = Arc::new(provider);
        let server = ServerConfig::builder_with_provider(provider.clone())
            .with_protocol_versions(&[&rustls::version::TLS13])
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![cert.clone()], key)
            .unwrap();
        let mut roots = RootCertStore::empty();
        roots.add(cert).unwrap();
        let client = ClientConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])
            .unwrap()
            .with_root_certificates(roots)
            .with_no_client_auth();
        Tls {
            client: Arc::new(client),
            server: Arc::new(server),
        }
    }

    pub fn client(&self) -> ClientConnection {
        ClientConnection::new(
            self.client.clone(),
            ServerName::try_from("localhost").unwrap(),
        )
        .unwrap()
    }

    pub fn server(&self) -> ServerConnection {
        ServerConnection::new(self.server.clone()).unwrap()
    }

    /// Both ends handshaken over a blocking stream.
    pub fn accept<S: Read + Write>(&self, s: &mut S) -> ServerConnection {
        let mut c = self.server();
        while c.is_handshaking() {
            c.complete_io(s).unwrap();
        }
        c
    }

    /// An established client with its server, in memory.
    pub fn pair(&self) -> (ClientConnection, ServerConnection) {
        let (mut c, mut s) = (self.client(), self.server());
        let mut b = Vec::new();
        while c.is_handshaking() || s.is_handshaking() {
            b.clear();
            while c.wants_write() {
                c.write_tls(&mut b).unwrap();
            }
            let mut r = &b[..];
            while !r.is_empty() {
                s.read_tls(&mut r).unwrap();
                s.process_new_packets().unwrap();
            }
            b.clear();
            while s.wants_write() {
                s.write_tls(&mut b).unwrap();
            }
            let mut r = &b[..];
            while !r.is_empty() {
                c.read_tls(&mut r).unwrap();
                c.process_new_packets().unwrap();
            }
        }
        (c, s)
    }
}
