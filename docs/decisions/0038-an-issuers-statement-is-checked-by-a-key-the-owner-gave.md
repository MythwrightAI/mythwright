# 0038: Somebody vouched for from outside signs in with a short statement checked by a key the owner gave, not by asking the issuer

## Status

accepted

Accepted 2026-12-13: the owner agreed to an identity provider for paid plans standing behind an issuer, never
reached by the factory.

## Date

2026-12-12

## Context

`Identity::sign_in_external` linked whoever a service vouched for to an
account here, and nothing called it. Nothing said which services were
believed, what somebody brought, how it was checked, or how access was taken
back. A hosted control plane needs all four: an identity service vouches for
a customer, and their factory signs them in (card 1362).

The design of the hosted side asks this first, as its question 1: "What does
the issuer hand a factory: a statement the factory checks by a key it was
given once (as a caller's signature is), or something it has to ask about
each time? The first keeps a factory working when this side is away; say
what taking somebody's access away then takes."

The rules that do not move: the application depends on nothing of the hosted
side, a free installation reaches nothing of it, and nothing here names an
address of ours. What somebody may do inside a factory is the factory's to
say; an issuer says only who somebody is.

## Decision

Proposed, until the owner decides between this and asking the issuer each
time. The factory's owner names an issuer by its Ed25519 public key, with
whom it may vouch for and how long a session it opens lasts. The issuer
signs a statement: `st1.<key>.<payload>.<signature>`, the payload a JSON
object of who (`sub`, `name`, `email`), for which factory (`aud`), when
(`iat`, `exp`, ten minutes at most) and a `nonce`. `POST
/api/signin/issued` checks it against the keys it was given, offline, and
signs the subject in once. Taking access back is removing the issuer, a key
of it, or one subject; each ends the sessions and withdraws the keys of the
accounts it reaches.

## Reasons

- The factory goes on working while the issuer is away, which is what
  question 1 asks to keep. Nothing is reached, so the `offline` gate holds
  without an exception.
- It is what a caller already is (`people::callers`): a description the
  owner gives once, and each call proved by what the issuer holds and the
  factory does not. Nothing new is trusted.
- An issuer written by anybody works the same: the format is three base64url
  parts and an Ed25519 signature, which every language has. Nothing of a
  provider is named here, and the hosted side is one issuer among others.
- Philosophy 0001 and 0003: which issuers are believed, by which keys, for
  whom, is the owner's to change while the factory runs. Philosophy 0002:
  every sign-in, naming, cut and removal is an event heard by `admin`.

## Alternatives considered

- **Asking the issuer each time** (introspection: the factory sends what it
  was brought to the issuer and is told who it is). Access is taken back at
  the issuer within one request. It loses because every sign-in needs the
  issuer up and reachable, the application would hold an address and a
  client for it, and a free installation would have to tell it from a paid
  one to keep the `offline` gate.
- **A JWT.** Close to this, and many libraries write one. Its header names
  the algorithm, which has been how forged tokens got through (`none`, a key
  read as a secret); it is signed over JSON written again, and a JOSE
  library would be a dependency. One version with one algorithm, signed
  over the bytes as sent, is simpler to check and as easy to write.
- **Statements that live hours.** Fewer trips to the issuer. A statement
  stolen or made before access was taken back works for its whole life, so
  it lives ten minutes and is good once; the session it opens lasts what
  the owner says, a day unless said.
- **Finding the account by address.** Rejected before (`people::outside`):
  an issuer that says the owner's address would be handed the owner's
  account.

## Consequences

- What taking access back cannot reach is a statement already made and not
  yet used, for at most ten minutes. An issuer that stops vouching for
  somebody stops making them statements; the owner who must stop it at once
  removes the issuer or cuts the subject off here.
- A session an issuer opened lasts a day unless the owner says, so somebody
  the issuer drops keeps that session until it ends, unless the owner acts
  here. The hosted side, wanting less, names a shorter session.
- An account an issuer vouches for is refused a password, so that nothing
  outlives the issuer's word. Linking one to an account that already exists
  takes that account's own say, and is not built.
- Taking a key from an issuer signs all its accounts out and withdraws
  their keys, since which key opened which session is not kept. An issuer
  changes keys by naming the next beside the old first.
- Naming an issuer took the premium or enterprise tier, as inviting did. Since decision 0046 neither takes a plan.
- If the owner chooses asking each time instead, this entry is superseded
  and the door and its checks stay; what is checked changes.

## Where it lives

`crates/people/src/issuers.rs`, `crates/people/src/stated.rs`,
`crates/people/src/outside.rs`, `crates/link/src/signed.rs`,
`crates/api/src/routes/issuers.rs`, `crates/cli/src/issuers.rs`,
`crates/manual/src/help_issued.rs`, `ui/src/opened.ts`;
docs/working/security.md, *Issuers*; docs/api.md, *Signing in from an
issuer*; `mw help issuer`.
