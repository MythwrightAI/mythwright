// std/slot: one service hosted behind a stable address, and replaced
// safely. Applied once, the service starts. Applied again with a changed
// service, the new version is started beside the old one, given a growing
// share of the connections while it is watched (`weights`, each watched
// for `observe`), and promoted, or rolled back if it misbehaves: refuses
// more than `max_fail_ratio` of what it was sent, becomes unhealthy, or
// exits. The address never changes, and the old version serves until the
// new one has proved itself.
//
// Proved itself by what it was sent: a new version no connection reached
// while it was watched has proved nothing. Unless told otherwise it is
// promoted all the same, and the slot says so (`slot.unwatched`, and
// `unwatched` in what it says as it promotes); with `min_connections` a
// stage that saw fewer fails and the new version is rolled back.
//
// What `blueprints/std/slot.bp` and `std/canary-stage` did, as one
// blueprint. Each thing it does is a step of its own, so a rollout stopped
// part way carries on from the step it was at. To roll out differently,
// copy this file, change it and load it under a name of your own
// (`mw blueprint load`).

var meta = {
  name: "std/slot",
  version: "3",
  description: "Hosts one service behind an address that never changes, and replaces it safely when it changes.",
  takes: [
    { name: "name", label: "Name", kind: "text", sentence: "The slot's name; also the name of its router." },
    {
      name: "service", label: "Service", kind: "table",
      sentence: "What to run: cmd (a program and its arguments), cli (this program's own command line) or run " +
        "(a script of your own), and its env, health, restart.",
    },
    { name: "listen", label: "Listen", kind: "number", default: 0, sentence: "Port of the stable address; 0 picks a free one." },
    {
      name: "expose", label: "Expose", kind: "flag", default: true,
      sentence: "Put a stable address in front. False for a component nothing connects to.",
    },
    { name: "rollout", label: "Rollout", choices: ["canary", "replace"], kind: "text", default: "canary", sentence: "How a new version takes over: canary or replace." },
    {
      name: "weights", label: "Weights", kind: "list", default: [10, 50, 100],
      sentence: "Share of traffic the new version gets at each stage.",
    },
    { name: "observe", label: "Observation time", kind: "text", default: "20s", sentence: "How long each stage is watched." },
    {
      name: "max_fail_ratio", label: "Maximum failure ratio", kind: "number", default: 0.05,
      sentence: "Share of the new version's connections that may fail.",
    },
    {
      name: "min_connections", label: "Minimum connections", kind: "number", default: 0,
      sentence: "How many connections the new version must have been sent in a stage for the stage to pass. " +
        "With 0, one that was sent nothing is promoted all the same, and the slot says it was promoted unwatched.",
    },
    { name: "ready_timeout", label: "Time to become ready", kind: "text", default: "60s", sentence: "How long the new version has to become healthy." },
  ],
  does: [
    "router.ensure", "rollout.next", "service.start", "service.wait_healthy", "service.stop",
    "router.route", "router.observe",
  ],
  holds: ["fleet", "blueprints"],
  ends: ["done"],
  cases: [
    {
      name: "the address first",
      view: { about: { name: "web", service: {}, listen: 0, expose: true, rollout: "canary", weights: [50] }, done: [] },
      answer: { do: [{ key: "front", do: "router.ensure", with: { name: "web", listen: 0 } }] },
    },
    {
      name: "a first version is put in place at once",
      view: {
        about: { name: "web", service: {}, listen: 0, expose: false, rollout: "canary", weights: [50],
          ready_timeout: "60s" },
        done: [
          { key: "next", do: "rollout.next", status: "ended", output: { generation: 1, name: "web-g1" } },
          { key: "candidate", do: "service.start", status: "ended", output: { name: "web-g1" } },
          { key: "ready", do: "service.wait_healthy", status: "ended", output: {} },
          { key: "remember", do: "set", status: "ended", output: {} },
          { key: "announce", do: "emit", status: "ended", output: {} },
        ],
      },
      answer: { end: "done", said: { address: null, port: null, service: "web-g1", generation: 1, unwatched: 0 } },
    },
  ],
};

function next(view) {
  var about = view.about || {};
  var steps = new Steps(view);
  var name = about.name;
  var expose = about.expose !== false;
  // What it was keeping as this rollout began: once it has remembered the
  // new version, everything before that is done, and what it keeps is the
  // new version's.
  var remembered = steps.done.remember && steps.done.remember.status === "ended";
  var stable = remembered ? null : (view.kept || {}).stable || null;

  var front = null;
  if (expose) {
    front = steps.need("front", "router.ensure", { name: name, listen: about.listen });
    if (!front) return steps.answer();
  }
  var generation = remembered ? (view.kept || {}).generation : (view.kept || {}).generation || 0;
  var after = steps.need("next", "rollout.next", { name: name, generation: generation });
  if (!after) return steps.answer();
  var started = steps.need("candidate", "service.start", { name: after.name, spec: about.service });
  if (!started) return steps.answer();
  var candidate = started.name;

  // Nothing is sent to a version that is not healthy.
  var ready = steps.decide("ready", "service.wait_healthy", { service: candidate, timeout: about.ready_timeout });
  if (!ready) return steps.answer();
  if (ready.status !== "ended") {
    var why = ready.why || "";
    if (!steps.decide("unready", "service.stop", { service: candidate })) return steps.answer();
    var rejected = { topic: "slot.rejected", slot: name, candidate: candidate, reason: why };
    if (!steps.decide("rejected", "emit", rejected)) return steps.answer();
    return steps.stop("ready-failed", why);
  }

  // A growing share of the connections, each stage watched.
  var shifts = [];
  if (!remembered && expose && stable !== null && about.rollout === "canary") {
    var weights = about.weights || [];
    for (var at = 0; at < weights.length; at++) {
      var n = at + 1, weight = weights[at];
      var backends = [{ service: stable, weight: "rest" }, { service: candidate, weight: weight }];
      if (!steps.need("shift-" + n, "router.route", { name: name, backends: backends })) return steps.answer();
      var shifted = { topic: "slot.shifted", slot: name, candidate: candidate, weight: weight };
      if (!steps.need("shifted-" + n, "emit", shifted)) return steps.answer();
      var watch = steps.decide("watch-" + n, "router.observe", {
        router: name, backend: candidate, for: about.observe,
        max_fail_ratio: about.max_fail_ratio, min_connections: about.min_connections,
      });
      if (!watch) return steps.answer();
      if (watch.status !== "ended") return rolledBack(steps, name, stable, candidate, watch.why || "");
      shifts.push(watch.output || {});
    }
  } else if (remembered) {
    // Remembered, what the stages gave is in what was done.
    (view.done || []).forEach(function (one) {
      if (/^watch-[0-9]+$/.test(one.key) && one.status === "ended") shifts.push(one.output || {});
    });
  }

  if (expose) {
    var all = { name: name, backends: [{ service: candidate, weight: 100 }] };
    if (!steps.need("promote", "router.route", all)) return steps.answer();
  }
  if (stable !== null || steps.done.retire) {
    if (!steps.need("retire", "service.stop", { service: stable })) return steps.answer();
  }
  if (!steps.need("remember", "set", { stable: candidate, generation: after.generation })) return steps.answer();

  var unwatched = shifts.filter(function (one) { return !one.connections; }).length;
  var promoted = {
    topic: "slot.promoted", slot: name, service: candidate, generation: after.generation,
    stages: shifts.length, unwatched: unwatched,
  };
  if (!steps.need("announce", "emit", promoted)) return steps.answer();
  // Promoted, and nothing was learnt of it: no connection reached it in
  // any stage it was watched through.
  if (shifts.length > 0 && unwatched === shifts.length) {
    var nothing = { topic: "slot.unwatched", slot: name, service: candidate, stages: shifts.length };
    if (!steps.need("unwatched", "emit", nothing)) return steps.answer();
  }
  return { end: "done", said: {
    address: front ? front.address : null, port: front ? front.port : null,
    service: candidate, generation: after.generation, unwatched: unwatched,
  } };
}

// Rolled back: everything to the version that was working, the new one
// stopped, and said.
function rolledBack(steps, name, stable, candidate, why) {
  var back = { name: name, backends: [{ service: stable, weight: 100 }] };
  if (!steps.decide("back", "router.route", back)) return steps.answer();
  if (!steps.decide("unproved", "service.stop", { service: candidate })) return steps.answer();
  var said = { topic: "slot.rolled_back", slot: name, candidate: candidate, reason: why };
  if (!steps.decide("rolled-back", "emit", said)) return steps.answer();
  return steps.stop("shift-failed", why);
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
// Decides `key`, and gives what it came to once it has settled (ended or failed).
Steps.prototype.decide = function (key, does, given) {
  this.decided.push({ key: key, do: does, with: given || {} });
  var done = this.done[key];
  return done && done.status !== "in hand" ? done : null;
};
// The same, for what it cannot go on without: what it gave, once it has
// ended; where it failed, the run fails with what it said.
Steps.prototype.need = function (key, does, given) {
  var done = this.decide(key, does, given);
  if (!done) return null;
  if (done.status === "ended") return done.output || {};
  this.failing = { key: key, why: done.why || "" };
  return null;
};
Steps.prototype.answer = function () {
  if (this.failing) return this.stop(this.failing.key + "-failed", this.failing.why);
  return { do: this.decided };
};
// The run fails, saying why.
Steps.prototype.stop = function (key, why) {
  this.decided.push({ key: key, do: "fail", with: { message: why } });
  return { do: this.decided };
};
