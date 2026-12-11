# Telemetry set where it is kept: who may send per project, what is kept per table (round 1)

A spec for the owner, then the @design council. Nothing here is built. Every `file:line` was opened and read at
`3e927f57c` (the release this branch, `review/telemetry-tables-r1`, is cut from). §10 lists what is assumed. The
page the owner decides on is the same spec written plainly (the factory page "Telemetry set per table"); this file is
its evidence.

## 0. What was asked

The owner, 2026-12-09: "I didn't imagine telemetry being a project setting, I imagined it being a table setting, am I
wrong?" Agreed with them the same day:

- **Per project, only who may send:** on or off, the project's key, its service keys, the address an exporter sends
  to. A standard exporter sends all three signals to one endpoint with one key, so these cannot be a table's.
- **Per table, in each table's own gear, a Telemetry section:** it fills from telemetry (a signal: spans, metrics or
  logs; which services; a filter such as failed spans only); which attributes become columns (the table's contract);
  redaction and masking for that table; which log levels it keeps; how long it keeps rows.
- **Any table may receive telemetry**, not only the three. The three made at switch-on are a starting point.

## 1. What exists

### 1.1 Where telemetry is set today

- **One panel per project:** `TelemetrySettings` (`ui/src/views/telemetry.tsx:71`), opened from the gear of the
  project's Pipelines page and of the project's own page (`openTelemetrySettings`, `telemetry.tsx:1-6`, `:60`), the
  part `telemetry` of the panel beside a table (`ui/src/tabletools.ts:42-43`).
- In it: the switch (card 1196, `telemetry.tsx:7-12`), the key shown once and where to send (`:139`), "What each signal
  may send" (`:246-247`), service keys (`ui/src/views/telemetrykeys.tsx`), redaction
  (`ui/src/views/telemetryredaction.tsx:1-5`), captured exports (`ui/src/views/telemetrycaptured.tsx:1-6`), and keeping
  the key in an environment (`ui/src/views/telemetrykept.tsx`, card 1183).
- **The switch** (`crates/resources/src/telemetry.rs:1-7`): on, it sets three pipelines from parts and makes the
  project's key (`:93-139`); off, it pauses them, keeps their rows and withdraws every telemetry key (`:141-171`). Only a
  person presses it, holding `blueprints:run`, `records:write` and the three `emit:` scopes (`:24-49`).
- **The three tables** are parts: `telemetry/spans.toml`, `metrics.toml`, `logs.toml` (`crates/shaped/src/telemetry.rs:
  1-20`), each a contract read as any pipeline's.
- **What a project's signals are held to** (`crates/received/src/setting.rs:1-6`, `:41-48`): its rates, the log level
  it keeps, its redaction, its captures; kept in the kv of the project's journal, read and set by
  `GET`/`PUT /api/otlp/{project}` (`crates/api/src/routes/otlp.rs:54-58`).

### 1.2 How what is received reaches a table

- `POST /api/otlp/{project}/v1/{traces|metrics|logs}` decodes a request into items and says them as events of the
  project's journal, `otel.<signal>.<project>` (`otlp.rs:1-4`; `crates/received/src/way.rs:56-59`), at most 1,000 items
  an event (`crates/typed/src/contract.rs:59-62`).
- **Each table is a pipeline that hears that topic.** Spans' contract: `[source] kind = "event"`, `topic =
  "otel.spans.{project}"`, `items = "items"`; keyed by `id`; `[keep] days = 7` (`crates/shaped/telemetry/spans.toml:
  10-25`). `std/fill` 4 writes an event's items as one round (`behaviours/std/fill.js:31`, `:56`; the action
  `fill.items`, `crates/sources/src/items.rs:310`).
- **So any table can already fill from telemetry:** a second contract on the same topic is a second pipeline hearing
  it. What it cannot do today is choose which items (§1.3).
- **Retention is already a table's:** `[keep]` is part of each contract (`contract.rs:83-104`).

### 1.3 What a contract can and cannot say

- A contract says its source, its sync, its fields (each `from` a name of the item, `a.b` for one inside another), an
  optional shape, keep and views (`contract.rs:65-81`, `:109-160`). Changes a field may take are a closed list
  (`contract.rs:46-57`).
- **No filter:** every item of every event is a row. There is no `where` on a source.
- **`from` splits at every dot** (`crates/typed/src/contract/changing.rs:210-221`), after trying the whole name at the
  top: an attribute key such as `http.method` inside an object cannot be named.

### 1.4 What an item carries

- **A span** (`crates/received/src/items.rs:132-189`): id, trace, span, parent, service, instance, name, kind, status,
  start, ms, error, route. Of its attributes, only `http.route` (`:157`).
- **Which spans are kept at all is decided as they are received:** a root, a server's or a consumer's, or a failed one
  (`items.rs:141-147`). A child span that did not fail is counted and dropped.
- **A metric point** carries its attributes as one written text, `attrs` (`items.rs:80-85`, `:245`), not as fields.
- **A log** (`items.rs:262-316`): id, service, instance, time, severity, body, trace, span; no attributes. A log below
  the project's level is dropped as it is received (`items.rs:270`), `WARN` unless said (`setting.rs:49-58`).

### 1.5 Redaction is before anything is kept

Decision 0021 (proposed): everything received is redacted as it is decoded, before an item, an event, a run or a row
is made of it (`docs/decisions/0021-what-telemetry-receives-is-redacted-before-it-is-kept.md`, *Decision*). So
redaction cannot move to a table without the event, its runs and the search index holding the values first, which is
the alternative 0021 lost to (*Alternatives considered*: "Redact the rows after they are written").

### 1.6 What a round costs

- **Events:** each signal of a project may say 60 events a minute unless it says otherwise (`way.rs:269-282`).
- **Each pipeline hearing an event runs one round, kept as a run** (`docs/design/otel.md` §5). Measured by K1
  (`docs/design/runs-kept.md:203-210`): a telemetry round is about 3 steps, 4.2 KB as lines, 205 bytes packed.
- So each table on a signal is up to 60 runs a minute, 86,400 a day: about 360 MB a day of runs kept whole and 18 MB
  packed, beside its rows. That is the fan-out: one event, one round per table that hears it.

## 2. The shape

### 2.1 Per project: who may send

The project's Settings, *Telemetry*, keeps:

| Setting | Why it is the project's |
|---|---|
| On or off | the switch; off withdraws every key |
| The project's key, and keeping it in an environment | one key sends all three signals |
| Service keys | one per service, each still sending all three |
| The address | `/api/otlp/<project>` for all three |
| What each signal may send (rates) | bounds the sender, before any table |
| Captured exports | what was sent, whole, before any table |
| Redaction: what is always masked or hashed before it is kept | decision 0021 (§1.5) |
| Which tables fill from it | a list, each opening its table's gear |

Redaction stays per project: the owner's list put it per table, and decision 0021 puts it before anything is kept, for
good reason. A table may **mask more** of what it keeps (§2.2); it can never see what the project masked.

### 2.2 Per table: what is kept

A table filled from telemetry has a *Telemetry* part in its gear (the panel beside it, `tabletools.ts:25-44`):

| Setting | Says | Kept as |
|---|---|---|
| Signal | spans, metrics or logs | the contract's `[source] topic` |
| Services | which services, or all | `[source] where`, new (§2.3) |
| Filter | which items, by any field: failed spans only, a route, a name | `[source] where` |
| Log levels | the lowest level kept, for a logs table | `where severity >= …`, and the project's floor (§2.4) |
| Columns | which fields, and which attributes, become columns | `[[fields]]` (attributes: §2.5) |
| Masking | a column kept masked, or hashed, in this table | a field's change, `mask` or `hash`, new |
| Keep | how long rows are kept | `[keep]`, as now |
| Runs a day | what this table costs | read, not set (§5) |

Each is a line of the table's contract, so the gear writes the contract (`PUT` of the pipeline, as any contract is
set, `crates/settings/src/fills.rs:342-350`) and a change holds from the next event (philosophy 0003).

### 2.3 A filter: `[source] where`

```toml
[source]
kind = "event"
topic = "otel.spans.{project}"
items = "items"
where = [
  { field = "service", in = ["storefront"] },
  { field = "status", is = "error" },
  { field = "route", starts = "/checkout" },
]
```

- Every condition must hold. Words: `is`, `in`, `not`, `starts`, `at_least` (a number or a log level). *As built
  (card 1219):* `at_most` beside it, and a field read into a number column takes only a number.
- Checked in `fill.items` as each item is shaped: an item that does not pass is counted (`left: filtered`) and no row is
  written. Pure, with a table of cases in `typed`.
- A filter picks among what is received; it cannot bring back what receiving drops (a child span that did not fail,
  §1.4; a log below the project's floor, §2.4).

### 2.4 Log levels

- Today the project's level drops logs as they are received (`items.rs:270`).
- From here: **the project's floor is the lowest level any of its log tables keeps**, worked out as a table's contract
  is set; each logs table keeps its own level with `where severity at_least`. So a table that wants `INFO` lowers the
  floor, and the others still keep `WARN`. The project's own `level` stays as an override (a floor no table may go
  under), shown in the project's section only when set.

### 2.5 Attributes as columns

- *As built (T4):* the object is `attributes` on all three signals, since a metric point's `attrs` stays its written
  text under its name (§4); so the example's columns read `attributes.customer.tier`.
- New: a span and a log carry their attributes as an object, `attrs`, held to a number of keys and their lengths as
  every text is (`items.rs:1-13`), after redaction (0021). A metric point's `attrs` becomes an object too, its written
  text kept beside it for what reads it now.
- `from` reads a key with dots inside an object: `attrs.http.method` is tried as `attrs` then `http.method` before
  `attrs` then `http` then `method` (`changing.rs:210-221`, a case added).
- The gear lists the attribute keys of the last items received (the redaction's last-request counts already say
  which keys came, `telemetryredaction.tsx:1-5`) and offers each as a column.

### 2.6 New tables, and the three

- **Switching on** still makes Spans, Metrics and Logs from their parts, as now: a starting point, each with its gear.
- **New table from telemetry:** in the project's section and in New table, choose a signal, a filter and columns; it
  makes a table and its pipeline. Names a table may be filled under are any the project has free.
- **A table people write by hand** is not filled from telemetry in this round: a contract is held to a people-written
  table and never grows it (`fills.rs:162-175`), and rows of an application beside rows of people need their own
  design. §9.

## 3. An example: Checkout errors

The storefront's failed checkout spans, kept 30 days, with the customer's tier and the payment provider as columns:

```toml
name = "Checkout errors"
fills = "checkout-errors"

[source]
kind = "event"
topic = "otel.spans.{project}"
items = "items"
where = [
  { field = "service", in = ["storefront"] },
  { field = "status", is = "error" },
  { field = "route", starts = "/checkout" },
]

[sync]
when = "each"
key = "id"
history = false

[keep]
days = 30

[[fields]]
from = "name"
to = "name"
kind = "text"

[[fields]]
from = "error"
to = "error"
kind = "text"

[[fields]]
from = "attrs.customer.tier"
to = "tier"
kind = "text"

[[fields]]
from = "attrs.payment.provider"
to = "provider"
kind = "text"

[[fields]]
from = "attrs.customer.email"
to = "customer"
kind = "text"
change = "hash"

[[fields]]
from = "start"
to = "start"
kind = "date"
change = "moment-from-ms"
```

- Spans keeps every kept span for 7 days; Checkout errors keeps the few that failed at checkout for 30, with columns
  Spans does not have.
- Its cost: one more round for each spans event, whether or not the event holds a checkout error (§5).

## 4. What happens to what exists

- **Nothing is lost and nothing has to be done.** Every contract of today is read as before: `where`, `attrs` columns
  and `mask`/`hash` are new and optional. The three tables keep filling; their rows stay.
- **The project's setting** (rates, level, redaction, capture, `setting.rs:41-48`) is read as before. The level stays
  the floor as an override (§2.4) until a log table says its own.
- **Parts a person changed** (the owner's film project, factories on today's contracts) are theirs: the shipped parts
  change only to add what is new, carried across by the three-way merge every part is (`shaped`).
- **A metric's `attrs`** keeps its written text beside the new object, so a table reading it now reads the same.

## 5. Costs

| What | Per event | At the default rate (60 events a minute a signal) |
|---|---|---|
| A table on a signal | one round: ~3 steps, 4.2 KB of runs whole, 205 B packed (§1.6) | 86,400 runs a day: ~360 MB whole, ~18 MB packed |
| Its rows | one row per item kept (after its filter) | as many as pass: a failed-only table writes few |
| A filter | one check per item, in memory | negligible beside the round |
| Attributes carried | more bytes per item, inside the 64 KiB an event may carry (`otel.md` §3) | fewer items per event at the same bytes |

- The fan-out is the round, not the span: a table that keeps one span in a thousand still runs once per event.
- **A cap:** at most so many tables on one signal of a project (`telemetry.tables`, 5 unless said, set by whoever may
  set the project's telemetry), refused with a sentence past it.
- **Measured in T2:** runs a day of each telemetry table, shown in its gear, read from its runs.
- **Later, if the cost matters:** one round per event writing every table of the signal (§9).

## 6. Settings, blueprints, Rust

- **Settings:** the project's section (§2.1, kv of its journal as now); each table's contract (a row of `fills`);
  `telemetry.tables`.
- **Blueprints:** `std/fill` 5 passes `where` to `fill.items`; raced against 4 on stand-ins (same rows where no `where`).
- **Rust:** `typed` (`where`, `mask`, `hash`, dotted keys), `received` (`attrs` objects, the derived floor), `sources`
  (`fill.items` filtering and counting), `resources` (the cap, the list of telemetry tables), the client.

## 7. Who may, and who is credited

- **The project's section:** as now: a person switches it (`telemetry.rs:24-50`); rates and redaction by whoever holds
  `projects:write` (`otel.md` §4).
- **A table's Telemetry part:** whoever may set its pipeline: `blueprints:run` and `records:write`
  (`fills.rs:349-350`). Reading its rows: whoever reads the table.
- **Rows** are written by the pipeline and credited to it, as every pipeline's are; a change of a contract is the
  person's who set it, in the pipeline's history.

## 8. A stop anywhere

- A contract set is one write; the next event is read under it.
- A round stopped mid-way is taken up as `fill.items` is today (it works out again what is still to be written), so a
  filter decided again gives the same rows.
- The derived floor is worked out where a contract is set and read where a request is received: nothing on a timer.

## 9. Pieces

| Piece | What | Proves |
|---|---|---|
| T1 | `[source] where` in `typed`, applied and counted in `fill.items`; `std/fill` 5 | cases of every word; a round writes only items that pass; an event with none passing writes nothing; raced against 4 |
| T2 | The table's gear *Telemetry* part: signal, services, filter, columns, keep, runs a day; writes the contract | client check: Spans' gear shows its signal and keep; set a filter, the next event keeps only matches |
| T3 | New table from telemetry (project section and New table); the cap | the Checkout errors example made from the client, filled by a stand-in exporter; a sixth table refused |
| T4 | Attributes: `attrs` objects on spans and logs, after redaction; dotted keys in `from` | a redacted attribute is never a column's value; `attrs.http.method` read; metric `attrs` text unchanged |
| T5 | Log levels per table, the derived floor, the override | a table at `INFO` lowers the floor; another at `WARN` keeps no `INFO` |
| T6 | `mask` and `hash` changes | the column holds the mask or the keyed hash; the project's masking still first |
| T7 | The project's section narrowed to who may send, with the list of telemetry tables | `telemetrypanel.mjs` and the moved checks updated |

T1 first, then T2 and T3; T4 to T7 in any order after T2.

## 10. Assumed, to check

- That `fill.items` can count filtered items beside what it counts now without a new event field (T1).
- That a metric point's `attrs` text is read by nothing but contracts and the captured exports (T4).
- That 5 tables a signal is a sound cap at the measured cost; T2's measure may move it.
- That nobody needs a hand-written table filled from telemetry in this round (§2.6).

## 11. Links

- `docs/design/otel.md` (the telemetry design, rounds 1 to 5), `docs/design/runs-kept.md` §2 (what a round costs).
- Decision 0021 (redaction before it is kept); philosophy 0001 and 0003.
- Cards 951, 1029, 1121, 1122, 1183, 1191, 1196.
