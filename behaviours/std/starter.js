// std/starter: a project begun for whoever takes it, set up with what it
// is asked to start with (a board, a library and a fleet, as the factory's
// conductor offers it), ready for a first card. One step, `project.begin`,
// as whoever applied this: what adding a project with `set_up` does. The
// project is called what it is asked, and is refused where that is taken,
// saying which project has it only to whoever opens that one (card 1462).
// Once it is added the factory's conductor gives it its own conductor,
// which takes up what it was set up with.

var meta = {
  name: "std/starter",
  version: "2",
  description: "Starts a project with a board, a library and a fleet, as whoever takes it, ready for a first card.",
  takes: [
    {
      name: "name", label: "Name", kind: "text", default: "My first project",
      sentence: "What the project is called; refused where that is taken, saying which project has it only to whoever opens that one.",
    },
    {
      name: "set_up", label: "Set up", kind: "list", default: ["board", "docs", "fleet"], offers_in: ["blueprint"],
      sentence: "What it starts with, by the names of what a project may be set up with (`mw project create --help`).",
    },
  ],
  does: ["project.begin"],
  holds: ["projects", "blueprints", "board", "records", "channels", "agents"],
  ends: ["done", "failed"],
  cases: [
    {
      name: "it begins the project, as asked, called anew",
      view: { about: { name: "Shop", set_up: ["board"] } },
      answer: { do: [{ key: "begun", do: "project.begin", with: { name: "Shop", set_up: ["board"], anew: true } }] },
    },
    {
      name: "begun, it says which project, and what it was given",
      view: {
        about: { name: "Shop", set_up: ["board"] },
        done: [{ key: "begun", do: "project.begin", status: "ended", output: { id: "shop", name: "Shop", set_up: { given: {} } } }],
      },
      answer: { end: "done", said: { project: "shop", name: "Shop", set_up: { given: {} } } },
    },
    {
      name: "one that could not be begun says why",
      view: {
        about: { name: "Shop", set_up: ["board"] },
        done: [{ key: "begun", do: "project.begin", status: "failed", why: "no" }],
      },
      answer: { end: "failed", said: { why: "no" } },
    },
  ],
};

function next(view) {
  var about = view.about || {};
  var asked = { key: "begun", do: "project.begin", with: { name: about.name, set_up: about.set_up, anew: true } };
  var done = (view.done || [])[0];
  if (!done || done.status === "in hand") return { do: [asked] };
  if (done.status !== "ended") return { end: "failed", said: { why: done.why || "the project was not begun" } };
  var out = done.output || {};
  return { end: "done", said: { project: out.id, name: out.name, set_up: out.set_up } };
}
