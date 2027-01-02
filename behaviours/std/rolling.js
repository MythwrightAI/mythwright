// std/rolling: the same thing done on each device of a list, one device
// at a time. The first device is the canary: where the command fails
// there, or the check after it never passes, the rollout stops, the
// devices after it are never touched, and the run's error names the
// device and says why. A device's own name, or `local`, is the device
// it runs on.
//
//   mw apply std/rolling --param 'devices=["builder-1","builder-2"]' \
//       --param run="systemctl --user restart worker" \
//       --param check="wget -qO- localhost:8080/health"
//
// What `blueprints/std/rolling.bp` and `std/rolling-step` did, as one
// blueprint. Stopped part way, it carries on from the step it was at:
// each device's work, each try of its check and each wait between are
// steps of their own, keyed by the device's place in the list.

var meta = {
  name: "std/rolling",
  version: "3",
  description: "Does the same thing on each device of a list, one at a time, and stops at the first where it fails.",
  takes: [
    { name: "devices", label: "Devices", kind: "list", sentence: "Device names, in the order to go." },
    { name: "run", label: "Command", kind: "text", sentence: "The command to run on each device." },
    { name: "check", label: "Check", kind: "text", default: "", sentence: "A command that must succeed afterwards; none if empty." },
    {
      name: "settle", label: "Time to settle", kind: "text", default: "0s",
      sentence: "How long to leave a device before moving on to the next.",
    },
  ],
  does: ["shell"],
  holds: ["shell", "blueprints"],
  ends: ["done"],
  cases: [
    {
      name: "the first device's work first",
      view: { about: { devices: ["a", "b"], run: "go", check: "", settle: "0s" }, done: [] },
      answer: { do: [{ key: "work-1", do: "shell", with: { run: "go" }, device: "a" }] },
    },
    {
      name: "the second after the first",
      view: { about: { devices: ["a", "b"], run: "go", check: "", settle: "0s" }, done: [
        { key: "work-1", do: "shell", status: "ended", output: {} },
      ] },
      answer: { do: [
        { key: "work-1", do: "shell", with: { run: "go" }, device: "a" },
        { key: "work-2", do: "shell", with: { run: "go" }, device: "b" },
      ] },
    },
    {
      name: "stopped at the first that fails",
      view: { about: { devices: ["a", "b"], run: "go", check: "", settle: "0s" }, done: [
        { key: "work-1", do: "shell", status: "failed", why: "exited with code 1" },
      ] },
      answer: { do: [
        { key: "work-1", do: "shell", with: { run: "go" }, device: "a" },
        { key: "stopped", do: "fail", with: { message: "on a, its work failed: exited with code 1" } },
      ] },
    },
    {
      name: "a check tried again after a wait",
      view: { about: { devices: ["a"], run: "go", check: "ok", settle: "0s" }, done: [
        { key: "work-1", do: "shell", status: "ended", output: {} },
        { key: "check-1-1", do: "shell", status: "failed", why: "not yet" },
      ] },
      answer: { do: [
        { key: "work-1", do: "shell", with: { run: "go" }, device: "a" },
        { key: "check-1-1", do: "shell", with: { run: "ok" }, device: "a" },
        { key: "again-1-1", do: "wait", with: { for: "2s" } },
      ] },
    },
    {
      name: "done",
      view: { about: { devices: ["a"], run: "go", check: "", settle: "0s" }, done: [
        { key: "work-1", do: "shell", status: "ended", output: {} },
      ] },
      answer: { end: "done", said: { devices: 1 } },
    },
  ],
};

// How many times a check is tried, and how long it waits before each try
// after the first: something that has just restarted is rarely ready at once.
var TRIES = 6;
var WAITS = ["2s", "4s", "8s", "16s", "32s"];

function next(view) {
  var about = view.about || {};
  var steps = new Steps(view);
  var devices = about.devices || [];
  for (var at = 0; at < devices.length; at++) {
    var device = devices[at], n = at + 1;
    var work = steps.decide("work-" + n, "shell", { run: about.run }, device);
    if (!work) return steps.answer();
    if (work.status !== "ended") return steps.stop("on " + device + ", its work failed: " + (work.why || ""));
    if (about.check) {
      for (var tried = 1; ; tried++) {
        var check = steps.decide("check-" + n + "-" + tried, "shell", { run: about.check }, device);
        if (!check) return steps.answer();
        if (check.status === "ended") break;
        if (tried === TRIES) {
          return steps.stop("on " + device + ", its check never passed: " + (check.why || ""));
        }
        if (!steps.decide("again-" + n + "-" + tried, "wait", { for: WAITS[tried - 1] })) return steps.answer();
      }
    }
    if (about.settle && about.settle !== "0s" && about.settle !== 0) {
      if (!steps.decide("settle-" + n, "wait", { for: about.settle })) return steps.answer();
    }
  }
  return { end: "done", said: { devices: devices.length } };
}

// What has been decided so far, a step at a time: each decided only once
// the one before it has settled, as a text's steps go one after another.
function Steps(view) {
  this.done = {};
  var done = this.done;
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.decided = [];
}
// Decides `key`, and gives what it came to once it has settled (ended or failed).
Steps.prototype.decide = function (key, does, given, device) {
  var one = { key: key, do: does, with: given || {} };
  if (device) one.device = device;
  this.decided.push(one);
  var done = this.done[key];
  return done && done.status !== "in hand" ? done : null;
};
Steps.prototype.answer = function () {
  return { do: this.decided };
};
// The run fails, saying why.
Steps.prototype.stop = function (why) {
  this.decided.push({ key: "stopped", do: "fail", with: { message: why } });
  return { do: this.decided };
};
