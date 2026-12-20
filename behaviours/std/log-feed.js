// std/log-feed: attached to an instance, every service it starts gets a
// log feed, a small component of its own that follows the service's log
// and ships it somewhere.
//
//   uses: [{ key: "logs", blueprint: "std/log-feed" }]
//   // or, to send it somewhere:
//   uses: [{ key: "logs", blueprint: "std/log-feed", with: { to: "nc logs.internal 5140" } }]
//
// The feed is a service in a slot of its own, so changing how logs are
// shipped (applying again with another `to`) replaces the feed and
// nothing else: the service it follows is never touched. What
// `blueprints/std/log-feed.bp` did, as a blueprint; following a file as it
// grows has no program that is on every system, so the feed is a line of
// the system's shell, as the text's was.
//
// Version 4 also looks, once it listens (its own `instance.active`), at
// the services the instance it is attached to runs already, and follows
// each: it hears a service start only from when it is active, and the
// instance it is attached to may start one before that. Version 3, which
// did not, is answered by this (`behaviours::WAS`).

var meta = {
  name: "std/log-feed",
  version: "4",
  description: "Gives every service an instance starts a log feed, which follows the service's log and ships it somewhere.",
  takes: [
    {
      name: "to", label: "Destination", kind: "text", default: "",
      sentence: "A command that reads lines on standard input. Without it, each service's log is appended to " +
        "<service>.feed.log in the project.",
    },
  ],
  // What the instance it is attached to starts and stops, without this
  // feed's own services: a feed does not get a feed.
  hears: [
    { name: "started", on: "service.started", scope: "target" },
    { name: "stopped", on: "service.stopped", scope: "target" },
    // Once it listens: what started before that.
    { name: "listening", on: "instance.active", scope: "own" },
  ],
  does: ["service.status", "service.list"],
  holds: ["fleet", "blueprints"],
  ends: ["done"],
  cases: [
    {
      name: "a service's log found first",
      view: { about: { to: "" }, heard: { topic: "service.started", data: { service: "web" } } },
      answer: { do: [{ key: "source", do: "service.status", with: { service: "web" } }] },
    },
    {
      name: "a feed stopped with its service",
      view: { about: { to: "" }, heard: { topic: "service.stopped", data: { service: "web" } } },
      answer: { do: [{ key: "stopped", do: "stop", with: { instance: "feed-web" } }] },
    },
    {
      name: "once it listens, what its instance runs already is listed",
      view: { about: { to: "" }, by: "listening", heard: { topic: "instance.active", data: {} } },
      answer: { do: [{ key: "services", do: "service.list", with: {} }] },
    },
    {
      name: "each service running before it listened is followed, as one heard starting is",
      view: {
        about: { to: "" }, by: "listening", heard: { topic: "instance.active", data: {} },
        done: [
          { key: "services", do: "service.list", status: "ended", output: { services: [{ name: "web", log: "/l/web.log" }] } },
        ],
      },
      answer: { do: [
        { key: "services", do: "service.list", with: {} },
        { key: "feed-0", do: "call", with: { blueprint: "std/slot", as: "feed-web", with: {
          name: "web-feed", expose: false, rollout: "replace",
          service: { run: "tail -n +1 -F '/l/web.log' >> web.feed.log", restart: "always" },
        } } },
      ] },
    },
    {
      name: "with nothing running before it listened it is done",
      view: {
        about: { to: "" }, by: "listening", heard: { topic: "instance.active", data: {} },
        done: [{ key: "services", do: "service.list", status: "ended", output: { services: [] } }],
      },
      answer: { end: "done", said: {} },
    },
  ],
};

function next(view) {
  var about = view.about || {};
  var heard = view.heard || {};
  var service = (heard.data || {}).service;
  var done = {};
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  var settled = function (key) { return done[key] && done[key].status !== "in hand" ? done[key] : null; };
  var failed = function (decided, key) {
    return { do: decided.concat([{ key: key + "-failed", do: "fail", with: { message: done[key].why || "" } }]) };
  };
  if (view.by === "listening") return looked(about, settled, failed);
  if (!heard.topic) return { end: "done", said: {} };
  if (heard.topic === "service.stopped") {
    var stopping = [{ key: "stopped", do: "stop", with: { instance: "feed-" + service } }];
    var stopped = settled("stopped");
    if (!stopped) return { do: stopping };
    return stopped.status === "ended" ? { end: "done", said: {} } : failed(stopping, "stopped");
  }
  var decided = [{ key: "source", do: "service.status", with: { service: service } }];
  var source = settled("source");
  if (!source) return { do: decided };
  if (source.status !== "ended") return failed(decided, "source");
  decided.push(feeding("feed", service, (source.output || {}).log, about));
  var feed = settled("feed");
  if (!feed) return { do: decided };
  return feed.status === "ended" ? { end: "done", said: {} } : failed(decided, "feed");
}

// The feed of `service`, whose output is written to `log`, as the
// decision `key`: a slot of its own under `feed-<service>`, so that the
// same asked twice finds it.
function feeding(key, service, log, about) {
  var follows = "tail -n +1 -F '" + log + "'";
  var run = about.to ? follows + " | " + about.to : follows + " >> " + service + ".feed.log";
  return { key: key, do: "call", with: { blueprint: "std/slot", as: "feed-" + service, with: {
    name: service + "-feed", expose: false, rollout: "replace", service: { run: run, restart: "always" },
  } } };
}

// Once it listens: each service its instance runs already, followed.
function looked(about, settled, failed) {
  var decided = [{ key: "services", do: "service.list", with: {} }];
  var listed = settled("services");
  if (!listed) return { do: decided };
  if (listed.status !== "ended") return failed(decided, "services");
  var services = (listed.output || {}).services || [];
  for (var i = 0; i < services.length; i++) {
    var key = "feed-" + i;
    decided.push(feeding(key, services[i].name, services[i].log, about));
    var feed = settled(key);
    if (!feed) return { do: decided };
    if (feed.status !== "ended") return failed(decided, key);
  }
  return { end: "done", said: {} };
}
