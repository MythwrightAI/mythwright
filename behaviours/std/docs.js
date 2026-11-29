// std/docs: a project's library, its documents as the Markdown files of
// a folder.
//
// What the blueprint of the same name did (`blueprints/std/docs.bp`,
// version 1), as a behaviour of one decision: the library is declared, as
// a row of the project's tables (`collection.ensure`), from what is said
// below. The documents are the files that end in `.md` in the folder said
// (`docs`, unless another is said) and in the folders under it, as they
// are. A document's title is the heading it begins with, or its file's
// name; what is declared beyond that is kept in a block of settings at the
// head of a document that has any of it. A document is known by where it
// is (`shop-docs:guides:install` is `guides/install.md`), and what happens
// to it is kept as its history, as a card's is.
//
//   mw apply std/docs --project shop
//   mw apply std/docs --project shop --param folder=notes

var meta = {
  name: "std/docs",
  version: 2,
  takes: [
    { name: "folder", kind: "text", default: "docs", says: "The folder of the project the documents are in, from the top of the project; `.` for the project itself." },
  ],
  does: ["collection.ensure"],
  ends: ["on"],
  cases: [
    {
      name: "gives what the library is and how many documents it has",
      view: { about: { folder: "notes" }, done: [{ key: "library", do: "collection.ensure", status: "ended", output: { at: "notes", records: 2 } }] },
      answer: { end: "on", said: { folder: "notes", documents: 2 } },
    },
  ],
};

// The documents, and what is kept of each.
function library(folder) {
  return {
    key: "library",
    do: "collection.ensure",
    with: {
      name: "docs",
      store: "documents",
      at: folder,
      fields: {
        title: { type: "text", required: true },
        body: { type: "text" },
        path: { type: "text" },
        tags: { type: "list" },
        // Whether it is written out when the library is (`std/site`).
        public: { type: "flag" },
      },
      views: { library: { kind: "list" } },
      history: {
        "record.created": "{actor} wrote it",
        "record.updated": "{actor} changed its {changed}",
        "record.commented": "{actor} said: {body}",
        "record.removed": "{actor} took it away",
      },
    },
  };
}

function next(view) {
  var decided = library((view.about || {}).folder);
  var done = (view.done || []).filter(function (one) { return one.key === "library"; })[0];
  if (!done || done.status === "in hand") return { do: [decided] };
  if (done.status === "failed") {
    return { do: [decided, { key: "failed-for", do: "fail", with: { message: "step `library` failed: " + (done.why || "") } }] };
  }
  return { end: "on", said: { folder: done.output.at, documents: done.output.records } };
}
