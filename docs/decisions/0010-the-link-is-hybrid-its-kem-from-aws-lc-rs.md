# 0010: The link between installations is hybrid, its KEM from aws-lc-rs

## Status

accepted

## Date

2026-12-05

## Context

A link between two installations (`crates/link`) carries a person's own data: a device's reports and commands, and
later whatever goes through the relay. Its handshake was `Noise_IK_25519_ChaChaPoly_BLAKE2s`, every key from X25519.
Somebody who records a link today and has a quantum computer later can read everything recorded: harvest now,
decrypt later. TLS already prefers `X25519MLKEM768` (card 963). Card 969 asked for the link to do the same. The
@design council approved the design 10 of 10 in round 2 (`docs/design/pqlink.md` on `review/pqlink`, 254369ea7).

The root `Cargo.toml` said the handshake needed only what the IK pattern needs, "in Rust throughout: no C or
assembly is built for it". `docs/working/security.md` said snow was built without `std` so as not to bring in
`ring` and C. Both are amended by this entry.

## Decision

Version 2 of the link is `Noise_IKpsk2_25519_ChaChaPoly_BLAKE2s`. Its pre-shared key is made of an ephemeral
ML-KEM-768 exchange inside the handshake:
- the device's encapsulation key heads the first message's payload, sealed and in the transcript;
- the hub encapsulates to it, and its ciphertext goes before its answer, outside the Noise message;
- both sides set `SHA-256(purpose ‖ ", psk" ‖ K ‖ ct)` in snow's slot 2 before the answer is written and read.

So `link::sealed` now calls C: aws-lc-rs's KEM, which TLS's rustls builds already with the same features. The psk's
derivation is the one way of making a key that is ours, and it is a hash of what both sides hold. Version 1 stays,
for devices and hubs of programs from before. The versions are known before the join (the invitation) and kept once
told (`Member::link`, `Membership::link`). Signatures stay as they are: identity is the static X25519 key, and a
post-quantum identity is later work (PQ4).

## Reasons

- Harvested links stay closed unless X25519 and ML-KEM are both broken.
- `psk2` is a modifier of Noise's specification, so the protocol's name says what runs.
- The KEM and its size are TLS's, from the crate the tree already builds for TLS: no new library is fetched, and no
  C is built that was not built already.
- The ciphertext is bound into the psk, so one put in place of another gives another key and the answer fails.

## Alternatives considered

- **snow's `hfs` extension** (`Noise_IKhfs_25519+Kyber1024`). It lost because snow calls it unstable, offers
  Kyber1024 alone, and answering it with ML-KEM would make the protocol's name untrue.
- **A pure-Rust `ml-kem` crate.** It lost because it would be fetched, on the owner's word, for what aws-lc-rs,
  already built, has.
- **A second handshake chained inside the first.** It lost because it costs a round trip and a second session, and
  leaves the first message and the welcome classical.
- **TLS around the link.** It lost because it protects one hop, not the two ends: through the relay it ends there.

## Consequences

- Each handshake carries 2272 more bytes and makes three ML-KEM operations, each tens of microseconds, once per link.
  Every answer to a version 2 hello, a refusal included, costs an encapsulation, after the per-address put-off.
- A device told the hub has version 2 never falls back: a 404 at `/api/gateway/hello2` is a failure, and only
  `mw device hub --link 1` at the device lets it back. Whatever carries links passes `/api/gateway/hello2` before a
  hub of this program says it has version 2 to devices behind it. The relay is the services' (PQ3).
- A device put back on an older program after the hub has kept it to version 2 is let in again by removing it on
  the hub and inviting it again.
- `offer2_for` and `hear2_for` serve any pair as `offer_for` and `hear_for` do. A pair other than a device and its
  hub stays on version 1 until it is moved.

## Where it lives

- `crates/link/src/sealed.rs`: `offer2`, `hear2`, `psk_of`, `PSK_SLOT`, `MAX_HELLO2`.
- `crates/gateway/src/door.rs`: `Version`, `LINKS`, `Member::link`, the version 1 refusal of a member of version 2.
- `crates/gateway/src/http.rs`: the device's version, kept and never lowered, and the version 2 handshake.
- `crates/gateway/tests/suite/sealed.rs` and `versions.rs`, the API suite's devices tests.
- The root `Cargo.toml` (aws-lc-rs and zeroize) and `docs/working/security.md`, *Devices and links*.
