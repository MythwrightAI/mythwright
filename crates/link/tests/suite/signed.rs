//! The check of a signature somebody outside made (Ed25519), held to the
//! first vector of RFC 8032, and keys of small order taken for nobody's.

use link::signed::{Signer, checks, is_key, is_small};

use crate::unhex;

#[test]
fn the_first_vector_of_rfc_8032_signs_and_checks_as_written() {
    let seed = unhex("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60");
    let public = unhex("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a");
    let signature = unhex(
        "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b",
    );
    let signer = Signer::from_seed(&seed).unwrap();
    assert_eq!(signer.public().to_vec(), public);
    assert_eq!(signer.sign(b"").to_vec(), signature);
    assert!(is_key(&public));
    assert!(checks(&public, b"", &signature));
    assert!(!checks(&public, b"x", &signature), "a signature of another message");
    let mut altered = signature.clone();
    altered[63] ^= 0x01;
    assert!(!checks(&public, b"", &altered));
    assert!(!checks(&public[..31], b"", &signature), "a key of the wrong length");
}

#[test]
fn a_key_of_small_order_is_nobodys_and_a_signature_anybody_writes_down_does_not_check_under_it() {
    let mut one = [0u8; 32];
    one[0] = 1;
    assert!(is_small(&one) && !is_key(&one));
    let mut signed_by_nobody = [0u8; 64];
    signed_by_nobody[0] = 1;
    assert!(!checks(&one, b"a credential nobody signed", &signed_by_nobody));
    let mut with_sign = one;
    with_sign[31] |= 0x80;
    assert!(is_small(&with_sign), "the sign of x is no way past it");
}
