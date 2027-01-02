# Blueprints, by example

Where this page says *the client*, it means Mythwright client put
beside the factory ([install.md](install.md#a-client)). Its pictures were
taken in the client the releases up to 0.5.3 carried. Everything here is done with `mw`.

Two things say how work goes:

- **Settings** say what exists and who does what. They are rows of a
  project's tables, and also plain TOML files in its folder.
- **Blueprints** decide what happens next. The core of how a card is
  worked and reviewed is built in. The rest is short JavaScript you can
  read, replace while the factory runs, and race against the one that ships.

A whole blueprint can be this short:

```js
var meta = {
  name: "greeter",
  hears: [{ on: "board.item.moved", where: { to: "done" } }],
  does: ["channel.ensure", "channel.post"],
  ends: ["done"],
};

function next(view) {
  var done = view.done || [];
  var todo = [];
  if (!view.heard) {
    // As it starts: the channel it says things in, kept for what it hears.
    todo.push({ key: "room", do: "channel.ensure", with: { name: "general" } });
    if (done[0] && done[0].status === "ended") todo.push({ key: "kept", do: "set", with: { room: done[0].output.id } });
  } else {
    var card = view.heard.data;
    todo.push({ key: "said", do: "channel.post", with: { channel: view.kept.room, body: card.title + " is done." } });
  }
  var settled = done.filter(function (one) { return one.status !== "in hand"; });
  return settled.length < todo.length ? { do: todo } : { end: "done" };
}
```

Load it (`mw blueprint load greeter.js`) and start it for a project
(`mw apply greeter --project shop`). It makes sure of a `#general`
channel, and says there each time a card of that project reaches *done*.

Loading checks every action it may decide against those the program has.
Change the sentence, load and apply it again, and it says the new one from
then on, with nothing restarted. Each decision is kept as a step
(`mw runs`, `mw run <id>`).

A blueprint is JavaScript: one function, `next(view)`, that answers what
is to be done next ([blueprints.md](blueprints.md)). One of your
own is a file loaded while the daemon runs. The blueprints that ship are
written the same way, and yours can call them.

A test (`api`: `readme.rs`) loads every blueprint on this page, runs its
cases, and plays it as described here. Five longer use cases each follow
one piece of work from start to finish:

- [A/B testing a change to a service](example-ab-service.md)
- [Choosing a model or a prompt on your real work](example-choosing-models.md)
- [A repository that looks after itself overnight](example-self-maintaining.md)
- [A team wiki kept current by agents](example-team-wiki.md)
- [Every branch tried before it lands](example-preview-pipeline.md)

## A board in your own columns

A project's board is itself a blueprint, `std/board`. To get a board with
the columns your team works in, call it with them:

```js
var meta = {
  name: "writing",
  holds: ["projects", "board", "blueprints"],
  ends: ["done"],
};

function next(view) {
  var board = { key: "board", do: "call", with: { blueprint: "std/board", with: {
    columns: ["ideas", "drafting", "editing", "published"],
  } }, must: true };
  var done = (view.done || [])[0];
  return done && done.status === "ended" ? { end: "done" } : { do: [board] };
}
```

```sh
mw project create blog --bare                # a project with nothing in it yet
mw blueprint load writing.js
mw apply writing --project blog
mw board add blog "A post about the launch"  # added to ideas, the first column
mw board move blog-1 drafting
```

`mw board blog` lists the four columns, and so does the board's page in
the client. A board is a table underneath, so the client can also show
the same cards as a table, a calendar or a gallery.

The project is created bare because the default fleet works the default
columns. With no blueprint of your own, `mw apply std/board --project blog
--param 'columns=["ideas","drafting","editing","published"]'` does the same.

![A board with the columns ideas, drafting, editing and published, a card in each](readme/board.png)

## An event of your own

Anything can be sent as an event under a topic of your own, and a
blueprint can hear it. Here a shop's payments, which happen outside the
factory, become cards to pack. The project is made as in [The first ten
minutes](first-ten-minutes.md), with its board and its channel:

```js
var meta = {
  name: "orders",
  hears: [{ name: "paid", on: "shop.paid", outside: true }],
  does: ["board.add", "channel.post"],
  holds: ["board", "channels"],
  ends: ["done"],
};

function found(view, key) {
  return (view.done || []).filter(function (one) { return one.key === key; })[0];
}

function next(view) {
  if (!view.heard) return { end: "done" };
  var project = view.instance.project, order = view.heard.data.order;
  var decided = [{ key: "card", do: "board.add", with: { project: project, title: "Pack order " + order }, must: true }];
  var card = found(view, "card");
  if (!card || card.status === "in hand") return { do: decided };
  decided.push({ key: "said", do: "channel.post", with: {
    channel: project, body: "Order " + order + " is paid: " + card.output.id + " is to pack it.",
  } });
  var said = found(view, "said");
  return said && said.status !== "in hand" ? { end: "done" } : { do: decided };
}
```

```sh
mw blueprint load orders.js
mw apply orders --project shop
mw emit shop.paid project=shop order=o-17    # said as you, of the project
mw key payments --scope emit:shop.paid       # a key that may say that one topic, and nothing else
curl -X POST -H "Authorization: Bearer <key>" -d '{"project": "shop", "order": "o-18"}' http://127.0.0.1:7700/api/emit/shop.paid
```

Each time the event is sent, a card (*Pack order o-17*) is added to the
board, and a message in the channel says which card it is.

`outside: true` means something outside the factory sends the event, such
as a payment provider or a script. Another blueprint would send one with
an `emit` decision. The key can send `shop.paid` and nothing else, and
nobody can send the system's own topics.

Everything `mw` and a client do is the daemon's HTTP API. A service of
your own can use it as far as its key allows: [the API guide](api.md)
says how, and lists every route with the scope it takes.

![The shop's board with a card to pack each order that was paid](readme/event.png)

## The bot in a channel

Everything blueprints post in a channel is posted by one bot,
`conductor`. It has no model behind it. A message to it is one of the
command line's commands, run as whoever sent it and limited to what they
may do. In a project's channel, the project is assumed.

```text
@conductor board add Order more tape --label supplies
@conductor board move shop-1 doing
@conductor board
@conductor help
```

The bot answers each one in the channel: the card added, the card moved,
the board column by column, and for `help` every command it accepts
(`api`: `commanded.rs`). The client suggests its commands as you type.

![The shop's channel: the orders said by the bot, and the bot asked to add a card, move one and show the board](readme/conductor.png)

## A rule that keeps time

A blueprint can wait for something, and stop waiting after a while. This
one says in the channel when a card has sat in review for a day. Each card
waits in a turn of its own (`turn`), so one waiting card holds up no other:

```js
var meta = {
  name: "nudge",
  hears: [{ name: "in_review", on: "board.item.moved", where: { to: "review" }, turn: "${event.data.id}" }],
  does: ["channel.post"],
  holds: ["channels"],
  ends: ["done"],
};

function next(view) {
  if (!view.heard) return { end: "done" };
  var card = view.heard.data;
  var decided = [{ key: "left", do: "wait", with: {
    event: "board.item.moved", where: "event.data.id == '" + card.id + "'", timeout: "1d",
  } }];
  var left = (view.done || [])[0];
  if (!left || left.status === "in hand") return { do: decided };
  if (!left.output.timed_out) return { end: "done" };
  decided.push({ key: "say", do: "channel.post", with: {
    channel: view.instance.project, body: card.title + " has waited a day in review.",
  } });
  var said = (view.done || [])[1];
  return said && said.status !== "in hand" ? { end: "done" } : { do: decided };
}
```

```sh
mw blueprint load nudge.js
mw apply nudge --project shop
```

A wait survives a restart of the daemon, and still ends when it was due.
A blueprint can also be begun at a time of day (`hears: [{ at: "09:30
Europe/London" }]`). A project's pipelines run when a branch moves, a
card reaches a column or a set time comes ([settings.md](settings.md)).

## Reading it before it runs

```sh
mw blueprint show nudge                      # what it takes, hears, may do and ends with
mw blueprint try nudge --view view.json      # what it would decide for that view, with nothing done
```

In the client, a project's **Blueprints** page, under the project in the
side panel, lists what runs there: each blueprint with its version, its
settings and its runs. **Compare…** there splits real work between ways of
one, and counts what each comes to.

## Changed while it runs

Most changes need no restart:

- **A blueprint of your own**: load it again, and what begins after uses
  the new version. What already runs keeps the version it began with.
- **Extensions, agents, a fleet's rows, environments, secrets and
  settings** take effect at once. A page open in a client picks up a new
  build of that client.
- **A new version of the program** needs a restart. So does a new version
  of the blueprints that ship, which are built into it.
