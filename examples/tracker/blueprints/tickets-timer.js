// tracker/tickets-timer: asks our tracker once a minute which tickets
// changed, and has `tracker/tickets` look when any did. It is started by
// `tracker/tickets` where that was applied with `timer`, and stopped by
// it where it was not. The asking is the runner's, on a timer; what it
// hears when the answer is another is said to what keeps the tickets in
// step.

var meta = {
  name: "tracker/tickets-timer",
  version: "4",
  description: "Asks the tracker once a minute which tickets changed, and has the tickets blueprint look when any did.",
  takes: [
    { name: "key", label: "Secret name", kind: "text", default: "", sentence: "A secret the factory keeps that our tracker's command acts as." },
  ],
  env: { TRACKER_TOKEN: { secret: "${params.key}" } },
  hears: [
    { name: "asked", poll: { every: "1m", do: "tracker.changed" } },
  ],
  does: ["tracker.changed"],
  holds: ["extensions:tracker", "emit", "secrets"],
  ends: ["done"],
  cases: [
    {
      name: "what changed has what keeps the tickets in step look",
      view: { by: "asked", instance: { project: "shop" }, heard: { topic: "poll.changed", data: {} } },
      answer: { do: [{ key: "look", do: "emit", with: { topic: "tracker.look", project: "shop" }, must: true }] },
    },
  ],
};

function next(view) {
  if (view.by !== "asked") return { end: "done", said: {} };
  var done = (view.done || []).filter(function (one) { return one.key === "look" && one.status !== "in hand"; });
  if (done.length > 0) return { end: "done", said: {} };
  return { do: [{ key: "look", do: "emit", with: { topic: "tracker.look", project: (view.instance || {}).project }, must: true }] };
}
