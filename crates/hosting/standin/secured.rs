//! A service outside the factory that answers over TLS, on this machine's
//! loopback, with a certificate of its own for that address: what a request
//! sent to an `https://` address is played against.
//!
//! Its certificate is written here, signed by the one key it is of, so no
//! file is kept and no program is asked. Nobody vouches for it: whoever is
//! not told to trust it ([`Secured::certificate`], as a file of roots) is to
//! refuse it.
//!
//! It is beside the stand-in because that is where what the suites share is,
//! a file for each thing (`#[path]`).

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivateSec1KeyDer};
use rustls::{ServerConfig, ServerConnection, SignatureScheme, Stream};

pub struct Secured {
    pub url: String,
    certificate: Vec<u8>,
    asked: Arc<Mutex<Vec<String>>>,
    over: Arc<AtomicBool>,
    port: u16,
}

impl Drop for Secured {
    fn drop(&mut self) {
        self.over.store(true, Ordering::SeqCst);
        // It is waiting for somebody: this is the last.
        let _ = TcpStream::connect(("127.0.0.1", self.port));
    }
}

impl Secured {
    /// Listens until it is let go of, and answers whatever is asked with `{"ok":true}`.
    pub fn start() -> Secured {
        let key = key();
        let certificate = certificate(&key);
        let chain = vec![CertificateDer::from(certificate.clone())];
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let config = ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(chain, key)
            .unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let (asked, over) = (Arc::<Mutex<Vec<String>>>::default(), Arc::new(AtomicBool::new(false)));
        let (hears, ends, config) = (asked.clone(), over.clone(), Arc::new(config));
        std::thread::spawn(move || {
            for came in listener.incoming() {
                if ends.load(Ordering::SeqCst) {
                    return;
                }
                let Ok(mut socket) = came else { continue };
                let mut connection = ServerConnection::new(config.clone()).unwrap();
                let mut stream = Stream::new(&mut connection, &mut socket);
                let mut said = Vec::new();
                let mut some = [0; 4096];
                while !said.windows(4).any(|end| end == b"\r\n\r\n") {
                    match stream.read(&mut some) {
                        Ok(read) if read > 0 => said.extend_from_slice(&some[..read]),
                        // Whoever does not trust it says so and goes: nothing was asked.
                        _ => break,
                    }
                }
                let said = String::from_utf8_lossy(&said).into_owned();
                let Some((first, _)) = said.split_once("\r\n") else { continue };
                hears.lock().unwrap().push(first.trim_end_matches(" HTTP/1.1").to_string());
                let body = "{\"ok\":true}";
                let answer = format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: \
                     close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(answer.as_bytes()).and_then(|()| stream.flush());
                connection.send_close_notify();
                let _ = connection.complete_io(&mut socket);
            }
        });
        Secured { url: format!("https://127.0.0.1:{port}"), certificate, asked, over, port }
    }

    /// What it was asked, a line each: `GET /health`.
    pub fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }

    /// Its certificate as a file of roots holds one (PEM).
    pub fn certificate(&self) -> String {
        let letters = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut text = String::new();
        for three in self.certificate.chunks(3) {
            let whole =
                three.iter().chain([0, 0].iter()).take(3).fold(0u32, |whole, one| whole << 8 | *one as u32);
            for at in 0..4 {
                let letter = letters[(whole >> (18 - 6 * at)) as usize & 63] as char;
                text.push(if at <= three.len() { letter } else { '=' });
            }
        }
        let lines: Vec<&str> =
            text.as_bytes().chunks(64).map(|line| std::str::from_utf8(line).unwrap()).collect();
        format!("-----BEGIN CERTIFICATE-----\n{}\n-----END CERTIFICATE-----\n", lines.join("\n"))
    }
}

/// One thing as DER writes it: what it is, how long, and what it holds.
fn der(tag: u8, holds: &[&[u8]]) -> Vec<u8> {
    let holds = holds.concat();
    let mut written = vec![tag];
    match holds.len() {
        short @ 0..=127 => written.push(short as u8),
        long => {
            let bytes: Vec<u8> = long.to_be_bytes().into_iter().skip_while(|byte| *byte == 0).collect();
            written.push(0x80 | bytes.len() as u8);
            written.extend(bytes);
        }
    }
    written.extend(holds);
    written
}

const SEQUENCE: u8 = 0x30;
/// P-256, by its name.
const CURVE: &[u8] = &[0x06, 0x08, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07];

/// The stand-in's key: a number anybody may know, for a certificate nobody trusts.
fn key() -> PrivateKeyDer<'static> {
    let number = der(0x04, &[&[7; 32]]);
    let key = der(SEQUENCE, &[&[0x02, 0x01, 0x01], &number, &der(0xa0, &[CURVE])]);
    PrivateKeyDer::Sec1(PrivateSec1KeyDer::from(key))
}

/// A certificate for `127.0.0.1` signed by its own key, good until the year 2099.
fn certificate(key: &PrivateKeyDer<'static>) -> Vec<u8> {
    let signs = rustls::crypto::aws_lc_rs::sign::any_ecdsa_type(key).unwrap();
    let public = signs.public_key().unwrap();
    // ECDSA with SHA-256.
    let algorithm = der(SEQUENCE, &[&[0x06, 0x08, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x04, 0x03, 0x02]]);
    let called = der(SEQUENCE, &[&[0x06, 0x03, 0x55, 0x04, 0x03], &der(0x0c, &[b"a stand-in"])]);
    let name = der(SEQUENCE, &[&der(0x31, &[&called])]);
    let good = der(SEQUENCE, &[&der(0x17, &[b"250101000000Z"]), &der(0x18, &[b"20990101000000Z"])]);
    let address = der(SEQUENCE, &[&der(0x87, &[&[127, 0, 0, 1]])]);
    let names = der(SEQUENCE, &[&[0x06, 0x03, 0x55, 0x1d, 0x11], &der(0x04, &[&address])]);
    let says = der(
        SEQUENCE,
        &[
            &der(0xa0, &[&[0x02, 0x01, 0x02]]),
            &[0x02, 0x01, 0x01],
            &algorithm,
            &name,
            &good,
            &name,
            public.as_ref(),
            &der(0xa3, &[&der(SEQUENCE, &[&names])]),
        ],
    );
    let signature =
        signs.choose_scheme(&[SignatureScheme::ECDSA_NISTP256_SHA256]).unwrap().sign(&says).unwrap();
    der(SEQUENCE, &[&says, &algorithm, &der(0x03, &[&[0], &signature])])
}
