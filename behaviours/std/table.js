// std/table: a table of a project's own, rows written by hand and columns
// added by whoever looks at it.
//
// What the blueprint of the same name did (`blueprints/std/table.bp`,
// version 1), as a blueprint of one decision: the table is declared, as a
// row of the project's tables (`collection.ensure`), from what is said
// below, keeping what is done to and said on its rows (`HISTORY`). It is what New… and then Table in the side panel applies for a
// project, as whoever asked, under the key `table-<name>`. It never
// declares a table over one the project has (`anew`): applied again under
// its own key it is the same done twice, and a name something else made a
// table of is refused, with nothing of that table changed.
//
//   mw apply std/table --project shop --key table-reading --param name=reading

var LAYOUTS = ["table", "list", "gallery"];

// What it keeps of each row's history, as a table a pipeline fills keeps it
// (`typed::through::HISTORY`, which a test holds this to): what is written
// of a row, and what is said on it and attached to it or taken away.
var HISTORY = {
  "record.created": "{actor} added it",
  "record.updated": "{actor} {changes}",
  "record.removed": "{actor} removed it",
  "record.commented": "{actor} said: {body}",
  "record.attached": "{actor} attached {name}",
  "record.attached.restored": "{actor} gave {name} back from the Trash",
  "record.detached": "{actor} took away {name}[, moving it to {into}]",
};


var meta = {
  name: "std/table",
  process_name: "${params.title ? params.title : params.name}",
  version: 2,
  description: "A table of a project's own, rows written by hand and columns added by whoever looks at it.",
  takes: [
    { name: "name", label: "Name", kind: "text", says: "What the table is called, as the project, its address and the command line know it." },
    { name: "title", label: "Title", kind: "text", default: "", says: "What it is called for people, where that is other than its name." },
    { name: "layout", label: "Layout", choices: LAYOUTS, kind: "text", default: "table", says: "How its rows are first laid out: table, list or gallery." },
  ],
  does: ["collection.ensure"],
  ends: ["on"],
  cases: [
    {
      name: "declares the table with its first column",
      view: { about: { name: "reading", title: "", layout: "list" }, done: [] },
      answer: { do: [{ key: "table", do: "collection.ensure", with: { name: "reading", title: "", anew: true, fields: { title: { type: "text", required: true } }, views: { all: { kind: "list" } }, history: HISTORY } }] },
    },
  ],
};

function next(view) {
  var about = view.about || {};
  if (LAYOUTS.indexOf(about.layout) < 0) {
    var why = "`layout` is `" + about.layout + "`, and a table is first laid out as one of: " + LAYOUTS.join(", ");
    return { do: [{ key: "refused", do: "fail", with: { message: why } }] };
  }
  // The table, its first column and how it is first laid out.
  var table = {
    key: "table",
    do: "collection.ensure",
    with: {
      name: about.name,
      title: about.title,
      anew: true,
      fields: { title: { type: "text", required: true } },
      views: { all: { kind: about.layout } },
      history: HISTORY,
    },
  };
  var done = (view.done || []).filter(function (one) { return one.key === "table"; })[0];
  if (!done || done.status === "in hand") return { do: [table] };
  if (done.status === "failed") {
    return { do: [table, { key: "failed-for", do: "fail", with: { message: "step `table` failed: " + (done.why || "") } }] };
  }
  return { end: "on", said: { name: done.output.name } };
}
