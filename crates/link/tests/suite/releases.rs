use crate::hex;
use aws_lc_rs::signature::{KeyPair, ML_DSA_65_SIGNING, PqdsaKeyPair};
use link::signed::{Keys, Pair, Refusal, Signed, Signer};

const LIST: &str = include_str!("openssl/example.list");

struct TestKey(Signer, PqdsaKeyPair);
impl TestKey {
    fn new(seed: u8) -> Self {
        Self(Signer::from_seed(&[seed; 32]).unwrap(), PqdsaKeyPair::generate(&ML_DSA_65_SIGNING).unwrap())
    }
    fn line(&self) -> String {
        format!("{} {}", hex(&self.0.public()), hex(self.1.public_key().as_ref()))
    }
    fn sign(&self, list: &str) -> Signed {
        let mut ml = vec![0; 3309];
        self.1.sign(list.as_bytes(), &mut ml).unwrap();
        Signed { bytes: list.as_bytes().to_vec(), ed: self.0.sign(list.as_bytes()).to_vec(), ml }
    }
}
fn keys(n: u32, r: &TestKey, c: &TestKey) -> String {
    format!(
        "# a signed list of files, format 1\n# keys thing {n}\n# release {}\n# change {}\n",
        r.line(),
        c.line()
    )
}
fn known(r: &TestKey, c: &TestKey) -> Keys {
    Keys::read(keys(1, r, c).as_bytes(), "thing").unwrap()
}

#[test]
fn a_list_openssl_signed_is_believed() {
    let pair =
        Pair::new(include_bytes!("openssl/ed25519.pub"), include_bytes!("openssl/ml-dsa-65.pub")).unwrap();
    assert_eq!(pair.name(), "e613-ed38-f548-ab5d-5e4f");
    let signed = Signed {
        bytes: LIST.as_bytes().to_vec(),
        ed: include_bytes!("openssl/ed25519.sig").to_vec(),
        ml: include_bytes!("openssl/ml-dsa-65.sig").to_vec(),
    };
    assert_eq!(pair.release(&signed, "thing").unwrap().version, [0, 7, 0]);
}
#[test]
fn a_list_with_one_of_its_two_signatures_is_refused() {
    let r = TestKey::new(1);
    let k = known(&r, &TestKey::new(2));
    for ed in [true, false] {
        let mut s = r.sign(LIST);
        if ed {
            s.ed.clear()
        } else {
            s.ml.clear()
        }
        assert_eq!(k.release.release(&s, "thing").unwrap_err(), Refusal::Missing);
    }
}
#[test]
fn a_true_list_of_another_product_is_refused() {
    let r = TestKey::new(1);
    let k = known(&r, &TestKey::new(2));
    assert_eq!(k.release.release(&r.sign(LIST), "other").unwrap_err(), Refusal::Wrong);
    for bad in [
        LIST.replace("release thing", "package thing"),
        LIST.replace("thing.tar.gz", "../thing"),
        format!("{LIST}# extra\n"),
        LIST.replace("size 3", "size -1"),
        LIST.replace("12-20", "02-31"),
    ] {
        assert!(k.release.release(&r.sign(&bad), "thing").is_err());
    }
}
#[test]
fn a_list_of_a_later_form_is_said_to_be_newer_and_not_forged() {
    let r = TestKey::new(1);
    let k = known(&r, &TestKey::new(2));
    let mut s = r.sign("# a signed list of files, format 2, read since 0.9.0\n");
    assert_eq!(k.release.release(&s, "thing").unwrap_err(), Refusal::Newer("0.9.0".into()));
    s.ml[0] ^= 1;
    assert_eq!(k.release.release(&s, "thing").unwrap_err(), Refusal::Signature);
}
#[test]
fn a_key_of_small_order_is_no_key() {
    assert!(Pair::new(&[0; 32], include_bytes!("openssl/ml-dsa-65.pub")).is_none());
}
#[test]
fn a_release_signed_by_the_change_key_is_refused() {
    let c = TestKey::new(2);
    assert_eq!(
        known(&TestKey::new(1), &c).release.release(&c.sign(LIST), "thing").unwrap_err(),
        Refusal::Signature
    );
}
#[test]
fn a_program_two_keys_behind_follows_both_lists() {
    let [a, b, c, d, e, f] = [1, 2, 3, 4, 5, 6].map(TestKey::new);
    let next = known(&a, &b).follow("thing", |n| match n {
        2 => Some(b.sign(&keys(2, &c, &d))),
        3 => Some(d.sign(&keys(3, &e, &f))),
        _ => None,
    });
    assert_eq!(next.number, 3);
    assert!(next.release.release(&e.sign(LIST), "thing").is_ok());
    assert!(next.release.release(&a.sign(LIST), "thing").is_err());
    assert_eq!(known(&a, &b).follow("thing", |_| Some(b.sign(&keys(3, &e, &f)))).number, 1);
}
#[test]
fn a_release_list_that_names_a_change_key_changes_nothing() {
    let [a, b, c] = [1, 2, 3].map(TestKey::new);
    let k = known(&a, &b);
    assert!(k.release.release(&a.sign(LIST), "thing").is_ok());
    assert_eq!(k.follow("thing", |_| Some(a.sign(&keys(2, &b, &c)))).number, 1);
}
#[test]
fn a_keys_list_this_install_does_not_need_is_not_read() {
    let k = known(&TestKey::new(1), &TestKey::new(2));
    k.follow("thing", |n| {
        assert_eq!(n, 2);
        None
    });
}

#[test]
fn the_list_and_both_signatures_are_bounded_before_verifying() {
    let dir = crate::scratch("list-limit");
    let list = dir.join("release.list");
    for (file, max) in
        [("release.list", 65536), ("release.list.ed25519", 64), ("release.list.ml-dsa-65", 3309)]
    {
        std::fs::write(dir.join(file), vec![0; max + 1]).unwrap();
        assert!(matches!(Signed::read(&list), Err(Refusal::Signature)));
        std::fs::write(dir.join(file), vec![0; max]).unwrap();
    }
    assert!(Signed::read(&list).is_ok());
}
