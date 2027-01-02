// std/profile: the variables of this factory's profile, what its owner
// says is true of it, for everything here to read (`profile.vars`). What
// `blueprints/std/profile.bp` did, as a blueprint. Given `vars`, the set
// is replaced whole: applied with none, there are none. Given `set` or
// `unset` (`mw profile set <name> <value>`, `mw profile unset <name>`),
// those are changed and the rest left as they are (version 3, card 1323).
// They are not for secrets. Only the owner can apply it: it takes `admin`.

var meta = {
  name: "std/profile",
  version: "3",
  description: "Sets the variables of this factory's profile, for everything here to read.",
  takes: [
    {
      name: "vars", label: "Variables", kind: "table", default: {},
      sentence: "The variables, each a name and a plain value (text, a number, true or false), such as " +
        "{\"api\": \"https://api.example\", \"replicas\": 3}. They replace whatever was set; none clears them. " +
        "Not for secrets.",
    },
    {
      name: "set", label: "Variables to set", kind: "table", default: {},
      sentence: "Variables to give a value, leaving the rest as they are, such as {\"replicas\": 4}.",
    },
    {
      name: "unset", label: "Variables to remove", kind: "list", default: [],
      sentence: "Names of variables that are no longer to be set, leaving the rest as they are.",
    },
  ],
  does: ["profile.set", "profile.change"],
  holds: ["admin"],
  ends: ["done"],
  cases: [
    {
      name: "set",
      view: { about: { vars: { a: 1 } }, done: [{ key: "set", do: "profile.set", status: "ended",
        output: { names: ["a"], set: ["a"], changed: [], removed: [] } }] },
      answer: { end: "done", said: { names: ["a"], set: ["a"], changed: [], removed: [] } },
    },
    {
      name: "one changed, the rest left",
      view: { about: { set: { b: 2 }, unset: ["c"] } },
      answer: { do: [{ key: "set", do: "profile.change", with: { set: { b: 2 }, unset: ["c"] } }] },
    },
    {
      name: "changed",
      view: { about: { set: { b: 2 } }, done: [{ key: "set", do: "profile.change", status: "ended",
        output: { names: ["a", "b"], set: ["b"], changed: [], removed: [] } }] },
      answer: { end: "done", said: { names: ["a", "b"], set: ["b"], changed: [], removed: [] } },
    },
  ],
};

function next(view) {
  var about = view.about || {};
  var set = about.set || {};
  var unset = about.unset || [];
  var some = Object.keys(set).length > 0 || unset.length > 0;
  var asked = some
    ? { key: "set", do: "profile.change", with: { set: set, unset: unset } }
    : { key: "set", do: "profile.set", with: { vars: about.vars || {} } };
  var done = (view.done || [])[0];
  if (!done || done.status === "in hand") return { do: [asked] };
  if (done.status !== "ended") {
    return { do: [asked, { key: "failed", do: "fail", with: { message: done.why || "nothing was set" } }] };
  }
  var out = done.output || {};
  return { end: "done", said: { names: out.names, set: out.set, changed: out.changed, removed: out.removed } };
}
