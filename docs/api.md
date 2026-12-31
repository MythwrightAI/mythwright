<!-- public -->

# The HTTP API

Everything the client and the command line do, they do through the
daemon's HTTP API, and so can any other program: a service of your own,
a script, or somebody else's central service that the factory is one
part of. It can read boards, add and move cards, change records, post in
channels, start blueprints, start work and follow what happens, each
held to what its key allows. And a service outside can tell the factory
that something happened there, with a key or with a signature it already
makes.

This guide says how a request carries a key, what an error looks like,
how events are followed and said from outside, and how a table is read a
window at a time; then it goes through one service's work from beginning
to end, and the requests used most, with what came back. [Every route, by
area](api/routes.md) is the second half: each route there is, with the
scope it takes and what it does. A test holds the two to the routes the
daemon serves: each of them is written down, and no other. The daemon
answers the same as data, `GET /api/routes`, with the worked examples here
beside each route they send to; the client's **API** page (Factory, in
Resources) lists them and tries one from the page, and `mw api <METHOD>
<path> [--body JSON|-]` sends one as the terminal is signed in.

The requests and answers here were sent with `curl` to a factory running
from the repository at `http://127.0.0.1:7795`, written `$URL`, and are
as they came back; only the device's name and the data folder's place
have been written in place of the machine's own.

## Where it answers

The daemon answers at the address `mw up` printed: `http://127.0.0.1:7700`
unless it was started with `--listen` (or a profile, which has its own).
Every route of the API is under `/api`; the few that are pages a browser
opens are beside it.

- It listens on this machine only unless told otherwise, and answers a
  request only when it is addressed to an IP address, to `localhost`, or
  to a name it was told is its own (`mw help names`,
  `POST /api/system/names`). A service on another machine reaches it at an
  address given with `--listen`, through whatever you put in front of it.
- It does not encrypt. On an address other machines can reach, put
  something that does (a reverse proxy, a tunnel) in front of it.
- A request that changes something and says, by `Origin` or
  `Sec-Fetch-Site`, that it came from a page of another site is refused.
  A service sends neither.
- While the daemon starts again and takes up what it was doing, what reads
  is answered at once and what changes anything waits until it is done.
- A complete, valid request that changes something, received by a running
  daemon, goes on through its usual handling when its caller closes the
  connection cleanly before the answer. What it did is read back as events,
  runs or rows; an apply sent again under the same key finds it there.
- That is all that is promised. A write that succeeded on the caller's side
  does not prove the daemon received it. A reset connection, a body cut
  short, a refused request, a daemon that fails or stops, and an unkeyed
  request sent twice are each their own case, and none is covered by it.
- A request held while the daemon takes up is answered as failed, and does
  nothing, when the start fails.

Bodies are JSON, sent with `Content-Type: application/json`, except where
a route takes a file's bytes (`PUT /api/projects/{id}/raw`, an attachment),
and every answer is JSON. A time is milliseconds since 1970 (UTC). An id is
text, and is handed back as it came.

## A key

A service signs in with a key: a token it sends with every request, which
holds what it was made with and nothing more.

```sh
mw key shop-service --scope board
```

```
key_<the token>
This is shown once. Keep it somewhere safe.
It holds: board
```

The token is printed once and only its hash is kept. Treat it as a
password: never in a repository, a channel or a log. With no `--scope` a
key holds everything its maker holds, `admin` included for the factory's
owner; name the scopes a service needs and it holds those only. Nobody
makes a key that holds what they do not hold themselves, and a key made
with a key holds no more than that key.

In the client, the factory's owner and whoever holds `admin` find
**System → Credentials**, which lists every key with what it holds;
**Make a key for scripts** there makes one that holds what they hold.

```sh
mw keys                       # the keys there are, with their ids
mw key roll <id>              # a new token for the same key; the old one is refused from then
mw key revoke <id>            # withdraws it, and every key made with it
mw key revoke <id> --leave    # the same, leaving what it applied running
```

Withdrawing a key stops what it applied, ends every stream it opened, and
withdraws every key made with it. Rolling it keeps its id
and what it holds, so what it applied goes on. A key may roll itself
(`POST /api/credentials/{id}/roll`), which is how a service changes its
own token without anybody's help. `mw help key` says the rest.

### Carrying it

Every request carries the token as a bearer token:

```
Authorization: Bearer key_<the token>
```

That is the one way for a service. The client's browser signs in with a
cookie that counts only beside a key its page keeps (`x-page-key`); none
of that is for a program. A request with no credential, or one that is
withdrawn, is answered `401`.

What a key does is said as the key: an event it causes names it in its
`source.actor` as `key:<id>` (its id, never its name, which its maker
chose), and so does a card it adds or moves (`by`). A blueprint that acts
for whoever moved a card checks what that key holds, not what its maker
holds.

### Scopes

A scope is an area, or one thing that may be done in an area
(`board:read`). Holding an area holds each of its parts: `board` holds
`board:read` and `board:write`. `GET /api/meta` lists every scope there is,
with what it allows, as the program says it.

| Scope | What it allows |
|---|---|
| `projects:read`, `projects:write` | list projects and read their files; make projects and change their files |
| `files:write` | write, make, move and remove a project's files and folders, and nothing else of it: not its settings files, its own blueprints, nor the application project's files; `projects:write` holds it |
| `board:read`, `board:write` | read cards; add, change and move them |
| `records:read`, `records:write` | read the records of the tables blueprints declared; add, change and remove them, other than cards |
| `records:arrange` | reorder pages and move a page under another, changing what none says |
| `columns` | add a column to a table for everybody, change it and take it away |
| `channels:read`, `channels:write` | read channels and messages; make channels and post in them |
| `inbox:read`, `inbox:write` | read one's own inbox; mark it read, put lines away |
| `blueprints:read`, `blueprints:run` | read blueprints, instances and runs; load blueprints, start and stop them |
| `agents:read`, `agents:write` | see agents; add, change and talk to them |
| `fleet:read`, `fleet:write` | see devices, services and measurements; change them |
| `search` | search |
| `react` | add and take back one's own reactions on messages and comments one may read |
| `emit`, `emit:<topic>` | say an event of a topic of your own from outside; one topic's |
| `secrets:use` | have the factory use a secret it keeps, without being shown it |
| `environments:secrets` | set the secrets of a project's environments, never shown one |
| `shell` | run commands on a device |
| `http:send` | send a request to an address outside the factory, from the daemon |
| `extensions`, `extensions:<package>` | run the programs of installed packages; one package's |
| `private`, `private:<word>` | read and change what a table keeps private; what is kept under one word |
| `themes`, `arranged`, `clock` | a person's own looks, side panel and clock (each `:read` and `:write`) |
| `admin` | manage accounts, keys, devices and the factory's settings |
| `elevated:read`, `elevated:grant`, `elevated:erase` | held only while a person is elevated: read a kept channel one is not in; hand power on; do what cannot be put back |

`admin` holds nothing else: a key that is to manage and also read cards
holds both. A table may ask more than its area: one that keeps its rows
private asks `private` (or its word) as well, and a field may say what
setting it takes. A refusal names each scope it took.

## Errors

Every error is answered with a status and one shape:

```json
{"error": {"kind": "denied", "message": "shop-service is not allowed to do this (needs `projects:read`)"}}
```

| Status | `kind` | When |
|---|---|---|
| 400 | `invalid` | what was sent is not what the route takes |
| 401 | `unauthenticated` | no credential, one that is withdrawn, or a signature that does not match |
| 403 | `denied` | the credential does not hold what this takes |
| 403 | `inbox_closed` | the inbox owner asks directly and has lost access to the subject |
| 404 | `not_found` | the item is missing or hidden. A key with `inbox:read` gets `not_found` for a line it cannot read |
| 404 | `no_such_route` | the daemon has no such route |
| 409 | `conflict` | it clashes with what is there now |
| 413 | (a line of text) | more was sent than the route takes |
| 503 | `unavailable` | it cannot be done now |
| 500 | `internal` | a fault of the daemon's |

When you read a line about a table you follow or ask for its changes,
the new permissions apply as soon as you hear `collection.ensured` or
`collection.forgotten`. If you lost access, `inbox_closed` says
“What this line is about is no longer open to you.”

A missing line, somebody else's line and a hidden channel message all
answer `not_found`. A line you could never read gives nothing away.

The message is a sentence for a person, and says what to do next where
there is something to do. Show it as it is; go by `kind` and the status,
never by the words, which change. A thing kept from the credential
(a private table, a channel kept to its members) answers as one that is
not there, so a `404` does not say that it does not exist.

```
$ curl -s -i $URL/api/projects
HTTP/1.1 401 Unauthorized
content-type: application/json

{"error":{"kind":"unauthenticated","message":"sign in first"}}

$ curl -s -H "Authorization: Bearer $KEY" $URL/api/board/nowhere
{"error":{"kind":"not_found","message":"`nowhere` has no board yet: apply `std/board` to it, the board that ships (`mw apply std/board --project nowhere`)"}}

$ curl -s -H "Authorization: Bearer $KEY" $URL/api/boards/shop
{"error":{"kind":"no_such_route","message":"this daemon has no `GET /api/boards/shop`; if what is asking is newer than the daemon, restart the daemon to bring it up to date"}}

$ curl -s -X POST -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' -d {} $URL/api/board/shop/items
{"error":{"kind":"invalid","message":"`title` is needed"}}
```

## Following events

Everything that happens in the factory is an event, and the client learns
of every change by following them: it reads a thing once, then follows
the events about it, and never asks again to see whether anything
changed. A service does the same.

`GET /api/events` is a stream of server-sent events (`text/event-stream`),
which stays open. It takes:

- `topics`: the topics to be sent, separated by commas; all of them where
  it is not given. A pattern's `*` stands for one word between dots and
  `**` for any number of them, none included: `board.**,run.*`.
- `since`: where to go on from: a cursor, handed back exactly as it came.
  Without it, only what happens from now on is sent. A `Last-Event-ID`
  header, which a browser's `EventSource` sends again by itself when it
  reconnects, says the same and goes before `since`.

Each event is one frame, its `data` the event as JSON, and its `id` the
cursor just after it:

```
data: {"seq":1332,"ts":1795787823698,"topic":"board.item.moved","source":{"device":"laptop","actor":"key:cred_1m8empx8q3wak6tp"},"data":{"by":"key:cred_1m8empx8q3wak6tp","from":"backlog","id":"shop-1","project":"shop","title":"Write a README for the shop","to":"ready"}}
id: at-0~factory~13~project:shop~1332
```

- A stream begun from now first sends a frame with only an `id`: the
  cursor of now.
- An event that is not kept (a log line as a step prints it) has `seq`
  `0` and no `id`; it is not sent again to a stream that resumes.
- A stream that resumes, or that fell behind, may say `event: behind`
  with the topics of passing events it may have missed (`run.started`,
  `step.finished` and the like). Read again whatever is shown of those.
  With `"all": true`, events after the place were taken out of the
  journal: read again everything that is shown. With `"at_start": true`,
  it is said before anything else, of what came before the stream began:
  whoever read everything again as the stream came back need not read it
  again for it.
- A comment, `: still here`, is sent every twenty seconds, so that what
  is in between does not close a quiet stream.
- The stream ends when the key that opened it is withdrawn.

To follow without missing anything, keep the `id` of the last frame
taken, and when the stream ends, open it again with `since` set to that.
The cursor is the daemon's: a factory may keep a journal of events for
each project, and the cursor holds a place in each. Never make one from an event's
`seq`, or count with `seq`: numbers are unique and grow within a journal,
and nothing more. (`since` takes a bare number from earlier versions, and
then says `behind`.)

### An event

```json
{
  "seq": 1373,
  "ts": 1795787823722,
  "topic": "board.item.moved",
  "source": {"device": "laptop", "instance": "in_1m8emq6k53wak6tw", "run": "run_1m8emq6k63wak6tx", "step": "claim", "actor": "user:acct_1m8empvy93wak6rv"},
  "data": {"by": "user:acct_1m8empvy93wak6rv", "from": "ready", "id": "shop-1", "project": "shop", "through": "std/lane-round", "title": "Write a README for the shop", "to": "doing"}
}
```

- `topic`: what happened, in words separated by dots.
- `ts`: when.
- `source`: where it came from, each part left out where it says nothing:
  the device, the instance, run and step of a blueprint that caused it,
  and `actor`, who: `user:<account>`, `key:<id>`, `agent:<name>`,
  `caller:<name>`, `device:<name>`, or `system`. It is set by the daemon,
  never by what was sent.
- `data`: what the topic carries.

What every topic carries, and who may hear it, is said by the program
itself: `GET /api/actions` lists each in `events`, with its fields and
`hears`, the scope that hearing it takes; `mw docs export <folder>` writes
the same as pages.

### Who hears what

A stream sends only what its credential may be told: an event about a
card takes `board:read`, about a record `records:read`, about a channel
`channels:read`, and so on, as `hears` says. Beyond the topic:

- An event about a private table's record takes what that table asks.
- An event of a channel is sent to whoever may open the channel: its
  project's or its workspace's members, or its own where it is kept to them.
- An event that says no project, channel or workspace is sent to everybody
  who may hear its topic only where it is the factory's own, such as
  `system.started`. Any other, one of your own among them, is sent only to
  whoever opens every project: say `project` in what it carries.
- An event about a run takes what the event that started the run took.
- One the program does not say who hears is sent to `admin` only.

Asking for a topic the key may not hear is not refused: those events are
not sent.

### Events kept

`GET /api/events/recent` reads the events kept, newest first, filtered as
the stream is: `topics`, `instance`, `run`, `after` (a cursor), `limit`
(100 unless said, at most 1,000). Its `cursor` is where to follow the
stream from next, so that nothing between the reading and the following
is missed:

```
$ curl -s -H "Authorization: Bearer $KEY" "$URL/api/events/recent?topics=board.**&limit=1"
{"cursor":"at-0~factory~13~project:shop~1329","events":[],"last_seq":1329,"more":false,"most":1}
```

## Saying events from outside

A blueprint can hear a topic of your own (`hears: [{ on: "shop.paid",
outside: true }]`), and a service outside says it in one of three ways. The
event's `data` is the JSON object sent, at most 256 KiB; an empty body is
`{}`. The system's own topics (`board.*`, `run.*` and the rest) are
never said from outside.

Say the project it is of in the data, as `project`. An event that names no
project is told only to whoever opens every project, and heard only by the
blueprints they applied; the answer then says so, as `unplaced`.

**With a key** that holds `emit:<topic>` (or `emit`, for every topic):
`POST /api/emit/{topic}`.

```
$ mw key payments --scope emit:shop.paid
$ curl -s -X POST -H "Authorization: Bearer $PAYMENTS" -d '{"project": "shop", "order": "o-18"}' $URL/api/emit/shop.paid
{"seq":25,"topic":"shop.paid"}

$ curl -s -X POST -H "Authorization: Bearer $PAYMENTS" -d '{"project": "shop", "order": "o-20"}' $URL/api/emit/board.item.created
{"error":{"kind":"invalid","message":"`board.item.created` is in a namespace only the system may publish under; say a topic of your own"}}
```

**With a key in the address**, for a service that can be given only an
address: `POST /in/{key}/{topic}`. Addresses end up in logs, so a key is
taken there only if saying events is all it holds.

```
$ curl -s -X POST -d '{"project": "shop", "order": "o-19"}' "$URL/in/$PAYMENTS/shop.paid"
{"seq":27,"topic":"shop.paid"}
```

**With a signature**, for a service that signs what it sends (a payment
provider, a repository's host) with a secret you share: a caller. It is
described once, by the factory's owner, with the topic its calls are said
as, the secret's name, and where the signature is; then the service sends
to `POST /in/{caller}`, with no key at all. The signature is HMAC-SHA256,
checked over the bytes as they arrived before anything is read; a call
that says when it was signed is refused once it is older than `within` (a
day at most), and one sent again within that time is answered as it was the
first time, and not said again, the daemon started again between them or
not. The event's actor is `caller:<name>`. Each caller has a secret of its
own: one checked with another caller's is refused.

```
$ mw secret set pay-signing < signing.txt
$ mw caller set payments --topic shop.paid --secret pay-signing --header X-Signature --prefix sha256= --project shop
payments is let in at http://127.0.0.1:7795/in/payments

$ SIGNED='{"order": "o-21"}'
$ SIG=$(printf '%s' "$SIGNED" | openssl dgst -sha256 -hmac "$(cat signing.txt)" -r | cut -d' ' -f1)
$ curl -s -X POST -H "X-Signature: sha256=$SIG" -d "$SIGNED" $URL/in/payments
{"seq":29,"topic":"shop.paid"}

$ curl -s -X POST -H "X-Signature: sha256=$SIG" -d '{"order": "o-22"}' $URL/in/payments
{"error":{"kind":"unauthenticated","message":"caller `payments`: the signature does not match what was sent: it was signed with another secret, or what arrived is not what was signed"}}
```

`PUT /api/callers/{name}` takes the same description as JSON: `topic`,
`secret`, `header`, `prefix`, `encoding` (`hex` or `base64`), `key` (how
the secret is written: `text`, `hex` or `base64`), `signed` (what was
signed: `{body}`, with `{time}` and `{header:<name>}` where the service
signs those too), `time_header`, `time_prefix` and `within` (`5m` unless
said). `mw help caller` has the ways the common services sign.

It takes `project` too: the project whose members hear what the caller
sends. The event carries it as `project`, whatever the service writes. A
`project` of the service's own is kept under `sent`: `event.data.sent.project`.

- A body with `project` and nothing else changes that alone; `null` gives the
  caller to no project.
- A body that describes the caller again with no word of `project` leaves the
  one it has.
- Where no project's members hear a caller, the answer and `GET /api/callers`
  have a sentence that says so, as `unplaced`. It is of no project, or its
  project is in the Trash or deleted. The call is taken all the same.

## Signing in from an issuer

An issuer is a service outside, such as an organisation's sign-in, that says
who somebody is. The factory's owner names it by its Ed25519 public key
(`mw issuer add`). It signs a short statement, and whoever brings that
statement is signed in. The factory never asks the issuer anything:
decision 0038 says why.

A statement is one line of four parts joined by full stops:

```
st1.<key>.<payload>.<signature>
```

- `st1` is the version, and says the signature is Ed25519. No field names
  an algorithm, so none can be swapped for a weaker one.
- `<key>` is the issuer's 32-byte public key, in base64url without padding.
- `<payload>` is a JSON object in UTF-8, in base64url without padding.
- `<signature>` is the 64-byte Ed25519 signature of the ASCII text before
  the last full stop, `st1.<key>.<payload>`, in base64url without padding.

The signature is over the bytes as sent, so nothing has to write JSON the
same way twice. The key is in the statement so a refusal can say whether
the key is unknown or the signature wrong. A statement is at most 4096
bytes.

The payload has these fields and no others; any other is refused:

| Field | What it is |
|---|---|
| `aud` | The factory it is for: its id for issuers, which `mw issuer list` and `GET /api/issuers` say. |
| `sub` | Whom the issuer means, as it always calls them: a stable id, never an address. |
| `name` | What they are called. |
| `email` | Their address, where the issuer gives one. Optional. |
| `iat` | When it was made, in whole seconds since the epoch. |
| `exp` | When it stops being good, likewise. At most 600 seconds after `iat`. |
| `nonce` | 16 to 128 letters, digits, `-` and `_`, new for each statement. |

`POST /api/signin/issued` takes `{"statement": "st1...."}` and no
credential. It answers as signing in does: a `token`, or with `"page":
true` a cookie for a browser. The checks are made in this order:

1. It reads as a statement.
2. An issuer named here holds the key it names.
3. The signature is that key's.
4. `aud` is this factory's id, so a statement for another factory, or for
   a copy of this one, is refused.
5. `exp` has not passed, `iat` is at most a minute ahead of this clock,
   and it lives ten minutes at most.
6. The issuer may vouch for its `email` (`any`, a domain as `@example.com`,
   or listed addresses), and its `sub` was not cut off.
7. Its `nonce` was not used before: each statement signs in once.

The account is the issuer's `sub`, found by the issuer and the subject and
never by the address. Where another account here already has the address,
the sign-in is refused and that account is left as it was.

```
$ mw issuer keypair --out acme.key
11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo
$ mw issuer add acme --key 11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo --vouch @example.com
acme is named, and vouches for @example.com
$ ST=$(mw issuer sign --from acme.key --for 0f1e-2d3c-4b5a-6978-8796 --subject user_01 --name Ada --email ada@example.com)
$ curl -s -X POST -d "{\"statement\": \"$ST\"}" $URL/api/signin/issued
{"token":"ses_…","account":{"id":"acct_…","email":"ada@example.com","name":"Ada",…}}

$ curl -s -X POST -d "{\"statement\": \"$ST\"}" $URL/api/signin/issued
{"error":{"kind":"unauthenticated","message":"that statement was used already: each signs somebody in once, so ask the issuer for another"}}
```

A browser is sent by the issuer's site to the client's address with the
statement after `#issued=`, as `http://127.0.0.1:7700/#issued=st1....`. A
browser never sends what follows `#`, so no log keeps it. The page takes
it off the address before anything else reads it, and brings it here.

**A statement to check an issuer against.** The key is the one of RFC
8032's first test of Ed25519: its seed is
`9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60`, its
public key `d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a`.
Signed with it, this payload:

```
{"aud":"0f1e-2d3c-4b5a-6978-8796","sub":"user_01","name":"Ada","email":"ada@example.com","iat":1767225600,"exp":1767225900,"nonce":"n0nce-for-the-vector"}
```

comes to this statement, letter for letter:

```
st1.11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo.eyJhdWQiOiIwZjFlLTJkM2MtNGI1YS02OTc4LTg3OTYiLCJzdWIiOiJ1c2VyXzAxIiwibmFtZSI6IkFkYSIsImVtYWlsIjoiYWRhQGV4YW1wbGUuY29tIiwiaWF0IjoxNzY3MjI1NjAwLCJleHAiOjE3NjcyMjU5MDAsIm5vbmNlIjoibjBuY2UtZm9yLXRoZS12ZWN0b3IifQ.STT2uyB94kDvdEZWnOlD-OmYQtBU9VNtwwXZs5Y_Q2xBEr_yvsQvtMpa97ira02wWtIvvOlt4xvMaxyDtdXCAw
```

OpenSSL makes the same signature: `openssl pkeyutl -sign -rawin` with that
key over the text before the last full stop. The people suite's
`issuers.rs` holds the program to it.

**Taking access away.** Removing an issuer, taking a key from it,
narrowing whom it may vouch for, or cutting one account off
(`mw issuer cut`) ends every session of the accounts it reaches. It also
withdraws every key they made, and stops what those keys applied. Such
an account has no password, so nothing else lets it in. A statement
already made still works until it expires, which is why one lives
minutes.

## Reading a table a window at a time

The board and every table a blueprint declares are read a window of rows
at a time, as the client reads them, by
`GET /api/collections/{project}/{name}/rows`:

- `limit`: how many rows, 100 unless said, at most 200.
- `fields`: the fields to be sent, separated by commas; all of them
  where it is not given.
- `view` (a view saved on the table), `sort` and `down`, `find` (words to
  find), `band` (one band of a view grouped by a column).
- Where the window is: `after` or `before` (a place an earlier answer
  handed out), `at` (a rank), or `around` (a row's id).
- `ids`: the rows with these ids, wherever they are, in place of a window.

The answer has `rows`, and `after` and `before`: the places to ask from
for the next window and the one before, `null` at an end. `at` is the
cursor of the events at the moment of reading: follow the stream from it
and nothing that changed the rows since is missed.

```
$ curl -s -H "Authorization: Bearer $KEY" "$URL/api/collections/shop/board/rows?limit=2&fields=title,status"
{"after":"5b2263323165613863393863666439326461222c302c6e756c6c2c325d","at":"at-0~factory~30~project:shop~1486","before":null,"looked":2,"rows":[{"commented":0,"created":1795787823686,"created_by":"user:acct_1m8empvy93wak6rv","data":{"status":"review","title":"Write a README for the shop"},"id":"shop-1","number":1,"position":1.0,"updated":1795787823816},{"commented":0,"created":1795787871691,"created_by":"user:acct_1m8empvy93wak6rv","data":{"status":"backlog","title":"Pack order o-18"},"id":"shop-2","number":2,"position":1.0,"updated":1795787871691}],"short":false}

$ curl -s -H "Authorization: Bearer $KEY" "$URL/api/collections/shop/board/rows?limit=2&fields=title,status&after=5b2263323165613863393863666439326461222c302c6e756c6c2c325d"
{"after":"5b2263323165613863393863666439326461222c302c6e756c6c2c345d","at":"at-0~factory~30~project:shop~1486","before":"5b2263323165613863393863666439326461222c302c6e756c6c2c335d","looked":2,"rows":[{"commented":0,"created":1795787871699,"created_by":"user:acct_1m8empvy93wak6rv","data":{"status":"backlog","title":"Pack order o-19"},"id":"shop-3","number":3,"position":2.0,"updated":1795787871699},{"commented":0,"created":1795787871723,"created_by":"user:acct_1m8empvy93wak6rv","data":{"status":"backlog","title":"Pack order o-21"},"id":"shop-4","number":4,"position":3.0,"updated":1795787871723}],"short":false}
```

`GET /api/collections/{project}/{name}/rows/counted` counts what a view
holds, by band, with `figures` (`points:sum`). A place handed out is the
daemon's, as a cursor is: hand it back as it came.
From a terminal, `mw table rows` reads the same windows and `mw table
counted` the same counts (`mw help table`).

## From beginning to end: a card worked

A service with a key that holds `board` adds a card to the board of a
project, moves it to `ready`, and follows the stream until the fleet has
worked it and put it in `review` for a person. The project was made with
`mw project create shop`, which gives it a board and a fleet, and its
worker ran on an agent package. On the built-in assistant, which cannot do
the work on a card, the worker says so in the project's channel and the
card stays in `doing`.

```sh
mw key shop-service --scope board
export URL=http://127.0.0.1:7700 KEY=key_<the token>   # where yours answers, and its token
```

First, where the stream is to be followed from, so that nothing the
service causes is missed:

```
$ curl -s -H "Authorization: Bearer $KEY" "$URL/api/events/recent?topics=board.**&limit=1"
{"cursor":"at-0~factory~13~project:shop~1329","events":[],"last_seq":1329,"more":false,"most":1}
```

Follow the board's events from there, then add the card and move it:

```
$ curl -sN -H "Authorization: Bearer $KEY" "$URL/api/events?since=at-0~factory~13~project:shop~1329&topics=board.**" > stream.txt &

$ curl -s -X POST -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' -d '{"title": "Write a README for the shop", "body": "What it sells, and how to run it."}' $URL/api/board/shop/items
{"assignee":null,"body":"What it sells, and how to run it.","created":1795787823686,"created_by":"user:acct_1m8empvy93wak6rv","due":null,"given":0,"id":"shop-1","labels":[],"moved":[],"number":1,"position":1.0,"pressed":[],"project":"shop","sent":"","status":"backlog","title":"Write a README for the shop","updated":1795787823686}

$ curl -s -X PATCH -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' -d '{"status": "ready"}' $URL/api/board/items/shop-1
{"assignee":null,"body":"What it sells, and how to run it.","created":1795787823686,"created_by":"user:acct_1m8empvy93wak6rv","due":null,"given":0,"id":"shop-1","labels":[],"moved":["backlog","key","","1"],"number":1,"position":1.0,"pressed":[],"project":"shop","sent":"","status":"ready","title":"Write a README for the shop","updated":1795787823698}
```

What the stream said, until `"to":"review"`: the card added and moved by
the key, taken by the fleet's worker (moved to `doing` by the blueprint
`std/lane-round`, for whoever started the fleet), and, its work done, put
in `review`:

```
$ cat stream.txt
data: {"seq":1330,"ts":1795787823686,"topic":"board.item.created","source":{"device":"laptop","actor":"key:cred_1m8empx8q3wak6tp"},"data":{"by":"key:cred_1m8empx8q3wak6tp","id":"shop-1","project":"shop","status":"backlog","title":"Write a README for the shop"}}
id: at-0~factory~13~project:shop~1330

data: {"seq":1332,"ts":1795787823698,"topic":"board.item.moved","source":{"device":"laptop","actor":"key:cred_1m8empx8q3wak6tp"},"data":{"by":"key:cred_1m8empx8q3wak6tp","from":"backlog","id":"shop-1","project":"shop","title":"Write a README for the shop","to":"ready"}}
id: at-0~factory~13~project:shop~1332

data: {"seq":1368,"ts":1795787823711,"topic":"board.item.updated","source":{"device":"laptop","instance":"in_1m8empx653wak6t0","run":"run_1m8emq6jx3wak6tv","step":"mine","actor":"user:acct_1m8empvy93wak6rv"},"data":{"assignee":null,"by":"user:acct_1m8empvy93wak6rv","changed":["again","taken"],"id":"shop-1","project":"shop","reworded":false,"status":"ready","through":"std/working","title":"Write a README for the shop"}}
id: at-0~factory~13~project:shop~1368

data: {"seq":1373,"ts":1795787823722,"topic":"board.item.moved","source":{"device":"laptop","instance":"in_1m8emq6k53wak6tw","run":"run_1m8emq6k63wak6tx","step":"claim","actor":"user:acct_1m8empvy93wak6rv"},"data":{"by":"user:acct_1m8empvy93wak6rv","from":"ready","id":"shop-1","project":"shop","through":"std/lane-round","title":"Write a README for the shop","to":"doing"}}
id: at-0~factory~13~project:shop~1373

data: {"seq":1411,"ts":1795787823816,"topic":"board.item.moved","source":{"device":"laptop","instance":"in_1m8emq6k53wak6tw","run":"run_1m8emq6k63wak6tx","step":"review","actor":"user:acct_1m8empvy93wak6rv"},"data":{"by":"user:acct_1m8empvy93wak6rv","from":"doing","id":"shop-1","project":"shop","through":"std/lane-round","title":"Write a README for the shop","to":"review"}}
id: at-0~factory~13~project:shop~1411
```

And the board as it is now:

```
$ curl -s -H "Authorization: Bearer $KEY" $URL/api/board/shop
{"columns":["backlog","ready","doing","review","done"],"items":[{"assignee":null,"body":"What it sells, and how to run it.","created":1795787823686,"created_by":"user:acct_1m8empvy93wak6rv","due":null,"given":0,"id":"shop-1","labels":[],"more":{"again":["heard","1"],"taken":"ready"},"moved":["doing","blueprint","","3"],"number":1,"position":1.0,"pressed":[],"project":"shop","sent":"","status":"review","title":"Write a README for the shop","updated":1795787823816}],"project":"shop"}
```

A service that waits for a card follows `board.item.moved` and goes by
`data.id` and `data.to`; one that went away opens the stream again with
the `id` of the last frame it took. What the worker said is in the
project's channel (`GET /api/channels/{id}/messages`, which takes
`channels:read`).

## The requests used most

`$KEY` below is a key that holds `projects`, `board`, `records`,
`channels`, `blueprints` and `agents:read`.

### Projects

```
$ curl -s -H "Authorization: Bearer $KEY" $URL/api/projects
{"projects":[{"brownfield":false,"created":1795787813759,"folder":"own","id":"shop","name":"shop","path":"/home/you/.local/share/mythwright/projects/shop","repository":true,"trusted":true}],"projects_folder":"/home/you/.local/share/mythwright/projects"}
```

`projects_folder` is where the factory makes projects; a project moved
into a folder of it (`mw project move`) is listed under that folder.
`under` and `group` say the project or the group a project is drawn in,
where `POST /api/projects/{id}/place` put it; each is empty where neither
is so, or where the key does not open the project it is under.

`POST /api/projects` with `{"name": "stock"}` makes one, set up as `mw
project create` sets it up (a board, a fleet, a library). It answers the
project, with `first_commit` saying what was committed and `set_up` what it
was given. `"set_up": false` makes the project alone.

### Cards

A card is added with `POST /api/board/{project}/items`: `title` (needed),
`body`, `status` (a column; the first unless said), `labels`, and `fields`
for what the board declared beside those. It is changed and
moved with `PATCH /api/board/items/{id}`: any of `title`, `body`,
`assignee` (an agent's name, or a person's; `null` for nobody), `labels`,
`due`, `fields`, and `status` to move it, with `before` (the card to be
put above), `note` (said with the move) and `give` (times more it may be
sent back). Each answers the card as it now is. `GET /api/board/{project}`
is the columns and every card.

### Records

```
$ curl -s -X POST -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' -d '{"fields": {"title": "Delivery", "body": "We deliver on Tuesdays."}}' $URL/api/collections/shop/docs/records
{"collection":"docs","created":1795787890839,"created_by":"user:acct_1m8empvy93wak6rv","data":{"body":"We deliver on Tuesdays.","path":"delivery.md","public":null,"tags":null,"title":"Delivery"},"id":"shop-docs:delivery","number":0,"position":0.0,"project":"shop","updated":1795787890839}

$ curl -s -X PATCH -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' -d '{"fields": {"body": "We deliver on Tuesdays and Fridays."}}' $URL/api/records/shop-docs:delivery
{"collection":"docs","created":1795787890836,"created_by":"system","data":{"body":"We deliver on Tuesdays and Fridays.","path":"delivery.md","public":null,"tags":null,"title":"Delivery"},"id":"shop-docs:delivery","number":0,"position":0.0,"project":"shop","updated":1795787890868}
```

`PATCH` changes the fields named and leaves the rest; an empty value
clears one, and a field the table does not have is refused.
`GET /api/collections` says which tables a project has, with their fields
and what each takes. A card is a record of the board's table: it is read
here too, and changed only by the board's routes.

### Channels and messages

A channel is named by its id or its name (a project's channel is named
after the project).

```
$ curl -s -H "Authorization: Bearer $KEY" $URL/api/channels
{"channels":[{"created":1795787813973,"id":"ch_1m8empx2n3wak6sb","members":[{"actor":"user:acct_1m8empvy93wak6rv","manages":true,"name":"Unnamed"},{"actor":"agent:shop-architect-1","name":"shop-architect-1"},{"actor":"agent:shop-worker-1","listens":false,"name":"shop-worker-1"},{"actor":"bot:conductor","name":"conductor"}],"name":"shop","project":"shop","topic":""}]}

$ curl -s -X POST -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' -d '{"body": "The README is in review."}' $URL/api/channels/shop/messages
{"attachments":[],"author":"user:acct_1m8empvy93wak6rv","author_name":"examples","body":"The README is in review.","channel":"ch_1m8empx2n3wak6sb","created":1795787844902,"id":"msg_1m8emqv963wak6vf","model":null,"replies":0,"reply_to":null,"thread":null}

$ curl -s -X POST -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' -d '{"name": "orders", "project": "shop"}' $URL/api/channels
{"created":1795787890932,"id":"ch_1m8ems87m3wak6vv","members":[{"actor":"user:acct_1m8empvy93wak6rv","manages":true,"name":"examples"}],"name":"orders","project":"shop","topic":""}
```

A message posted with a key is its maker's, shown by the key's name.
`GET /api/channels/{id}/messages` reads them oldest first, a hundred
unless `limit` says (at most 500), `before` a message's id for those
before it, `thread` for one thread. A message says `thread` to be said
under another, and `attachments` for files sent first with
`POST /api/channels/{id}/attachments`.

### Starting a blueprint, and its runs

`POST /api/blueprints` loads a blueprint of your own (`source`, its text,
and `file`, the name it was read from, whose ending says it is
JavaScript), keeps it as a version and makes it current; it needs
`blueprints:run`. `POST /api/apply` then starts it, or starts it again:
by `blueprint` (its name, `std/board` for one that ships), with
`project`, `params` (its settings) and a `key` that names the instance
(two starts with one key are one instance). It needs `blueprints:run`,
or `run:<name>` for that blueprint alone (a key made with `--scope
run:orders` starts `orders` and nothing else), and what the blueprint's
meta `requires`; each step it decides needs what that step takes. Here `orders.js` is the blueprint
of *An event of your own* in [blueprints-by-example.md](blueprints-by-example.md), which puts a card on the board
for each `shop.paid`:

```
$ curl -s -X POST -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' -d "$(jq -n --rawfile source orders.js '{source: $source, file: "orders.js"}')" $URL/api/blueprints
{"kind":"script","name":"orders","new":true,"version":"e2810eea11929fa4"}

$ curl -s -X POST -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' -d '{"blueprint": "orders", "project": "shop"}' $URL/api/apply
{"blueprint":"orders@e2810eea11929fa4","changed":true,"created":true,"instance":"in_1m8emrndy3wak6vk","key":"orders","run":"run_1m8emrne03wak6vm"}
```

After the three events said in *Saying events from outside*, its last run
and the steps of it:

```
$ curl -s -H "Authorization: Bearer $KEY" "$URL/api/runs?project=shop&limit=1"
{"runs":[{"error":null,"event":{"data":{"order":"o-21"},"seq":29,"source":{"actor":"caller:payments","device":"laptop"},"topic":"shop.paid","ts":1795787871721},"finished":1795787871725,"flow":"on.paid","id":"run_1m8emrnf93wak6vs","instance":"in_1m8emrndy3wak6vk","outputs":null,"revision":"e2810eea11929fa4","started":1795787871721,"status":"ok"}]}

$ curl -s -H "Authorization: Bearer $KEY" $URL/api/runs/run_1m8emrnf93wak6vs
{"error":null,"event":{"data":{"order":"o-21"},"seq":29,"source":{"actor":"caller:payments","device":"laptop"},"topic":"shop.paid","ts":1795787871721},"finished":1795787871725,"flow":"on.paid","id":"run_1m8emrnf93wak6vs","instance":"in_1m8emrndy3wak6vk","outputs":null,"revision":"e2810eea11929fa4","started":1795787871721,"status":"ok","steps":[{"attempt":1,"error":null,"finished":1795787871724,"output":{"assignee":null,"body":"","created":1795787871723,"created_by":"user:acct_1m8empvy93wak6rv","due":null,"given":0,"id":"shop-4","labels":[],"moved":[],"number":4,"position":3.0,"pressed":[],"project":"shop","sent":"","status":"backlog","title":"Pack order o-21","updated":1795787871723},"run":"run_1m8emrnf93wak6vs","started":1795787871722,"status":"ok","step":"card","tolerated":false},{"attempt":1,"error":null,"finished":1795787871725,"output":{"id":"msg_1m8emrnfd3wak6vt"},"run":"run_1m8emrnf93wak6vs","started":1795787871724,"status":"ok","step":"said","tolerated":false}]}

$ curl -s -X POST -H "Authorization: Bearer $KEY" $URL/api/processes/in_1m8emrndy3wak6vk/stop
{"ok":true}

$ curl -s -H "Authorization: Bearer $KEY" "$URL/api/events/recent?topics=instance.*&limit=2"
{"cursor":"at-0~factory~33~project:shop~1488~project:stock~2049","events":[{"data":{"key":"orders","status":"stopped"},"seq":1488,"source":{"device":"laptop","instance":"in_1m8emrndy3wak6vk"},"topic":"instance.finished","ts":1795787891066},{"data":{"blueprint":"orders@e2810eea11929fa4","why":"asked"},"seq":1487,"source":{"device":"laptop","instance":"in_1m8emrndy3wak6vk"},"topic":"instance.stopped","ts":1795787891066}],"last_seq":2049,"more":true,"most":2}
```

What an instance applied with a key runs with that key's authority, and
stops when the key is withdrawn. A run of an event the key may not hear is
read without the event's data, outputs and reasons, and its steps' logs
(`GET /api/runs/{id}/steps/{step}/log`) are refused as for a run that is
not there.

### Agents

`GET /api/agents` lists the agents, each with the package it runs on
(`adapter`), its project, what it holds, its wall and what it is told;
`GET /api/agents/{name}/turns` its last turns. A fleet's agents are rows
of the project's `agents` table, and are changed there
(`PATCH /api/records/{id}`, which takes `agents:write` and each scope it
gives). An agent is never given more than whoever changes it holds.

### The Trash, and what the bot is said in a channel

`POST /api/trash/{id}/restore` gives back what `GET /api/trash` lists.
`only` holds it as a restore said to the bot in a workspace's channel is
held: a project of that workspace, and only one that took no channels or
blueprints with it. Such a one is refused before anything is written,
with why in `error.reason`, and is still in the Trash.

```
$ curl -s -X POST -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' -d '{"only": {"kind": "project", "channel": "ch_1ma3bjapcvr252xy", "workspace": "ada-s-workspace"}}' $URL/api/trash/trash_1ma3bjaqcvr252y1/restore
{"at":"yard","restored":{"at":1797556611820,"by":"user:acct_1ma3bjanxvr252xv","called":"Yard","goes":null,"id":"trash_1ma3bjaqcvr252y1","kind":"project","may":false,"project":"yard","thing":"yard","who":""}}

$ curl -s -X POST -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' -d '{"only": {"kind": "project", "channel": "ch_1ma3bjapcvr252xy", "workspace": "ada-s-workspace"}}' $URL/api/trash/trash_1ma3bjascvr252y6/restore
{"error":{"kind":"conflict","message":"`trash_1ma3bjascvr252y6` took channels of its own or blueprints with it, which are not given back from a channel: `mw trash restore trash_1ma3bjascvr252y6` gives it back whole, and it is still in the Trash","reason":"whole"}}
```

A workspace may switch a command the bot is said in a channel off for its
channels, which takes `admin` and only ever takes away (`mw bots off`):

```
$ curl -s -X PUT -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' -d '{"workspace": "ada-s-workspace", "command": "trash restore", "on": false}' $URL/api/system/speaker/commands
{"name":"conductor","off":["trash restore"],"workspace":"ada-s-workspace"}
```

## Every route

[Every route, by area](api/routes.md): signing in; keys, accounts and
groups; events; projects and their files; the board; tables and records;
blueprints, instances and runs; environments, deploys and flags; agents
and packages; channels and messages; the inbox, following and pages;
secrets and the Trash; the daemon, its device and its fleet; a person's
own settings; and the pages served beside the API.
