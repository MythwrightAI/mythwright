// github/issues-timer: asks GitHub once a minute which issues changed, for
// a factory that GitHub cannot reach, and has `github/issues` look when any
// did. It is started by `github/issues` where that was applied with
// `timer`, and stopped by it where it was not.
//
// What the blueprint of the same name did (version 1, in the manifest), as
// a blueprint: the asking is the runner's, on a timer, and what it hears
// when the answer is another is said to what keeps the issues in step.

var meta = {
  name: "github/issues-timer",
  version: "5",
  description: "Asks GitHub once a minute which issues changed, for a factory GitHub cannot reach, and has the issues blueprint look when any did.",
  takes: [
    { name: "key", label: "Secret name", kind: "text", default: "", sentence: "A secret the factory keeps that the program acts as at GitHub. Left empty, the program acts as whoever is signed in to it on this device." },
  ],
  env: { GH_TOKEN: { secret: "${params.key}" } },
  hears: [{ name: "asked", poll: { every: "1m", do: "github.changed" } }],
  does: ["github.changed"],
  holds: ["extensions:github", "emit", "secrets"],
  ends: ["done"],
  cases: [
    {
      name: "what changed has what keeps the issues in step look",
      view: { by: "asked", instance: { project: "shop" }, heard: { topic: "poll.changed", data: {} } },
      answer: { do: [{ key: "look", do: "emit", with: { topic: "issues.look", project: "shop" }, must: true }] },
    },
  ],
};

function next(view) {
  if (view.by !== "asked") return { end: "done", said: {} };
  var done = (view.done || []).filter(function (one) { return one.key === "look" && one.status !== "in hand"; });
  if (done.length > 0) return { end: "done", said: {} };
  return { do: [{ key: "look", do: "emit", with: { topic: "issues.look", project: (view.instance || {}).project }, must: true }] };
}
