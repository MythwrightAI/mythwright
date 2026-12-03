// std/topics: the factory's topics, each a page of a wiki: a title, a body
// written as a document, where it stands, a summary kept current, and its
// replies, each of which may answer another. A page may hold pages under
// it; one with no page above it is a wiki.
//
// What the blueprint of the same name did (`blueprints/std/topics.bp`,
// version 2), as a blueprint: its two tables declared, as rows of the
// factory's own tables (`@`, which no project is), one after the other,
// from what is said below. A topic is a workspace's or a project's, as a
// channel is, and its place is two of its cells, which the factory writes.
// Applied once for no project, by whoever manages the factory, as the first
// topic is made.

// The table of the categories topics are filed under.
var CATEGORIES = {
  key: "categories",
  do: "collection.ensure",
  with: {
    project: "@",
    name: "categories",
    fields: {
      title: { type: "text", required: true },
      body: { type: "document" },
      parents: { type: "records", of: "categories" },
      workspace: { type: "text", quiet: true, hidden: true },
    },
    views: { categories: { kind: "table" } },
    history: ["record.*"],
  },
};

// The table every topic is a row of. A topic is something the daemon itself
// reads: where it is, who follows it, what answered it and the page it is
// under. `topic` is what it takes one to be, and the fields but the last
// are that.
var TOPICS = {
  key: "topics",
  do: "collection.ensure",
  with: {
    project: "@",
    name: "topics",
    model: "topic",
    fields: {
      title: { type: "text", required: true },
      body: { type: "document" },
      summary: { type: "document" },
      status: { type: "choice", of: ["open", "answered", "closed", "standing"] },
      // Where it is: a workspace's own, or a project's, and never both.
      // The factory writes these, as a topic is moved, and nobody else.
      workspace: { type: "text", quiet: true, hidden: true },
      project: { type: "text", quiet: true, hidden: true },
      // Who is told when what is known of it changes.
      followers: { type: "list", quiet: true, hidden: true },
      // The reply that answered it, by the number it was said at.
      answer: { type: "text", quiet: true },
      // The page it is under, by its id: nothing for a wiki.
      parent: { type: "text", quiet: true, hidden: true },
      // Where it is filed.
      categories: { type: "records", of: "categories" },
    },
    views: { topics: { kind: "table" }, status: { kind: "board", by: "status" } },
    history: {
      "record.created": "{actor} made it",
      "record.updated": "{actor} changed its {changed}",
      "record.removed": "{actor} took it away",
      "record.commented": "{actor} replied: {body}",
      "topic.*": "",
    },
  },
};

var meta = {
  name: "std/topics",
  version: 3,
  description: "The factory's pages, each a page of a wiki with a body, a summary and replies.",
  does: ["collection.ensure"],
  ends: ["on"],
  cases: [
    {
      name: "the categories first, and then the topics",
      view: { done: [{ key: "categories", do: "collection.ensure", status: "ended", output: {} }] },
      answer: { do: [CATEGORIES, TOPICS] },
    },
  ],
};

function next(view) {
  var done = view.done || [];
  var of = function (key) { return done.filter(function (one) { return one.key === key; })[0]; };
  var decided = [CATEGORIES];
  var steps = [CATEGORIES, TOPICS];
  for (var i = 0; i < steps.length; i++) {
    var one = of(steps[i].key);
    if (!one || one.status === "in hand") return { do: decided };
    if (one.status === "failed") {
      decided.push({ key: "failed-for", do: "fail", with: { message: "step `" + steps[i].key + "` failed: " + (one.why || "") } });
      return { do: decided };
    }
    if (i + 1 < steps.length) decided.push(steps[i + 1]);
  }
  return { end: "on" };
}
