# 0025: A blueprint says its licence, and ours may be taken, changed and passed on

## Status

accepted

## Date

2026-12-08

## Context

The owner, 2026-12-08, discussing whether Mythwright should offer whole setups as blueprints,
such as an enterprise stack of a marketing site, an API server, a gateway and an admin site.
Their concern: the application is meant to be customized, and people are encouraged to build
connectors and setups of their own. First-party templates could crowd out what others would
make. They then said: "when we do release these types of blueprints they should be able to be
taken and changed and distributed by the person that changed them (basically MIT/Apache 2.0
but for our blueprints)".

The application is licensed `MIT OR Apache-2.0` (`Cargo.toml`, `LICENSE-MIT`,
`LICENSE-APACHE`), and that covers the blueprints and packages in this repository
(`behaviours/std/`, `extensions/`). But a blueprint travels on its own: it is loaded into a
factory, taken into a project (`mw blueprint take`), and copied out. Nothing in its file or its
meta says what may be done with it. A blueprint that comes from somewhere other than this
repository, such as the services side, or a person's own, says nothing either.

## Decision

- **Every blueprint Mythwright publishes is `MIT OR Apache-2.0`,** wherever it is published from
  (this repository, the services side, an example). Anyone may take it, change it and pass it on,
  their changed version included.
- **A blueprint says its licence in its meta,** as an SPDX expression (`license`). The ones that
  ship say `MIT OR Apache-2.0`. A person's own may say what they choose, or nothing; nothing is
  read as "not said", never as a grant.
- **A copy keeps the licence it was taken under:**
  - a blueprint taken into a project, or copied out, carries the licence its source said;
  - its history says who changed it, as Apache-2.0 asks of a changed copy;
  - the person may license their own changes as they choose, where the original allows it, as
    both licences do.
- **First-party blueprints use only what anyone's may use:** no private action, no hook a
  community blueprint cannot reach. A whole setup, such as a stack, takes its parts by name, so
  any part can be anyone's. Ours are examples among equals, listed and installed as others' are.

## Reasons

- The application's purpose is to be changed (philosophy 0001). A blueprint people may not take
  and change works against that, and an unsaid licence is a reason not to build on it.
- A permissive licence that matches the application's own means one rule for everything
  Mythwright publishes. Apache-2.0 carries a patent grant, and MIT is the simplest to reuse.
- Keeping first-party blueprints to public primitives keeps the ecosystem open. Where ours needs
  more, that is a gap in the platform, to be opened for everyone.

## Alternatives considered

- **Leave blueprints under the repository's licence without saying it in each.** A blueprint
  copied out of a factory loses where it came from, and with it its licence.
- **A copyleft licence for blueprints**, so that changes must be shared. It would discourage
  exactly the companies and people the owner wants building on them.
- **Templates as a closed product of the services side.** It would make the setups others build
  second-class, against the owner's concern.

## Consequences

- A blueprint's meta gains `license`, read and shown wherever a blueprint is shown (the client's
  Blueprints, `mw blueprint show`, the API), and carried by `mw blueprint take` and any export.
  That is a card of its own.
- Blueprints published from the services side carry the licence and its texts, though that
  repository is closed.
- A first-party setup, such as the enterprise stack, is built only from public actions and
  composed of parts named by blueprint, any of which can be someone else's.

- **Considered, not decided (the owner, 2026-12-08).** People might sell blueprints, as Notion's
  and Shopify's templates are sold. Developers might offer subscriptions, consulting or
  enterprise support for a blueprint, with Mythwright providing the contract primitives the two
  parties work under. So `license` is not only a free licence: a sold blueprint says its own
  terms there, and nothing in this entry stops that. Selling, payment and support contracts
  would be the services side's (the paid part), never the open application's, and would get an
  entry of their own when decided.

## Where it lives

- `Cargo.toml` (`license`), `LICENSE-MIT` and `LICENSE-APACHE`.
- `behaviours/std/` and `extensions/`.
- `crates/behaviour` (a behaviour's meta).
- Philosophy 0001 and 0003.
