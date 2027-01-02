// std/environments: the environments a project starts with, named sets
// of variables and secrets of its own (`dev`, `prod`), each made with no
// variables; one the project has already is left as it is, so applying
// it again is applying it once (docs/environments.md). What
// `blueprints/std/environments.bp` did, as a blueprint.

var meta = {
  name: "std/environments",
  // 3: what it holds for what it calls names `secrets:use`, a scope there is, in place of `secrets`, which nobody holds
  // whole, so applying it over another's was refused to the owner too (card 1570).
  version: "3",
  description: "Makes the environments a project starts with, dev and prod, each a named set of variables and secrets.",
  takes: [
    {
      name: "names", label: "Names", kind: "list", default: ["dev", "prod"],
      sentence: "The environments the project is to have, each a name such as `staging`.",
    },
  ],
  does: ["environment.ensure"],
  holds: ["projects", "shell", "secrets:use"],
  ends: ["done"],
  cases: [
    {
      name: "made",
      view: { about: { names: ["dev"] }, done: [{ key: "made", do: "environment.ensure", status: "ended",
        output: { made: ["dev"] } }] },
      answer: { end: "done", said: {} },
    },
  ],
};

function next(view) {
  var about = view.about || {};
  var asked = { key: "made", do: "environment.ensure", with: { names: about.names || [] } };
  var done = (view.done || [])[0];
  if (!done || done.status === "in hand") return { do: [asked] };
  if (done.status !== "ended") {
    return { do: [asked, { key: "failed", do: "fail", with: { message: done.why || "nothing was made" } }] };
  }
  return { end: "done", said: {} };
}
