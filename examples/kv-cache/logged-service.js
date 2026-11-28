// A service with a log feed attached.
//
// The feed is a component of its own (`uses`, the feed that ships,
// `std/log-feed`): start this again under the same key with another `to`
// and the feed is replaced while the service keeps running, untouched.
//
//   mw behaviour load examples/kv-cache/logged-service.js
//   mw apply logged-service --key cache --param binary=$PWD/target/debug/kv-cache
//   mw apply logged-service --key cache --param binary=$PWD/target/debug/kv-cache --param 'to=nc logs.internal 5140'

var meta = {
  name: "logged-service",
  takes: [
    { name: "binary", kind: "text", default: "target/debug/kv-cache", sentence: "The program that is started." },
    { name: "to", kind: "text", default: "", sentence: "Where the log goes; a file in the project if empty." },
  ],
  uses: [{ key: "logs", behaviour: "std/log-feed", with: { to: "${params.to}" } }],
  holds: ["fleet", "blueprints"],
  ends: ["done"],
  cases: [
    {
      name: "the service is hosted by the slot that ships",
      view: { about: { binary: "kv-cache", to: "" }, done: [] },
      answer: { do: [{ key: "host", do: "call", with: { behaviour: "std/slot", as: "slot", with: {
        name: "cache", service: { cmd: ["kv-cache"], health: { tcp: true, interval: "200ms" } },
      } } }] },
    },
  ],
};

function next(view) {
  var decided = [{ key: "host", do: "call", with: { behaviour: "std/slot", as: "slot", with: {
    name: "cache",
    service: { cmd: [view.about.binary], health: { tcp: true, interval: "200ms" } },
  } } }];
  var host = (view.done || []).filter(function (one) { return one.key === "host"; })[0];
  if (!host || host.status === "in hand") return { do: decided };
  if (host.status === "failed") return { do: decided.concat([{ key: "host-failed", do: "fail", with: { message: host.why } }]) };
  return { end: "done", said: { address: (host.output || {}).address } };
}
