//! The provider every HTTP client of the program is built with (`link::tls`): `aws-lc-rs`, the owner's choice for
//! its post-quantum key exchange, offered first.

use rustls::NamedGroup;

#[test]
fn every_client_offers_the_post_quantum_key_exchange_first() {
    let provider = link::tls::provider();
    let groups: Vec<NamedGroup> = provider.kx_groups.iter().map(|group| group.name()).collect();
    assert_eq!(
        groups.first(),
        Some(&NamedGroup::X25519MLKEM768),
        "the key exchanges offered, in order: {groups:?}"
    );
    // And a classical one beside it, for a site that speaks no post-quantum exchange yet.
    assert!(groups.contains(&NamedGroup::X25519), "{groups:?}");
}
