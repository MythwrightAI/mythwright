// std/insights: a project's Insights, a line of its side panel that opens a
// short guide to its insight tables: tables a pipeline fills from what the
// project's own scripts say happened (a build ran, a release went out), one
// line a script runs for each row (card 864). It makes no table and sets no
// pipeline: the guide does, as somebody chooses a starting point there. It
// puts the line in the project's outline (`outline.put`), where it is drawn
// only once something puts it there; applying it again puts it nowhere new.
// One of the things a project may be set up with (`std/project`'s rows,
// `insights`), off unless chosen, and added later from the project's New….

var meta = {
  name: "std/insights",
  version: "1",
  description: "Gives a project an Insights line, a short guide to tables its own scripts fill, one line run for each row.",
  takes: [],
  does: ["outline.put"],
  holds: ["projects"],
  ends: ["done"],
  cases: [
    {
      name: "put",
      view: { about: {}, done: [{ key: "put", do: "outline.put", status: "ended", output: { folder: null, changed: true } }] },
      answer: { end: "done", said: {} },
    },
    {
      name: "putting",
      view: { about: {}, done: [] },
      answer: { do: [{ key: "put", do: "outline.put", with: { things: ["insights"] } }] },
    },
  ],
};

function next(view) {
  var asked = { key: "put", do: "outline.put", with: { things: ["insights"] } };
  var done = (view.done || [])[0];
  if (!done || done.status === "in hand") return { do: [asked] };
  if (done.status !== "ended") {
    return { do: [asked, { key: "failed", do: "fail", with: { message: done.why || "the Insights line was not put" } }] };
  }
  return { end: "done", said: {} };
}
