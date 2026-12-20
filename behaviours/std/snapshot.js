// std/snapshot: a copy of this factory, written to a folder, to start
// another factory from (`mw up --profile dev2 --from <folder>`). What
// `blueprints/std/snapshot.bp` did, as a blueprint. The folder holds the
// database as it was at one moment, what was attached to messages, the
// installed extensions and the projects' files, and `snapshot.json`;
// nothing in it is signed in and nothing in it is running
// (docs/profiles.md). This factory is only read. Only the owner can
// apply it: it takes `admin`.

var meta = {
  name: "std/snapshot",
  version: "2",
  description: "Writes a copy of this factory to a folder, to start another factory from.",
  takes: [
    {
      name: "to", label: "Destination", kind: "text",
      sentence: "The folder to write it to, by its whole path: one that does not exist yet, or an empty one, " +
        "outside the factory's data and its projects.",
    },
  ],
  does: ["factory.snapshot"],
  holds: ["admin"],
  ends: ["done"],
  cases: [
    {
      name: "written",
      view: { about: { to: "/x" }, done: [{ key: "snapshot", do: "factory.snapshot", status: "ended",
        output: { to: "/x", snapshot: "/x/snapshot.json", made: 1, files: 2, left_out: [] } }] },
      answer: { end: "done", said: { to: "/x", snapshot: "/x/snapshot.json", made: 1, files: 2, left_out: [] } },
    },
  ],
};

function next(view) {
  var about = view.about || {};
  var asked = { key: "snapshot", do: "factory.snapshot", with: { to: about.to } };
  var done = (view.done || [])[0];
  if (!done || done.status === "in hand") return { do: [asked] };
  if (done.status !== "ended") {
    return { do: [asked, { key: "failed", do: "fail", with: { message: done.why || "it was not written" } }] };
  }
  var out = done.output || {};
  return { end: "done", said: {
    to: out.to, snapshot: out.snapshot, made: out.made, files: out.files, left_out: out.left_out,
  } };
}
