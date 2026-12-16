# OpenTelemetry received by the factory: an application's traces, metrics and logs kept as tables (round 5)

Card mythwright-951. A design for the @design council, round 5.

- Round 4 (`0c107360d`) was 5 of 10. Every seat that rejected it named the rate: it was charged in the bytes received,
  and what is written can be a hundred times more. Each point of round 4 is answered at the end.
- Round 3 (`9faca8cf0`) approved card O1. O1 landed as `bad635837` and was merged in `42fea5a7e`, with decision 0009
  marked `proposed` (`docs/decisions/README.md:79`).
- Every `file:line` here is at release `4bbfc316c`.
- A claim about OTLP cites the pinned specification: `crates/received/proto/specification.md`, of release v1.12.0
  (`crates/received/proto/PINNED.txt:1-2`).
- A claim about an exporter's settings is not in the pinned files. Each such claim is marked **(unpinned)**, and is
  checked against the owner's captured exports before it is relied on.

**What is to be approved now is card O2 only:** the way in. That is the routes (§1), the scope list and the key (§2),
the events a request becomes, what one request may write and who is told of them (§3), and the rate, charged in what
is written (§4). O2 is whole by itself: its API cases need no table.

**O3 (rows) is laid out in full in §5, and held on one point.** A round keeps the whole event it heard in its run,
and runs are never taken out. That holds for every pipeline, not only telemetry, and is now card mythwright-982 of
its own. It does not change anything O2 builds. The event's form (§3) is what joins O2 to O3, and it is decided now. So
the two are reviewed together and built apart.

**The owner (the card):** "the factory accepts OpenTelemetry (OTLP over HTTP, on this machine only by default)…". The
card also asks for a key per application, held to its project, and for no new dependency without asking.

## 0. What is there

- **O1, landed.** `received::spans`, `metrics` and `logs` turn a request into a `Batch`: its items, and a `Left`
  counting what was left out and why (`crates/received/src/lib.rs:105-110`, `:75-103`, `:131-145`). A malformed body
  is a `Refused` sentence (`lib.rs:112-123`). How much one request may make is the caller's `Limits`. The default is
  5,000 items, each small enough that it "fits well inside the 256 KiB an event may carry" (`lib.rs:56-73`).
  `Left::dropped` is what was left out on purpose. `over` is what would have been kept past the item limit
  (`lib.rs:90-91`, `:98-103`). Logs are kept at a level given by the caller, `WARN` (13) where nothing is said
  (`lib.rs:142-148`).
- **Emitting with a key.** `POST /api/emit/{topic}` goes through `say`:
  - the topic must be sayable (`crates/api/src/routes/outside.rs:137`);
  - the credential must hold `emit:<topic>` (`:138`);
  - the body must be a JSON object of at most 256 KiB (`:139`; `crates/behaviour/src/outside.rs:13`, `:41-52`).
  `Sayer` and `say` are private to `api` (`outside.rs:63`, `:131`). The key's id becomes the event's actor
  (`outside.rs:69-76`). A bearer header is read (`crates/served/src/carried.rs:16-21`).
- **Topics.** A topic is lowercase words joined by dots (`crates/behaviour/src/topics.rs:41-47`). The families only
  the system may say include `metric` and `log`, but not `otel` (`topics.rs:5-37`). Anyone holding `emit` for an
  `otel.*` topic may therefore say it through `/api/emit` too.
- **Keys.** A key holds only the scopes it is made with, and no more than its maker holds
  (`crates/manual/src/help_who.rs:393-397`). A key is rolled with `key roll` (`help_who.rs:374-391`). The measuring
  key's topics are built from `SHIPPED` (`crates/resources/src/measuring.rs:18-21`).
- **Insights.** Their contracts ship as parts: `insights/<table>.toml`, listed in `SHIPPED`
  (`crates/shaped/src/insights.rs:9-22`). They are switched on per project (`crates/resources/src/insights.rs:79-103`).
- **Pipelines.** `std/fill` 3 hears its contract's topic. Each event heard is a round, which is one run
  (`behaviours/std/fill.js:1-3`, `:41`). A round finds one row by the contract's key through `rows.keyed`, and adds or
  changes that one row (`fill.js:267-289`). A round keeps its diff where history is on (`fill.js:242`), which is the
  default (`crates/typed/src/contract.rs:113-124`).
- **Writing many rows.** `Records::lay` writes many rows as one write, and nothing where anything is refused
  (`crates/studio/src/laid.rs:69-79`). A file kept in sync is written in windows of 1,000 rows or 4 MiB
  (`crates/sources/src/load.rs:30-32`), each window one `lay` (`crates/sources/src/sync.rs:468-558`).
- **Events.** An event naming a project is kept in that project's journal (`crates/journal/src/events.rs:227-242`;
  `crates/journal/src/set.rs:374-384`). Several events are kept as one write, or not at all
  (`crates/journal/src/together.rs:274-280`, `:91-97`). Events are kept 14 days, and the newest 50,000 are always kept
  (`crates/journal/src/housekept.rs:19-21`).
- **Runs.** A run is written with the whole event that began it (`crates/runner/src/trigger.rs:904-915`;
  `crates/runs/src/runs.rs:109-119`; the column `event`, `crates/runs/src/schema.rs:36`). Nothing deletes a run: the
  only `DELETE` in `runs` takes out a run's steps to do them again (`runs.rs:535`, `:567`).
- **The server.** It is HTTP/1 only (`Cargo.toml:94`). Paths under `/api` are nested there
  (`crates/api/src/routes/mod.rs:202`). The guard refuses a request that changes something from another origin
  (`crates/served/src/guard.rs:182-195`). A route that takes a large body sets its own limit
  (`crates/api/src/routes/files.rs:25`). A 429 with `Retry-After` is answered by
  `crates/api/src/routes/devices.rs:166-170`.
- **Size.** `api` is 13,173 lines and `cli` 14,982, against a ceiling of 15,000 per crate (`xtask/src/gates.rs:183`).
  `cli` has no room, so O2 adds no command to it.

## 1. The routes (O2)

- **Paths:** `POST /api/otlp/{project}/v1/traces`, `/v1/metrics` and `/v1/logs`. These are the spec's default paths
  (`specification.md:500-509`) under a base of the project's own.
- **Order of checks.** The credential and its scope come first, then the project (404,
  `crates/projects/src/lib.rs:602`), then the rate (§4), then the body. A caller with no credential learns nothing of
  which projects there are. The route takes `Sayer` as a `Result`, so that its 401 and 403 are answered as a
  `Status` and not as the API's JSON error (`crates/api/src/routes/outside.rs:79-95`).
- **Where they live.**
  - A new `crates/api/src/routes/otlp.rs`, merged beside `outside::routes()` (`mod.rs:174`).
  - `Sayer` becomes `pub(crate)`.
  - `say` is split in two. One part checks: sayable, and holds `emit:<topic>` (`outside.rs:137-138`). The other says
    the events. `/api/emit` and the OTLP routes both go through both parts, so nothing private moves out of `api`.
- **Encodings.** `application/x-protobuf` and `application/json` (`specification.md:444-445`, `:489-490`), chosen by
  `Content-Type` (`:701-703`). The answer has the request's `Content-Type` (`:560-564`). Any other type is answered
  415.
- **Body.** The route reads at most 4 MiB itself, so that its 413 can carry a `Status`
  (`specification.md:522-527`, `:623-625`). The spec recommends 64 MiB (`:524-525`). 4 MiB bounds what one request
  costs to decode. What it may write is bounded apart from that, by §3's cap.
- **Answers.**

  | Case | Answer | Spec |
  |---|---|---|
  | All kept, or left out by the server's choice: `not_kept` (a child span, a record below the level), `no_value`, `no_severity` | 200, an empty `Export…ServiceResponse`; JSON `{}` | `:575-586` |
  | No items at all | 200 as above, and no event is said | `:575-576` |
  | Items that could not be taken: `bad_ids`, `unsupported` (an exponential histogram, a summary, a sum with no temporality), and `over` (past §3's cap) | 200 with `partial_success`: `rejected_<signal>` is their sum, and `error_message` names each kind and its count | `:590-605`; field numbers `collector/trace/v1/trace_service.proto:59`, `:67`, `:76`, and the same in metrics and logs |
  | `Refused` | 400 | `:658-666` |
  | No credential, or one without the topic's scope | 401 or 403 | `:646` (not retried) |
  | Body over 4 MiB | 413 | `:526-527` |
  | Another `Content-Type`, or any `Content-Encoding` but `identity` | 415 | `:646` (not retried) |
  | Past the rate (§4) | 429 with `Retry-After` | `:651`, `:670-682` |
  | The journal's write failed | 503 | `:651` (retried) |

  Every 4xx and 5xx the route answers carries a `Status` (`specification.md:623-626`) holding only `message`, in
  protobuf where the request said `application/x-protobuf` and in JSON otherwise, a 415 included. What the guard
  turns away is answered before the route (`crates/served/src/guard.rs:147-155`) and is not a `Status`. `Status`
  is not among the pinned files: its field number 2 is googleapis's **(unpinned)**, and O2's cases hold it against
  the owner's captured exports.
- **`Left` in two parts.** `Left::dropped` (`lib.rs:98-103`) counts `bad_ids` and `unsupported` with what the
  server chose to leave out. O2 adds `Left::rejected`, the sum of `bad_ids`, `unsupported` and `over`, which is what
  the answer reports; `dropped` keeps only the server's choices.
- **Gzip is refused, knowingly short of the spec,** which says every server MUST support it
  (`specification.md:92-95`, `:515-517`). Nothing in the workspace inflates: no inflate crate is in `Cargo.lock`. The
  choice is the owner's (question 1). Until then, an exporter that compresses gets a 415, which it does not retry
  (`:646`), and the 415's message says to turn compression off. An exporter that compresses by default is turned
  away until it is told not to; `mw help otlp` says so.
- **Measured.** Each request is measured as `otlp.received`, by signal, with its bytes, items and whether it was
  taken, as a caller's call is (`outside.rs:165-171`; `crates/journal/src/metrics.rs:301`).
- **Not here.**
  - **gRPC:** it needs HTTP/2 (`Cargo.toml:94`).
  - **Port 4318** (`specification.md:718`): the exporter is given the daemon's own address.
  - **Browser exporters:** the guard refuses them (`guard.rs:182-195`).
- **Offline.** The routes only receive. Their tests send on loopback, under the `offline` gate.

## 2. The scope list and the key (O2)

- **Topics, the project last:** `otel.spans.<project>`, `otel.metrics.<project>` and `otel.logs.<project>`. A project
  id is a topic word (`topics.rs:41-47`). The three topics are one pure function in `received`, with the scopes
  `emit:<topic>` beside it. The route, `mw help otlp` and O4's switch all read that function. It is not `SHIPPED`, so
  the measuring key gains nothing (`measuring.rs:18-21`).
- **The key needs no new code in O2.** A person makes it as any key is made, holding exactly the three scopes:
  `mw key otel-shop --scope emit:otel.spans.shop --scope emit:otel.metrics.shop --scope emit:otel.logs.shop`
  (`help_who.rs:393-397`). It is shown once and rolled like any key (`help_who.rs:374-391`). A key that holds more
  is taken too, as a header-borne key is by `/api/emit` (`outside.rs:100-108`); only an address-borne key is held to
  saying (`outside.rs:110-127`).
- **`mw help otlp`** (in `manual`, which has room) writes the three lines to paste:
  - the endpoint, `OTEL_EXPORTER_OTLP_ENDPOINT=http://127.0.0.1:7700/api/otlp/shop`;
  - the header, `OTEL_EXPORTER_OTLP_HEADERS=Authorization=Bearer%20<key>`;
  - the protocol, `OTEL_EXPORTER_OTLP_PROTOCOL=http/protobuf`.

  Those variables, and how the endpoint is joined to `/v1/<signal>`, are the SDKs' **(unpinned)**. They are checked
  against the owner's captured exports before the page ships.
- **One key per project.** A key per `service.name` is question 3, answered by O7 (§6.7). O4's switch makes and withdraws this key as the
  measuring key's switch does (`measuring.rs:42-69`).

## 3. Events: the split, one write, who is told (O2)

The event is the contract between O2 and O3. Its form is decided now.

- **What one request may write: 4 MiB of items,** as one window of a file kept in sync may (`load.rs:30-32`).
  - **Why.** O1 copies what a request says once into every item: the resource's `service` and `instance`
    (`crates/received/src/items.rs:150-151`, `:293-294`), and for a point also the scope, the name and the unit
    (`items.rs:217-231`). Each of those texts is up to 1 KiB (`lib.rs:67-72`). So a small body can make a great
    deal: at O1's defaults a request makes up to "some 120 MiB of items" (`lib.rs:67-69`).
  - **Where it is held: in O1.** O2 adds `Limits::most_bytes`, the bytes of items a request may make, as written.
    The builder counts each item's written size as it keeps it (`items.rs:82-91`), and an item past the cap is counted
    as `over` like one past `most_items` (`items.rs:63-65`). So what O1 holds in memory is bounded too, and not only
    what is written.
  - **What the sender is told.** Items past the cap are reported as rejected, in a `partial_success` (§1).
- **The split.** A request's items are said as events on the signal's topic.
  - Each event carries at most 1,000 items, and at most 64 KiB as written. Both are under the 256 KiB an event said
    from outside may carry (`behaviour/src/outside.rs:13`).
  - 1,000 is a window (`load.rs:31`), so O3 writes an event as one `lay`. The limit is `typed::contract::MOST_ITEMS`,
    beside `MOST_FIELDS` (`contract.rs:55-56`), so the route and the pipeline read one number.
  - 64 KiB keeps the newest-50,000 floor small (§4).
  - The route serializes each event and measures it itself, since `Writing::say` holds it to no size
    (`together.rs:91-97`).
  - A request therefore writes at most 4 MiB in at most 64 events.
- **What each event carries:** `{ "project", "items": [...], "part", "of" }`. The first part also carries `left`, the
  counts of `Left` (`lib.rs:75-96`). An item alone is never over the event limit: O1 cuts its texts, so an item is at
  most some 25 KiB (`lib.rs:67-72`). One that somehow is over is counted as `over` and never said. A request that
  makes no items says no event.
- **One write, on the journal that keeps the project's events.**
  - The route calls `write` on `rows_of(project)` where the project has a journal of its own (`set.rs:374-384`), and
    on the factory's journal where it has none.
  - It never writes a project's events through the factory's journal. There `Writing::say` puts each such event in
    `after`, and says it alone once the write is kept, dropping one that fails (`together.rs:91-97`, `:340-347`). That
    is not whole or nothing.
  - So a request is kept whole or not at all, in at most 4 MiB (above).
  - The case runs on a project with a journal of its own and on one without, under `cargo xtask ways`.
  - A retry after a stop makes the same rows, since every item's `id` is a hash of what it is
    (`crates/received/src/value.rs:161-170`; `items.rs:146`, `:218`, `:292`). Its events are written again, and
    are charged again (§4).
- **Who is told: whoever holds both `records:read` and `blueprints:read`.**
  - Each event is said with `Source::taking(Some("records:read"))` (`crates/kernel/src/event.rs:65-71`).
  - A follower is told an event only where both hold (`crates/api/src/state.rs:207-210`):
    - what the event takes (`crates/journal/src/told.rs:79-101`);
    - the scope of its topic, `blueprints:read` for a topic nobody described
      (`crates/behaviour/src/events.rs:79-85`).
  - `std/fill` holds `records` and `blueprints` (`fill.js:56`), so it still hears them
    (`crates/runner/src/events.rs:200-221`).
- **Handed only to whoever asks for `otel`.**
  - A page follows `/api/events` naming no topics (`ui/src/events.ts:76-78`), and is handed every event it may
    hear (`crates/api/src/routes/mod.rs:603-606`). From O2 on that would be every telemetry event, in every open
    tab, read by no page.
  - `ASKED_ONLY` holds `device.sample` back for this same fault (`mod.rs:628-631`, card 972). It is matched by the
    whole topic, and only for a follower that names nothing (`mod.rs:544`, `:603`).
  - O2 matches it by family as well, and adds `otel`. A follower that names `otel.**` is handed them; one that names
    nothing is not.
  - The case: a page's stream is not handed a span, and `mw events --follow --topics 'otel.**'` is.
- **Not reserved.** `otel` stays out of `RESERVED_TOPICS` (`topics.rs:5-37`). Its topics end in a project, and a
  described event's topic must match exactly (`behaviour/src/events.rs:191-193`, `:198-207`). So an `otel.*` event
  may also come through `/api/emit`, in any shape up to 256 KiB. That is why O3 holds its own cap (§5).
  - The case: one said through `/api/emit` is held as one through `/api/otlp` is: told to the same readers, and
    handed only to those who ask. Nothing of OTLP is done to it: it is not decoded, split or charged to §4's buckets.

## 4. The rate (O2): charged in what is written

- **Per project and signal, not per key,** so that more keys do not raise the bound.
- **Two buckets, both read before decoding.**
  - **Received bytes.** Charged with the body's length before it is decoded. They bound what parsing costs:
    8 MiB a minute, holding 8 MiB, so two full requests.
  - **Written bytes.** Charged after decoding and before the write, with the events' bytes as the route serialized
    them (§3). It may go into debt by one request, at most 4 MiB.

  A request is answered 429 with `Retry-After` (`specification.md:670-682`) before anything is decoded where either
  bucket is empty or in debt. `Retry-After` is the time until both would take it again. So a sender over the rate
  costs no parsing, and the journal is charged what it keeps.
- **An honest application is charged for what is kept.** What O1 leaves out by choice (a child span,
  `items.rs:129-133`; a log below the level, `items.rs:255-258`) costs only received bytes. With the larger received
  bucket, a traced application is not turned away for data that costs the journal nothing.
- **The bound, in written bytes, per project:** the larger of two things.
  - **The rate over the 14 days events are kept** (`housekept.rs:19-21`): 3 signals × 256 KiB × 20,160 minutes, about
    14.8 GiB, and a debt of 4 MiB a signal.
  - **The floor:** a journal keeps its newest 50,000 events whatever their age (`housekept.rs:21`, `:44-46`). At 64 KiB
    an event (§3), that is at most about 3.1 GiB.

  The worst case is about 15 GiB a project, held while the sender keeps at the default for two weeks.
- **Memory is bounded** the way the gateway's door bounds it: at most 1,024 buckets, the oldest forgotten first
  (`crates/gateway/src/door.rs:96-98`, `:567-577`).
- **Time is the journal's clock,** so the cases run on `ManualClock` (`AGENTS.md:407-408`).
- **A setting, not a constant.** The written rate, the received rate and the log level O1 takes (`lib.rs:142-148`)
  are kept per project, in the kv of the journal that keeps the project's records (`set.rs:415-418`;
  `crates/journal/src/lib.rs:586`, `:603`). So they move with the project's own journal.
  - They are read with `GET /api/otlp/{project}`, by whoever holds `projects:read`.
  - They are set with `PUT /api/otlp/{project}`, by whoever holds `projects:write`.
  - A `PUT` says `otlp.set`, with what was and is now and by whom, as `caller.set` is said (`outside.rs:241-242`).
    It is described in `api`'s `events.rs` and told to `projects:read`. `kv_set` says nothing by itself
    (`crates/journal/src/lib.rs:603`).
  - From the command line it is `mw telemetry setting shop` and `mw telemetry set shop --written … --level …`
    (`crates/commanded/src/telemetried.rs`), each a door to these routes.
- **Defaults: 256 KiB written a minute per signal, 8 MiB received, and `WARN`.** The 429's message and `mw help otlp`
  say what that means: one request that writes its full 4 MiB leaves its signal refused for about 16 minutes. O3
  measures what an application really writes, and may change the default.

## 5. Rows (O3, held on one point)

**Settled now, to be built by O3:**
- **`[source] items = "items"`** in a contract: every element of the event's `items` is shaped by the contract's
  fields, as an event's data is now (`crates/typed/src/contract/changing.rs:173`).
- **`std/fill` 4.** Where the contract says `items`, the round is one step, `fill.items`. It is in `sources`, beside
  `sync.write`, and it:
  1. shapes each item;
  2. refuses, and counts, items past `MOST_ITEMS` (§3);
  3. finds the rows already kept with one keyed read of all the event's ids (a filter whose value is a list,
     `crates/studio/src/rows.rs:33-40`, gathered by the indexed column, `crates/studio/src/window.rs:14-17`);
  4. writes adds and changes as one `lay` (`laid.rs:69-79`).

  It works out again from the table what is still to be written, as `sync.write` does (`sync.rs:10-15`), so a round
  taken up after a stop writes nothing twice. Version 4 is raced against 3 through a comparison before it is the
  default (`AGENTS.md:495-497`). Version 3 stays registered (`crates/behaviours/src/lib.rs:162-163`).
- **The cap is held where `std/fill` writes,** whatever way the event came (§3, not reserved).
- **The tables ship as parts.** `shaped/telemetry/spans.toml`, `metrics.toml` and `logs.toml` go in a list
  `TELEMETRY`, beside and apart from `SHIPPED` (`shaped/src/insights.rs:12-17`). A person may change them as any part
  (`crates/resources/src/insights.rs:66-69`). Each is keyed by `id`, with `history = false` (`contract.rs:94-106`).
  A case holds each one's topic to `received`'s function for its signal (§2).

**The point O3 is held on: a round keeps its event for ever.** A run is written with the whole event
(`trigger.rs:904-915`, `runs.rs:119`), and nothing takes a run out (§0). Pruning events after 14 days therefore
does not reach telemetry. Every event, up to 256 KiB, stays in its run. An application that exports once a second
makes 86,400 runs a day per signal.
- **(a)** The runner takes out ended runs of an instance that asks for it after so many days. That is a new
  housekeeping step, with its row in *Being told, not looking* (`AGENTS.md:500-502`). The runner knows no process,
  so it is a property of the instance, not of telemetry.
- **(b)** A run of an instance that asks for it keeps the event's number, and not its data, and reads the data from
  the journal while the round runs. A round taken up after the event was pruned then fails, saying so.
- **(c)** A round takes every event waiting for it, not one. That cuts runs under load, but not at a trickle.

This is now card mythwright-982, since it holds for every pipeline. That card measures runs on a factory shaped like
the owner's, and proposes one of these to the council. O3 is built on what 982 settles.

## 6. Retention and the switch (O4)

Written 2026-12-07 on the runs kept (K1 to K3, decision 0017) and O3 as built (`std/fill` 4, `fill.items`, the
three parts in `shaped::telemetry`, and each signal's events a minute). Not yet put to the council in detail. Every
`file:line` here is at `8c862d2a1`.

**What exists that it uses.** The project's night (`std/runs-kept`, started by each project's conductor at the time
its `runs` settings say, kept across a restart, a night missed while the daemon was stopped kept once as it is back:
`crates/conducting/src/kept.rs:1-16`, the row *Packing a project's runs* of `docs/architecture.md`, *Being told,
not looking*). The Trash's entry for a record with what went with it (`kept.with`,
`crates/studio/src/trash.rs:144-165`), given back in one write (`restore_record`, `:205`) and deleted for good with
everything in it (`crates/trash/src/lib.rs`, `gone`). A pipeline's own credit (`sources::actions::for_pipeline`).
The insights' switch and its key (`crates/resources/src/insights.rs`, `measuring.rs`).

### 6.1 `[keep]` in a contract

```toml
[keep]
days = 7        # a row not written for 7 days goes to the Trash; 1 to 3,650
trash_days = 1  # and from there for good after 1 day; 0 to 30, 1 unless said
```

- **What it says.** A row of the table the pipeline fills whose last write (`updated`) is more than `days` days
  before the night's run goes to the Trash. A row the pipeline writes again (an item sent again, §5) is young again.
  A contract with no `[keep]` keeps its rows for ever, as every contract does now.
- **Telemetry's default.** The three parts ship with `days = 7` and `trash_days = 1`. A week is what a person looks
  back over when something broke; the rows of a signal at the default rate are bounded by it (§4: at most 256 KiB a
  minute written, so some 2.5 GB a week a signal at the very most, and far less as rows).
- **Read and checked** where every contract is (`typed::contract::read`): a number out of its range, or a key
  `[keep]` does not know, is refused in a sentence. It is part of the contract, so it is versioned with it and shown
  where the contract is.
- **Who may set it** is whoever may set the pipeline (`mw pipeline set`: `blueprints:run` and `records:write`,
  `crates/settings/src/fills.rs:307-309`). For telemetry it is a part of the factory, changed as any part is, by
  whoever may change the application project; the switch (§6.3) sets the project's pipelines from the part as it is
  then. No new scope.

### 6.2 The night that trims, a window at a time

- **The timer is the project's night, not a new one.** `std/runs-kept` 3 adds a third step after packing and
  deleting runs: `fill.expire`, asked with the night's `within`. The factory's own night (no project) has no tables
  and asks nothing. No row is added to *Being told, not looking*; the night's row says it trims too. Version 3 is
  raced against 2 on the same work (`runskeptraced.rs`), and 2 stays registered (`behaviours::WAS`).
- **`fill.expire`** (its work in `settings::expiring`; registered by `conducting` beside `runs.delete`, and like it
  asked only by the project's own night, since the conductor reads no records) reads the project's pipelines that
  say `[keep]`, on or paused.
  For each, the table it fills:
  1. **a table people write by hand is never trimmed.** Only a table written by what keeps it
     (`by_hand: false`, which every table a pipeline makes is, `crates/studio/src/byhand.rs:1-16`) is. One a person
     writes is passed over and named in what the step says. This is the narrower of the two options: the other, to
     trim it but keep the rows a person changed, would read each row's history, which a table with
     `history = false` (the three telemetry tables) does not keep. So no table a person writes is trimmed. And in a
     table kept by what keeps it, **a row a person mended by hand** (`?override=true`, which takes `columns` and
     says `mended` in that row's history) is kept: never sent for its age, since their change is theirs to take
     away;
  2. finds, reading the table by its rows' numbers, oldest first (`records_numbered`), at most a window of rows past `days` (1,000 rows or the bytes a
     window of `sources::load` holds, whichever is less);
  3. in **one write** of the journal that keeps the project's records: deletes them, keeps them whole in **one
     Trash entry** (the first row, the others in `with`, as a page's pages go), says `fill.expired` with the
     table, how many and the entry, and nothing per row (a window of telemetry is a thousand rows, and a
     `record.removed` each would be a thousand events a window);
  4. goes on to the next window until none is left or the night's `within` minutes are over: what is left goes the
     next night.
- **A restart mid-way** loses nothing and does nothing twice. Each window is its own write, whole or not at all. The
  step taken up after a stop (the runner's own taking up, `docs/working/restarts.md`) starts again from the
  beginning and finds only the rows still in the table and still past their age.
- **What the step says**: for each table, the rows sent to the Trash, the windows, the entries, and the tables passed
  over with why. The night's run says it with its own counts.

### 6.3 The Trash keep

- An entry of rows past their keep goes for good after its contract's `trash_days`, or after the factory's own keep
  (`trash.kept`, thirty days unless the owner says) where that is shorter; where the factory deletes at once, the
  rows go at once, with no entry. The entry keeps its days in what it keeps (`kept.days`), and the hourly emptying
  (`trash::Trash::empty`, a row of *Being told, not looking* already) reads them.
- **Few entries.** One entry a window, so a signal at the most it may write makes at most some 600 entries a day,
  and a day's keep holds about that many. The hourly emptying reads the Trash's rows, which stay few.
- **Seen and given back** as any row of the table is: by whoever may read the table, and given back by whoever may
  change it. Given back, a window is back whole, where it was, unless one of its ids is in the table again (then it
  is refused, saying which, as a record is now). **A row given back that is still past its keep goes again the next
  night**, unless the contract's `days` is raised first; the entry says so as it is given back.

### 6.4 The Telemetry switch

`GET` and `PUT /api/projects/{id}/telemetry`, beside the insights' switch (`resources`), and `mw help otlp` says it.

- **On** (`{ "on": true }`): each of the three pipelines set from its part as the factory has it now
  (`shaped::telemetry::TELEMETRY`, its id put where the part says `{project}`), or switched on again as it was where
  it is paused; and the project's **telemetry key** made where none is out.
- **Off** (`{ "on": false }`): the three pipelines paused, their tables and rows kept (they age out by their keep as
  any row does: a paused pipeline still trims, since its rows still take room), and the key withdrawn.
- **Who may press it**: a signed-in person, never an agent or a key, since it makes a key; who holds what setting a
  pipeline takes (`blueprints:run` and `records:write`) and the three scopes the key holds (a key holds no more than
  whoever makes it). Refused before anything is made, in a sentence saying which.

### 6.5 The telemetry key

- **Made once**, named `otel-<project>`, holding exactly the three scopes `received::way::scopes(project)` and
  nothing else (§2), made as whoever pressed the switch, as any key is (`people`, kept by its hash only,
  `docs/working/security.md`).
- **Shown once**: the answer to the `PUT` that made it carries its token as `key`, with the three lines to paste
  (§2). Nothing else keeps it: no file (unlike the measuring key, which `measure` reads on this machine), no event,
  no log. A `GET`, or a `PUT` that finds one out, says only that one is out and when it was made.
- **A new one** is had by rolling it as any key is (`mw key roll otel-<project>`), or by switching off and on.
- **Withdrawn** as the switch goes off: every key of its name that is out, whoever made it.

### 6.6 What it stores, and its cases

- **Stored**: the contract's `[keep]` (in the pipeline's row, as the contract is); Trash entries of `kind = record`
  with `with`, which exist already; and `kept.days` in them. No table step, and nothing changes how the journal
  commits.
- **Cases** (API suite): rows past their keep go to the Trash on the project's night in windows, a young row and a
  row written again stay; a table written by hand is passed over and said; a night stopped mid-way and taken up
  writes nothing twice; a window given back is back whole, and goes again the next night; the entry goes for good
  after its `trash_days`; the switch sets the three pipelines and answers the key once, a second `PUT` says one is
  out, off pauses them and withdraws the key, an agent and a person without the scopes are refused; and
  `std/runs-kept` 3 raced against 2.

### 6.7 Keys of a project's own for its services (O7, built 2026-12-07)

Card 1121. The owner: "one per project/configurable for more?". The project's one telemetry key (§6.5) stays the
usual, and nothing changes for a project that makes no other: a project may also make a key for each of its services.

- **What it holds.** The project's three `emit` scopes, each narrowed to the service:
  `emit:otel.spans.shop/checkout`, `emit:otel.metrics.shop/checkout`, `emit:otel.logs.shop/checkout`
  (`resources::servicekeys::service_scopes`). A topic has no `/`, so none of them lets the key say anything through
  `/api/emit`, and the OTLP route takes it only for its own service. The key is what says what it is: nothing is kept
  beside it, so no failed second write can leave a key unnarrowed, and one made by hand with `mw key --scope` holding
  the same three is the same key. It is named `otel-<project>/<service>` (a project's id has no `/`).
- **A service** is its `service.name` as the application says it, 1 to 100 letters, digits, `-`, `_` or `.` (what a
  scope may say, `kernel::principal::named`). An application named otherwise sends with the project's key.
- **Made** by a signed-in person who holds the project's three signals or that service's (a key holds no more than
  whoever makes it), while the project's telemetry is on, one a service at a time (a second is refused, saying to
  withdraw it or `mw key roll` it). **Shown once**, in the answer that made it, with the endpoint; the client adds
  `OTEL_SERVICE_NAME` to the exporter's lines.
- **Seen** in the switch's `GET` as `services`, to whoever may read the project: each one's service, name, id, when it
  was made and by whom, and when it last sent something kept (`used`). The project's key says `used` too.
- **Last used** is noted by the OTLP route in the write that says the request's events, in the kv of that journal
  (`otlp.used`, by the key's id): no table step, and no write of its own. A request that keeps nothing (every span
  left out on purpose) does not move it.
- **Refused as another service.** Every item a request keeps must say one of the key's services; where one says
  another, or none, the whole request is refused, 403, with a `Status` in the shape the per-minute limit's refusal is
  said in: "shop's spans may be sent as `checkout` with this key, and this request sends as `payments`. Send each
  service's with its own key, or a collector's with the project's (`mw help otlp`)". **Refused whole, not kept in part**:
  what a key may do is not partly so; a 403 is not retried and the exporter says it, where a partial success's count is
  easily missed; nothing of another service's is written; and a batch of several services is a collector's, which
  sends with the project's key. It is asked after decoding, since a service is said only by each resource: the
  request's received bytes are charged, and its written bytes given back. An item left out on purpose (a child span, a
  log below the level) is not asked, since nothing of it is kept.
- **Withdrawn alone**: `DELETE` names the service, and its key goes as any key does (its maker, or whoever manages the
  installation). Withdrawing the project's key (`mw key revoke`) leaves the service keys; switching telemetry off
  withdraws them all with it (§6.4), which O4 and O5 had not said, since there were none.
- **Routes**, beside the switch (`resources`, so not in the API guide, as the switch's are not):
  `POST /api/projects/{id}/telemetry/keys` with `{ "service": "checkout" }`, and
  `DELETE /api/projects/{id}/telemetry/keys/{service}`. `mw` reaches them as it reaches the switch, with `mw api`
  (`mw help otlp`); a command of their own would put `cli` over its size.
- **Cases** (API suite, `telemetried/services.rs`): kept as its service, refused as another, as several, and as none,
  refused through `/api/emit`, the project's key sending as any; withdrawn alone, the others going on, the project's
  key withdrawn leaving them; off withdrawing them all and none made while off; who may make one, and a name refused.
  The CLI suite makes, lists and withdraws one through `mw api`; `servicekeys.mjs` in the client.

## 7. Size

| Where | Adds | Now |
|---|---|---|
| `received` (O2): `Limits::most_bytes` and `Left::rejected`; topics and scopes; the split; the answers and `Status` in both encodings; the two buckets' arithmetic. All pure, with tables of cases | ~380 | 1,688 lines |
| `api` (O2): `routes/otlp.rs`, `say` split, the setting's two routes, `otlp.set`, `ASKED_ONLY` by family | ~240 | 13,173 lines |
| `manual` (O2): `mw help otlp` | ~40 | 6,345 lines |
| `typed` (O3): `[source] items`, `MOST_ITEMS` (named by O2) | ~60 | `contract.rs` 521 lines |
| `sources` (O3): `fill.items` | ~250 | 3,124 lines |
| `std/fill` 4 (O3) | ~80 | `fill.js` 297 lines |

## 8. Cards

| Card | Delivers | Shown by | Now / held |
|---|---|---|---|
| O1 | `received` | landed, `bad635837` | done |
| O2 | §1 to §4: routes, scope list, `mw help otlp`, the cap on what a request writes, events and who is told, the two buckets and their setting | the API suite and `received`'s tables of cases, listed below | **now** |
| O3 | §5: `[source] items`, `fill.items`, `std/fill` 4 raced against 3, the parts, and the runs point settled | API suite, a comparison, `cargo xtask rate` | held: §5's point |
| O4 | §6: `[keep]` and the night that trims, the Trash keep, the switch and the key | API suite, a comparison of `std/runs-kept` 3 against 2 | written 2026-12-07 |
| O5 | Client: the switch, the key shown once, the setting, the views (said in the parts, `[[views]]`) | `telemetrypanel.mjs` | built 2026-12-07 |
| O7 | §6.7: keys of a project's own for its services, beside its one key | API suite, CLI suite, `servicekeys.mjs` | built 2026-12-07 |
| O8 | §10: what is received redacted before anything of it is kept | `received`'s `redacted.rs`, the API suite's `redacted.rs`, the CLI suite's `unredacted.rs`, `redactionpanel.mjs` | built 2026-12-07 |
| O6 | §11: captured exports, kept redacted, downloaded and read again | `received`'s `captured.rs`, the API suite's `telemetried/captured.rs`, the CLI suite's `captured.rs`, `capturedpanel.mjs` | built 2026-12-07 |

O2's cases:
- each signal in each encoding;
- an empty request, which says no event;
- `partial_success` for an exponential histogram, a span with bad ids, and items past 4 MiB;
- 400, 401, 403, 404, 413, 415 and 503, each with a `Status` in the request's encoding;
- a 401 for an unknown project, never a 404;
- 429 with `Retry-After` on `ManualClock`, from each bucket. A small body with 1 KiB resource and scope texts and
  5,000 points is charged for what it writes, and the next request is refused;
- one request's events kept together, on a project with a journal of its own and on one without, under
  `cargo xtask ways`;
- told only to whoever holds `records:read` and `blueprints:read`;
- not handed to a page's stream, and handed to a follower of `otel.**`;
- one said through `/api/emit`, held the same and charged nothing;
- `otlp.set` said by a `PUT`;
- the `offline` gate.

## 9. Open questions

1. **Gzip** (`specification.md:92-95`). Choose one:
   - an inflate crate, which is a new dependency and the owner's to allow;
   - an inflater written here against a pinned RFC 1951, as the protobuf decoder was (decision 0009);
   - refusing, as O2 does. O2 is the same whichever is chosen.
2. **The owner's captured exports:** one of each signal in each encoding from an SDK, and one from the Collector.
   They are what checks the variables and the `Status` field (§1, §2) and what O3 measures.
3. **One key per project** (proposed), or one per `service.name`? Answered by O7 (§6.7): one per project stays the
   usual, and a project may make a key for each service beside it.
4. **Runs for O3:** (a), (b) or (c) of §5.

## 10. Redaction (O8), built

Card mythwright-1122, built 2026-12-07; decision 0021 (`proposed`). The owner: "is there a way we can mask secret
values? Or is there an industry standard for handling this type of thing?" OpenTelemetry's practice is to redact
before storage, an allowlist of keys over a blocklist, and a value grouped by hashed. What was agreed, and built:

1. Every value holding one of the project's own secrets (those its environments keep, `mw secret … --project`) is
   masked as `‹secret›`, wherever the secret's text appears inside it.
2. Known patterns, each on unless the project turns it off: bearer tokens (`‹bearer›`), `Authorization` and `Cookie`
   headers by their attribute's key (`http.request.header.authorization`, … ; `‹header›`), private key blocks
   (`‹private key›`), card numbers that pass Luhn's check (`‹card›`), emails (`‹email›`).
3. A project may keep only the attribute keys it names (the rest dropped), and keep the values of keys it groups by as
   a keyed hash, `hash:` and 16 hex digits of an HMAC-SHA-256 with a key of the project's.
4. An attribute's name goes through the same masking as its value (card 1542), wherever it is kept: in a row, in the
   run and event it came from, and among the names offered as a table's columns. Two names that come to one word are
   told apart by a number (`‹email› 2`), so no value is lost. The keys a project names are read as they were sent.
5. Each request says how many values and names were masked (by rule), dropped and hashed, never what.

**Where it sits, from the route to the rows.** `POST /api/otlp/{project}/v1/{signal}` checks the credential, the
project, the body's size, its type and encoding, reads the project's setting, admits it by the rate and inflates a gzip
body, all as O2 built it. Then, off the runtime's threads in one blocking task, it reads the rules (the setting's
`redaction`), every value the project's environments keep (`hosting::secrets::Secrets::values_of`) and, where it
hashes, the project's key (`Secrets::telemetry_key`), and decodes the body with `received::redact::Redacting`, a
`Sink` in front of the one that makes items: each resource, scope, span, metric, point and record is redacted as the
decoder hands it on, before an item is made of it. So every item, and every digest an item's id is made of, is of what
was redacted. The items are split into events (§3) with the counts in the first part's `redacted`, and one write of
the journal says the events and keeps the counts as the signal's last (`otlp.redacted`, `<project>/<signal>`). The
pipelines (O3) make rows of those events, and the runs that keep them keep what was redacted. Until then the body and
what is decoded are only in memory: a refusal's message names fields and never values, what is measured names the
project and the signal, and the daemon prints nothing of a request.

**How it is proved nowhere.** The API suite's `redacted.rs` plants a secret, a bearer token, a card number, an email,
a cookie and a private key, sends them as logs, a span and a metric point, reads the rows and events masked, stops
the node so that its databases are put away, and searches every file of the data folder (journals, runs, rows, the
search index) for each planted text. The CLI suite's `unredacted.rs` does the same with the daemon as a process, and
searches what it printed and what it said on its error stream too. `received`'s `redacted.rs` holds each rule to a
table of cases.

**What differs from the plan.**
- **The setting is kept as the telemetry's other setting is**, in the kv of the project's journal (`otlp.setting`),
  read by `GET /api/otlp/{project}` and set by `PUT` with `redaction` (each part named, whole), said as `otlp.set`.
  The card asked for rows mirrored as a TOML file "as the Telemetry row's other settings are"; they are not (O2's
  rates and level live in that kv, §4), so it went beside them. Its checks are Rust (`Rules::changed`).
- **What is said on an `otel.` topic through `/api/emit`** (§3, not reserved) has its texts masked by the same
  secrets and patterns, and the value of any key naming a header; it has no OTLP attributes to keep or hash.
- **A secret shorter than 6 bytes is not sought**: a word that short is found in ordinary text.
- **The keys a row is made of are always kept** by an allowlist (`service.name`, `service.instance.id`,
  `http.route`), their values masked as any other's.
- **A card number** is 13 to 19 digits starting 2 to 6, spaced or hyphened or not, in a text; an integer value is
  not read as one. A millisecond time (13 digits starting 1) is not one.
- **Rows from before names were masked** (card 1542) are left as they were. To find one, filter the telemetry table by its
  attributes column containing the secret's or the address's own text. Change a secret found so; removing the row is
  for whoever manages the factory to say.
- **The hash's key** is made the first time a project hashes, sealed beside the secrets (`@telemetry/<project>`),
  carried by no copy of the factory and taken away with the project: a copy hashes the same value to another text.
- **The counts are of what was read**, a span or record the server then leaves out (§3) included, since it is
  redacted before that choice.
- **O6** (card 1120, built, §11) keeps what was received through the same `Redacting`, so it is never raw of what
  this masks.

## 11. Captured exports (O6), built

Card mythwright-1120, built 2026-12-07. The owner: "i think I want captured exports". What a project's telemetry
received is kept as it came, for a window the project says, to download and replay into another tool, and to read again
into its tables after their contracts changed.

**What is kept: what was decoded and redacted, written again as the OTLP JSON request it came as.** Decision 0021 has
nothing kept unredacted, and O8's `Redacting` redacts what a decoder reads, a sink in front of the one that makes items.
What a decoder passes over it never sees: a log record's attributes, a span's events but its exception's message, its
links, a histogram's buckets. The bytes that came hold all of that, unredacted, so they are never kept. `received::
redacted_captured` puts a sink of its own (`captured::Capturing`) behind the redaction and in front of the item
builder: it writes down each resource, scope, span, metric, point and record as it is handed on, as OTLP's JSON
encoding has it (ids in hex, 64-bit integers as strings, a double that is not finite as its name), whichever encoding
the request came in. So a capture holds everything a row is made of, every span read (a child span and a record below
the level among them), and nothing a project's rules mask; and read again by either decoder it makes the same items
and leaves out the same (`received`'s `captured.rs` holds each signal to that in both encodings). Re-encoding was
chosen over keeping the redacted items: items are what rows are made of, not a request another tool reads.

**Where.** `received::archived`: a folder of the data folder's archive, `archive/otlp/<project>/`, beside the runs'
archive, a file a day (of UTC) and signal, `<day>.<signal>.jsonl.gz`. Each request is one gzip member holding one line
of JSON, its time the member's own (`MTIME`, to the second), so `zcat` of a file is the requests in the order they came,
a line each. A member is appended whole, one write, after the request's events are kept, under one lock with every
trim and removal; one cut short by a stop is its file's last, and reading stops there. The file is the owner's alone
(0600, its folder 0700).

**The setting** is O2's (`otlp.setting`), its pure part moved from `api` to `received::setting` so that the route, the
captured routes and the night read it one way: `capture`, `{ on, days, bytes_per_day }`, off, 7 days (1 to 30) and
64 MiB a day (at least 1 KiB) unless said, set by `PUT /api/otlp/{project}` and said as `otlp.set`. **Bytes a day** are
counted as kept, compressed, over the project's three signals' files of the day; a request past them is received as
ever and not captured (measured as `otlp.captured` with `how = full`). `GET /api/otlp/{project}` says `captured`:
`bytes`, `files`, `from`, `today` and `full`, beside the setting.

**Read** by whoever holds `records:read` and opens the project: `GET /api/projects/{id}/telemetry/captured?signal=&
from=&to=`, one signal's window (milliseconds, to the second; all that is kept where neither is said) streamed as it is
read, `application/x-ndjson`, a request a line: the file a tool that replays OTLP's JSON reads, or posted again a line at
a time. A page has its browser save it, so it is a shown address (`served::carried::shown`). `mw api GET` prints such an
answer as it came, never read as one value. Nothing of a capture is said in an event or a channel.

**Read again** by whoever holds `records:write` and opens the project: `POST …/telemetry/captured/again` with
`{ from?, to? }`, answered 202 at once and done in the background, one at a time a project. Each request of the window,
of each signal, is made into items by the setting as it is now (its level; its redaction but its hashing, since a value
kept hashed would be hashed again into another), split as O2 splits, and said on its signal's topic with `again: true`,
its events one write, for the pipelines to make rows of by their contracts as they are now, a round each; an item's row
is found by its key, so written again and never twice. It is not charged to the signal's buckets: a person asks for
it, and what it says is bounded by the window. `otlp.captured.read` says when it ends: requests, events, items, the
requests that could not be read, and why it stopped where it did.

**Trimmed** on the project's night: `fill.expire`, its night's last step, first deletes the day files whose every
request is older than `days` (a request is kept `days` days at least and a day more at most), the capture on or off,
and says `otlp.captured.trimmed` with how many and their bytes; its output says `captured`. **Removed** with the project
deleted for good (`trash::project_gone`), kept while it is in the Trash. A copy of the factory takes only the runs'
archive, so it does not carry them.

**The client**: Captured exports in the Spans, Metrics and Logs rows' details (`views/telemetrycaptured.tsx`), below
Redaction: the switch, said first that what is kept carries what an application sent and to keep it short, the days and
MiB a day, what is kept and since when, From and To days, a Download link for each signal, and Read again, which says
what it read once the daemon says it is done.

**What differs from the card.**
- **Not packed by the night.** A capture is compressed as it is written, and kept days, not a year, so the night only
  deletes it; nothing moves it into the runs' parts.
- **Deleted, not through the Trash.** A capture is a copy of what its rows were made of, deleted at the end of a window
  the project chose, as the journal deletes its events after 14 days (`housekept`); through the Trash it would be kept
  longer than the window said.
- **A day's file, not a window to the millisecond**: trimming is by whole days, and a window read is to the second.
- **Its own setting's door**: the switch and its numbers are `PUT /api/otlp/{project}` (`mw api`), as O2's rates are,
  and download and read again are beside the telemetry switch; `cli` has no room for a command.

## Rounds answered

Round 4 (`0c107360d`) was 5 of 10. Earlier rounds' answers stand (round 3's in O1 as it landed; round 1's and 2's
in round 2, `af17afffb`).

| Round 4 point | Seats | Where it went |
|---|---|---|
| The rate is charged in body bytes, and O1 writes up to a hundred times more; §4's 15 GiB is wrong | opus-1, opus-2, opus-3, fable-1, fable-2 | §4: a second bucket charged in written bytes, going into debt by one request; the bound worked out again in written bytes |
| One request's write has no size limit (up to some 120 MiB) | opus-1, opus-3, fable-1, fable-2 | §3: 4 MiB a request, held in O1 by `Limits::most_bytes`; past it is `over` |
| Rejected items (`bad_ids`, `unsupported`) answered as accepted | opus-1 | §1: `Left::rejected` in `rejected_<signal>` with an `error_message` |
| Every page is handed every telemetry event | fable-1, fable-2 | §3: `ASKED_ONLY` by family, with `otel` in it |
| Per key, not per project | opus-2 | §4: per project and signal |
| The rate charges for what is dropped on purpose | fable-1, fable-2 | §4: received bytes are a bucket of their own, eight times larger |
| The newest 50,000 events stay whatever their age | fable-1, sonnet-3 | §4: the floor, at 64 KiB an event |
| One write only on the project's own journal; a case for each kind of project | sonnet-1, sonnet-2, sonnet-3, sonnet-5, opus-2, opus-3, fable-2 | §3 |
| Events may be larger than their body; say the bound is of body bytes | sonnet-4 | §4: the bound is now of written bytes |
| A full request empties the bucket for 16 minutes: say so | sonnet-4 | §4: in the 429 and `mw help otlp` |
| A case that `/api/emit` is not taken for OTLP | sonnet-4 | §3 |
| The route measures each event itself | sonnet-2 | §3 |
| 401 and 403 as a `Status`; the body read by the route | sonnet-3, fable-1 | §1: `Sayer` taken as a `Result`; the route reads the body |
| Who is told needs both scopes | fable-1, fable-2 | §3 |
| 5xx as a `Status` | fable-2 | §1: 503 |
| The setting says no event and stays in the factory's kv | fable-1, fable-2 | §4: in the project's journal, with `otlp.set` |
| Credential before the 404; "every 4xx the route answers"; the 415's encoding; a request with no items | fable-1 | §1, §3 |

## Decisions ledger

- 0009 (`proposed`) is O1's: OTLP over HTTP, decoded here from a pinned release, with no gRPC and no protobuf library
  (`docs/decisions/0009-otlp-decoded-here-from-a-pinned-release.md`).
- O2 adds no decision. It is a way in as `outside.rs` already has them (`outside.rs:1-31`).
- O3 adds "What comes from outside enters as events, and rows come by pipelines only", with §5's choice on runs
  among its consequences.
- O8 adds 0021 (`proposed`): what telemetry receives is redacted before it is kept.
