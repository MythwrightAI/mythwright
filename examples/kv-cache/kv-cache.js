// Build a small key-value cache and host it behind a stable address.
//
// Start it once and the cache is started. Start it again under the same
// key with another `version` and the new one is rolled out as a canary by
// the slot that ships (`std/slot`): started beside the old, given 10%,
// then 50%, then all of the traffic, watched at each stage, and rolled
// back if it misbehaves (`fault` makes it).
//
// It builds with `cargo build -p kv-cache`, so as it stands it is for a
// checkout of this repository, where that command means something. Built
// beforehand, it is given the program and told not to build:
//
//   cargo build -p kv-cache
//   mw behaviour load examples/kv-cache/kv-cache.js
//   mw apply kv-cache --key kv-cache --param build=false --param binary=$PWD/target/debug/kv-cache
//   mw apply kv-cache --key kv-cache --param build=false --param binary=$PWD/target/debug/kv-cache --param version=v2

var meta = {
  name: "kv-cache",
  takes: [
    { name: "version", kind: "text", default: "v1", sentence: "Reported by the cache; change it to roll out." },
    { name: "port", kind: "number", default: 0, sentence: "Port of the stable address; 0 picks a free one." },
    { name: "build", kind: "flag", default: true, sentence: "Build the program first." },
    { name: "binary", kind: "text", default: "target/debug/kv-cache", sentence: "The program that is started." },
    { name: "observe", kind: "text", default: "20s", sentence: "How long each stage of a rollout is watched." },
    { name: "fault", kind: "text", default: "", sentence: "Make this version misbehave, to see a rollback." },
  ],
  does: ["system.check", "shell"],
  holds: ["shell", "fleet", "blueprints"],
  ends: ["done"],
  cases: [
    {
      name: "built, it is hosted by the slot that ships",
      view: {
        about: { version: "v2", port: 0, build: true, binary: "target/debug/kv-cache", observe: "20s", fault: "" },
        done: [
          { key: "check", do: "system.check", status: "ended", output: {} },
          { key: "build", do: "shell", status: "ended", output: {} },
        ],
      },
      answer: { do: [
        { key: "check", do: "system.check", with: { min_free_mem_mb: 128, min_free_disk_mb: 128 } },
        { key: "build", do: "shell", with: { cmd: ["cargo", "build", "-p", "kv-cache"] }, timeout: "30m" },
        { key: "host", do: "call", with: { blueprint: "std/slot", as: "slot", with: {
          name: "kv-cache", listen: 0, observe: "20s",
          service: { cmd: ["target/debug/kv-cache"], env: { KV_VERSION: "v2", KV_FAULT: "" }, health: { tcp: true, interval: "200ms" } },
        } } },
      ] },
    },
  ],
};

function found(view, key) {
  return (view.done || []).filter(function (one) { return one.key === key; })[0];
}

// Each decided again in every answer, and the next only once the one
// before it has ended. One that fails fails the run.
function needed(view, decided, decision) {
  decided.push(decision);
  var one = found(view, decision.key);
  if (!one || one.status === "in hand") return null;
  return one;
}

function next(view) {
  var about = view.about;
  var decided = [];
  var check = needed(view, decided, { key: "check", do: "system.check", with: { min_free_mem_mb: 128, min_free_disk_mb: 128 } });
  if (!check) return { do: decided };
  if (check.status === "failed") return { do: decided.concat([{ key: "check-failed", do: "fail", with: { message: check.why } }]) };
  if (about.build) {
    var build = needed(view, decided, { key: "build", do: "shell", with: { cmd: ["cargo", "build", "-p", "kv-cache"] }, timeout: "30m" });
    if (!build) return { do: decided };
    if (build.status === "failed") return { do: decided.concat([{ key: "build-failed", do: "fail", with: { message: build.why } }]) };
  }
  var host = needed(view, decided, { key: "host", do: "call", with: { blueprint: "std/slot", as: "slot", with: {
    name: "kv-cache",
    listen: about.port,
    observe: about.observe,
    service: {
      cmd: [about.binary],
      env: { KV_VERSION: about.version, KV_FAULT: about.fault },
      health: { tcp: true, interval: "200ms" },
    },
  } } });
  if (!host) return { do: decided };
  if (host.status === "failed") {
    // Said for whatever watches rollouts, and then the run fails with why.
    decided.push({ key: "rollout-failed", do: "emit", with: { topic: "kv.rollout_failed", version: about.version, reason: host.why } });
    var told = found(view, "rollout-failed");
    if (!told || told.status === "in hand") return { do: decided };
    return { do: decided.concat([{ key: "host-failed", do: "fail", with: { message: host.why } }]) };
  }
  var out = host.output || {};
  return { end: "done", said: { address: out.address, port: out.port, version: about.version } };
}
