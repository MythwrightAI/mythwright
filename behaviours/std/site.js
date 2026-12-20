// std/site: a project's library written out as web pages that anything
// can serve: a front page, a page for each document that is published,
// the pictures and files those pages use, and one style sheet. Only what
// is published is written (a document that says `public: true` in its
// head, or every one with `publish: all`). It stays, and writes the
// library out again whenever a file of it is added, changed or taken
// away; the folder is replaced as a whole each time, and only if an
// export wrote what is in it.
//
//   mw apply std/site --project shop
//   mw apply std/site --project shop --param publish=all --param to=public
//
// What `blueprints/std/site.bp` did, as a blueprint.

var meta = {
  name: "std/site",
  version: "3",
  description: "Writes a project's published documents out as web pages, and again whenever the library changes.",
  takes: [
    { name: "library", label: "Library", kind: "text", default: "docs", sentence: "The library, by its name: `docs` is what `std/docs` makes." },
    {
      name: "to", label: "Destination", kind: "text", default: "site",
      sentence: "The folder of the project the pages are written to, from the top of the project. It is replaced " +
        "as a whole, and has to be beside the library's own folder, not in it.",
    },
    {
      name: "publish", label: "Documents to publish", choices: ["marked", "all"], kind: "text", default: "marked",
      sentence: "Which documents: `marked`, the ones whose own settings say `public: true`; or `all`.",
    },
  ],
  // Every way a document comes to change is a file of the project
  // changing; and so many changed at once that they were not each said.
  hears: [
    { name: "changed", on: "project.file.changed", where: { project: "${instance.project}" } },
    { name: "many", on: "project.rescanned", where: { project: "${instance.project}" } },
  ],
  does: ["library.export"],
  holds: ["projects", "records"],
  ends: ["done"],
  cases: [
    {
      name: "written out, and its folder kept",
      view: { about: { library: "docs", to: "site", publish: "marked" }, done: [
        { key: "written", do: "library.export", status: "ended",
          output: { from: "docs", to: "site", pages: 2, files: 0, left_out: [] } },
      ] },
      answer: { do: [
        { key: "written", do: "library.export", with: { collection: "docs", to: "site", publish: "marked" } },
        { key: "where", do: "set", with: { folder: "docs" } },
      ] },
    },
    {
      name: "a file that is none of the library's changes nothing",
      view: {
        about: { library: "docs", to: "site", publish: "marked" }, kept: { folder: "docs" },
        heard: { topic: "project.file.changed", data: { folders: ["src"] } },
      },
      answer: { end: "done", said: {} },
    },
  ],
};

function next(view) {
  var about = view.about || {};
  var heard = view.heard || {};
  var data = heard.data || {};
  var export_ = { collection: about.library, to: about.to, publish: about.publish };
  var done = {};
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  var failed = function (key) {
    return { do: decided.concat([{ key: key + "-failed", do: "fail", with: { message: done[key].why || "" } }]) };
  };
  var decided = [{ key: "written", do: "library.export", with: export_ }];
  if (heard.topic === "project.file.changed") {
    var folder = (view.kept || {}).folder;
    if (!(data.folders || []).some(function (one) { return one === folder; })) return { end: "done", said: {} };
  }
  var written = done.written;
  if (!written || written.status === "in hand") return { do: decided };
  if (written.status !== "ended") return failed("written");
  if (heard.topic) return { end: "done", said: {} };
  // The library's own folder is kept, to know which changes to a file are changes to it.
  var out = written.output || {};
  decided.push({ key: "where", do: "set", with: { folder: out.from } });
  var where = done.where;
  if (!where || where.status === "in hand") return { do: decided };
  if (where.status !== "ended") return failed("where");
  return { end: "done", said: { to: out.to, pages: out.pages, files: out.files, left_out: out.left_out } };
}
