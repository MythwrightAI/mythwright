// std/pause: the work of one project stopped for a while, and started again
// (decision 0048). A press begins it (`work stop`, `work start`, an app's
// control, the project's menu), run by the factory's own conductor, since the
// project's is what stops. A blueprint of one's own may start it too: at a time of day, at
// a limit on what was spent, while an application is in use.
//
// It decides when: at once, for as long as `for` says, or until somebody
// starts it; and how, as the person chose at the confirmation (`how`). What
// stopping is, it has no say in: from `project.hold` on, nothing new begins
// for the project, what is in hand is cut and kept or let finish, and
// `project.release` takes each up once. What is to be done around either
// for everybody goes here; what one blueprint lets go of as its project is
// held, it says itself (`held`, `goes_on` of its meta).
//
// Pressed again it is applied again over itself: the stop that waited to
// start the project again is over, and the last press is what is done.

var meta = {
  name: "std/pause",
  version: 1,
  description: "Stops the work of one project for a while, and starts it again from where it was.",
  takes: [
    { name: "project", kind: "text", sentence: "The project whose work it is." },
    { name: "does", kind: "text", default: "stop", sentence: "`stop`, or `start` to have it go on." },
    { name: "how", kind: "text", default: "terminate", sentence: "`terminate` cuts what is at work now; `safe` lets it finish." },
    { name: "services", kind: "text", default: "stop", sentence: "`stop`, the services its work started stopped with it and started again after; or `keep`." },
    { name: "for", kind: "text", default: "", sentence: "How long it is stopped, such as `1h`; until somebody starts it, if empty." },
    { name: "by", kind: "text", default: "", sentence: "Who pressed, as an actor; whoever applied it, if empty." },
    { name: "by_name", kind: "text", default: "", sentence: "What they are called." },
    { name: "through", kind: "text", default: "", sentence: "What the key it was pressed through is called, where an application's was." },
  ],
  does: ["project.hold", "project.release"],
  holds: ["projects:stop", "projects:start"],
  ends: ["stopped", "started"],
  cases: [
    {
      name: "stopped_until_somebody_starts_it",
      view: { about: { project: "shop", does: "stop", by: "user:ada", by_name: "Ada" }, done: [] },
      answer: { do: [{ key: "hold", must: true, do: "project.hold", with: { project: "shop", how: "terminate", services: "stop", for: "", by: "user:ada", by_name: "Ada", through: "" } }] },
    },
    {
      name: "over_once_it_is_stopped",
      view: { about: { project: "shop", does: "stop" }, done: [{ key: "hold", do: "project.hold", status: "ended", output: { held: true } }] },
      answer: { end: "stopped" },
    },
    {
      name: "stopped_for_an_hour_it_waits",
      view: { about: { project: "shop", does: "stop", how: "safe", for: "1h" }, done: [{ key: "hold", do: "project.hold", status: "ended", output: { held: true } }] },
      answer: { do: [
        { key: "hold", must: true, do: "project.hold", with: { project: "shop", how: "safe", services: "stop", for: "1h", by: "", by_name: "", through: "" } },
        { key: "wait", must: true, do: "wait", with: { for: "1h" } },
      ] },
    },
    {
      name: "and_starts_it_again",
      view: { about: { project: "shop", does: "stop", how: "safe", for: "1h" }, done: [
        { key: "hold", do: "project.hold", status: "ended", output: { held: true } },
        { key: "wait", do: "wait", status: "ended", output: { timed_out: false } },
      ] },
      answer: { do: [
        { key: "hold", must: true, do: "project.hold", with: { project: "shop", how: "safe", services: "stop", for: "1h", by: "", by_name: "", through: "" } },
        { key: "wait", must: true, do: "wait", with: { for: "1h" } },
        { key: "release", must: true, do: "project.release", with: { project: "shop", by: "", by_name: "" } },
      ] },
    },
    {
      name: "started_by_a_press",
      view: { about: { project: "shop", does: "start", by: "user:ada", by_name: "Ada" }, done: [] },
      answer: { do: [{ key: "release", must: true, do: "project.release", with: { project: "shop", by: "user:ada", by_name: "Ada" } }] },
    },
  ],
};

function next(view) {
  var about = view.about || {};
  var by = about.by || "", called = about.by_name || "";
  var ended = {};
  (view.done || []).forEach(function (one) { if (one.status === "ended") ended[one.key] = true; });
  var release = { key: "release", must: true, do: "project.release", with: { project: about.project, by: by, by_name: called } };
  if (about.does === "start") return ended.release ? { end: "started" } : { do: [release] };
  var hold = { key: "hold", must: true, do: "project.hold", with: {
    project: about.project, how: about.how || "terminate", services: about.services || "stop", for: about.for || "", by: by, by_name: called, through: about.through || "",
  } };
  if (!ended.hold) return { do: [hold] };
  if (!about.for) return { end: "stopped" };
  var wait = { key: "wait", must: true, do: "wait", with: { for: about.for } };
  if (!ended.wait) return { do: [hold, wait] };
  return ended.release ? { end: "started" } : { do: [hold, wait, release] };
}
