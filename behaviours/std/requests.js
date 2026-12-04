// std/requests: a project's saved requests, of the factory's own API or of
// an address outside it, and the answers each was given.
//
// Two tables, declared as rows of the project's tables, one after the
// other: `requests`, each a request saved from Try on the API page or
// written new, kept in a folder; and `responses`, each one sending of a
// request with what came back, naming the request it answers. The keeper
// of saved requests (the `requests` crate) applies it for a project as
// the first request is saved there, as whoever saves it, under no
// environment, and reads both through the models `request` and
// `response`: what is written here of their fields is what those say.
//
//   mw apply std/requests --project shop --environment ''

var METHODS = ["GET", "POST", "PUT", "PATCH", "DELETE"];

// A request: what is sent, each part of which may say `{{name}}` of an
// environment, who it is sent as, and where it is kept.
var REQUESTS = {
  key: "requests",
  do: "collection.ensure",
  with: {
    name: "requests",
    title: "Requests",
    model: "request",
    fields: {
      title: { type: "text", required: true },
      // One of METHODS, as the API writes it, which the keeper holds it to.
      method: { type: "text", required: true, suggests: METHODS },
      path: { type: "text", required: true },
      query: { type: "text" },
      headers: { type: "text" },
      body: { type: "text" },
      as: { type: "text" },
      folder: { type: "text" },
      notes: { type: "text" },
      environment: { type: "text" },
      // What is checked of each answer, a check a line: `status is 200`,
      // `$.data.title equals "Shop"`, `within 500 ms` (version 2).
      checks: { type: "text" },
      // The newest of its answers, by their ids, written by the keeper as
      // each comes: a list, since `responses` is declared after this.
      answers: { type: "list", quiet: true, hidden: true },
    },
    views: { all: { kind: "table" }, folders: { kind: "list" } },
    history: ["record.*"],
  },
};

// An answer: how it went, what came back up to what is kept, and what
// was sent, each secret in it written as its name.
var RESPONSES = {
  key: "responses",
  do: "collection.ensure",
  with: {
    name: "responses",
    title: "Responses",
    model: "response",
    fields: {
      title: { type: "text", required: true },
      request: { type: "record", of: "requests" },
      status: { type: "number" },
      ms: { type: "number" },
      size: { type: "number" },
      body: { type: "text" },
      cut: { type: "flag" },
      kind: { type: "text" },
      sent: { type: "text" },
      as: { type: "text" },
      environment: { type: "text" },
      // What came of each of the request's checks, a line each, and
      // whether every one held: neither, where it checked nothing.
      checks: { type: "list" },
      passed: { type: "flag" },
    },
    views: { all: { kind: "table" } },
    history: ["record.*"],
  },
};

var meta = {
  name: "std/requests",
  version: 2,
  description: "A project's saved requests of an API, and the answer each sending was given.",
  does: ["collection.ensure"],
  ends: ["on"],
  cases: [
    {
      name: "the requests first",
      view: { done: [] },
      answer: { do: [REQUESTS] },
    },
    {
      name: "then the responses, once the requests are there",
      view: { done: [{ key: "requests", do: "collection.ensure", status: "ended", output: {} }] },
      answer: { do: [REQUESTS, RESPONSES] },
    },
  ],
};

function next(view) {
  var done = view.done || [];
  var of = function (key) { return done.filter(function (one) { return one.key === key; })[0]; };
  var decided = [REQUESTS];
  var steps = [REQUESTS, RESPONSES];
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
