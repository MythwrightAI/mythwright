// std/design-library: a project's design library, its tokens and
// components as files of its `design` folder.
//
// A blueprint of one decision: the files of the library a project starts
// with are written (`design.init`) where they are not there yet: tokens
// with light and dark (`design/tokens.json`); a button, an input, a card
// and a nav bar (`design/components/`); a sign-in screen made of them
// (`design/screens/`); and a canvas with it on (`design/canvas.json`). A file that is there is
// left as it is, so applying it again gives back only what was taken
// away. What is in the files is the project's to change from then on, by
// hand on its Design page or by an agent: each is checked as it is
// written.
//
//   mw design init shop
//   mw apply std/design-library --project shop

var meta = {
  name: "std/design-library",
  version: 1,
  description: "Writes the design library a project starts with, its tokens and components as files, where they are not there yet.",
  takes: [],
  does: ["design.init"],
  ends: ["on"],
  cases: [
    {
      name: "writes the library and says how many files it wrote",
      view: { done: [{ key: "library", do: "design.init", status: "ended", output: { written: ["design/tokens.json", "design/components/button.json"], kept: [] } }] },
      answer: { end: "on", said: { written: 2, kept: 0 } },
    },
    {
      name: "asks for the library first",
      view: { done: [] },
      answer: { do: [{ key: "library", do: "design.init", with: {} }] },
    },
  ],
};

function next(view) {
  var decided = { key: "library", do: "design.init", with: {} };
  var done = (view.done || []).filter(function (one) { return one.key === "library"; })[0];
  if (!done || done.status === "in hand") return { do: [decided] };
  if (done.status === "failed") {
    return { do: [decided, { key: "failed-for", do: "fail", with: { message: "step `library` failed: " + (done.why || "") } }] };
  }
  var output = done.output || {};
  return { end: "on", said: { written: (output.written || []).length, kept: (output.kept || []).length } };
}
