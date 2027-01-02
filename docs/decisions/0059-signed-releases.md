# 0059: A release is one list signed with two algorithms

## Status

accepted

## Date

2026-12-16

## Context

Anyone able to replace a download could also replace its published checksum.
Agents run as the owner, so private keys on their machine would be available to them.

## Decision

The owner alone keeps two pairs of keys. The safest place for them is an
offline computer no agent uses.
Each pair has an Ed25519 key and an ML-DSA-65 key. Signatures are always both.
The release pair signs the exact bytes of one list covering every archive.
The change pair signs only numbered lists naming the complete next set of public keys.

The installed program follows consecutive changes, then checks both signatures before
parsing a release. Its list cannot supply a key. The program checks the product,
version, size and hash and unpacks its own checked copy. The new program installs itself.

The first install is checked by a person before anything runs. Only there, when the
tool cannot check ML-DSA-65, the person may verify Ed25519 alone. Both signature
files must be present. The key comes from an independent source and the archive
must match the signed hash. Every future check depends on that first program.

## Reasons

The build leaves a draft. The owner compares the full list digest on a phone and the
signing computer. This covers every byte the owner signs. Requiring both signatures
prevents removal of one from silently reducing the checks an installer makes.

A separate change key can replace a lost release key. Each change names both new
keys so a program several changes behind can follow them in order.

## Alternatives considered

- A build secret lets a changed workflow sign releases.
- A hardware key would need to support both algorithms.
- Host attestations alone would put the host in charge of which releases to trust.
- Comparing parts of each hash leaves some of the signed list unchecked.

## Consequences

A release waits for every build and the owner's signatures. A dishonest build can
still lie about what it made. An old program denied a change list can still believe
a stolen release key. Losing the change key requires a release with a replacement
built in before changing the release key again.

Nightlies remain unsigned. A typed digest checks only the file against what the
person supplied. No refusal suggests this option. Operating system signing is separate.

## Where it lives

`crates/link/src/signed`, `crates/cli/src/installed.rs`, `release-keys/`,
`xtask/src/release_keys.rs`, `.github/workflows/package.yml` and the
[manual check](../checking-a-release.md).
