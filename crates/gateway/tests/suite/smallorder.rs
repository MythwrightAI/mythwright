//! A key of small order is no key (card 1564): anybody can make a signature that checks under one, so `link::signed`
//! reads none as a key and takes nothing signed under one. The library it checks with does both, which is shown here
//! of each such point: that shows the points are those, too, with nothing taken from where they are written down.

use aws_lc_rs::signature::{ED25519, UnparsedPublicKey};
use link::signed::{PUBLIC, SIGNATURE, Signer, checks, is_key, is_small};

/// What is written of each, its top bit (the sign of `x`) unset: orders 4, 1, 8, 8 and 2, and the first two again
/// written past the field's size.
const WRITTEN: [&str; 7] = [
    "0000000000000000000000000000000000000000000000000000000000000000",
    "0100000000000000000000000000000000000000000000000000000000000000",
    "26e8958fc2b227b045c3f489f2ef98f0d5dfac05d3c63339b13802886d53fc05",
    "c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac037a",
    "ecffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
    "edffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
    "eeffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
];

/// Each with either sign of `x`.
fn every() -> Vec<[u8; PUBLIC]> {
    let read = |text: &str| -> [u8; PUBLIC] {
        std::array::from_fn(|at| u8::from_str_radix(&text[2 * at..2 * at + 2], 16).unwrap())
    };
    let signed = |mut point: [u8; PUBLIC]| {
        point[PUBLIC - 1] |= 0x80;
        point
    };
    WRITTEN.iter().map(|text| read(text)).flat_map(|point| [point, signed(point)]).collect()
}

/// A message and a signature of it under `point` that the library takes, made with no private key: the second half is
/// nothing, and the first one of the points themselves.
fn made_up(point: &[u8; PUBLIC]) -> Option<(String, Vec<u8>)> {
    let key = UnparsedPublicKey::new(&ED25519, point);
    (0..64).map(|n| format!("let me in, {n}")).find_map(|message| {
        every()
            .into_iter()
            .map(|first| [first.as_slice(), &[0; SIGNATURE - PUBLIC]].concat())
            .find(|signature| key.verify(message.as_bytes(), signature).is_ok())
            .map(|signature| (message, signature))
    })
}

#[test]
fn a_point_of_small_order_is_no_key_and_nothing_checks_under_one() {
    for (nth, point) in every().into_iter().enumerate() {
        assert!(is_small(&point) && !is_key(&point), "{point:02x?}");
        let made_up = made_up(&point);
        if let Some((message, signature)) = &made_up {
            assert!(!checks(&point, message.as_bytes(), signature), "{point:02x?}");
        }
        // The eight points, each as it is written once: the first five with either sign, but where `x` is nothing and
        // has none. Another way of writing one the library may not take, and then nothing is made up under it.
        let (written, signed) = (nth / 2, nth % 2 == 1);
        if written < 5 && !(signed && [1, 4].contains(&written)) {
            assert!(made_up.is_some(), "a signature is made up under {point:02x?}");
        }
    }
}

#[test]
fn a_key_somebody_holds_is_a_key_and_what_it_signs_checks() {
    for seed in 0..64u8 {
        let signer = Signer::from_seed(&[seed; 32]).unwrap();
        let public = signer.public();
        assert!(is_key(&public) && !is_small(&public));
        assert!(checks(&public, b"hello", &signer.sign(b"hello")));
        assert!(!checks(&public, b"hullo", &signer.sign(b"hello")));
    }
    assert!(!is_small(&[0; 31]) && !is_key(&[0; 31]));
}
