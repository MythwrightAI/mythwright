# 0008: OpenTelemetry is received over HTTP and decoded here from a pinned release, with no gRPC and no protobuf library

## Status

proposed

## Date

2026-12-05

## Context

Card mythwright-951 asks that the factory accept OpenTelemetry (OTLP over HTTP, on this machine only by default),
with no new dependency without asking. The design (`docs/design/otel.md` on `review/otel`) was approved for its first
card, O1, by the @design council in its third round, 7 of 10. O1 is the crate that decodes a request and makes items
of it. The owner brought in the OpenTelemetry protocol's `.proto` files and specification, release v1.12.0, kept whole
under `crates/received/proto/` (`PINNED.txt` holds the archive's SHA-256).

## Decision

OTLP is taken over HTTP only, in protobuf and in JSON. Both are decoded by hand in the crate `received`, against the
pinned `.proto` files and the specification's JSON rules: no protobuf library, no code generated from the `.proto`
files, and no gRPC. A request is made into items, each a JSON object, with what is left out counted by why.

## Reasons

- The server is HTTP/1 only (`Cargo.toml`, axum with `http1`). gRPC needs HTTP/2, and so would bring a new server stack.
- What O1 reads of OTLP is a few dozen fields of eight messages. A decoder of that size, held to rules for untrusted
  bytes with a table of cases each, is smaller than a library and the build it would add, and needs nothing new:
  `serde_json`, `sha2` and `base64` were already here.
- The pinned files are what the field numbers are checked against: the cases encode every request by the numbers the
  files give (`tests/suite/pinned.rs`), so a decoder written from memory would fail them.

## Alternatives considered

- **gRPC.** It needs HTTP/2, a second server stack, and a protobuf library: refused for O1, and still open after it.
- **A protobuf library, with code generated from the `.proto` files.** A dependency the card says to ask for, a build
  step, and code that decodes every field of every message, most of which nothing here reads. Its limits on untrusted
  input would be the library's, not ones a case here holds.

## Consequences

- What comes from outside is untrusted. Both decoders keep the rules in `crates/received/src/lib.rs`, each with its
  case: an `AnyValue` nests at most 24 deep (so that the same value is under the 128 levels `serde_json` reads, with
  the request's own wrappers, and both encodings write it the same); every length checked against the bytes left; a
  varint at most ten bytes; a field not read passed over by its wire type, packed or not; groups (wire types 3 and 4)
  and the wire types 6 and 7 refused; invalid UTF-8 replaced by U+FFFD, as the specification says decoders should; a
  malformed body refused whole, with a sentence, and never a panic.
- What one request can make is bounded however it is sent: at most `most_items` items (5,000 by default) and every
  text an item carries cut to a most length (1 KiB, or 8 KiB for a span's error, a log's body and a point's
  attributes), what is past them counted (`over`, `cut`). The resource and the scope are each written and hashed once.
- Points the decoder does not keep are counted, never kept as something else: exponential histograms, summaries, a sum
  or histogram of unspecified temporality, and a point with no recorded value. A histogram is kept as its count and
  sum, without its buckets: percentiles are for the spans' views, not the metrics'.
- A metric's stream is a hash of the resource's attributes, the scope whole (name, version and attributes), the kind,
  the unit, the name and the point's attributes. A cumulative point's id adds its start and the minute, a gauge's the
  minute, a delta point's its time to the nanosecond: within a minute the last point applied is the row.
- A log record's id is its time, its resource, its body, its trace and its span: records alike in all of those (their
  scope and attributes aside) are one row. A span's id is its trace and span: one sent again is the same row.
- The written form is the one way attributes are made text: keys sorted, a key said twice the last, a double as
  `serde_json` writes it (`1.0`, never `1`) and NaN and the infinities as their words; `serde_json` is built with
  `float_roundtrip`, so a double read from JSON is the double protobuf carries.
- A message field sent twice in protobuf is merged, as protobuf merges it. In JSON, a value or a point that says two
  kinds at once is refused.
- The `.proto` files are not read by the `providers` gate, and their licence is the notices file's third part
  (`xtask/src/brought.rs`). A new release is brought in by the owner, with its note and `brought.rs` changed together.

## Where it lives

- `crates/received/` (decoders, items, the cases), `crates/received/proto/` (the pinned release).
- `xtask/src/brought.rs`, `xtask/src/gates.rs` (`providers`, `LAYERS`), `xtask/src/notices.rs`,
  `THIRD-PARTY-NOTICES.md`.
