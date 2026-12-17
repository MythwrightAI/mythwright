# 0021: What telemetry receives is redacted before it is kept

## Status

proposed

## Date

2026-12-07

## Context

A project's telemetry (card 951, O1 to O5) keeps what an application sends: span names and errors, the attributes of
metric points, log bodies. Applications put secrets there without meaning to: a token in a log line, an
`Authorization` header recorded as an attribute, a customer's email or card number. The owner asked (card 1122) whether
secret values could be masked, and whether there is an industry standard for it. OpenTelemetry's practice is to
redact before storage, at the source (the SDKs' options) or in the Collector (its redaction, attributes and transform
processors), preferring an allowlist of keys to a blocklist, and hashing a value that is grouped by rather than keeping
it.

## Decision

Everything a project's telemetry receives is redacted as it is decoded, before an item, an event, a run or a row is
made of it, by a `Sink` placed in front of the one that makes items (`received::redact::Redacting`). The project's own
secrets are always masked, wherever they appear inside a value; bearer tokens, `Authorization` and `Cookie` headers,
private key blocks, Luhn-checked card numbers and emails are masked unless the project turns that pattern off; a
project may keep only the attribute keys it names and keep those it groups by as a keyed hash with a key of its own.
An attribute's name is redacted as its value is (card 1542): the same secrets and patterns, before anything is kept.
Each request says how many values each rule met, never what. Anything that later keeps what was received (the raw
request, O6) keeps it through the same `Sink`.

## Reasons

- Redacted where it comes in, nothing unredacted reaches the journal, a run, a row, the search index or a copy of the
  factory, so nothing has to be found and scrubbed after.
- The factory knows the project's secrets, which no SDK or Collector does: masking them by their values catches what
  no pattern would.
- An allowlist and a keyed hash are what OpenTelemetry's own processors offer, so a person who knows those knows these.

## Alternatives considered

- **Leave it to the sender** (the SDK's options, a Collector in front). It lost: most applications send what their
  libraries record, and the factory is where the secrets are known.
- **Redact the rows after they are written.** It lost: the events, the runs that keep them and the search index would
  have held the values first.
- **A blocklist of keys only.** It lost: a key nobody thought of is kept; an allowlist is offered beside the patterns.

## Consequences

- Each request reads the project's secrets (their sealed files) once; a secret shorter than 6 bytes is not sought.
- A hashed value differs between projects and between a factory and its copy, whose key is not carried.
- What is redacted cannot be had back: a person who needs a value turns that pattern off before it is sent.

## Where it lives

`crates/received/src/redact.rs` (the rules and their cases, `crates/received/tests/suite/redacted.rs`);
`crates/hosting/src/secrets.rs` (`values_of`, `telemetry_key`, `redaction`); `crates/api/src/routes/otlp.rs` (the
setting, the route, `redact_said`); `ui/src/views/telemetryredaction.tsx`; the API suite's `redacted.rs` and the CLI
suite's `unredacted.rs`; `docs/design/otel.md` §10; `docs/working/security.md`.
