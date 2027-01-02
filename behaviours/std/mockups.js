// std/mockups: a project's mockups, pages made to try an idea with.
//
// What the blueprint of the same name did (`blueprints/std/mockups.bp`,
// version 1), as a blueprint of one decision: the mockups are declared, as
// a row of the project's tables (`collection.ensure`), from what is said
// below. A mockup is a folder of plain web files in the folder said
// (`mockups`, unless another is said): it is one for holding a file called
// `index.html`, and whatever that page uses is beside it. What is kept
// about a mockup beyond its files is in a small file beside its page,
// `mockup.yaml`. A mockup is known by where it is (`shop-mockups:pricing`
// is `mockups/pricing/`), and what happens to one is kept as its history.
//
//   mw apply std/mockups --project shop
//   mw apply std/mockups --project shop --param folder=design/mockups

var meta = {
  name: "std/mockups",
  version: 2,
  description: "A project's mockups: folders of plain web files made to try an idea with.",
  takes: [
    { name: "folder", label: "Folder", kind: "text", default: "mockups", says: "The folder of the project the mockups are in, from the top of the project. Each folder in it that holds an `index.html` is one." },
  ],
  does: ["collection.ensure"],
  ends: ["on"],
  cases: [
    {
      name: "gives where the mockups are and how many there are",
      view: { about: { folder: "mockups" }, done: [{ key: "mockups", do: "collection.ensure", status: "ended", output: { at: "mockups", records: 0 } }] },
      answer: { end: "on", said: { folder: "mockups", mockups: 0 } },
    },
  ],
};

// The mockups, and what is kept of each.
function mockups(folder) {
  return {
    key: "mockups",
    do: "collection.ensure",
    with: {
      name: "mockups",
      store: "mockups",
      at: folder,
      fields: {
        title: { type: "text", required: true },
        path: { type: "text" },
        // The mockup this is another way of doing, where it is one.
        of: { type: "record", of: "mockups" },
        status: { type: "choice", of: ["draft", "review", "chosen", "dropped"] },
        notes: { type: "text" },
      },
      views: { mockups: { kind: "gallery" } },
      history: {
        "record.created": "{actor} made it",
        "record.updated": "{actor} changed its {changed}",
        "record.commented": "{actor} said: {body}",
        "record.removed": "{actor} took it away",
      },
    },
  };
}

function next(view) {
  var decided = mockups((view.about || {}).folder);
  var done = (view.done || []).filter(function (one) { return one.key === "mockups"; })[0];
  if (!done || done.status === "in hand") return { do: [decided] };
  if (done.status === "failed") {
    return { do: [decided, { key: "failed-for", do: "fail", with: { message: "step `mockups` failed: " + (done.why || "") } }] };
  }
  return { end: "on", said: { folder: done.output.at, mockups: done.output.records } };
}
