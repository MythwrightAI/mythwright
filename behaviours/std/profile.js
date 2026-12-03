// std/profile: the variables of this factory's profile, what its owner
// says is true of it, for everything here to read (`profile.vars`). What
// `blueprints/std/profile.bp` did, as a blueprint. The set is replaced
// whole: applied with none, there are none. They are not for secrets.
// Only the owner can apply it: it takes `admin`.

var meta = {
  name: "std/profile",
  version: "2",
  description: "Sets the variables of this factory's profile, for everything here to read.",
  takes: [
    {
      name: "vars", kind: "table", default: {},
      sentence: "The variables, each a name and a plain value (text, a number, true or false), such as " +
        "{\"api\": \"https://api.example\", \"replicas\": 3}. They replace whatever was set; none clears them. " +
        "Not for secrets.",
    },
  ],
  does: ["profile.set"],
  holds: ["admin"],
  ends: ["done"],
  cases: [
    {
      name: "set",
      view: { about: { vars: { a: 1 } }, done: [{ key: "set", do: "profile.set", status: "ended",
        output: { names: ["a"], set: ["a"], changed: [], removed: [] } }] },
      answer: { end: "done", said: { names: ["a"], set: ["a"], changed: [], removed: [] } },
    },
  ],
};

function next(view) {
  var about = view.about || {};
  var asked = { key: "set", do: "profile.set", with: { vars: about.vars || {} } };
  var done = (view.done || [])[0];
  if (!done || done.status === "in hand") return { do: [asked] };
  if (done.status !== "ended") {
    return { do: [asked, { key: "failed", do: "fail", with: { message: done.why || "nothing was set" } }] };
  }
  var out = done.output || {};
  return { end: "done", said: { names: out.names, set: out.set, changed: out.changed, removed: out.removed } };
}
