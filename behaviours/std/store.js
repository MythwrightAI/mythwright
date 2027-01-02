// std/store: a database made and hosted as a store service, for tables
// to be kept in (`store: service`, `at:` its `url`; docs/stores.md). This
// is the SQLite case: the database is one file, made if it is not there
// (`store init`), served by the product's own command line (`store
// serve`) in a slot of its own (`std/slot`, replaced at once: a new
// version serves the same file). Another database is another blueprint
// of this shape, and nothing in the application changes for it: copy
// this file and change what it does. Stopping it stops the service; the
// file, and what is in it, stays.
//
// What `blueprints/std/store.bp` did, as a blueprint.

var meta = {
  name: "std/store",
  version: "3",
  description: "Makes and hosts a SQLite database as a store service, for tables to be kept in.",
  takes: [
    {
      name: "name", label: "Name", kind: "text", default: "store",
      sentence: "The store's name. With the project's, it is the name of its service on this device.",
    },
    {
      name: "file", label: "File", kind: "text", default: "",
      sentence: "The database file, relative to the project. Left empty, it is `.data/<name>.db`, which is not " +
        "listed among the project's files.",
    },
    {
      name: "port", label: "Port", kind: "number", default: 0,
      sentence: "The port of its address; 0 picks a free one, and keeps it for as long as the store is not stopped.",
    },
    { name: "ready_timeout", label: "Time to become ready", kind: "text", default: "60s", sentence: "How long it has to start answering." },
  ],
  does: ["shell"],
  holds: ["shell", "fleet", "blueprints"],
  ends: ["done"],
  cases: [
    {
      name: "the file and the service named first",
      view: { about: { name: "store", file: "", port: 0, ready_timeout: "60s" }, instance: { project: "shop" } },
      answer: { do: [{ key: "place", do: "set", with: { file: ".data/store.db", service: "shop-store" } }] },
    },
    {
      name: "hosted, and its address said",
      view: {
        about: { name: "store", file: "", port: 0, ready_timeout: "60s" }, instance: { project: null },
        done: [
          { key: "place", do: "set", status: "ended", output: {} },
          { key: "create", do: "shell", status: "ended", output: {} },
          { key: "host", do: "call", status: "ended",
            output: { address: "127.0.0.1:9", port: 9, service: "store-g1" } },
        ],
      },
      answer: { end: "done", said: {
        url: "http://127.0.0.1:9", file: ".data/store.db", service: "store-g1", port: 9,
      } },
    },
  ],
};

function next(view) {
  var about = view.about || {};
  var steps = new Steps(view);
  var project = (view.instance || {}).project;
  // Where the database is, and what its service is called: a service's
  // name is the device's, so the project's goes in front, and two
  // projects can each have a store called `store`.
  var file = about.file ? about.file : ".data/" + about.name + ".db";
  var service = project ? project + "-" + about.name : about.name;
  if (!steps.need("place", "set", { file: file, service: service })) return steps.answer();
  // The database, made if it is not there. The file is one argument of
  // the command and no part of it, so that no name anyone gives it is run.
  if (!steps.need("create", "shell", { cli: ["store", "init", "--db", file] })) return steps.answer();
  var hosted = steps.need("host", "call", { blueprint: "std/slot", as: "slot", with: {
    name: service,
    listen: about.port,
    rollout: "replace",
    ready_timeout: about.ready_timeout,
    service: { cli: ["store", "serve", "--db", file], health: { http: "/health", interval: "1s" } },
  } });
  if (!hosted) return steps.answer();
  return { end: "done", said: {
    url: "http://" + hosted.address, file: file, service: hosted.service, port: hosted.port,
  } };
}

// What has been decided so far, a step at a time: each decided only once
// the one before it has settled, as a text's steps go one after another.
function Steps(view) {
  this.done = {};
  var done = this.done;
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.decided = [];
  this.failing = null;
}
// What it cannot go on without: what it gave, once it has ended; where it
// failed, the run fails with what it said.
Steps.prototype.need = function (key, does, given) {
  this.decided.push({ key: key, do: does, with: given || {} });
  var done = this.done[key];
  if (!done || done.status === "in hand") return null;
  if (done.status === "ended") return done.output || {};
  this.failing = { key: key, why: done.why || "" };
  return null;
};
Steps.prototype.answer = function () {
  if (this.failing) {
    this.decided.push({ key: this.failing.key + "-failed", do: "fail", with: { message: this.failing.why } });
  }
  return { do: this.decided };
};
