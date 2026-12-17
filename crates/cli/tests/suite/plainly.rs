//! A command asked of an address of plain HTTP reads none of the system's
//! roots for TLS, and one asked over TLS still reads them (card 1466). A
//! command of the factory on this machine read every root for nothing, a
//! third of what a short one took, and on a system with none to read it
//! could ask its own factory nothing.
//!
//! Linux's alone: where its roots are is said to the program there by
//! `SSL_CERT_FILE` and `SSL_CERT_DIR`, and elsewhere the system's own
//! verifier is asked.
#![cfg(target_os = "linux")]

use crate::{Rig, run_in};

#[tokio::test]
async fn a_command_over_plain_http_reads_no_roots_and_one_over_tls_still_does() {
    let rig = Rig::signed_in().await;
    // Roots said to be where there are none.
    let nowhere = rig.dir.join("no-roots");
    let none = [
        ("SSL_CERT_FILE", nowhere.join("roots.pem").display().to_string()),
        ("SSL_CERT_DIR", nowhere.display().to_string()),
    ];
    let plain = rig.run_with(&none, &["whoami"]).await;
    assert_eq!(plain.code, 0, "{}{}", plain.out, plain.err);
    assert!(plain.out.starts_with("Ada (user:"), "{}", plain.out);
    let over_tls = run_in(&rig.dir, "https://127.0.0.1:1", &none, &["whoami"]).await;
    assert_eq!(over_tls.code, 1, "{}{}", over_tls.out, over_tls.err);
    assert!(over_tls.err.contains("this system's roots could not be read"), "{}", over_tls.err);
}
