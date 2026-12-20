// std/plan: the tickets of a plan, added to the board as cards.
//
// A plan is a document in the project. Whoever writes it, an agent or a
// person, ends it with its tickets, as a block of this form:
//
//   ```tickets
//   [
//     { "title": "Lay the floor", "body": "What is wanted, and how one would know it is done." },
//     { "title": "Put the shelves up", "after": [1], "labels": ["carpentry"], "kind": "feature", "priority": "high" }
//   ]
//   ```
//
// Asked for such a document, this adds a card for each ticket, each saying
// which cards it waits on (`after` lists tickets by their place in the
// block, counted from 1, and becomes the ids of their cards), and then the
// block is replaced in the document by the list of the cards it came to,
// so that asked for it again it adds nothing. The cards are added to the
// board's first column, and with `ready` are made ready once each says
// what it waits on, and not before. A ticket's `labels`, `kind` (one of
// the board's kinds, by what it is called) and `priority` (one of the
// words its priority offers) are its card's, so that a stage that gives
// cards by label (`gives = "labels"`, `gives_to`) routes them as any; a
// label is taken as adding a card takes one, and a kind or priority the
// board has not got adds no card at all, and is said with what it has.
// What a block says and what it comes to are `tickets.read`'s,
// `tickets.given`'s and `tickets.filed`'s: nothing is worked out here.
//
// What the blueprint of the same name did (`blueprints/std/plan.bp`,
// version 4), as a blueprint: its steps decided one after another under
// their names, a step of its lists one decision over what it went over
// (`added`, `linked`, `readied`), however many tickets there are.

var meta = {
  name: "std/plan",
  version: 7,
  description: "Adds the tickets a plan ends with to the board as cards.",
  takes: [
    { name: "project", label: "Project", kind: "text", sentence: "The project it works in." },
    { name: "path", label: "Path", kind: "text", sentence: "The plan, from the top of the project: `docs/plans/cart.md`." },
    {
      name: "ready", label: "Ready", kind: "flag", default: false,
      sentence: "Make the cards ready once they are added: each is begun as soon as the cards it waits on are done. Otherwise they stay in the board's first column until someone moves them.",
    },
    { name: "channel", label: "Channel", kind: "text", default: "", sentence: "Where it is said that they were added; nowhere if empty." },
    { name: "wrote", label: "Who wrote it", kind: "text", default: "", sentence: "Who wrote the plan, where known: an agent (`agent:<name>`) is said in each card's history." },
  ],
  does: [
    "fs.read", "tickets.read", "board.list", "record.list", "tickets.given", "channel.post", "board.add", "tickets.filed",
    "board.update", "board.move", "fs.write",
  ],
  holds: ["board", "records", "channels", "projects"],
  ends: ["on"],
  cases: [
    {
      name: "a document that lists no tickets adds nothing",
      view: {
        about: { project: "shop", path: "docs/plans/a.md", ready: false, channel: "", wrote: "" },
        done: [
          { key: "doc", do: "fs.read", status: "ended", output: { content: "Nothing." } },
          { key: "tickets", do: "tickets.read", status: "ended", output: { came: "none" } },
        ],
      },
      answer: { end: "on", said: { cards: [] } },
    },
    {
      name: "a card for each ticket, one after another, as one decision",
      view: {
        about: { project: "shop", path: "docs/plans/a.md", ready: true, channel: "", wrote: "" },
        done: [
          { key: "doc", do: "fs.read", status: "ended", output: { content: "…" } },
          { key: "tickets", do: "tickets.read", status: "ended", output: { came: "read", tickets: [{ title: "A" }, { title: "B", body: "b" }] } },
          { key: "added", do: "board.add", status: "ended", output: [{ id: "shop-1" }, { id: "shop-2" }] },
          { key: "filing", do: "tickets.filed", status: "ended", output: { links: [{ id: "shop-2", after: ["shop-1"] }], content: "…" } },
          { key: "linked", do: "board.update", status: "ended", output: [{}] },
        ],
      },
      answer: { do: [
        { key: "doc", do: "fs.read", with: { path: "docs/plans/a.md", missing_ok: true }, must: true },
        { key: "tickets", do: "tickets.read", with: { content: "…" }, must: true },
        { key: "added", do: "board.add", with: {}, each: [
          { project: "shop", title: "A", body: "\n\nFrom the plan docs/plans/a.md.", fields: { after: [] }, wrote: "" },
          { project: "shop", title: "B", body: "b\n\nFrom the plan docs/plans/a.md.", fields: { after: [] }, wrote: "" },
        ] },
        { key: "filing", do: "tickets.filed", with: {
          content: "…", tickets: [{ title: "A" }, { title: "B", body: "b" }], made: [{ id: "shop-1" }, { id: "shop-2" }],
          in_place: "The tickets of this plan are on the board: {ids}.",
        }, must: true },
        { key: "linked", do: "board.update", with: {}, must: true, each: [{ id: "shop-2", fields: { after: ["shop-1"] } }] },
        { key: "readied", do: "board.move", with: {}, must: true, each: [{ id: "shop-1", to: "ready" }, { id: "shop-2", to: "ready" }] },
      ] },
    },
    {
      name: "a ticket's labels, kind and priority are its card's, the kind read as the board calls it",
      view: {
        about: { project: "shop", path: "docs/plans/a.md", ready: false, channel: "", wrote: "" },
        done: [
          { key: "doc", do: "fs.read", status: "ended", output: { content: "…" } },
          { key: "tickets", do: "tickets.read", status: "ended", output: { came: "read", tickets: [{ title: "A", labels: ["ui"], kind: "Bug", priority: "high" }, { title: "B" }] } },
          { key: "board", do: "board.list", status: "ended", output: { choices: { priority: ["urgent", "high", "normal", "low"] } } },
          { key: "kinds", do: "record.list", status: "ended", output: { items: [{ id: "shop-kinds-1", data: { title: "Bug" } }] } },
          { key: "given", do: "tickets.given", status: "ended", output: { came: "given", given: [{ labels: ["ui"], fields: { kind: "shop-kinds-1", priority: "high" } }, { labels: [], fields: {} }] } },
        ],
      },
      answer: { do: [
        { key: "doc", do: "fs.read", with: { path: "docs/plans/a.md", missing_ok: true }, must: true },
        { key: "tickets", do: "tickets.read", with: { content: "…" }, must: true },
        { key: "board", do: "board.list", with: { project: "shop", ids: [] }, must: true },
        { key: "kinds", do: "record.list", with: { project: "shop", collection: "kinds" }, must: true },
        { key: "given", do: "tickets.given", with: {
          tickets: [{ title: "A", labels: ["ui"], kind: "Bug", priority: "high" }, { title: "B" }],
          kinds: [{ id: "shop-kinds-1", data: { title: "Bug" } }], choices: { priority: ["urgent", "high", "normal", "low"] },
        }, must: true },
        { key: "added", do: "board.add", with: {}, each: [
          { project: "shop", title: "A", body: "\n\nFrom the plan docs/plans/a.md.", fields: { after: [], kind: "shop-kinds-1", priority: "high" }, wrote: "", labels: ["ui"] },
          { project: "shop", title: "B", body: "\n\nFrom the plan docs/plans/a.md.", fields: { after: [] }, wrote: "" },
        ] },
      ] },
    },
    {
      name: "tickets that say what the board has not got add no card, and it is said why",
      view: {
        about: { project: "shop", path: "docs/plans/a.md", ready: false, channel: "shop", wrote: "" },
        done: [
          { key: "doc", do: "fs.read", status: "ended", output: { content: "…" } },
          { key: "tickets", do: "tickets.read", status: "ended", output: { came: "read", tickets: [{ title: "A", labels: ["ui"] }, { title: "B", priority: "asap" }] } },
          { key: "board", do: "board.list", status: "ended", output: { choices: { priority: ["high", "low"] } } },
          { key: "given", do: "tickets.given", status: "ended", output: { came: "unfit", why: "the priority of ticket 2, `asap`, is none of the board's priorities (high, low)" } },
          { key: "unfit", do: "channel.post", status: "ended", output: {} },
        ],
      },
      answer: { end: "on", said: { cards: [] } },
    },
    {
      name: "a run begun where each card was a decision of its own goes on so",
      view: {
        about: { project: "shop", path: "docs/plans/a.md", ready: false, channel: "", wrote: "" },
        done: [
          { key: "doc", do: "fs.read", status: "ended", output: { content: "…" } },
          { key: "tickets", do: "tickets.read", status: "ended", output: { came: "read", tickets: [{ title: "A" }, { title: "B", body: "b" }] } },
          { key: "added-1", do: "board.add", status: "ended", output: { id: "shop-1" } },
        ],
      },
      answer: { do: [
        { key: "doc", do: "fs.read", with: { path: "docs/plans/a.md", missing_ok: true }, must: true },
        { key: "tickets", do: "tickets.read", with: { content: "…" }, must: true },
        { key: "added-1", do: "board.add", with: { project: "shop", title: "A", body: "\n\nFrom the plan docs/plans/a.md.", fields: { after: [] }, wrote: "" } },
        { key: "added-2", do: "board.add", with: { project: "shop", title: "B", body: "b\n\nFrom the plan docs/plans/a.md.", fields: { after: [] }, wrote: "" } },
      ] },
    },
  ],
};

var WAIT = {};

// What has been decided so far, a step at a time: each decided again in
// every answer, and the next only once the one before it has settled.
function Steps(view) {
  var done = (this.done = {});
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.decided = [];
}
// A step the text does not let fail: what it gave, once it has ended. Where
// it fails, so does the run, as the text's did.
Steps.prototype.need = function (key, does, given, each) {
  var decision = { key: key, do: does, with: given, must: true };
  if (each) decision.each = each;
  this.decided.push(decision);
  var one = this.done[key];
  if (!one || one.status !== "ended") throw WAIT;
  return one.output || {};
};
// A step that has something to do as it fails: what became of it; with
// `each`, done for each of a list as one decision.
Steps.prototype.may = function (key, does, given, each) {
  var decision = { key: key, do: does, with: given };
  if (each) decision.each = each;
  this.decided.push(decision);
  var one = this.done[key];
  if (!one || one.status === "in hand") throw WAIT;
  return one;
};
// The same step for each of `items`, one after another, as one decision
// however many there are: what each gave, in order. A run begun where each
// was a decision of its own, under the step's name and its place
// (`linked-2`, as the version before decided them), goes on so.
Steps.prototype.each = function (key, items, does, given) {
  var self = this;
  if (items.length === 0) return [];
  if (!this.done[key + "-1"]) return this.need(key, does, {}, items.map(given));
  return items.map(function (item, at) { return self.need(key + "-" + (at + 1), does, given(item)); });
};

// The cards could not be added: said where the work is reported, with
// what usually is the matter, and the run fails with why.
function unadded(s, about, one, failing) {
  if (about.channel !== "") {
    s.need("unadded", "channel.post", {
      channel: about.channel,
      body: about.path + ": its tickets could not be added as cards: " + or(one.why, "") +
        ". A board that keeps no `after` of its cards was made before a card could wait on others: apply `std/board` to the project again, and then save the plan again.",
    });
  }
  s.need(failing, "fail", { message: or(one.why, "") });
}

function or(value, otherwise) {
  return value === undefined || value === null ? otherwise : value;
}

function next(view) {
  var s = new Steps(view);
  var about = view.about || {};
  var none = { end: "on", said: { cards: [] } };
  try {
    var doc = s.need("doc", "fs.read", { path: about.path, missing_ok: true });
    var tickets = s.need("tickets", "tickets.read", { content: or(doc.content, "") });
    // A document that lists no tickets has none to add; one whose tickets
    // were added already is such a document.
    if (tickets.came === "none") return none;
    if (tickets.came === "unread") {
      // Said, with why; nothing is added.
      if (about.channel !== "") {
        s.need("unread", "channel.post", {
          channel: about.channel,
          body: about.path + ": its tickets could not be read, and no card was added (" + or(tickets.why, "") +
            "). They are a list written as JSON between a line that says ```tickets and one that says ```: each a mapping with a `title`, and where wanted a `body` and `after`, the places in the list of the tickets it waits on.",
        });
      }
      return none;
    }
    var listed = tickets.tickets || [];
    // What the tickets give their cards beyond a title, a body and their
    // waiting, asked only of tickets that say any of it; the board's
    // priorities and its kinds read only where a ticket names one.
    var saying = function (key) {
      return listed.some(function (item) { return item[key] !== undefined && item[key] !== null && item[key] !== ""; });
    };
    var gave = [];
    if (saying("labels") || saying("kind") || saying("priority")) {
      var board = saying("kind") || saying("priority") ? s.need("board", "board.list", { project: about.project, ids: [] }) : {};
      var kinds = saying("kind") ? s.need("kinds", "record.list", { project: about.project, collection: "kinds" }) : {};
      var given = s.need("given", "tickets.given", { tickets: listed, kinds: or(kinds.items, []), choices: or(board.choices, {}) });
      if (given.came === "unfit") {
        // Said, with why; nothing is added, and the plan keeps its block
        // to be put right and saved again.
        if (about.channel !== "") {
          s.need("unfit", "channel.post", {
            channel: about.channel,
            body: about.path + ": no card was added from its tickets: " + or(given.why, "") +
              ". Put them right in the plan and save it again: a ticket's `labels` are words, its `kind` one of the board's kinds by what it is called, and its `priority` one of the words the board's priority offers.",
          });
        }
        return none;
      }
      gave = or(given.given, []);
    }
    // A card for each ticket, where cards begin; none made ready yet, since
    // a card is not to be begun before it says what it waits on. One
    // decision over them; a run begun card by card goes on so.
    var card = function (item, at) {
      var made = {
        project: about.project, title: or(item.title, null),
        body: or(item.body, "") + "\n\nFrom the plan " + about.path + ".", fields: { after: [] }, wrote: about.wrote,
      };
      var its = gave[at] || {};
      if (its.labels && its.labels.length > 0) made.labels = its.labels;
      var fields = its.fields || {};
      for (var name in fields) made.fields[name] = fields[name];
      return made;
    };
    var added = [];
    if (s.done["added-1"]) {
      for (var at = 0; at < listed.length; at++) {
        var one = s.may("added-" + (at + 1), "board.add", card(listed[at], at));
        if (one.status !== "ended") unadded(s, about, one, "added");
        added.push(one.output || {});
      }
    } else if (listed.length > 0) {
      var all = s.may("added", "board.add", {}, listed.map(card));
      if (all.status !== "ended") unadded(s, about, all, "added-failed");
      added = all.output || [];
    }
    var filing = s.need("filing", "tickets.filed", {
      content: or(doc.content, null), tickets: listed, made: added,
      in_place: "The tickets of this plan are on the board: {ids}.",
    });
    s.each("linked", filing.links || [], "board.update", function (link) {
      return { id: link.id, fields: { after: link.after } };
    });
    if (about.ready) {
      s.each("readied", added, "board.move", function (card) { return { id: card.id, to: "ready" } });
    }
    // The plan says which cards came of it: asked for again, this adds nothing.
    s.need("filed", "fs.write", { path: about.path, content: or(filing.content, null) });
    var said = about.path + ": " + added.length + " cards were added from its tickets: " + or(filing.listed, "") + ".";
    if (about.channel !== "" && about.ready) {
      s.need("said", "channel.post", {
        channel: about.channel, body: said + " They are ready: each is begun when the cards it waits on are done.",
      });
    }
    if (about.channel !== "" && !about.ready) {
      s.need("said_waiting", "channel.post", {
        channel: about.channel,
        body: said + " They are in " + or((added[0] || {}).status, "") + ", where nothing is done with them. Move them to ready to have them worked.",
      });
    }
    return { end: "on", said: { cards: or(filing.ids, []) } };
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
